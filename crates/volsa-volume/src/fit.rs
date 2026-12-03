//! Lining up two scans of one person made on different days: the turn and the move (six
//! numbers, nothing stretched) that make the information the two scans share as large as it
//! goes. Mutual information asks only that one tissue has one brightness within each scan,
//! not the same brightness in both, so scans of different kinds can be lined up too.
//!
//! It works coarse to fine on small copies of both scans, made once (see [`FIT_SIDES`]), from
//! several starts on the coarsest, by a search that needs no slopes and is bounded at each
//! size. It reads every voxel many times over and is for a worker thread: never the window's.
//! The same pair gives the same fit on any processor, with any number of threads.

#[cfg(test)]
mod cases;
#[cfg(test)]
mod cases_more;
mod copies;
mod head;
mod levels;
mod likeness;
#[cfg(test)]
mod looks;
#[cfg(test)]
mod looks_tests;
#[cfg(test)]
mod measure_tests;
mod places;
mod polish;
mod rigid;
mod search;
mod setup;
mod shading;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_held;
mod thick;
#[cfg(test)]
mod unclean;
#[cfg(test)]
mod unclean_tests;
mod verdict;

use volsa_core::Grid;

pub use copies::FIT_SIDES;
use copies::{GaveUp, NoCopy};
pub use rigid::Rigid;
use setup::Setup;

/// The least share of the first scan (of its mask, where there is one) the second must cover
/// once fitted for the fit to be used: below a tenth there is too little of the two in one
/// place to trust a likeness of.
pub const LEAST_COVERED: f64 = 0.1;

/// The least likeness (see [`Fit::after`]) a fit must reach to be used: a floor below which no
/// fit is trusted, whatever else it shows. On made-up pairs as unclean as real heads, true
/// fits reach 0.22 to 0.25 (0.35 to 0.67 on cleaner ones); scans of real heads come out less
/// alike still, which is why the floor is low. Shapes that are not a head reach 0.10 to 0.11:
/// it is the standout that refuses them.
pub const LEAST_LIKENESS: f64 = 0.08;

/// How far a fit must stand out from the fits around it (see [`Fit::standout`]) to be used:
/// what tells a true fit, a narrow peak, from a low, flat hill. True fits on the made-up
/// pairs, clean or unclean, stand out by 0.26 to 0.39, shapes that are not a head by 0.05 to
/// 0.09, a margin of about 0.05 either way. On scans of real heads the margin was found to be
/// thinner.
pub const LEAST_STANDOUT: f64 = 0.14;

/// Where several fits are climbed to finer copies, the one chosen is rivalled, and not used,
/// when another more than 16 mm from it (in the move and the turn at the corners) is at least
/// this share as alike: two places fit nearly as well and nothing says which is right. On
/// public scans of heads from several visits, the fits found right had no rival above 0.6 of
/// them, and one that looked wrong and passed every other test had a rival at 0.83.
pub const RIVAL_SHARE: f64 = 0.8;

/// How much a fit that moves the scans must improve the likeness on the scans as scanned to
/// be used: a move must earn its place. Noise alone gained a made-up pair lined up already up
/// to 0.012.
pub const LEAST_GAIN: f64 = 0.02;

/// A fit that moves no corner of the first scan further than this, in millimetres, and does
/// not gain [`LEAST_GAIN`], finds the scans lined up already: [`FitOutcome::AsScanned`]. Two
/// made-up scans of one head lying still, whose brightness slopes differently in each, were
/// fitted up to 1.3 mm apart for no gain; a degree moves corners 150 mm away 2.6 mm.
pub const STILL_MM: f64 = 4.0;

/// The farthest turn, in degrees about any axis, from every start that the search looks at;
/// the starts are turned up to [`START_TURN_DEGREES`] themselves.
pub const FARTHEST_TURN_DEGREES: f64 = 30.0;

/// The farthest move from every start that the search looks at, as a share of the shorter
/// of the two scans' longest sides.
pub const FARTHEST_MOVE_SHARE: f64 = 0.5;

/// Where the second covers less than this share of what it covers of the first from the best
/// starting place, the likeness the search climbs is lowered in proportion. Over a sliver
/// of overlap two scans are alike by chance: on a made-up pair the likeness rose from 0.11
/// to 0.22 as the overlap fell from 0.37 to 0.02, enough to beat a faint true fit.
pub const KEEP_COVER: f64 = 0.5;

/// The fewest voxels a scan may have along its longest side to be fitted. Coarser than a
/// head in 64 voxels (4 mm a voxel), a fit cannot be made to a millimetre, and made-up pairs
/// at 8 mm a voxel were lined up wrongly by degrees and stood out as true fits do.
pub const FEWEST_VOXELS: u32 = 64;

/// How far from a fit, in millimetres, the fits are that it must stand out from.
const PROBE_MM: f64 = 8.0;

/// The turns tried from each starting place on the coarsest copies, in degrees: none, and
/// this much either way about each axis in turn. A person can lie turned by more than a few
/// degrees, and a search from one start can settle on the wrong hill.
pub const START_TURN_DEGREES: f64 = 15.0;

/// How many of the starts, the best after a short climb, are climbed to the end on the
/// coarsest copies; the best of those is refined on the finer ones.
const STARTS_KEPT: usize = 3;

/// The short climb each start is given on the coarsest copies, as [`STEPS`] gives them.
const TRIAL: (f64, f64, u32) = (2.0, 1.0, 40);

/// The search at each size (as [`FIT_SIDES`]), in voxels of that size: the first step each line
/// is searched with, either way; how finely each line is searched; and the most likenesses
/// it may ask for. Lines are searched to a quarter, an eighth and a sixteenth of a voxel: at
/// 2 mm a voxel that is an eighth of a millimetre, well within the millimetre asked for.
const STEPS: [(f64, f64, u32); 3] = [(1.0, 0.25, 300), (1.0, 0.125, 400), (0.5, 0.0625, 300)];

/// How a fit is getting on: told after each round of its search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitProgress {
    /// The size it is working at, from 1 (the coarsest).
    pub level: u8,
    /// How many sizes it works at.
    pub levels: u8,
    /// How many likenesses it has asked for at this size.
    pub asked: u32,
    /// The best likeness found so far at this size (see [`Fit::after`]).
    pub likeness: f64,
}

/// What a fit found, used or not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// The turn and the move from the first scan to the second.
    pub rigid: Rigid,
    /// How alike the scans are as scanned, with no fit: the entropy correlation coefficient,
    /// twice the information they share over the sum of what each holds, from 0 (one says
    /// nothing of the other) to 1 (one says all of the other). Measured on the finest copies,
    /// over the mask where there is one.
    pub before: f64,
    /// How alike the scans are with the fit, measured as `before` is.
    pub after: f64,
    /// The share of the first scan (of its mask, where there is one), from 0 to 1, that the
    /// second covers with the fit.
    pub covered: f64,
    /// How far the fit stands out from fits a little way from it: the share of its likeness
    /// lost, on average, by moving 8 mm along, or turning to move the corners 8 mm about,
    /// each axis either way.
    pub standout: f64,
}

/// How far a fit can be trusted, in words the window can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    /// Not to be used.
    None,
    /// Used, but the peak is shallow, the scans are little alike, or the overlap is small:
    /// worth checking by eye with the fit switched off and on.
    Fair,
    /// A clear peak, the scans clearly alike, and half or more of the first covered.
    Sure,
}

/// A used fit is [`Confidence::Sure`] when it stands out by this much, is
/// [`SURE_LIKENESS`] alike and covers [`SURE_COVERED`] of the first scan.
pub const SURE_STANDOUT: f64 = 0.3;
/// See [`SURE_STANDOUT`].
pub const SURE_LIKENESS: f64 = 0.25;
/// See [`SURE_STANDOUT`].
pub const SURE_COVERED: f64 = 0.5;

impl Fit {
    /// How much the fit improved the likeness on the scans as scanned; below 0 it is worse.
    pub fn gain(&self) -> f64 {
        self.after - self.before
    }

    /// How many times as alike the scans are with the fit as they were as scanned: 1 for no
    /// change. Reported, not judged by: scans lined up already gain nothing and are right, and
    /// right and wrong fits were found to overlap in it. As scanned, a likeness is taken to be
    /// at least 0.001.
    pub fn gain_ratio(&self) -> f64 {
        self.after / self.before.max(0.001)
    }

    /// How far the fit could be trusted were it used: [`Confidence::Sure`] or
    /// [`Confidence::Fair`]. [`FitOutcome::confidence`] says [`Confidence::None`] for a fit
    /// that is not to be used.
    pub fn confidence(&self) -> Confidence {
        if self.standout >= SURE_STANDOUT
            && self.after >= SURE_LIKENESS
            && self.covered >= SURE_COVERED
        {
            Confidence::Sure
        } else {
            Confidence::Fair
        }
    }
}

/// Why a fit is not to be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unfit {
    /// A scan, or the mask, could not be read whole.
    Unread,
    /// The mask is not on the first scan's grid, or counts no voxel.
    BadMask,
    /// A scan has fewer than [`FEWEST_VOXELS`] along its longest side.
    TooCoarse,
    /// The second covers too little of the first (see [`LEAST_COVERED`]).
    LittleOverlap,
    /// The scans are too little alike with the fit (see [`LEAST_LIKENESS`]).
    Unlike,
    /// The fit does not stand out from fits around it (see [`LEAST_STANDOUT`]).
    NoPeak,
    /// The fit is worse than the scans as scanned, or moves them and does not improve on
    /// them by enough (see [`LEAST_GAIN`] and [`STILL_MM`]).
    NotBetter,
}

/// How a fit ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FitOutcome {
    /// Found, and to be used.
    Fitted(Fit),
    /// The scans are lined up as scanned: the two match, and the best fit found moves them
    /// no more than [`STILL_MM`] for less than [`LEAST_GAIN`]. Nothing is to be moved; the
    /// window can say "Already lined up". What was found is kept for the record.
    AsScanned(Fit),
    /// Found, and not to be used: the scans are to be shown as scanned. What was found is
    /// kept for the record.
    Failed {
        /// What was found.
        found: Fit,
        /// Why it is not to be used.
        why: Unfit,
    },
    /// Given up when asked, before it was done.
    GivenUp,
}

impl FitOutcome {
    /// The turn and move to use, if the fit is to be used: [`Rigid::NONE`] for scans lined
    /// up as scanned.
    pub fn to_use(&self) -> Option<Rigid> {
        match self {
            Self::Fitted(fit) => Some(fit.rigid),
            Self::AsScanned(_) => Some(Rigid::NONE),
            Self::Failed { .. } | Self::GivenUp => None,
        }
    }

    /// Whether the scans were found lined up as scanned, with nothing to move.
    pub fn already_lined_up(&self) -> bool {
        matches!(self, Self::AsScanned(_))
    }

    /// How far the fit can be trusted: [`Confidence::None`] for one not to be used.
    pub fn confidence(&self) -> Confidence {
        match self {
            Self::Fitted(fit) | Self::AsScanned(fit) => fit.confidence(),
            Self::Failed { .. } | Self::GivenUp => Confidence::None,
        }
    }
}

/// Find the turn and the move that line `second` up with `first`: run on a worker thread.
///
/// `mask`, where given, is on the first scan's grid (its columns, rows and slices) and says
/// how much each voxel of the first counts, from 0 to 1: so that a fit can be made on the
/// head alone, leaving out a neck and jaw that bend between visits. Without one every voxel
/// counts.
///
/// `give_up` is asked between likenesses and between slices read, some hundreds of times a
/// second on a scan of a head, and the fit ends with [`FitOutcome::GivenUp`] soon after it
/// says yes. `said` is told how the fit is getting on, from the fit's own threads. The work is
/// bounded: a fixed most of likenesses at each size and a fixed number of starts, each reading
/// every voxel of a copy once, some two thousand in all.
///
/// The fit runs on threads of its own, as many as the pool it is called from has (all the
/// processor's, called from outside any): on threads shared with other work, a thread
/// waiting for its part of a likeness could take up another's long task meanwhile, and the fit
/// would end long after it was asked to give up.
pub fn fit(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    mask: Option<&dyn Grid>,
    give_up: &(dyn Fn() -> bool + Sync),
    said: &mut (dyn FnMut(FitProgress) + Send),
) -> FitOutcome {
    if give_up() {
        return FitOutcome::GivenUp;
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(rayon::current_num_threads())
        .thread_name(|index| format!("volsa-fit-{index}"))
        .build();
    match pool {
        Ok(pool) => pool.install(|| fit_here(first, second, mask, give_up, said)),
        // Without threads of its own it still fits, on the threads it was called from.
        Err(_) => fit_here(first, second, mask, give_up, said),
    }
}

/// [`fit`], on the threads it is called from.
fn fit_here(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    mask: Option<&dyn Grid>,
    give_up: &(dyn Fn() -> bool + Sync),
    said: &mut (dyn FnMut(FitProgress) + Send),
) -> FitOutcome {
    let not_fitted = |why| FitOutcome::Failed {
        found: Fit {
            rigid: Rigid::NONE,
            before: 0.0,
            after: 0.0,
            covered: 0.0,
            standout: 0.0,
        },
        why,
    };
    if mask.is_some_and(|mask| mask.dims() != first.dims()) {
        return not_fitted(Unfit::BadMask);
    }
    let longest = |dims: [u32; 3]| dims.into_iter().max().unwrap_or(0);
    if longest(first.dims()) < FEWEST_VOXELS || longest(second.dims()) < FEWEST_VOXELS {
        return not_fitted(Unfit::TooCoarse);
    }
    let setup = match Setup::new(first, second, mask, give_up) {
        Ok(Some(setup)) => setup,
        Ok(None) => return not_fitted(Unfit::BadMask),
        Err(NoCopy::GaveUp) => return FitOutcome::GivenUp,
        Err(NoCopy::Unread) => return not_fitted(Unfit::Unread),
    };
    match setup
        .search(give_up, said)
        .and_then(|(at, rivalled)| setup.judge(&at, rivalled, give_up))
    {
        Ok(outcome) => outcome,
        Err(GaveUp) => FitOutcome::GivenUp,
    }
}

/// For trying the fit out, not part of it: what the search would climb at `rigid` at each
/// size, coarsest first, then the likeness and the cover on the finest copies.
#[cfg(feature = "testkit")]
pub fn climbed_with(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    rigid: &Rigid,
) -> Option<(Vec<f64>, f64, f64)> {
    let setup = Setup::new(first, second, None, &|| false).ok()??;
    Some(setup.climbed_with(rigid))
}
