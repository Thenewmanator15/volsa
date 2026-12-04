//! A rehearsal played with made-up frames and no window.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::report::{Report, StageReport};
use super::script::{self, Scan, Stage, Step};
use super::{Next, OPENING, PATIENCE, Rehearsal, Seen, asked, keeps_nothing};
use crate::action::Action;
use crate::pictures::Pictures;
use crate::reducer::reduce;
use crate::stopwatch::{Frame, Phase};
use crate::testing::{FINE_SCAN, THICK_SCAN, id};

mod by_hand;
mod pointer;

/// A whole number of milliseconds.
fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

/// The 30-slice series, with the 64-slice one to show and come back from.
fn scan() -> Scan {
    Scan {
        series: id(THICK_SCAN),
        slices: 30,
        other: Some(id(FINE_SCAN)),
    }
}

/// What the window shows of `scan` once its slice is on the screen and its volume on the card.
fn open(scan: Scan) -> Seen {
    Seen {
        slice: true,
        on_card: true,
        no_volume: false,
        scan: Some(scan),
        dims: Some([4, 4, 30]),
        compared: true,
    }
}

/// A rehearsal of a window made at `started`, drawing with a made-up card.
fn rehearsal(started: Instant) -> Rehearsal {
    let path = PathBuf::from("C:/scans/Jane Doe/timings.json");
    Rehearsal::writing(path, Some("Made-up Card 9000".to_owned()), started)
}

/// How far apart the frames played here are, in milliseconds: nearly a screen drawn sixty
/// times a second.
const APART: u64 = 16;
/// How many frames a rest of the script lasts when they are that far apart.
const REST_FRAMES: usize = 32;

/// Play frames until the rehearsal is finished, the first being frame number `from`: each is
/// told what it sees and when it is, the frame before it having taken as many milliseconds as
/// its own number. Gives the steps that were played, in order.
fn played(rehearsal: &mut Rehearsal, seen: &Seen, started: Instant, from: u64) -> Vec<Step> {
    let mut steps = Vec::new();
    for frame in from..5_000 {
        let next = rehearsal.next(seen, started + ms(APART * frame));
        rehearsal.began((frame > 0).then(|| Frame::of_pictures(ms(frame))));
        match next {
            Next::Step(step) => steps.push(step),
            Next::Nothing => {}
            Next::Finished => return steps,
        }
    }
    panic!("the rehearsal never finished");
}

/// The stage of a report called `name`.
fn stage<'a>(report: &'a Report, name: &str) -> &'a StageReport {
    let found = report.stages.iter().find(|stage| stage.name == name);
    found.unwrap_or_else(|| panic!("no stage called {name}"))
}

/// The actions of a stage, in order.
fn actions(stage: &Stage) -> Vec<Action> {
    let acts = stage.steps.iter().filter_map(|step| match step {
        Step::Act(action) => Some((**action).clone()),
        _ => None,
    });
    acts.collect()
}

/// Shows ST-07.
#[test]
fn the_script_goes_through_every_slice_one_at_a_time_and_leaves_things_as_it_found_them() {
    let mut state = crate::testing::thick_scan_ready();
    crate::testing::shown(&mut state);
    let window = state.viewports[0].wl;
    let stages = script::of(&scan());
    let mut slices = Vec::new();
    for action in actions(&stages[0]) {
        reduce(&mut state, action);
        slices.push(state.viewports[0].slice);
    }
    assert_eq!(slices, (0..30).collect::<Vec<_>>(), "each slice once");
    let mut windows = Vec::new();
    for action in actions(&stages[1]) {
        reduce(&mut state, action);
        windows.push(state.viewports[0].wl);
    }
    assert_eq!(windows.len(), script::WINDOW_STEPS);
    assert!(windows.windows(2).all(|pair| pair[0] != pair[1]));
    assert_eq!(windows.last(), Some(&window), "back where it was");
    for action in stages[2..].iter().flat_map(actions) {
        reduce(&mut state, action);
    }
    assert_eq!(state.pictures, Pictures::Slices, "as Volsa opens");
    let series = state.viewports[0].series.clone();
    assert_eq!(series, Some(id(THICK_SCAN)), "the first series again");
}

/// Shows ST-07.
#[test]
fn every_stage_has_a_name_of_its_own_and_does_what_the_design_lists() {
    let stages = script::of(&scan());
    let names: Vec<&str> = stages.iter().map(|stage| stage.name).collect();
    for (place, name) in names.iter().enumerate() {
        assert_eq!(names.iter().position(|other| other == name), Some(place));
        assert_ne!(*name, OPENING);
    }
    let does = |name: &str| actions(stages.iter().find(|stage| stage.name == name).expect(name));
    let turns = does("turn the 3D view");
    assert_eq!(turns.len(), script::TURNS);
    assert!(
        turns
            .iter()
            .all(|turn| matches!(turn, Action::SceneOrbit { .. }))
    );
    let shows = |name: &str, pictures| does(name) == [Action::SetPictures(pictures)];
    assert!(shows("show the 3D view alone", Pictures::Scene));
    assert!(shows("show the planes", Pictures::Planes));
    assert!(shows("show the slices again", Pictures::Slices));
    let (viewport, series) = (0, id(FINE_SCAN));
    let other = Action::SelectSeries { viewport, series };
    assert_eq!(does("show another series"), [other]);
    // A scan alone in its export has no other series to show, nor to compare with.
    let alone = script::of(&Scan {
        other: None,
        ..scan()
    });
    assert_eq!(alone.len(), stages.len() - 7);
    assert!(alone.iter().all(|stage| !stage.name.contains("series")));
}

/// Shows ST-07 and ST-08.
#[test]
fn nothing_is_played_until_the_scan_is_on_the_screen_and_its_volume_on_the_card() {
    let started = Instant::now();
    let mut rehearsal = rehearsal(started);
    let nothing_yet = Seen::default();
    assert_eq!(rehearsal.next(&nothing_yet, started), Next::Nothing);
    let sliced = Seen {
        on_card: false,
        ..open(scan())
    };
    assert_eq!(rehearsal.next(&sliced, started + ms(700)), Next::Nothing);
    assert_eq!(rehearsal.next(&sliced, started + ms(900)), Next::Nothing);
    let first = rehearsal.next(&open(scan()), started + ms(4000));
    let (viewport, slice) = (0, 0);
    let to_the_first = Step::act(Action::SetSlice { viewport, slice });
    assert_eq!(first, Next::Step(to_the_first), "the script begins");
    let report = rehearsal.report();
    assert_eq!(report.first_slice_ms, Some(700.0), "when it was first seen");
    assert_eq!(report.on_card_ms, Some(4000.0));
    assert_eq!(report.scan.map(|scan| scan.slices), Some(30));
    assert_eq!(stage(&report, OPENING).lasted_ms, 4000.0);
}

/// Shows ST-08.
#[test]
fn each_frame_goes_to_the_stage_whose_step_it_drew() {
    let started = Instant::now();
    let mut rehearsal = rehearsal(started);
    let two_slices = Scan {
        slices: 2,
        other: None,
        ..scan()
    };
    // Two frames while the scan opens, then the script: frame n takes n + 1 milliseconds.
    let waiting = Seen::default();
    for frame in 0..2 {
        let _ = rehearsal.next(&waiting, started + ms(frame));
        rehearsal.began((frame > 0).then(|| Frame::of_pictures(ms(frame))));
    }
    let steps = played(&mut rehearsal, &open(two_slices.clone()), started, 2);
    let script = script::of(&two_slices);
    let all = script.iter().flat_map(|stage| stage.steps.clone());
    let done: Vec<Step> = all.filter(|step| !matches!(step, Step::Rest(_))).collect();
    assert_eq!(steps, done, "every step that does something, once");
    let report = rehearsal.report();
    // The opening has the two frames before the script, and no frame of the script's.
    let opening = stage(&report, OPENING);
    assert_eq!(opening.frames, 2);
    let slices = stage(&report, "step through the slices");
    assert_eq!(
        (slices.frames, slices.median_ms, slices.worst_ms),
        (2, 3.0, 4.0)
    );
    assert_eq!(slices.worst_phase, Some(Phase::Pictures.name()));
    assert_eq!(slices.worst_phase_ms, Some(4.0));
    // Every stage has a frame for each of its steps and the frames of its rests, which last by
    // the clock however fast the frames come; and no frame is counted twice.
    let frames_of = |step: &Step| match step {
        Step::Rest(long) if *long == script::REST => REST_FRAMES,
        _ => 1,
    };
    let mut expected = 2;
    for played in &script {
        let frames: usize = played.steps.iter().map(frames_of).sum();
        let timed = stage(&report, played.name).frames;
        assert_eq!(timed, frames, "{}", played.name);
        expected += frames;
    }
    let frames: usize = report.stages.iter().map(|stage| stage.frames).sum();
    assert_eq!(frames, expected);
    assert_eq!(
        rehearsal.next(&waiting, started),
        Next::Finished,
        "and stays so"
    );
}

/// Shows ST-07.
#[test]
fn a_stage_that_shows_another_series_draws_until_that_series_is_shown() {
    let started = Instant::now();
    let mut rehearsal = rehearsal(started);
    let mut seen = open(scan());
    let (viewport, series) = (0, id(FINE_SCAN));
    let show_other = Next::Step(Step::act(Action::SelectSeries { viewport, series }));
    let mut frame = 0;
    let mut step = |rehearsal: &mut Rehearsal, seen: &Seen| {
        frame += 1;
        let next = rehearsal.next(seen, started + ms(frame));
        rehearsal.began(Some(Frame::of_pictures(ms(1))));
        next
    };
    while step(&mut rehearsal, &seen) != show_other {}
    // The other series is not there yet: frames are drawn, and nothing is done.
    seen.on_card = false;
    for _ in 0..5 {
        assert_eq!(step(&mut rehearsal, &seen), Next::Nothing);
    }
    // Once it is, the first series is shown again in the very next frame.
    seen.on_card = true;
    let (viewport, series) = (0, id(THICK_SCAN));
    let back = Next::Step(Step::act(Action::SelectSeries { viewport, series }));
    assert_eq!(step(&mut rehearsal, &seen), back);
    seen.slice = false;
    assert_eq!(step(&mut rehearsal, &seen), Next::Nothing);
    seen.slice = true;
    assert_eq!(
        step(&mut rehearsal, &seen),
        Next::Nothing,
        "the script is over"
    );
    assert_eq!(step(&mut rehearsal, &seen), Next::Finished);
    let report = rehearsal.report();
    assert_eq!(stage(&report, "show another series").frames, 6);
    assert_eq!(stage(&report, "show the first series again").frames, 2);
    // A series with no volume to put on the card is shown once its slice is.
    let flat = Seen {
        on_card: false,
        no_volume: true,
        ..open(scan())
    };
    assert!(flat.shown());
}

/// Shows ST-10.
#[test]
fn a_scan_with_no_volume_and_a_rehearsal_out_of_patience_write_what_they_have() {
    let started = Instant::now();
    let flat = Seen {
        on_card: false,
        no_volume: true,
        dims: None,
        ..open(scan())
    };
    let mut rehearsal = rehearsal(started);
    assert_eq!(rehearsal.next(&flat, started + ms(300)), Next::Nothing);
    rehearsal.began(None);
    assert_eq!(rehearsal.next(&flat, started + ms(400)), Next::Finished);
    let report = rehearsal.report();
    assert_eq!(
        (report.first_slice_ms, report.on_card_ms),
        (Some(300.0), None)
    );
    assert_eq!(report.scan, None);
    assert_eq!(report.stages.len(), 1, "the opening alone");
    // A window that never shows its scan does not stay open for ever.
    let mut stuck = self::rehearsal(started);
    let late = started + PATIENCE + ms(1);
    assert_eq!(stuck.next(&Seen::default(), started + ms(5)), Next::Nothing);
    stuck.began(None);
    assert_eq!(stuck.next(&Seen::default(), late), Next::Nothing);
    stuck.began(Some(Frame::of_pictures(ms(2))));
    assert_eq!(stuck.next(&Seen::default(), late), Next::Finished);
    assert_eq!(stage(&stuck.report(), OPENING).frames, 1);
    // And so with one that runs out of patience part of the way through its script.
    let mut slow = self::rehearsal(started);
    assert!(matches!(slow.next(&open(scan()), started), Next::Step(_)));
    slow.began(None);
    assert_eq!(slow.next(&open(scan()), late), Next::Nothing);
    slow.began(Some(Frame::of_pictures(ms(2))));
    assert_eq!(slow.next(&open(scan()), late), Next::Finished);
    assert_eq!(slow.report().stages.len(), 2);
}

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

/// Shows ST-10.
#[test]
fn a_rehearsal_is_asked_for_by_a_path_and_shows_and_keeps_nothing_between_runs() {
    assert_eq!(asked(None), None);
    assert_eq!(asked(Some("".into())), None, "set to nothing is not asking");
    let path = PathBuf::from("timings.json");
    assert_eq!(asked(Some("timings.json".into())), Some(path.clone()));
    // Like a picture of the window: no preferences, places or annotations are read or written.
    let folder = || Some(PathBuf::from("where settings are kept"));
    let kept = |capturing, rehearsing: Option<&PathBuf>| {
        let alone = keeps_nothing(capturing, rehearsing.map(PathBuf::as_path));
        crate::ui::capture::kept_between_runs(alone, folder())
    };
    assert_eq!(kept(false, Some(&path)), None);
    assert_eq!(kept(true, None), None);
    assert_eq!(kept(false, None), folder(), "any other run keeps them");
}
