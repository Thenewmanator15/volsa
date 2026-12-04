//! The maps: grey as it always was, lightness that rises steadily along the even ones, a
//! two-ended one that is the same either side of its middle, and nothing a screen cannot show.

use super::oklab::Lch;
use super::*;

/// The maps whose lightness rises from the first entry to the last, each with the lightness
/// it is to begin and end at.
const EVEN: [(ColourMap, [f64; 2]); 3] = [
    (ColourMap::Warm, [0.0, 1.0]),
    (ColourMap::Dusk, [0.12, 0.98]),
    (ColourMap::Sea, [0.2, 0.95]),
];

/// Each entry of a map as lightness, chroma and hue.
fn seen(map: ColourMap) -> Vec<Lch> {
    map.entries()
        .iter()
        .map(|entry| Lch::of_screen(*entry))
        .collect()
}

/// How far apart two colours look: the distance between them in the space the maps are
/// worked out in.
fn apart(one: Lch, other: Lch) -> f64 {
    let flat = |colour: Lch| {
        let turn = colour.hue.to_radians();
        (colour.chroma * turn.cos(), colour.chroma * turn.sin())
    };
    let ((a, b), (c, d)) = (flat(one), flat(other));
    ((one.lightness - other.lightness).powi(2) + (a - c).powi(2) + (b - d).powi(2)).sqrt()
}

/// Shows CM-02.
#[test]
fn grey_is_the_default_and_its_entries_are_the_greys_a_slice_has_always_had() {
    assert_eq!(ColourMap::default(), ColourMap::Grey);
    assert!(Colour::default().is_plain_grey());
    for (at, entry) in ColourMap::Grey.entries().iter().enumerate() {
        assert_eq!(*entry, [at as f32 / 255.0; 3], "entry {at}");
    }
    for share in [0.0, 0.123_456, 0.5, 0.999, 1.0] {
        assert_eq!(Colour::default().of(share), [share; 3]);
    }
    let bytes: Vec<u8> = [0.0, 0.25, 0.5, 1.0]
        .map(|share| Colour::default().bytes(share)[0])
        .to_vec();
    assert_eq!(bytes, [0, 64, 128, 255]);
}

/// Shows CM-03.
#[test]
fn the_maps_are_in_the_order_of_their_rows_with_plain_names_of_their_own() {
    let rows: Vec<u32> = ColourMap::ALL.iter().map(|map| map.row()).collect();
    assert_eq!(rows, [0, 1, 2, 3, 4]);
    let names: Vec<&str> = ColourMap::ALL.iter().map(|map| map.name()).collect();
    assert_eq!(names, ["Grey", "Warm", "Dusk", "Sea", "Blue to red"]);
    // No name says what a scan shows, or promises more than a way of looking.
    let not_said = [
        "hot",
        "bone",
        "blood",
        "flow",
        "perfusion",
        "pet",
        "lesion",
        "tumour",
        "rainbow",
        "jet",
        "spectrum",
    ];
    for map in ColourMap::ALL {
        let words = format!("{} {}", map.name(), map.runs()).to_lowercase();
        for word in not_said {
            let said = words.split(|c: char| !c.is_alphabetic()).any(|w| w == word);
            assert!(!said, "{map:?} says {word:?}");
        }
    }
}

/// Shows CM-03.
#[test]
fn no_entry_of_any_map_is_outside_what_a_screen_shows() {
    for map in ColourMap::ALL {
        let entries = map.entries();
        assert_eq!(entries.len(), ENTRIES);
        for (at, entry) in entries.iter().enumerate() {
            let within = entry.iter().all(|part| (0.0..=1.0).contains(part));
            assert!(within, "{map:?} entry {at} is {entry:?}");
        }
    }
}

/// Shows CM-03.
#[test]
fn lightness_rises_by_the_same_step_at_every_entry_of_an_even_map() {
    for (map, [first, last]) in EVEN {
        let seen = seen(map);
        let step = (last - first) / 255.0;
        for (at, entry) in seen.iter().enumerate() {
            let wanted = first + step * at as f64;
            assert!(
                (entry.lightness - wanted).abs() < 1.0e-4,
                "{map:?} entry {at}: lightness {} for {wanted}",
                entry.lightness
            );
        }
        for (at, pair) in seen.windows(2).enumerate() {
            let rise = pair[1].lightness - pair[0].lightness;
            assert!(
                (rise - step).abs() < step / 20.0,
                "{map:?} rises {rise} after entry {at}, not {step}"
            );
        }
    }
}

/// Shows CM-03.
#[test]
fn no_map_jumps_between_one_entry_and_the_next() {
    // Grey is held entry by entry above: it is even on the screen's own curve, not in this space.
    for map in ColourMap::ALL.into_iter().skip(1) {
        let seen = seen(map);
        let steps: Vec<f64> = seen
            .windows(2)
            .map(|pair| apart(pair[0], pair[1]))
            .collect();
        let mean = steps.iter().sum::<f64>() / steps.len() as f64;
        let (at, largest) = steps
            .iter()
            .copied()
            .enumerate()
            .fold(
                (0, 0.0),
                |most, step| if step.1 > most.1 { step } else { most },
            );
        assert!(
            largest < 3.0 * mean && largest < 0.02,
            "{map:?} steps {largest} after entry {at}; its usual step is {mean}"
        );
    }
}

/// Shows CM-03.
#[test]
fn the_even_maps_are_in_colour_and_warm_runs_from_black_through_red_and_yellow_to_white() {
    for (map, _) in EVEN {
        let middle = seen(map)[ENTRIES / 2];
        assert!(middle.chroma > 0.08, "{map:?} is nearly grey: {middle:?}");
    }
    let warm = ColourMap::Warm.entries();
    assert!(
        warm[0].iter().all(|part| *part < 1.0e-6),
        "black: {:?}",
        warm[0]
    );
    let white = warm[ENTRIES - 1];
    assert!(white.iter().all(|part| *part > 0.999), "white: {white:?}");
    let seen = seen(ColourMap::Warm);
    let (red, yellow) = (seen[ENTRIES / 4], seen[ENTRIES * 7 / 8]);
    assert!((15.0..50.0).contains(&red.hue), "a red: {red:?}");
    assert!((85.0..115.0).contains(&yellow.hue), "a yellow: {yellow:?}");
    let [r, g, b] = warm[ENTRIES / 4];
    assert!(
        r > 2.0 * g && r > 2.0 * b,
        "a quarter along is red: {r} {g} {b}"
    );
}

/// Shows CM-03.
#[test]
fn the_two_ended_map_is_the_same_either_side_of_a_pale_middle() {
    let map = ColourMap::BlueToRed;
    assert!(map.is_two_ended());
    let two_ended = ColourMap::ALL.iter().filter(|map| map.is_two_ended());
    assert_eq!(two_ended.count(), 1);
    let seen = seen(map);
    for at in 0..ENTRIES / 2 {
        let (low, high) = (seen[at], seen[ENTRIES - 1 - at]);
        assert!(
            (low.lightness - high.lightness).abs() < 1.0e-4,
            "entry {at} is not as light as its opposite: {low:?} {high:?}"
        );
        assert!(
            (low.chroma - high.chroma).abs() < 1.0e-4,
            "entry {at} is not as far from grey as its opposite: {low:?} {high:?}"
        );
        if at + 1 < ENTRIES / 2 {
            assert!(
                seen[at + 1].lightness > low.lightness,
                "rises to the middle"
            );
        }
    }
    // Blue at the low end, red at the high, and next to no colour in the middle.
    let [r, _, b] = map.entries()[0];
    assert!(b > 2.0 * r, "the low end is blue");
    let [r, _, b] = map.entries()[ENTRIES - 1];
    assert!(r > 2.0 * b, "the high end is red");
    let (below, above) = (seen[ENTRIES / 2 - 1], seen[ENTRIES / 2]);
    assert!(below.chroma < 0.005 && above.chroma < 0.005);
    assert!(below.lightness > 0.9, "the middle is pale: {below:?}");
}

/// Shows CM-04.
#[test]
fn a_colour_is_read_between_entries_backwards_when_inverted_and_held_to_the_window() {
    for map in ColourMap::ALL {
        let plain = Colour {
            map,
            inverted: false,
        };
        let inverted = Colour {
            map,
            inverted: true,
        };
        let entries = map.entries();
        for at in [0, 1, 100, 254, 255] {
            let share = at as f32 / 255.0;
            let found = plain.of(share);
            let close = found
                .iter()
                .zip(entries[at])
                .all(|(found, entry)| (found - entry).abs() < 1.0e-5);
            assert!(close, "{map:?} entry {at}: {found:?}");
        }
        // Half way between two entries is half way between their colours.
        let between = plain.of(100.5 / 255.0);
        for channel in 0..3 {
            let wanted = f32::midpoint(entries[100][channel], entries[101][channel]);
            assert!((between[channel] - wanted).abs() < 1.0e-4);
        }
        assert_eq!(inverted.of(0.25), plain.of(0.75));
        assert_eq!(inverted.of(0.0), plain.of(1.0));
        assert!(!inverted.is_plain_grey());
        assert_eq!(plain.of(-3.0), plain.of(0.0));
        assert_eq!(plain.of(7.0), plain.of(1.0));
        assert_eq!(plain.of(f32::NAN), plain.of(0.0));
    }
}

#[test]
fn the_shaders_are_told_the_row_and_whether_to_read_it_backwards() {
    let sea = Colour {
        map: ColourMap::Sea,
        inverted: true,
    };
    assert_eq!(sea.numbers(), [3.0, 1.0, 0.0, 0.0]);
    assert_eq!(Colour::default().numbers(), [0.0; 4]);
}
