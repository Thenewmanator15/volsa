//! What a rehearsal's file holds: times, counts and names, and nothing that says whose scan
//! it was.

use std::time::Instant;

use super::{open, played, rehearsal};
use crate::stopwatch::Phase;
use crate::testing::id;
use crate::ui::rehearse::OPENING;
use crate::ui::rehearse::script::{self, Scan};

/// Shows ST-09.
#[test]
fn the_file_holds_times_counts_and_names_and_nothing_that_says_whose_scan_it_was() {
    let started = Instant::now();
    let mut rehearsal = rehearsal(started);
    let private = Scan {
        series: id("1.2.840.99999.7"),
        slices: 3,
        other: Some(id("1.2.840.99999.8")),
    };
    let _ = played(&mut rehearsal, &open(private.clone()), started, 0);
    let text = rehearsal.report().text();
    for secret in ["Jane", "Doe", "scans", "timings", "99999", "C:"] {
        assert!(!text.contains(secret), "{secret} is in the file");
    }
    // Every name in it is one of these, and every word in it is the card's or Volsa's own.
    let names = [
        "adapter",
        "scan",
        "columns",
        "rows",
        "slices",
        "first_slice_ms",
        "on_card_ms",
        "stages",
        "name",
        "frames",
        "lasted_ms",
        "median_ms",
        "p99_ms",
        "worst_ms",
        "over_16_7_ms",
        "over_33_ms",
        "worst_phase",
        "worst_phase_ms",
        "worst_frame",
        "slow_frames",
        "at",
        "ms",
        "parts",
    ];
    let mut words = vec!["Made-up Card 9000", OPENING];
    words.extend(script::of(&private).iter().map(|stage| stage.name));
    words.extend(Phase::ALL.iter().map(|phase| phase.name()));
    let read: serde_json::Value = serde_json::from_str(&text).expect("the file is JSON");
    let (mut seen_names, mut seen_words) = (Vec::new(), Vec::new());
    gather(&read, &mut seen_names, &mut seen_words);
    for name in &seen_names {
        assert!(names.contains(&name.as_str()), "{name} is in the file");
    }
    for word in &seen_words {
        assert!(words.contains(&word.as_str()), "{word:?} is in the file");
    }
    assert!(
        seen_words
            .iter()
            .any(|word| word == "step through the slices")
    );
    assert_eq!(read["scan"]["slices"], 30);
    assert_eq!(read["stages"][1]["frames"], 3);
}

/// Every name and every piece of text in a JSON value.
fn gather(value: &serde_json::Value, names: &mut Vec<String>, words: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => words.push(text.clone()),
        serde_json::Value::Array(items) => {
            for item in items {
                gather(item, names, words);
            }
        }
        serde_json::Value::Object(fields) => {
            for (name, value) in fields {
                names.push(name.clone());
                gather(value, names, words);
            }
        }
        _ => {}
    }
}

/// Shows ST-08.
#[test]
fn every_frame_over_the_budget_is_listed_with_its_parts_the_longest_first() {
    use std::time::Duration;

    use crate::stopwatch::Frame;
    use crate::ui::rehearse::report::{SLOWEST_LISTED, StageReport};

    let ms = |took: f64| Duration::from_secs_f64(took / 1000.0);
    let mut frames: Vec<Frame> = [0.5, 3.0, 0.7, 6.5, 2.0, 2.4]
        .into_iter()
        .map(|took| Frame::of_pictures(ms(took)))
        .collect();
    let stage = StageReport::of("made up", &frames, ms(100.0));
    let listed: Vec<(usize, f64)> = stage
        .slow_frames
        .iter()
        .map(|slow| (slow.at, slow.ms))
        .collect();
    assert_eq!(
        listed,
        [(3, 6.5), (1, 3.0), (5, 2.4)],
        "over 2 ms, the longest first"
    );
    assert_eq!(stage.slow_frames[0].parts, [("pictures", 6.5)]);
    frames = vec![Frame::of_pictures(ms(9.0)); SLOWEST_LISTED + 5];
    let stage = StageReport::of("made up", &frames, ms(100.0));
    assert_eq!(
        stage.slow_frames.len(),
        SLOWEST_LISTED,
        "no more than so many"
    );
}
