//! The windows of every preset, worked out together from one count of a slice's values, are
//! the windows each preset gave when it counted the values for itself: the same to the bit, on
//! made-up slices of every kind a file stores.

use proptest::prelude::*;
use volsa_core::{Rescale, WindowLevel};

use super::*;

/// The window a preset gave before the presets shared a count: this is that code, kept here
/// word for word as what the windows are held to.
fn as_before(preset: &Preset, values: &[f32]) -> WindowLevel {
    let ends = || {
        let all = Histogram::from_values(values, BINS)?;
        let last_rank = all.count().saturating_sub(1) as f64;
        let mut bin = all.bin_width();
        let (mut low, mut high) = (
            all.percentile(preset.low_pct),
            all.percentile(preset.high_pct),
        );
        for _ in 0..LOOKS_AGAIN {
            if bin <= 0.0 || high - low >= TOO_FEW_BINS * bin {
                break;
            }
            let (from, to) = (low - bin, high + bin);
            let finite = values.iter().copied().filter(|value| value.is_finite());
            let below = finite.clone().filter(|value| *value < from).count() as f64;
            let about: Vec<f32> = finite.filter(|value| (from..=to).contains(value)).collect();
            let Some(finer) = Histogram::from_values(&about, BINS) else {
                break;
            };
            let last_here = (finer.count().saturating_sub(1) as f64).max(1.0);
            let here = |pct: f64| (pct / 100.0 * last_rank - below) / last_here * 100.0;
            low = finer.percentile(here(preset.low_pct));
            high = finer.percentile(here(preset.high_pct));
            bin = finer.bin_width();
        }
        Some((low, high))
    };
    let Some((low, high)) = ends() else {
        return WindowLevel::new(0.0, 1.0);
    };
    WindowLevel::new(low + (high - low) / 2.0, high - low)
}

/// The bits of each window, so that equal means the same to the bit.
fn bits(windows: [WindowLevel; 3]) -> [(u32, u32); 3] {
    windows.map(|window| (window.center.to_bits(), window.width.to_bits()))
}

fn held_equal(values: &[f32], what: &str) {
    let before = PRESETS.map(|preset| as_before(&preset, values));
    assert_eq!(bits(preset_windows(values)), bits(before), "{what}");
    let one_at_a_time = PRESETS.map(|preset| preset.window(values));
    assert_eq!(bits(one_at_a_time), bits(before), "{what}, one at a time");
}

/// The values of stored numbers under a rescale, as a decoded slice gives them.
fn rescaled(stored: impl Iterator<Item = i32>, slope: f64, intercept: f64) -> Vec<f32> {
    let rescale = Rescale { slope, intercept };
    stored.map(|number| rescale.value(number)).collect()
}

/// Shows NV-06.
#[test]
fn made_up_slices_get_the_windows_they_got_before() {
    // Unsigned numbers as an MR slice stores them: a dark surround and a body of tissue.
    let unsigned = (0..4096_i32).map(|at| if at % 7 == 0 { 0 } else { at % 1500 });
    held_equal(&rescaled(unsigned, 1.0, 0.0), "unsigned");
    // Signed numbers with the slope and intercept a CT slice gives.
    let signed = (0..4096_i32).map(|at| (at * 37) % 3000 - 1000);
    held_equal(&rescaled(signed.clone(), 1.0, -1024.0), "signed, rescaled");
    held_equal(&rescaled(signed, 0.25, 12.5), "a slope that is not whole");
    // Values that were never whole numbers.
    let floats: Vec<f32> = (0..3000_u16)
        .map(|at| f32::from(at).sin() * 0.003)
        .collect();
    held_equal(&floats, "32-bit values");
    held_equal(&[], "empty");
    held_equal(&[f32::NAN; 16], "nothing finite");
    held_equal(&[7.0; 512], "all the same");
    // One value far outside the rest: the windows are found by counting again, more finely.
    let mut far: Vec<f32> = (0..1000_u16).map(f32::from).collect();
    far.extend([1.0e9, -1.0e9, f32::INFINITY, f32::NAN]);
    held_equal(&far, "values far outside");
}

proptest! {
    /// Shows NV-06.
    #[test]
    fn any_slice_of_stored_numbers_gets_the_windows_it_got_before(
        stored in prop::collection::vec(any::<i16>(), 0..600),
        unsigned in any::<bool>(),
        slope in prop::sample::select(vec![1.0_f64, 0.5, 2.5, 1.0e-3]),
        intercept in prop::sample::select(vec![0.0_f64, -1024.0, 100.5]),
        outlier in prop::option::of(-1.0e9_f32..1.0e9),
    ) {
        let numbers = stored.iter().map(|number| {
            if unsigned { i32::from(number.cast_unsigned()) } else { i32::from(*number) }
        });
        let mut values = rescaled(numbers, slope, intercept);
        values.extend(outlier);
        let before = PRESETS.map(|preset| as_before(&preset, &values));
        prop_assert_eq!(bits(preset_windows(&values)), bits(before));
    }
}
