//! What a worker is asked to decode: some slices of one file, and a request for the frames
//! of a series.

use volsa_core::SeriesId;

/// Some slices to decode from one file: (place in the series, frame within the file).
pub(super) struct Batch {
    pub(super) entry: String,
    pub(super) slices: Vec<(usize, Option<u32>)>,
}

/// One request for the frames of a series.
pub(super) struct Request {
    pub(super) series: SeriesId,
    /// The slice being shown, which frames are kept near.
    pub(super) around: usize,
    /// Which source was open when the request was made.
    pub(super) opened: u64,
    /// Which request for this series it is.
    pub(super) number: u64,
}
