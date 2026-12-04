//! The keys that arrange the pictures: S for the slices, T for the three planes, D for 3D; and
//! no key of an action is taken while a text field has the keyboard.

use egui::{Event, Key, Modifiers, RawInput};

use super::super::keys::{self, Held};
use super::*;
use crate::pictures::Pictures;
use crate::scene::SceneStatus;
use crate::state::Layout;
use crate::testing::thick_scan_ready;

/// What pressing `key` alone does in `state`, while its action can be used.
fn pressed(key: Key, state: &AppState) -> Option<Action> {
    match keys::pressed(key, Held::default(), state)? {
        Does::Act(act) => act(state),
        Does::Ask(_) => None,
    }
}

/// Shows UT-C-04.
#[test]
fn s_t_and_d_arrange_the_pictures_as_slices_three_planes_and_3d() {
    let mut state = thick_scan_ready();
    state.scene.status = SceneStatus::Ready;
    let mut flat = thick_scan_ready();
    flat.scene.status = SceneStatus::Unavailable(Vec::new());
    for (key, id, pictures) in [
        (Key::S, "pictures.slices", Pictures::Slices),
        (Key::T, "pictures.planes", Pictures::Planes),
        (Key::D, "pictures.scene", Pictures::Scene),
    ] {
        let set = Some(Action::SetPictures(pictures));
        assert_eq!(pressed(key, &state), set, "{key:?}");
        let shortcut = find(id).and_then(|command| command.key);
        assert_eq!(shortcut.map(|shortcut| shortcut.key), Some(key), "{id}");
        // With no 3D view, the arrangements that show it are left as they are.
        let wanted = set.filter(|_| pictures == Pictures::Slices);
        assert_eq!(pressed(key, &flat), wanted, "{key:?} with no 3D view");
    }
}

/// Shows LT-11.
#[test]
fn l_switches_the_light_between_lit_and_even_and_back() {
    use volsa_render::Look;

    use crate::reducer::reduce;
    let mut state = thick_scan_ready();
    state.scene.status = SceneStatus::Ready;
    assert!(state.scene.lit, "Volsa starts lit");
    assert_eq!(pressed(Key::L, &state), Some(Action::SceneLit(false)));
    reduce(&mut state, Action::SceneLit(false));
    assert_eq!(pressed(Key::L, &state), Some(Action::SceneLit(true)));
    let shortcut = find("scene.light.switch").and_then(|command| command.key);
    assert_eq!(shortcut.map(|shortcut| shortcut.shown), Some("L"));
    // Its two buttons each say what they choose, and neither has the key to itself.
    for (id, lit) in [("scene.light.lit", true), ("scene.light.even", false)] {
        let command = find(id).expect("listed");
        assert!(command.key.is_none(), "{id}");
        let Does::Act(act) = &command.does else {
            panic!("{id} changes the state");
        };
        assert_eq!(act(&state), Some(Action::SceneLit(lit)), "{id}");
    }
    // Only the Surface look is lit this way: in the others the key does nothing, and the
    // buttons say why.
    for look in [Look::Vr, Look::Mip] {
        state.scene.look = look;
        assert_eq!(pressed(Key::L, &state), None, "{look:?}");
        let why = (find("scene.light.even").expect("listed").why_not)(&state);
        assert!(why.is_some_and(|why| why.contains("Surface")), "{look:?}");
    }
    // And with no 3D view there is nothing to light.
    let mut flat = thick_scan_ready();
    flat.scene.status = SceneStatus::Unavailable(Vec::new());
    assert_eq!(pressed(Key::L, &flat), None);
}

/// A key pressed with nothing held.
fn down(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// What the window's key path takes from a frame in which H, 1, M and / are pressed, after
/// a frame in which a text field was drawn, and given the keyboard if `typing`.
fn typed(typing: bool) -> (Vec<Action>, Vec<Request>) {
    let state = thick_scan_ready();
    let ctx = egui::Context::default();
    let mut text = String::new();
    let field = egui::Id::new("a field");
    let mut taken = (Vec::new(), Vec::new());
    let pressed = [Key::H, Key::Num1, Key::M, Key::Slash].map(down);
    for events in [Vec::new(), pressed.to_vec()] {
        let input = RawInput {
            events,
            ..RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let drawn = ui.add(egui::TextEdit::singleline(&mut text).id(field));
            if typing {
                drawn.request_focus();
            }
            taken = keys::answered(ui.ctx(), &state);
        });
        // No renderer is behind this pass to take the font texture.
        output.textures_delta.clear();
    }
    taken
}

/// Shows UI-04 and UI-05.
#[test]
fn keys_do_nothing_while_a_text_field_has_focus() {
    let (actions, requests) = typed(true);
    assert_eq!((actions, requests), (Vec::new(), Vec::new()));
    let (actions, requests) = typed(false);
    let flip = Action::Flip {
        viewport: 0,
        horizontal: true,
    };
    assert_eq!(actions, [flip, Action::SetLayout(Layout::One)]);
    assert_eq!(
        requests,
        [Request::ShowTab(Tab::Measure), Request::Search],
        "with the field let go"
    );
}
