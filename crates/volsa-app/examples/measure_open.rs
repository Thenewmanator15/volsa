//! Measures how soon Volsa shows a picture of an export of many series, the way the window
//! opens one but with no window: from opening to the first slice on show, to the first slice
//! of the series finally chosen, and to the finished index. Prints one line for each, in
//! milliseconds since the export was asked for, and whether the series shown first was the
//! one shown at the end.
//!
//! ```text
//! cargo run --release -p volsa-app --example measure_open -- some/export
//! ```
//!
//! With `VOLSA_MEASURE_NO_3D` set the 3D view is not wanted, as when the window shows slices
//! alone: no volume is built while the export is read.
//!
//! Nothing about the patient is printed: the series are told by their size alone, and the
//! index by a number worked out from all of it, which is the same whenever the index is. Use
//! it with made-up studies from `write_phantom`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use volsa_app::{Action, NoticeKind, Session};
use volsa_core::SeriesId;

/// How long the workers may take before the measurement gives up.
const PATIENCE: Duration = Duration::from_secs(600);
/// The memory budget, as the window's is by default.
const BUDGET_BYTES: usize = 2 << 30;

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [path] = args.as_slice() else {
        eprintln!("Usage: measure_open PATH");
        return ExitCode::from(2);
    };
    match measure(path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// The series the first viewport shows with its slice decoded and its window chosen.
fn on_show(session: &Session) -> Option<SeriesId> {
    let shown = session.state().viewports.first()?;
    shown.series.clone().filter(|_| !shown.wl_pending)
}

/// A series by its size alone.
fn shape(session: &Session, series: &SeriesId) -> String {
    let listed = session.state().series(series);
    listed.map_or_else(String::new, |listed| {
        let info = &listed.info;
        format!("{} x {} x {}", info.cols, info.rows, info.slices)
    })
}

/// A number worked out from everything the finished index holds but the series it read
/// first, so that two indexes can be told to be the same without printing either.
fn digest(session: &Session) -> u64 {
    let Some(index) = session.state().index.as_ref() else {
        return 0;
    };
    let all = format!(
        "{:?}{:?}{:?}{:?}{:?}",
        index.studies, index.series, index.skipped, index.refused, index.documents
    );
    // FNV-1a.
    let step = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    all.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// What has been seen of the opening so far, each with when, in milliseconds since asking.
#[derive(Default)]
struct Seen {
    /// The first series to be on show with its slice.
    first: Option<(SeriesId, f64)>,
    /// The series on show now, and when its slice first was.
    latest: Option<(SeriesId, f64)>,
    /// When the index was finished.
    indexed: Option<f64>,
}

impl Seen {
    /// Look at what the session shows now. Whether the measurement is over: the index is
    /// finished and the series in the first viewport has its slice.
    fn look(&mut self, session: &Session, opened: Instant) -> bool {
        if let Some(series) = on_show(session) {
            let now = ms(opened);
            self.first.get_or_insert_with(|| (series.clone(), now));
            if self
                .latest
                .as_ref()
                .is_none_or(|(shown, _)| *shown != series)
            {
                self.latest = Some((series, now));
            }
        }
        let shown = session.state().viewports.first();
        let shown = shown.and_then(|viewport| viewport.series.as_ref());
        let settled = self.latest.as_ref().map(|(series, _)| series) == shown;
        self.indexed.is_some() && shown.is_some() && settled
    }

    fn print(self, session: &Session) -> Result<(), String> {
        let shown = self.first.zip(self.latest);
        let ((early, first_ms), (chosen, chosen_ms)) = shown.ok_or("Nothing was shown.")?;
        let series = session.state().index.as_ref().map_or(0, |i| i.series.len());
        let early_shape = shape(session, &early);
        println!("{first_ms:>9.1} ms  first picture   {early_shape}");
        let chosen_shape = shape(session, &chosen);
        println!("{chosen_ms:>9.1} ms  chosen series   {chosen_shape}");
        let indexed = self.indexed.unwrap_or_default();
        println!("{indexed:>9.1} ms  index finished  {series} series");
        let same = if early == chosen { "yes" } else { "no" };
        println!("                 early pick is the final pick: {same}");
        println!("                 index digest: {:016x}", digest(session));
        Ok(())
    }
}

fn measure(path: &Path) -> Result<(), String> {
    // The workers report to here, and what they say is passed on to the session by hand,
    // so that the moment the index is finished can be told.
    let (to_here, from_workers) = channel();
    let (to_session, reports) = channel();
    let local = std::env::temp_dir().join("volsa-measure-open");
    let mut session = Session::new(to_here, reports, BUDGET_BYTES, Some(local));
    if std::env::var_os("VOLSA_MEASURE_NO_3D").is_some() {
        session.dispatch(Action::SceneWanted(false));
    }
    let opened = Instant::now();
    session.dispatch(Action::OpenPath(path.to_owned()));
    let mut seen = Seen::default();
    loop {
        match from_workers.recv_timeout(Duration::from_millis(1)) {
            Ok(report) => {
                if report == Action::IndexDone {
                    seen.indexed = Some(ms(opened));
                }
                let passed_on = to_session.send(report);
                passed_on.map_err(|_| "The session has gone.")?;
                session.pump();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Err("The workers have gone.".to_owned()),
        }
        let failed = |notice: &volsa_app::Notice| notice.kind == NoticeKind::Error;
        if let Some(notice) = session.state().notices.iter().find(|n| failed(n)) {
            return Err(format!("The export could not be opened: {}", notice.text));
        }
        if seen.look(&session, opened) {
            return seen.print(&session);
        }
        if opened.elapsed() > PATIENCE {
            return Err("Gave up waiting for the workers.".to_owned());
        }
    }
}
