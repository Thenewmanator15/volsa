//! Saving the 3D scene as a picture or as a turntable that goes once round the patient. What
//! is saved is the scene alone: no letters, captions or handles, and no words but those of a
//! lit picture, which says in its corner that it is lit (see the module `stamp`).

use std::path::{Path, PathBuf};

use egui::Ui;
use volsa_core::SeriesId;
use volsa_render::{Light, Lit, SceneParams, turntable};

use crate::export::{
    ExportError, SUGGESTED_NAME, TURNTABLE_FRAMES, TURNTABLE_SECONDS, gif, png, turntable_size,
    write,
};
use crate::state::{AppState, Notice, NoticeKind};
use crate::ui::commands::{self, Does, Request};
use crate::worker::Workers;

mod progress;

pub use progress::{is_open as turntable_is_open, progress, stop as stop_turntable};

/// How many pictures each picture of a lit turntable is the average of. A turntable's
/// pictures are small and shown for a twelfth of a second each: a third of what a still
/// view is given is enough, and keeps the window answering while they are drawn.
const TURNTABLE_LIT_PICTURES: u32 = 16;

/// The key of the notice that says how saving went.
const SAVING: &str = "saving";

/// What the person asked to save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// The scene as it is, as one picture.
    Picture,
    /// The scene going once round the patient, as an animation.
    Turntable,
}

/// What the Export menu holds: a button for each kind of file, each an action of the list of
/// actions. Greyed until there is a 3D view to save.
pub fn contents(ui: &mut Ui, state: &AppState) -> Option<Asked> {
    let picture = commands::button(ui, "scene.save.picture", state, None);
    let turning = commands::button(ui, "scene.save.turntable", state, None);
    match picture.or(turning)? {
        Does::Ask(Request::SaveScene(asked)) => Some(asked),
        _ => None,
    }
}

/// Ask the person where to save, offering a name that says nothing of the scan.
pub fn choose(asked: Asked) -> Option<PathBuf> {
    let (title, kind, ending) = match asked {
        Asked::Picture => ("Save the 3D view as a picture", "PNG picture", "png"),
        Asked::Turntable => ("Save a turntable of the 3D view", "Animated GIF", "gif"),
    };
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(format!("{SUGGESTED_NAME}.{ending}"))
        .add_filter(kind, &[ending])
        .save_file()
}

/// Save one picture, and say how it went. Making the file takes a moment, so the window has
/// a worker do this ([`save_picture_on`]).
pub fn save_picture(path: &Path, rgba: &[u8], size: [u32; 2]) -> Notice {
    said(path, png(rgba, size).and_then(|file| write(path, &file)))
}

/// Make a picture into a PNG file and write it, on a worker, so that the window is not held up
/// meanwhile. What to say until then is given back; the worker posts how it went when it is
/// done.
pub fn save_picture_on(workers: &Workers, path: PathBuf, rgba: Vec<u8>, size: [u32; 2]) -> Notice {
    let (name, meanwhile) = (name_of(&path), saving(&path));
    let why = "writing it stopped part-way";
    let otherwise = about(
        NoticeKind::Error,
        format!("{name} could not be saved: {why}."),
    );
    workers.post(otherwise, move || save_picture(&path, &rgba, size));
    meanwhile
}

/// What to tell the person once a file has been saved, or has not.
pub fn said(path: &Path, outcome: Result<(), ExportError>) -> Notice {
    match outcome {
        Ok(()) => about(NoticeKind::Info, format!("Saved {}", name_of(path))),
        Err(why) => about(NoticeKind::Error, why.to_string()),
    }
}

/// A notice about saving. Each takes the place of the one before.
fn about(kind: NoticeKind, text: String) -> Notice {
    Notice {
        kind,
        text,
        details: Vec::new(),
        key: Some(SAVING),
    }
}

/// The name of the file the person chose, without the folders it is in.
fn name_of(path: &Path) -> String {
    let name = path.file_name();
    name.map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A picture of the scene being drawn to be saved: where it goes and what it is of, kept
/// from frame to frame while a lit picture, the average of 48, is drawn a picture a frame.
pub struct Picture {
    /// Where the person chose to save it.
    pub path: PathBuf,
    /// The scene as it stood when the drawing began, the size it is laid out at, and the
    /// picture's size in pixels.
    pub scene: SceneParams,
    pub viewport: [f32; 2],
    pub pixels: [u32; 2],
    /// The series it is of: with another shown, it is begun again as a picture of that.
    pub series: Option<SeriesId>,
    /// Whether the person has been told that it is being saved.
    pub said: bool,
}

/// What to say while a picture is drawn and made into its file.
pub fn saving(path: &Path) -> Notice {
    about(NoticeKind::Info, format!("Saving {}…", name_of(path)))
}

/// A notice that a picture could not be drawn for saving.
pub fn not_drawn(why: &impl ToString) -> Notice {
    about(NoticeKind::Error, why.to_string())
}

/// Put a finished turntable's pictures together and write its file on a worker, so that the
/// window is not held up meanwhile. What to say until then is given back; the worker posts
/// how it went when it is done.
pub fn finish_on(workers: &Workers, making: Turntable) -> Notice {
    let (meanwhile, otherwise) = (making.saving(), making.not_saved());
    workers.post(otherwise, move || making.finish());
    meanwhile
}

/// A turntable being made. One picture is drawn for each frame the interface draws, so the
/// window stays alive and the person can stop it.
pub struct Turntable {
    path: PathBuf,
    /// The scene for each picture, in order.
    scenes: Vec<SceneParams>,
    /// The pictures drawn so far.
    drawn: Vec<Vec<u8>>,
    /// The size the scene is laid out at, and the size of each picture in pixels.
    viewport: [f32; 2],
    size: [u32; 2],
}

impl Turntable {
    /// A turntable of the scene as it is now, to be saved at `path`.
    pub fn new(path: PathBuf, scene: &SceneParams, viewport: [f32; 2]) -> Self {
        let cameras = turntable(&scene.camera, TURNTABLE_FRAMES);
        // A lit scene is drawn lit, each picture sharpened as far as a turntable's are.
        let light = match scene.light {
            Light::Even => Light::Even,
            Light::Lit(_) => Light::Lit(Lit {
                picture: TURNTABLE_LIT_PICTURES - 1,
                rough: false,
            }),
        };
        let full = |camera| SceneParams {
            camera,
            quality: 1.0,
            light,
            ..scene.clone()
        };
        Self {
            path,
            scenes: cameras.into_iter().map(full).collect(),
            drawn: Vec::new(),
            viewport,
            size: turntable_size(viewport),
        }
    }

    /// How many pictures have been drawn, and how many there will be.
    pub fn progress(&self) -> (usize, usize) {
        (self.drawn.len(), self.scenes.len())
    }

    /// The scene to draw next, the size it is laid out at and the picture's size in pixels;
    /// `None` when every picture has been drawn.
    pub fn next(&self) -> Option<(&SceneParams, [f32; 2], [u32; 2])> {
        let scene = self.scenes.get(self.drawn.len())?;
        Some((scene, self.viewport, self.size))
    }

    /// Take the picture drawn of the scene [`Turntable::next`] gave.
    pub fn take(&mut self, rgba: Vec<u8>) {
        self.drawn.push(rgba);
    }

    /// What to say while the pictures are put together and the file is written.
    pub fn saving(&self) -> Notice {
        about(NoticeKind::Info, format!("Saving {}…", name_of(&self.path)))
    }

    /// What to say if putting the pictures together stops before it can say how it went.
    pub fn not_saved(&self) -> Notice {
        let name = name_of(&self.path);
        let why = "putting its pictures together stopped part-way";
        about(
            NoticeKind::Error,
            format!("{name} could not be saved: {why}."),
        )
    }

    /// Put the pictures together, write the file, and say how it went.
    pub fn finish(self) -> Notice {
        let file = gif(&self.drawn, self.size, TURNTABLE_SECONDS);
        said(&self.path, file.and_then(|file| write(&self.path, &file)))
    }
}

#[cfg(test)]
mod tests;
