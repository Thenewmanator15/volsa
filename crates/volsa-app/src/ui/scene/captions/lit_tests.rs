//! What a lit scene is drawn from, and what it says of itself.

use volsa_render::{Light, Look};

use super::*;
use crate::action::Action;
use crate::reducer::reduce;
use crate::testing::thick_scan_ready;

/// Shows LT-13.
#[test]
fn a_lit_surface_is_drawn_sharpened_and_says_that_its_shadows_are_drawn() {
    let state = thick_scan_ready();
    assert!(state.scene.lit, "Volsa starts lit");
    let scene = scene_params(&state, 1.0).expect("a scene");
    assert_eq!((scene.look, scene.light), (Look::Surface, Light::SHARPENED));
    assert_eq!(lit_text(&state), Some(LIT));
    assert!(LIT.contains("Lit") && LIT.contains("not measured"), "{LIT}");
}

/// Shows LT-02 and LT-13.
#[test]
fn in_even_light_and_in_the_other_looks_nothing_is_lit_and_nothing_is_said() {
    let mut even = thick_scan_ready();
    reduce(&mut even, Action::SceneLit(false));
    let scene = scene_params(&even, 1.0).expect("a scene");
    assert_eq!(scene.light, Light::Even);
    assert_eq!(lit_text(&even), None);
    for look in [Look::Vr, Look::Mip] {
        let mut state = thick_scan_ready();
        reduce(&mut state, Action::SceneLook(look));
        assert!(
            state.scene.lit,
            "the choice stands for when the surface is back"
        );
        let scene = scene_params(&state, 1.0).expect("a scene");
        assert_eq!((scene.look, scene.light), (look, Light::Even));
        assert_eq!(lit_text(&state), None, "{look:?}");
    }
}

/// Shows LT-13.
#[test]
fn a_scene_with_nothing_to_draw_says_nothing_of_its_light() {
    let state = AppState::default();
    assert_eq!(scene_params(&state, 1.0), None);
    assert_eq!(lit_text(&state), None);
}
