//! The file of places: what it holds, how it is bounded, and what becomes of one that cannot
//! be read.

use super::*;
use volsa_core::{FrameOfReference, SeriesId};
use volsa_volume::Rigid;

use crate::compare::{ByHand, Who};

use crate::kept_file::aside;
use crate::views::series_key;

fn place(slice: usize) -> Place {
    Place {
        slice,
        window: Some([40.0, 400.0]),
        zoom: 2.0,
        pan: [3.0, -4.0],
        flip_h: true,
        flip_v: false,
        turns: 2,
        map: volsa_render::ColourMap::Grey,
        inverted: false,
    }
}

fn keep(folder: &Path, key: &str, slice: usize) {
    save(folder, &[(key.to_owned(), place(slice))], None).expect("saves");
}

/// Shows LO-07.
#[test]
fn places_that_are_saved_are_loaded_again_and_those_of_other_series_are_left() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let deeper = folder.path().join("not").join("there yet");
    assert_eq!(load(&deeper), Kept::default(), "no file holds nothing");
    keep(&deeper, "one", 1);
    let both = [("two".to_owned(), place(2)), ("three".to_owned(), place(3))];
    save(&deeper, &both, Some(("a study", "two"))).expect("saves");
    keep(&deeper, "one", 11);
    let kept = load(&deeper);
    assert_eq!(kept.place("one"), Some(place(11)), "the later of the two");
    assert_eq!(kept.place("two"), Some(place(2)));
    assert_eq!(kept.place("three"), Some(place(3)));
    assert_eq!(kept.place("four"), None);
    assert_eq!(kept.first(&["a study".to_owned()]), Some("two"));
    assert_eq!(kept.first(&["another study".to_owned()]), None);
}

/// Shows LO-02.
#[test]
fn of_several_studies_the_first_series_of_the_one_written_last_is_given() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    save(folder.path(), &[], Some(("early", "one"))).expect("saves");
    save(folder.path(), &[], Some(("late", "two"))).expect("saves");
    let kept = load(folder.path());
    let studies = ["early", "late", "never seen"].map(str::to_owned);
    assert_eq!(kept.first(&studies), Some("two"));
    save(folder.path(), &[], Some(("early", "three"))).expect("saves");
    assert_eq!(load(folder.path()).first(&studies), Some("three"));
}

/// Shows LO-05 and CM-10.
#[test]
fn the_file_holds_keys_and_numbers_and_nothing_else() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    // The keys are hashes of made-up identifiers, as Volsa files them.
    let key = series_key(&SeriesId("made-up series".to_owned()));
    let study = series_key(&SeriesId("made-up study".to_owned()));
    let kept = [(key.clone(), place(5))];
    save(folder.path(), &kept, Some((study.as_str(), key.as_str()))).expect("saves");
    let text = std::fs::read_to_string(folder.path().join(FILE)).expect("reads");
    let read: serde_json::Value = serde_json::from_str(&text).expect("is json");
    let expected = serde_json::json!({
        "written": 2,
        "series": { key.clone(): { "number": 1, "place": {
            "slice": 5, "window": [40.0, 400.0], "zoom": 2.0, "pan": [3.0, -4.0],
            "flip_h": true, "flip_v": false, "turns": 2, "map": 0, "inverted": false,
        } } },
        "studies": { study: { "number": 2, "series": key } },
    });
    assert_eq!(read, expected, "no time, no path, no name: {text}");
}

/// Shows LO-06.
#[test]
fn past_the_most_that_are_kept_the_ones_written_longest_ago_are_dropped() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let key = |number: usize| format!("{number:016x}");
    let many: Vec<(String, Place)> = (0..MAX_PLACES).map(|n| (key(n), place(n))).collect();
    save(folder.path(), &many, Some((&key(0), &key(0)))).expect("saves");
    assert_eq!(load(folder.path()).series.len(), MAX_PLACES);
    // The first written is written again, so it is no longer the oldest: the second is.
    keep(folder.path(), &key(0), 77);
    keep(folder.path(), "one more", 1);
    let kept = load(folder.path());
    assert_eq!(kept.series.len(), MAX_PLACES);
    assert_eq!(kept.place(&key(0)), Some(place(77)));
    assert_eq!(kept.place(&key(1)), None, "the oldest went");
    assert_eq!(kept.place(&key(2)), Some(place(2)));
    assert_eq!(kept.place("one more"), Some(place(1)));
    // Studies are bounded the same way.
    for study in 1..=MAX_PLACES {
        save(folder.path(), &[], Some((&key(study), "a series"))).expect("saves");
    }
    let kept = load(folder.path());
    assert_eq!(kept.studies.len(), MAX_PLACES);
    assert_eq!(kept.first(&[key(0)]), None, "the oldest study went");
    assert_eq!(kept.first(&[key(1)]), Some("a series"));
}

/// Shows LO-06.
#[test]
fn a_file_with_far_too_many_entries_is_cut_to_the_most_in_one_write() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let entry = |number: u64| KeptPlace {
        number,
        place: place(0),
    };
    let series = (1..=3000_u64).map(|n| (format!("{n:016x}"), entry(n)));
    let crowded = Kept {
        written: 3000,
        series: series.collect(),
        studies: BTreeMap::new(),
        locks: BTreeMap::new(),
    };
    let text = serde_json::to_string(&crowded).expect("writes");
    std::fs::write(folder.path().join(FILE), text).expect("writes");
    keep(folder.path(), "one more", 1);
    let kept = load(folder.path());
    assert_eq!(kept.series.len(), MAX_PLACES);
    assert!(kept.series.values().all(|entry| entry.number > 2501));
    assert_eq!(kept.place("one more"), Some(place(1)));
}

/// Shows LO-07.
#[test]
fn a_file_that_cannot_be_read_holds_nothing_and_is_put_aside_not_written_over() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join(FILE);
    keep(folder.path(), "one", 1);
    let whole = std::fs::read_to_string(&file).expect("reads");
    let another = whole.replace("\"slice\"", "\"layer\"");
    let cut_short = &whole[..whole.len() / 2];
    let not_text = [0xFF_u8, 0xFE, b'{', 0x00, 0x80];
    let unreadable: [&[u8]; 5] = [
        b"not json",
        another.as_bytes(),
        cut_short.as_bytes(),
        b"",
        &not_text,
    ];
    for bytes in unreadable {
        std::fs::write(&file, bytes).expect("writes");
        assert_eq!(load(folder.path()), Kept::default(), "{bytes:?}");
        assert_eq!(std::fs::read(&file).expect("reads"), bytes, "left alone");
        keep(folder.path(), "two", 2);
        assert_eq!(
            std::fs::read(aside(&file)).expect("reads"),
            bytes,
            "kept aside"
        );
        assert_eq!(load(folder.path()).place("two"), Some(place(2)));
    }
}

/// Shows LO-08.
#[test]
fn a_number_too_large_to_be_one_is_read_and_then_refused_as_a_place() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join(FILE);
    keep(folder.path(), "one", 1);
    let whole = std::fs::read_to_string(&file).expect("reads");
    // More than the numbers of a place can hold: it is read as endless.
    let endless = whole.replace("\"zoom\": 2.0", "\"zoom\": 1e39");
    assert_ne!(endless, whole);
    std::fs::write(&file, endless).expect("writes");
    let read = load(folder.path()).place("one").expect("still a place");
    assert!(read.zoom.is_infinite());
    assert_eq!(read.fitted(30), None);
}

fn frames() -> (FrameOfReference, FrameOfReference) {
    (
        FrameOfReference::of("1.2.826.0.1.3680043.9.9999.41.900"),
        FrameOfReference::of("1.2.826.0.1.3680043.9.9999.42.900"),
    )
}

fn a_lock() -> KeptLock {
    let placement = Rigid::from_degrees([1.0, 2.0, 3.0], [0.0; 3], [4.0, 5.0, 6.0]);
    let who = Who::Hand;
    KeptLock::of(&ByHand { placement, who }).expect("numbers")
}

/// Shows WP-H9.
#[test]
fn a_lock_is_kept_under_the_two_frames_read_back_and_forgotten() {
    let folder = tempfile::tempdir().expect("a folder");
    save_lock(folder.path(), frames(), Some(a_lock())).expect("written");
    assert_eq!(load(folder.path()).locks(), vec![(frames(), a_lock())]);
    let (a, b) = frames();
    save_lock(folder.path(), (b, a), None).expect("written");
    assert_eq!(
        load(folder.path()).locks(),
        vec![],
        "forgotten either way round"
    );
}

/// Shows WP-H9.
#[test]
fn a_lock_holds_six_numbers_and_who_and_nothing_from_the_files() {
    let folder = tempfile::tempdir().expect("a folder");
    keep(folder.path(), "one", 1);
    save_lock(folder.path(), frames(), Some(a_lock())).expect("written");
    let text = std::fs::read_to_string(folder.path().join(FILE)).expect("reads");
    assert!(
        !text.contains("9999") && !text.contains("1.2.826"),
        "{text}"
    );
    let read: serde_json::Value = serde_json::from_str(&text).expect("is json");
    let locks = read["locks"].as_object().expect("locks");
    let (key, entry) = locks.iter().next().expect("one lock");
    let hex = |part: &str| part.len() == 16 && part.chars().all(|c| c.is_ascii_hexdigit());
    let parts: Vec<&str> = key.split('-').collect();
    assert!(
        parts.len() == 2 && parts.iter().all(|part| hex(part)),
        "{key}"
    );
    let lock = entry["lock"].as_object().expect("a lock");
    let mut fields: Vec<&str> = lock.keys().map(String::as_str).collect();
    fields.sort_unstable();
    assert_eq!(fields, ["shift", "turn", "who"]);
    assert_eq!(
        load(folder.path()).place("one"),
        Some(place(1)),
        "places kept"
    );
}

/// Shows WP-H9.
#[test]
fn a_lock_that_is_not_numbers_is_never_written() {
    let placement = Rigid::from_degrees([1.0, 2.0, 3.0], [0.0; 3], [f64::NAN, 5.0, 6.0]);
    let who = Who::Volsa;
    assert_eq!(KeptLock::of(&ByHand { placement, who }), None);
}

/// Shows WP-H9.
#[test]
fn at_most_500_locks_are_kept_the_oldest_dropped_first() {
    let folder = tempfile::tempdir().expect("a folder");
    let pair = |n: u64| {
        (
            FrameOfReference::from_digest(n),
            FrameOfReference::from_digest(n + 10_000),
        )
    };
    for n in 1..=501 {
        save_lock(folder.path(), pair(n), Some(a_lock())).expect("written");
    }
    let locks = load(folder.path()).locks();
    assert_eq!(locks.len(), MAX_PLACES);
    assert!(
        !locks.iter().any(|(frames, _)| *frames == pair(1)),
        "the first went"
    );
    assert!(locks.iter().any(|(frames, _)| *frames == pair(501)));
}

/// Shows WP-H9.
#[test]
fn a_file_without_locks_or_with_a_lock_changed_by_hand_keeps_its_places() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join(FILE);
    keep(folder.path(), "one", 1);
    assert_eq!(load(folder.path()).locks(), vec![], "a file with no locks");
    let lock = |turn: f64, who: u8| serde_json::json!({ "number": 1, "lock": { "turn": [turn, 0.0, 0.0], "shift": [0.0, 0.0, 0.0], "who": who } });
    let mut read: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("reads")).expect("json");
    read["locks"] = serde_json::json!({
        "0000000000000001-0000000000000002": lock(9.0, 0),
        "0000000000000003-0000000000000004": lock(0.1, 9),
        "not-a-digest": lock(0.1, 0),
        "0000000000000005-0000000000000006": { "number": 2, "lock": { "turn": "a turn" } },
        "0000000000000007-0000000000000008": lock(0.1, 1),
    });
    std::fs::write(&file, read.to_string()).expect("writes");
    let kept = load(folder.path());
    assert_eq!(kept.place("one"), Some(place(1)), "the places are kept");
    let usable: Vec<_> = kept
        .locks()
        .into_iter()
        .filter_map(|(frames, lock)| Some((frames, lock.taken()?)))
        .collect();
    let good = (
        FrameOfReference::from_digest(7),
        FrameOfReference::from_digest(8),
    );
    assert_eq!(usable.len(), 1, "{usable:?}");
    assert_eq!(usable[0].0, good);
    assert_eq!(usable[0].1.who, Who::FineTuned { fair: false });
}

/// Shows WP-H9.
#[test]
fn locks_written_as_nothing_or_as_a_list_keep_the_places_and_hold_no_lock() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join(FILE);
    keep(folder.path(), "one", 1);
    let text = std::fs::read_to_string(&file).expect("reads");
    for locks in [
        serde_json::json!(null),
        serde_json::json!([]),
        serde_json::json!(7),
    ] {
        let mut read: serde_json::Value = serde_json::from_str(&text).expect("json");
        read["locks"] = locks.clone();
        std::fs::write(&file, read.to_string()).expect("writes");
        let kept = load(folder.path());
        assert_eq!(kept.place("one"), Some(place(1)), "{locks}");
        assert_eq!(kept.locks(), vec![], "{locks}");
    }
}

/// Shows LO-08 and WP-H9.
#[test]
fn a_number_past_what_can_be_read_drops_its_entry_alone() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join(FILE);
    save(
        folder.path(),
        &[("one".into(), place(1)), ("two".into(), place(2))],
        None,
    )
    .expect("saves");
    save_lock(folder.path(), frames(), Some(a_lock())).expect("written");
    let text = std::fs::read_to_string(&file).expect("reads");
    let spoilt = text.replace("\"slice\": 2,", "\"slice\": 1e999,");
    let spoilt = spoilt.replace("\"who\": 0", "\"who\": -1e999");
    let written = text.find("\"written\": ").expect("a count") + "\"written\": ".len();
    let count = text[written..]
        .split(',')
        .next()
        .expect("a number")
        .to_owned();
    let spoilt = spoilt.replacen(&format!("\"written\": {count}"), "\"written\": 1e999", 1);
    assert_eq!(spoilt.matches("1e999").count(), 3, "{spoilt}");
    std::fs::write(&file, &spoilt).expect("writes");
    let kept = load(folder.path());
    assert_eq!(kept.place("one"), Some(place(1)), "the other place is kept");
    assert_eq!(
        kept.place("two"),
        None,
        "the entry with the number is dropped"
    );
    assert_eq!(kept.locks(), vec![], "and so is the lock with one");
    keep(folder.path(), "three", 3);
    assert!(!aside(&file).exists(), "the file was read, not put aside");
    let kept = load(folder.path());
    assert_eq!(
        (kept.place("one"), kept.place("three")),
        (Some(place(1)), Some(place(3)))
    );
}
