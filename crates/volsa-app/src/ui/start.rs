//! Opening the window: the size it opens at, and what a picture of it wants in it.

use std::path::PathBuf;

use super::{VolsaApp, capture, icon, rehearse};
use crate::prefs::SMALLEST_WINDOW;

/// The size the window opens at, in points at the interface's usual size, when no size is
/// remembered: small enough for most screens, until it is fitted to the one it is on.
const OPENS_AT: [f32; 2] = [1024.0, 640.0];
/// The size of a picture's window when the picture asks for none, in points of the
/// interface.
const PICTURE: [f32; 2] = [1440.0, 900.0];

impl VolsaApp {
    /// Make ready what a picture of the window wants: the interface at the size it asks for,
    /// everything at rest rather than fading in, the windows and the tab it wants open in it,
    /// and the pictures arranged as it asks.
    pub(super) fn set_up_a_picture(&mut self, ctx: &egui::Context) {
        ctx.set_zoom_factor(capture::zoom().unwrap_or(1.0));
        // A picture is of things as they come to rest, not part-way through fading in.
        ctx.all_styles_mut(|style| style.animation_time = 0.0);
        // A picture for the documentation may want one of the windows open in it.
        let wanted = std::env::var(capture::SHOW_VARIABLE).unwrap_or_default();
        let opens = capture::opens(&wanted);
        self.tags.open = opens.tags;
        self.rail.other_open = opens.other;
        if opens.speed {
            self.watch.toggle_line();
        }
        if opens.search {
            self.search.open();
        }
        if let Some(tab) = capture::tab_asked(&wanted) {
            self.screen.show_tab(tab);
        }
        if capture::asks_for(&wanted, "more") {
            super::tabs::open_every_fold(ctx);
        }
        if let Some(pictures) = capture::arrangement_asked(&wanted) {
            self.dispatch(crate::action::Action::SetPictures(pictures));
        }
        self.help_open = opens.keys;
        self.about_open = opens.about;
        self.pose = capture::pose(&wanted);
        self.label_pose = capture::label_pose(&wanted);
    }
}

/// The size the window opens at, in points at the interface's usual size: for a picture, the
/// size it asks for at the interface size it asks for; otherwise the size remembered, or one
/// small enough for most screens. Either way, never smaller than the smallest window.
fn opening_size(capturing: bool) -> [f32; 2] {
    let size = if capturing {
        let asked = std::env::var(capture::SIZE_VARIABLE).ok();
        let asked = asked.and_then(|size| capture::size_from(&size));
        capture::window_for(asked.unwrap_or(PICTURE), capture::zoom().unwrap_or(1.0))
    } else {
        let (settings, _) = capture::folders(false);
        let remembered = crate::prefs::Kept::new(settings).remembered().window;
        remembered.unwrap_or(OPENS_AT)
    };
    let ([wide, high], [least_w, least_h]) = (size, SMALLEST_WINDOW);
    [wide.max(least_w), high.max(least_h)]
}

/// Open the Volsa window and run until it is closed. `initial` is a scan to open at once,
/// and `labels` a label file to open on it as soon as it can be shown in 3D.
///
/// If the window's code panics, the window is gone by the time the panic reaches here: the
/// person is told that Volsa stopped and where its log is, in a message window of the system
/// for a build with no console, and the panic then goes on to end the program. A picture of
/// the window tells no one.
///
/// # Errors
///
/// When the window or its graphics device cannot be created.
pub fn run(initial: Option<PathBuf>, labels: Option<PathBuf>) -> eframe::Result {
    // A rehearsal is like a picture in this: its window is the size a picture's is, it reads
    // and writes none of what Volsa keeps between runs, and a crash in it tells no one.
    let capturing = capture::Capture::from_environment().is_some();
    let capturing = rehearse::keeps_nothing(capturing, rehearse::asked_now().as_deref());
    let (settings, local) = capture::folders(capturing);
    crate::log::start(local.as_deref());
    crate::moved::into_local(settings.as_deref(), local.as_deref());
    // The screen the window is on is not known until the window is there: it opens at this
    // size and is fitted to its screen on its first frame.
    let viewport = egui::ViewportBuilder::default()
        .with_title("Volsa")
        .with_icon(icon::icon())
        .with_inner_size(opening_size(capturing))
        .with_min_inner_size(SMALLEST_WINDOW);
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    crate::device::ask_for_what_volumes_need(&mut options.wgpu_options);
    // This thread draws the window: it is run before the work behind it, which can keep every
    // core busy, so that no frame waits for a turn (docs/measurements/2026-12-03-wipe.md).
    let first = volsa_models::put_this_thread_first();
    tracing::info!("the window's thread is put first: {first}");
    let create = move |creation: &eframe::CreationContext<'_>| -> Result<Box<dyn eframe::App>, _> {
        Ok(Box::new(VolsaApp::new(creation, initial, labels)))
    };
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        eframe::run_native("Volsa", options, Box::new(create))
    }));
    ran.unwrap_or_else(|panic| {
        if let Some(said) = crate::said::after_a_crash(capturing, crate::log::path()) {
            crate::said::tell(&said, crate::said::WINDOWED);
        }
        std::panic::resume_unwind(panic)
    })
}
