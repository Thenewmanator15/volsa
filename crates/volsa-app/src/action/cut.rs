//! What can be done to the cuts that open the 3D view.

/// Something done to a cut through the volume in the 3D view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CutAction {
    /// Cut the volume open straight across the view, through the middle of the scene.
    Add,
    /// Move a cut along its own direction.
    Move {
        /// Which cut, by its place in the list.
        cut: usize,
        /// How far, in millimetres; a positive distance removes more.
        by_mm: f64,
    },
    /// Turn a cut with the pointer.
    Turn {
        /// Which cut, by its place in the list.
        cut: usize,
        /// How far the pointer was dragged, in pixels across and down.
        by: [f32; 2],
    },
    /// Take a cut away.
    Remove {
        /// Which cut, by its place in the list.
        cut: usize,
    },
}
