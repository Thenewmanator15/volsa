//! The made-up disc that `write_phantom disc` writes, at a tenth of its size: laid out as a
//! folder for each series, as one flat folder and as a compressed zip, Volsa shows its most
//! detailed series before the disc has been read through, and that series is the one still
//! shown when it has.

use std::path::Path;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use volsa_app::{Action, OpeningAction, Session};
use volsa_core::SeriesId;
use volsa_dicom::best_series;

#[expect(
    dead_code,
    reason = "the large studies are written by the example alone"
)]
#[path = "../examples/write_phantom/big.rs"]
mod big;
#[path = "../examples/write_phantom/body.rs"]
mod body;
#[path = "../examples/write_phantom/disc.rs"]
mod disc;
#[path = "../examples/write_phantom/labels.rs"]
mod labels;
#[path = "../examples/write_phantom/more.rs"]
mod more;
#[expect(dead_code, reason = "the small study is written by the example alone")]
#[path = "../examples/write_phantom/study.rs"]
mod study;

/// How long the workers may take over one export before the test gives up.
const PATIENCE: Duration = Duration::from_secs(120);

/// What opening an export showed.
struct Shown {
    /// The series in the first viewport when a worker had said one was read first, and
    /// whether the export had been read through by then.
    early: Option<(Option<SeriesId>, bool)>,
    /// The series in the first viewport once the export had been read through.
    at_the_end: Option<SeriesId>,
    /// The series the finished index would open, and how many series and files it lists.
    best: Option<SeriesId>,
    series: usize,
    files: usize,
}

/// Open `path` as the window does, passing on by hand what the workers report so that what
/// is shown can be looked at between one report and the next.
fn open(path: &Path) -> Shown {
    let (to_here, from_workers) = channel();
    let (to_session, reports) = channel();
    let mut session = Session::new(to_here, reports, 1 << 28, None);
    session.dispatch(Action::OpenPath(path.to_owned()));
    let first_shown = |session: &Session| session.state().viewports[0].series.clone();
    let (mut early, mut done) = (None, false);
    let started = Instant::now();
    while !done {
        assert!(
            started.elapsed() < PATIENCE,
            "the export was not read in time"
        );
        let Ok(report) = from_workers.recv_timeout(Duration::from_millis(50)) else {
            continue;
        };
        done = report.ends_a_reading();
        let read_first = matches!(report, Action::Opening(OpeningAction::ReadFirst { .. }));
        to_session.send(report).expect("the session listens");
        session.pump();
        if read_first {
            early = Some((first_shown(&session), done));
        }
    }
    let index = session.state().index.as_ref().expect("an index");
    Shown {
        early,
        at_the_end: first_shown(&session),
        best: best_series(index).map(|series| series.info.id.clone()),
        series: index.series.len(),
        files: index.series.iter().map(|series| series.slices.len()).sum(),
    }
}

/// Shows BL-14.
#[test]
fn the_most_detailed_series_of_the_disc_is_shown_early_and_stays_in_all_three_layouts() {
    let folder = tempfile::tempdir().expect("a folder to write into");
    let (folders, flat) = (folder.path().join("folders"), folder.path().join("flat"));
    let zipped = folder.path().join("disc.zip");
    let small = true;
    let written = disc::write(&folders, disc::Disc { flat: false, small }).expect("written");
    let again = disc::write(&flat, disc::Disc { flat: true, small }).expect("written");
    assert_eq!((written, again), (835, 835));
    big::zip(&folders, &zipped, false).expect("zipped");
    let most_detailed = Some(SeriesId(disc::uid(disc::MOST_DETAILED)));
    for path in [folders, flat, zipped] {
        let shown = open(&path);
        assert_eq!((shown.series, shown.files), (40, 835), "{path:?}");
        assert_eq!(shown.best, most_detailed, "{path:?}");
        let early = Some((most_detailed.clone(), false));
        assert_eq!(shown.early, early, "{path:?}: shown before the end");
        assert_eq!(
            shown.at_the_end, most_detailed,
            "{path:?}: and still at the end"
        );
    }
}

/// Shows BL-14.
#[test]
fn the_whole_disc_is_forty_series_in_eight_thousand_files_one_plainly_the_most_detailed() {
    let shapes = (1..=disc::SERIES).map(|number| disc::shape(number, false));
    let voxels = |(side, slices): (u16, u16)| u64::from(side) * u64::from(side) * u64::from(slices);
    let files: u32 = shapes.clone().map(|(_, slices)| u32::from(slices)).sum();
    assert_eq!(files, 8000);
    let most = voxels(disc::shape(disc::MOST_DETAILED, false));
    assert_eq!(most, 512 * 512 * 400);
    let next = shapes.map(voxels).filter(|size| *size != most).max();
    assert!(next.is_some_and(|next| next * 5 < most), "{next:?}");
}
