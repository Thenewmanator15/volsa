//! The second layer of a plane: the scan compared, drawn right of a line down the panel, each
//! point of the patient read through its own placement after any lining up.

use volsa_core::{Affine, Patient, WindowLevel};

use crate::colour::Colour;
use crate::second::SecondOnCard;
use crate::volume_params::{MIN_WINDOW, rows_to_texture};

/// How the scan compared is drawn beside the one shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SecondLayer {
    /// From a point of the patient as the scan shown places it to the same point as the scan
    /// compared places it: the identity when the two are drawn as scanned.
    pub lined_up: Affine<Patient, Patient>,
    /// Its own window.
    pub window: WindowLevel,
    /// Its own colours.
    pub colour: Colour,
    /// Where the line is, as a share of the panel's width from its left: the scan shown is
    /// drawn left of it and the scan compared right of it.
    pub line: f32,
}

/// What the shader is told of the second layer: three rows from the patient to the compared
/// texture, then its window with the line's pixel and whether it is drawn, then its colours.
/// All nought when there is none to draw.
pub(super) fn params(
    second: Option<&SecondOnCard>,
    layer: Option<SecondLayer>,
    width: f32,
) -> [[f32; 4]; 5] {
    let (Some(second), Some(layer)) = (second, layer) else {
        return [[0.0; 4]; 5];
    };
    let to_voxel = layer.lined_up.then(&second.patient_to_voxel());
    let [u, v, w] = rows_to_texture(&to_voxel, second.dims());
    let (smallest, span) = second.mapping();
    let black = (layer.window.low() - smallest) / span;
    let black_to_white = (layer.window.width / span).max(MIN_WINDOW);
    let line = layer.line.clamp(0.0, 1.0) * width;
    [
        u,
        v,
        w,
        [black, black_to_white, line, 1.0],
        layer.colour.numbers(),
    ]
}
