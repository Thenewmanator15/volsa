//! Saving the 3D scene: what the menu offers, what a notice says, and that a picture and a
//! turntable are made into their files, here or on a worker.

use std::io::Cursor;

use egui::{Event, Modifiers, PointerButton, RawInput, pos2};
use image::AnimationDecoder;
use image::codecs::gif::GifDecoder;
use volsa_core::{Point, WindowLevel};
use volsa_render::{Camera, Look, NamedView};

use super::*;

fn scene() -> SceneParams {
    SceneParams {
        camera: Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 0.5),
        window: WindowLevel::new(200.0, 400.0),
        look: Look::Surface,
        cuts: Vec::new(),
        slice: None,
        quality: 0.5,
        skip_empty: true,
        light: volsa_render::Light::Even,
    }
}

/// Click down the menu and gather what was asked for, in the order met.
fn sweep(there: bool) -> Vec<Asked> {
    let ctx = egui::Context::default();
    let mut state = AppState::default();
    if there {
        state.scene.status = crate::scene::SceneStatus::Ready;
    }
    let mut asked = Vec::new();
    let mut pass = |events: Vec<Event>| {
        let input = RawInput {
            events,
            ..RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| asked.extend(contents(ui, &state)));
        // No renderer is behind these passes to take the font texture.
        output.textures_delta.clear();
    };
    pass(Vec::new());
    for y in (4..80u8).step_by(4) {
        let pos = pos2(30.0, f32::from(y));
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        pass(vec![Event::PointerMoved(pos), button(true)]);
        pass(vec![button(false)]);
    }
    asked.dedup();
    asked
}

#[test]
fn the_menu_offers_a_picture_and_a_turntable_once_there_is_a_3d_view() {
    assert_eq!(sweep(true), [Asked::Picture, Asked::Turntable]);
    assert_eq!(sweep(false), []);
}

#[test]
fn a_picture_is_saved_and_the_notice_names_the_file_and_nothing_else() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let path = folder.path().join("volsa-3d.png");
    let notice = save_picture(&path, &[9; 3 * 2 * 4], [3, 2]);
    assert_eq!(
        (notice.kind, notice.text.as_str()),
        (NoticeKind::Info, "Saved volsa-3d.png")
    );
    let read = image::load_from_memory(&std::fs::read(&path).expect("reads")).expect("a png");
    assert_eq!((read.width(), read.height()), (3, 2));
    let failed = save_picture(
        &folder.path().join("no folder").join("x.png"),
        &[9; 24],
        [3, 2],
    );
    assert_eq!(failed.kind, NoticeKind::Error);
    assert!(
        failed.text.starts_with("The file could not be written"),
        "{}",
        failed.text
    );
}

/// Shows NW-08.
#[test]
fn a_picture_is_made_into_its_file_on_a_worker_which_says_when_it_is_saved() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let path = folder.path().join("volsa-3d.png");
    let (sender, reports) = std::sync::mpsc::channel();
    let mut session = crate::session::Session::new(sender, reports, 1 << 20, None);
    let rgba = vec![9; 3 * 2 * 4];
    let meanwhile = save_picture_on(session.workers(), path.clone(), rgba, [3, 2]);
    assert_eq!(
        (meanwhile.kind, meanwhile.text.as_str()),
        (NoticeKind::Info, "Saving volsa-3d.png…"),
        "said at once: the window does not wait for the file"
    );
    let said = |session: &crate::session::Session| {
        let notices = &session.state().notices;
        notices
            .iter()
            .any(|notice| notice.text == "Saved volsa-3d.png")
    };
    while !said(&session) {
        let heard = session.wait(std::time::Duration::from_secs(60));
        assert!(heard > 0, "the worker says how it went");
    }
    let read = image::load_from_memory(&std::fs::read(&path).expect("reads")).expect("a png");
    assert_eq!((read.width(), read.height()), (3, 2));
}

#[test]
fn a_turntable_draws_seventy_two_scenes_at_full_quality_and_saves_them_as_a_gif() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let path = folder.path().join("volsa-3d.gif");
    let mut making = Turntable::new(path.clone(), &scene(), [200.0, 100.0]);
    assert_eq!(making.progress(), (0, 72));
    let mut yaws = Vec::new();
    while let Some((scene, viewport, size)) = making.next() {
        assert_eq!((viewport, size), ([200.0, 100.0], [200, 100]));
        assert_eq!((scene.quality, scene.look), (1.0, Look::Surface));
        yaws.push(scene.camera.yaw);
        let grey = u8::try_from(yaws.len()).expect("72 at most");
        making.take([grey, grey, grey, 255].repeat(200 * 100));
    }
    assert_eq!((yaws.len(), making.progress()), (72, (72, 72)));
    assert_eq!(yaws[0], scene().camera.yaw, "it starts as the scene is");
    yaws.dedup();
    assert_eq!(yaws.len(), 72, "and every picture is from a different side");
    let notice = making.finish();
    assert_eq!(notice.text, "Saved volsa-3d.gif");
    let file = Cursor::new(std::fs::read(&path).expect("reads"));
    let frames = GifDecoder::new(file).expect("a gif").into_frames().count();
    assert_eq!(frames, 72);
}

/// Shows LT-14.
#[test]
fn each_picture_of_a_lit_turntable_is_sharpened_and_an_even_one_is_left_even() {
    let lit = SceneParams {
        light: Light::SHARPENED,
        ..scene()
    };
    let making = Turntable::new(PathBuf::from("volsa-3d.gif"), &lit, [200.0, 100.0]);
    let sixteen = Light::Lit(Lit {
        picture: 15,
        rough: false,
    });
    assert!(making.scenes.iter().all(|scene| scene.light == sixteen));
    let even = Turntable::new(PathBuf::from("volsa-3d.gif"), &scene(), [200.0, 100.0]);
    assert!(even.scenes.iter().all(|scene| scene.light == Light::Even));
}

#[test]
fn a_turntable_with_no_pictures_drawn_says_so_and_writes_nothing() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let path = folder.path().join("volsa-3d.gif");
    let notice = Turntable::new(path.clone(), &scene(), [400.0, 300.0]).finish();
    assert_eq!(notice.kind, NoticeKind::Error);
    assert_eq!(notice.text, "There is no picture of that size to save.");
    assert!(!path.exists());
}

/// A turntable of small pictures with every one drawn.
fn drawn(path: PathBuf) -> Turntable {
    let mut making = Turntable::new(path, &scene(), [20.0, 10.0]);
    while let Some((_, _, [wide, high])) = making.next() {
        making.take(vec![200; (wide * high * 4) as usize]);
    }
    making
}

#[test]
fn what_is_said_while_a_turntable_is_put_together_gives_way_to_how_it_went() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let making = drawn(folder.path().join("volsa-3d.gif"));
    let (saving, stopped) = (making.saving(), making.not_saved());
    assert_eq!(
        (saving.kind, saving.text.as_str()),
        (NoticeKind::Info, "Saving volsa-3d.gif…")
    );
    let said = "volsa-3d.gif could not be saved: putting its pictures together stopped part-way.";
    assert_eq!(
        (stopped.kind, stopped.text.as_str()),
        (NoticeKind::Error, said)
    );
    let done = making.finish();
    assert!(saving.key.is_some(), "so that the next takes its place");
    assert_eq!((saving.key, stopped.key), (done.key, done.key));
}

#[test]
fn a_finished_turntable_is_put_together_on_a_worker_which_says_when_it_is_saved() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let path = folder.path().join("volsa-3d.gif");
    let (sender, reports) = std::sync::mpsc::channel();
    let mut session = crate::session::Session::new(sender, reports, 1 << 20, None);
    let meanwhile = finish_on(session.workers(), drawn(path.clone()));
    assert_eq!(meanwhile.text, "Saving volsa-3d.gif…");
    let said = |session: &crate::session::Session| {
        let notices = &session.state().notices;
        notices
            .iter()
            .any(|notice| notice.text == "Saved volsa-3d.gif")
    };
    while !said(&session) {
        let heard = session.wait(std::time::Duration::from_secs(60));
        assert!(heard > 0, "the worker says how it went");
    }
    let file = Cursor::new(std::fs::read(&path).expect("reads"));
    let frames = GifDecoder::new(file).expect("a gif").into_frames().count();
    assert_eq!(frames, 72);
}
