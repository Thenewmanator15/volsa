//! A made-up disc as a hospital hands one over, for measuring how soon Volsa shows a picture
//! of an export of many series: forty series of the made-up body in some eight thousand
//! files, one of them plainly the most detailed. Every value is invented.

use std::path::Path;

use rayon::prelude::*;
use volsa_dicom::testkit::{SliceOptions, classic_slice};

use crate::body::{self, HEIGHT};
use crate::{big, study};

/// How many series the disc holds.
pub const SERIES: u16 = 40;
/// Which of them, counting from 1, is the most detailed.
pub const MOST_DETAILED: u16 = 17;
/// The side, in pixels, and the slices of the most detailed series.
const DETAILED: (u16, u16) = (512, 400);
/// The side and the slices of the other series, taken in turn.
const OTHERS: [(u16, u16); 6] = [
    (256, 200),
    (192, 230),
    (128, 270),
    (256, 130),
    (320, 70),
    (160, 300),
];
/// How far across the body every series reaches, in millimetres.
const ACROSS: f64 = 410.0;

/// How the disc is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disc {
    /// Every file in one folder, numbered through, and not a folder for each series.
    pub flat: bool,
    /// A disc for a test: a tenth of the slices, each an eighth of the side.
    pub small: bool,
}

/// The side and the slices of the series numbered `number`, counting from 1.
pub fn shape(number: u16, small: bool) -> (u16, u16) {
    let (side, slices) = if number == MOST_DETAILED {
        DETAILED
    } else {
        let turn = usize::from(number) % OTHERS.len();
        OTHERS.get(turn).copied().unwrap_or(DETAILED)
    };
    if small {
        (side / 8, (slices / 10).max(12))
    } else {
        (side, slices)
    }
}

/// The identifier of the series numbered `number`.
pub fn uid(number: u16) -> String {
    format!("1.2.826.0.1.3680043.9.9999.9.{number}")
}

/// Write the disc into `folder`, under `DICOM`: a folder for each series, or every file in
/// the one folder numbered through in the order of the series. Gives how many files it wrote.
pub fn write(folder: &Path, disc: Disc) -> std::io::Result<u32> {
    let mut written = 0_u32;
    for number in 1..=SERIES {
        let (side, slices) = shape(number, disc.small);
        let into = if disc.flat {
            folder.join("DICOM")
        } else {
            folder.join(format!("DICOM/S{number:02}"))
        };
        std::fs::create_dir_all(&into)?;
        let first = written;
        (0..slices).into_par_iter().try_for_each(|place| {
            let name = if disc.flat {
                format!("IM{:06}.dcm", first + u32::from(place))
            } else {
                format!("I{place:05}.dcm")
            };
            std::fs::write(into.join(name), slice(number, side, slices, place))
        })?;
        written += u32::from(slices);
    }
    Ok(written)
}

/// One slice of a series: the made-up body at that height, as a scan of this series' kind
/// reads it, with the scan's noise.
fn slice(number: u16, side: u16, slices: u16, place: u16) -> Vec<u8> {
    let pixel = ACROSS / f64::from(side);
    let apart = HEIGHT / f64::from(slices);
    let first = -pixel * (f64::from(side) - 1.0) / 2.0;
    let z = (f64::from(place) + 0.5) * apart;
    // Each series is a little brighter or duller than the last, as sequences differ.
    let gain = 0.7 + 0.05 * f64::from(number % 9);
    let stored = big::grid(side, side, pixel, z)
        .map(|(col, row, point)| {
            let clean = big::magnetic(body::at(point)) * gain;
            study::stored(clean + 15.0 * body::noise(col, row, u32::from(place)).abs())
        })
        .collect();
    let description = if number == MOST_DETAILED {
        "made-up disc, the most detailed".to_owned()
    } else {
        format!("made-up disc, series {number}")
    };
    classic_slice(&SliceOptions {
        instance_number: i32::from(place) + 1,
        rows: side,
        cols: side,
        position: Some([first, first, z]),
        pixel_spacing: Some([pixel, pixel]),
        slice_thickness: Some(apart),
        stored,
        ..study::image(&uid(number), i32::from(number), &description)
    })
}
