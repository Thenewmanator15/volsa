//! A made-up pair for comparing two dates: the made-up head of `volsa_volume::testkit` scanned
//! on two made-up days as two exports, the second with the head turned by a few degrees and
//! moved by a centimetre or two, in another contrast, and with one small bead more. Both
//! exports are written into one folder, each in a folder of its own: opened, the folder lists
//! both; either can be opened alone and the other added beside it. Every name, date,
//! identifier and value is invented.

use std::path::Path;

use rayon::prelude::*;
use volsa_dicom::testkit::{SliceOptions, classic_slice};
use volsa_volume::Rigid;
use volsa_volume::testkit::{Head, centred};

/// Columns, rows and slices of each scan, 1 mm apart.
pub const DIMS: [u32; 3] = [256, 256, 200];
/// How the second day's head lies against the first's: turned 4, -3 and 5 degrees about the
/// patient's axes and moved 12, -8 and 15 mm. The fit is to find this.
pub const SECOND_DAY: ([f64; 3], [f64; 3]) = ([4.0, -3.0, 5.0], [12.0, -8.0, 15.0]);

/// One made-up day.
struct Day {
    folder: &'static str,
    date: &'static str,
    study: &'static str,
    frame: &'static str,
    description: &'static str,
    head: Head,
    /// How a value of the head is stored on this day: each day its own contrast.
    contrast: fn(f32) -> f64,
}

/// Write the pair into `folder`: `older/DICOM` and `newer/DICOM`. Gives the two folders.
pub fn write(folder: &Path) -> std::io::Result<[std::path::PathBuf; 2]> {
    let (turn, shift) = SECOND_DAY;
    let days = [
        Day {
            folder: "older",
            date: "20240115",
            study: "1.2.826.0.1.3680043.9.9999.31",
            frame: "1.2.826.0.1.3680043.9.9999.31.900",
            description: "made-up head T1, first day",
            head: Head {
                noise: 20.0,
                seed: 1,
                ..Head::new(Rigid::NONE)
            },
            contrast: |value| f64::from(value),
        },
        Day {
            folder: "newer",
            date: "20250610",
            study: "1.2.826.0.1.3680043.9.9999.32",
            frame: "1.2.826.0.1.3680043.9.9999.32.900",
            description: "made-up head T1, second day",
            head: Head {
                bead: true,
                noise: 20.0,
                seed: 2,
                ..Head::new(Rigid::from_degrees(turn, [0.0; 3], shift))
            },
            // Another contrast: the brighter parts closer together, as another sequence.
            contrast: |value| 900.0 * (f64::from(value.max(0.0)) / 1200.0).sqrt(),
        },
    ];
    let mut written = Vec::new();
    for day in &days {
        let into = folder.join(day.folder).join("DICOM");
        std::fs::create_dir_all(&into)?;
        write_day(&into, day)?;
        written.push(folder.join(day.folder));
    }
    let [older, newer]: [std::path::PathBuf; 2] = written
        .try_into()
        .map_err(|_| std::io::Error::other("two days"))?;
    Ok([older, newer])
}

fn write_day(into: &Path, day: &Day) -> std::io::Result<()> {
    let placed = centred(DIMS, [1.0; 3]);
    let volume = day
        .head
        .volume(DIMS, placed)
        .ok_or_else(|| std::io::Error::other("the grid is a volume"))?;
    let [cols, rows, slices] = DIMS;
    let in_slice = (cols * rows) as usize;
    let origin = placed.origin();
    (0..slices).into_par_iter().try_for_each(|slice| {
        let from = slice as usize * in_slice;
        let stored = (0..in_slice)
            .map(|at| {
                let value = volume.values().get(from + at).copied().unwrap_or(0.0);
                crate::study::stored((day.contrast)(value))
            })
            .collect();
        let bytes = classic_slice(&SliceOptions {
            study_uid: day.study.to_owned(),
            study_date: Some(day.date.to_owned()),
            study_description: "Made-up head".to_owned(),
            series_uid: format!("{}.1", day.study),
            series_number: 1,
            series_description: day.description.to_owned(),
            instance_number: i32::try_from(slice).unwrap_or(0) + 1,
            rows: u16::try_from(rows).unwrap_or(u16::MAX),
            cols: u16::try_from(cols).unwrap_or(u16::MAX),
            position: Some([origin[0], origin[1], origin[2] + f64::from(slice)]),
            pixel_spacing: Some([1.0, 1.0]),
            slice_thickness: Some(1.0),
            frame_of_reference: Some(day.frame.to_owned()),
            stored,
            ..SliceOptions::default()
        });
        std::fs::write(into.join(format!("I{slice:04}.dcm")), bytes)
    })
}
