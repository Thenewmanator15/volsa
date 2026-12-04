//! A damaged report, or a file that is not a report, is an error and never a panic.

use proptest::prelude::*;

use super::tests::a_report;
use super::*;
use crate::testkit::{DocumentOptions, SliceOptions, classic_slice};

/// The class of a key-image note, which is a structured report but not one to read as text.
const KEY_IMAGE_NOTE: &str = "1.2.840.10008.5.1.4.1.1.88.59";

/// Shows UI-34.
#[test]
fn a_damaged_report_is_an_error_not_a_panic() {
    let bytes = a_report(&DocumentOptions::default());
    for cut in [0, 1, 100, 132, 200, bytes.len() / 2, bytes.len() - 1] {
        let result = read_report(&bytes[..cut]);
        assert!(
            result.is_err(),
            "{cut} bytes of {} gave {result:?}",
            bytes.len()
        );
    }
}

/// Shows UI-34.
#[test]
fn what_is_not_a_report_is_an_error() {
    assert!(matches!(
        read_report(b"just some text"),
        Err(VolsaError::NotDicom)
    ));
    let image = classic_slice(&SliceOptions::default());
    assert!(read_report(&image).is_err(), "an image is not a report");
    let other = DocumentOptions {
        sop_class: Some("1.2.840.10008.5.1.4.1.1.11.1".to_owned()),
        ..DocumentOptions::default()
    };
    assert!(
        read_report(&a_report(&other)).is_err(),
        "a presentation state is not a report"
    );
    let note = DocumentOptions {
        sop_class: Some(KEY_IMAGE_NOTE.to_owned()),
        ..DocumentOptions::default()
    };
    assert!(
        read_report(&a_report(&note)).is_err(),
        "a key-image note is not a report to read as text"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn whatever_the_bytes_reading_a_report_never_panics(
        cut in 0usize..700,
        at in 0usize..700,
        byte in any::<u8>(),
    ) {
        let mut bytes = a_report(&DocumentOptions::default());
        if let Some(slot) = bytes.get_mut(at) {
            *slot = byte;
        }
        bytes.truncate(cut.max(1));
        // Either answer will do: the test is that there is one.
        let _ = read_report(&bytes);
        let _ = pdf_bytes(&bytes);
    }
}
