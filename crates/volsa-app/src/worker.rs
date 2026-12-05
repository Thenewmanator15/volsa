//! Work done off the interface's thread: indexing a source, decoding its slices, and
//! building the volume of a series.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use volsa_core::SeriesId;
use volsa_dicom::{Index, IndexedSeries, SeriesSource};
use volsa_labels::LabelSet;
use volsa_render::CardRoom;

use crate::action::{Action, Effect};
use crate::cache::FrameCache;
use crate::opening::OpeningAction;
use crate::volume_store::VolumeStore;

mod adding;
mod annotations;
mod card;
mod documents;
mod early;
mod fitting;
mod frames;
mod held;
mod indexing;
mod kept;
pub(crate) mod labelling;
mod labels;
mod memory;
mod newest;
mod opened;
mod places;
mod plugins;
mod pool;
mod post;
mod preview;
mod request;
mod second;
pub(crate) mod segmentation;
mod shown;
mod surface;
mod susceptibility;
mod tags;
mod veins;
mod views;
mod volume;

pub use labels::{MAX_LABEL_FILE_BYTES, NAMES_NOT_READ, table_beside};
#[cfg(test)]
pub(crate) use memory::TESTS_FREE_MEMORY;
use request::{Batch, Request};
#[cfg(test)]
pub(crate) use second::TOO_LARGE as TOO_LARGE_TO_COMPARE;

/// Runs the work [`reduce`](crate::reduce) asks for on background threads and reports back
/// with further [`Action`]s. What they write to the log never holds what a file contains.
pub struct Workers {
    /// The threads the work runs on; the shared pool of the process when none could be made.
    pool: Option<rayon::ThreadPool>,
    /// The threads volumes are built on, apart, so that a slice a viewport asks for is never
    /// left waiting behind the many slices of a volume.
    builds: Option<rayon::ThreadPool>,
    shared: Arc<Shared>,
}

/// What every background task can reach.
struct Shared {
    reports: Sender<Action>,
    cache: Arc<Mutex<FrameCache>>,
    /// The memory budget for decoded values: what the frame cache was given at the start.
    budget: usize,
    /// The most bytes in one slab of a volume built.
    slab_bytes: AtomicUsize,
    /// Whether it has been said that the volume being built could not be put on disk.
    told_no_room: AtomicBool,
    /// Held while a slab is being put on disk: one at a time, each copy of a slab made to be
    /// written being memory too.
    putting_away: Mutex<()>,
    /// How much more memory the system can give Volsa now; tests put a stand-in here.
    free_memory: Mutex<memory::FreeMemorySource>,
    /// These very workers, for what is done later on another thread.
    me: Weak<Shared>,
    /// The source that is open, once it has been indexed.
    source: Mutex<Option<Box<dyn SeriesSource>>>,
    /// How many sources have been opened, counting once more each time what was shown of one
    /// before it was read through is let go. Work begun under an earlier count stops.
    opened: AtomicU64,
    /// The series that can be read while its export is still being read.
    early: early::Kit,
    /// The file of many frames opened last.
    kept: opened::Opened,
    /// The newest request for each series. Work begun for an earlier request stops.
    newest: Mutex<HashMap<SeriesId, u64>>,
    requests: AtomicU64,
    /// The volume the 3D scene shows.
    volumes: Arc<Mutex<VolumeStore>>,
    /// How many volumes have been asked for. One being built for an earlier request stops.
    builds: AtomicU64,
    /// How many susceptibility maps have been asked for or given up. One worked out
    /// for an earlier request is not kept.
    maps: AtomicU64,
    /// What the window's graphics device can hold of a volume, and how. Until the window
    /// says, what every device made for the desktop can.
    card_room: Mutex<CardRoom>,
    /// What the window's graphics device does itself, and so is not done here first.
    device_does: volume::DeviceDoes,
    /// The series whose volume is being built. Its slices are decoded for the volume.
    wanted_volume: Mutex<Option<SeriesId>>,
    /// The volume being built, while it is: a slice already in it is shown from it.
    underway: Mutex<Option<volume::Underway>>,
    /// The folder views, annotations and labelling are kept in, if there is one.
    settings: Option<PathBuf>,
    /// How many times the saved views have been asked to be written, and the newest of
    /// those requests that has been, for each series.
    stores: AtomicU64,
    stored: Mutex<newest::Newest>,
    /// The same two counts for the kept annotations.
    notes: AtomicU64,
    noted: Mutex<newest::Newest>,
    /// The count and the newest of the writes of where series were left.
    places: places::Kit,
    /// The labels kept, and how many reads (and runs) of labels have been asked for or given up.
    labels: Mutex<Option<Arc<LabelSet>>>,
    label_reads: AtomicU64,
    labelling: labelling::Kit,
    /// What the plugins' work keeps.
    plugins: plugins::Kit,
    /// The files of the labels held, and the choices written.
    keeping: kept::Keeping,
    /// The clicks in the 3D scene whose surface is still to be found.
    surfaces: surface::Kit,
    /// The windows worked out for the slices shown, and what makes one stale.
    windows: shown::Kit,
    /// The smaller copy last asked for, for a card that turned a volume down.
    smaller: card::Asked,
    /// The scan compared with the one shown: how many have been asked for, and the room the
    /// card has for one.
    second: second::Kit,
}

impl Workers {
    /// Workers that report through `reports`, keep slices in `cache`, volumes in `volumes` and
    /// views in the folder `settings` if one is given, and label with `labeller` or the runtime.
    pub fn new(
        reports: Sender<Action>,
        cache: Arc<Mutex<FrameCache>>,
        volumes: Arc<Mutex<VolumeStore>>,
        settings: Option<PathBuf>,
        labeller: Option<Arc<dyn labelling::Labeller>>,
    ) -> Self {
        let budget = lock(&cache).budget();
        if let Some(local) = &settings {
            // Slabs a Volsa that stopped left on disk.
            crate::spill::clear_leftovers(local);
        }
        let shared = Arc::new_cyclic(|me| Shared {
            reports,
            cache,
            budget,
            slab_bytes: AtomicUsize::new(held::SLAB_BYTES),
            told_no_room: AtomicBool::new(false),
            putting_away: Mutex::new(()),
            free_memory: Mutex::new(Box::new(memory::free_memory_now)),
            me: me.clone(),
            source: Mutex::new(None),
            opened: AtomicU64::new(0),
            early: early::Kit::default(),
            kept: opened::Opened::default(),
            newest: Mutex::new(HashMap::new()),
            requests: AtomicU64::new(0),
            volumes,
            builds: AtomicU64::new(0),
            maps: AtomicU64::new(0),
            card_room: Mutex::new(CardRoom::default()),
            device_does: volume::DeviceDoes::default(),
            wanted_volume: Mutex::new(None),
            underway: Mutex::new(None),
            settings,
            stores: AtomicU64::new(0),
            stored: Mutex::new(newest::Newest::default()),
            notes: AtomicU64::new(0),
            noted: Mutex::new(newest::Newest::default()),
            places: places::Kit::default(),
            labels: Mutex::new(None),
            label_reads: AtomicU64::new(0),
            labelling: labelling::Kit::new(labeller),
            plugins: plugins::Kit::default(),
            keeping: kept::Keeping::default(),
            surfaces: surface::Kit::default(),
            windows: shown::Kit::default(),
            smaller: card::Asked::default(),
            second: second::Kit::default(),
        });
        // Every thread that opens files has the stack a reader of DICOM files is given.
        Self {
            pool: pool::reading("volsa-worker"),
            builds: pool::building("volsa-build"),
            shared,
        }
    }

    /// Do what an effect asks. `index` is the index the state holds, which says where the
    /// slices of a series are to be found.
    pub fn run(&self, effect: Effect, index: Option<&Index>) {
        match effect {
            Effect::StartIndex(path) => self.start_index(path),
            Effect::AddIndex(path) => self.add_index(path),
            Effect::BuildSecond { series } => self.build_second(index, &series),
            Effect::DropSecond => self.drop_second(),
            Effect::FitSecond { pairs } => self.fit_second(index, &pairs),
            Effect::FineTuneSecond { pairs, start } => self.fine_tune_second(index, &pairs, start),
            Effect::RequestFrames { series, around } => {
                let listed =
                    index.and_then(|index| index.series.iter().find(|s| s.info.id == series));
                if let Some(listed) = listed {
                    self.request_frames(listed, around, usize::MAX);
                }
            }
            Effect::RequestThumbnails => {
                // One small picture does for all the volumes of a series that holds several.
                let series = index.map_or(&[][..], |index| index.series.as_slice());
                for listed in series.iter().filter(|listed| listed.info.leads_its_set()) {
                    self.request_frames(listed, listed.slices.len() / 2, 1);
                }
            }
            Effect::BuildVolume { series } => {
                let listed =
                    index.and_then(|index| index.series.iter().find(|s| s.info.id == series));
                if let Some(listed) = listed {
                    self.build_volume(listed);
                }
            }
            Effect::BuildSmooth { series } => self.build_smooth(series),
            Effect::DropSmooth => lock(&self.shared.volumes).want_smoothed(false),
            Effect::PutAwayOnCard { series } => self.put_away_on_card(series),
            Effect::LoadViews { series } => self.load_views(series),
            Effect::StoreViews { series, views } => self.store_views(&series, views),
            Effect::LoadAnnotations { series } => self.load_annotations(series),
            Effect::StoreAnnotations { series, items } => self.store_annotations(&series, items),
            kept @ (Effect::LoadPlaces { .. }
            | Effect::StorePlaces { .. }
            | Effect::KeepLock { .. }) => self.places(kept),
            Effect::ReadLabels { labels, table } => self.read_labels(labels, table),
            Effect::FindVeins {
                series,
                named,
                onto,
            } => self.find_veins(&series, named, onto),
            Effect::ReadDocument { entry } => self.read_document(entry),
            Effect::ReadSegmentation { entry } => self.read_segmentation(entry),
            Effect::SaveDocumentPdf { entry, to } => self.save_document_pdf(entry, to),
            Effect::DropLabels => self.drop_labels(),
            map @ (Effect::MakeSusceptibility { .. } | Effect::DropSusceptibility) => self.map(map),
            labelling @ (Effect::LookForLabelling { .. }
            | Effect::LabelScan { .. }
            | Effect::StopLabelling
            | Effect::TakeLabels { .. }) => self.labelling(labelling),
            kept @ (Effect::FindKept { .. }
            | Effect::ForgetKept { .. }
            | Effect::SaveLabels { .. }
            | Effect::StoreChoices(_)) => self.kept(kept),
            Effect::Plugins(effect) => self.plugins(effect),
            Effect::FindSurface(ask) => self.find_surface(*ask),
            Effect::None => {}
        }
    }

    /// Open another source. Everything belonging to the one before is dropped at once; work
    /// still running for it finds itself out of date and stops.
    fn start_index(&self, path: PathBuf) {
        let reading = self.shared.begin_reading();
        let (shared, export) = (Arc::clone(&self.shared), reading.export);
        self.spawn(move || {
            let finished = shielded(|| shared.index_source(&path, reading));
            if !finished && shared.is_reading(export) {
                // Without this the window would wait for ever for the index.
                let why = "This scan could not be read: the reader stopped on one of its files";
                shared.say_of(
                    export,
                    Action::Opening(OpeningAction::Failed(why.to_owned())),
                );
            }
        });
    }

    /// Decode the slices of a series that are not yet in the cache, those nearest `around`
    /// first, and no more of them than `at_most` or than the cache can hold. None of a series
    /// held as a volume, and one at most of a series whose volume is being built.
    fn request_frames(&self, listed: &IndexedSeries, around: usize, at_most: usize) {
        let shared = &self.shared;
        let series = listed.info.id.clone();
        // A held series' slices and windows come from its volume. One whose volume is being
        // built is decoded there once; here only the slice shown, and not even that one when
        // the volume already has it.
        if self.say_windows(&series, around) {
            return;
        }
        let building = lock(&shared.wanted_volume).as_ref() == Some(&series);
        let at_most = if building { at_most.min(1) } else { at_most };
        let number = shared.requests.fetch_add(1, Ordering::SeqCst) + 1;
        lock(&shared.newest).insert(series.clone(), number);
        let request = Arc::new(Request {
            series,
            around,
            opened: shared.opened.load(Ordering::SeqCst),
            number,
        });
        if building && self.shown_from_the_build(listed, &request) {
            return;
        }

        let frame_bytes =
            usize::try_from(listed.info.voxel_count() / listed.slices.len().max(1) as u64)
                .unwrap_or(usize::MAX)
                .saturating_mul(size_of::<f32>());
        let room = (lock(&shared.cache).budget() / frame_bytes.max(1)).max(1);
        let mut nearest: Vec<usize> = (0..listed.slices.len()).collect();
        nearest.sort_by_key(|slice| slice.abs_diff(around));
        nearest.truncate(room.min(at_most));
        let wanted = {
            let cache = lock(&shared.cache);
            nearest
                .into_iter()
                .filter(|slice| !cache.contains(&request.series, *slice))
                .collect()
        };
        let mut batches = opened::batches(listed, wanted).into_iter();
        let Some(first) = batches.next() else {
            return;
        };
        // The file holding the slice being shown is decoded before the others are begun, so
        // that slice is always the first to arrive.
        let shared = Arc::clone(&self.shared);
        self.spawn(move || {
            shared.decode(&first, &request);
            for batch in batches {
                let (shared, request) = (Arc::clone(&shared), Arc::clone(&request));
                rayon::spawn_fifo(move || {
                    shielded(|| shared.decode(&batch, &request));
                });
            }
        });
    }

    fn spawn(&self, work: impl FnOnce() + Send + 'static) {
        let work = move || {
            shielded(work);
        };
        match &self.pool {
            Some(pool) => pool.spawn(work),
            None => rayon::spawn(work),
        }
    }

    /// Run the building of a volume on its own threads, the work it shares out with it.
    fn spawn_build(&self, work: impl FnOnce() + Send + 'static) {
        match &self.builds {
            Some(builds) => builds.spawn(move || {
                shielded(work);
            }),
            None => self.spawn(work),
        }
    }
}

impl Shared {
    fn report(&self, action: Action) {
        // If the application has gone there is no one left to tell.
        let _ = self.reports.send(action);
    }
}

/// Run a piece of background work so that a panic inside it ends that piece of work and
/// nothing else; false when it panicked. Left alone, a panic on a worker thread would stop
/// the whole program, and the readers and decoders are other people's code fed whatever a
/// file holds.
fn shielded(work: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).is_ok()
}

/// Lock a mutex, carrying on with what it holds even if a thread panicked while holding it.
fn lock<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod adding_tests;
#[cfg(test)]
mod device_tests;
#[cfg(test)]
mod labels_tests;
#[cfg(test)]
mod once_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod volume_tests;
