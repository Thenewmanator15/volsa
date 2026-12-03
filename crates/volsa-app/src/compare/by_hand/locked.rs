//! A line-up locked for two dates: kept for every scan of the one against every scan of the
//! other, either way round, and said with who lined it up.

use volsa_volume::Rigid;

use super::super::lining::{FAIR, Sitting};
use super::{FINE_TUNED, Who};
use crate::state::AppState;

/// What the view says of a line-up locked as the person lined it up by hand.
pub const BY_HAND: &str = "Lined up by hand";
/// What it says of Volsa's best guess, locked unchanged.
pub const GUESS_LOCKED: &str = "Volsa's best guess, locked by you";
/// What it says of Volsa's own line-up, locked unchanged.
pub const VOLSA_LOCKED: &str = "Lined up by Volsa, locked by you";

/// A line-up locked by the person: the placement, and who lined it up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ByHand {
    /// The turn and move from the sitting of the scan shown to that of the scan compared.
    pub placement: Rigid,
    /// Who lined it up.
    pub who: Who,
}

/// A lock kept for a pair of sittings.
#[derive(Debug, Clone, PartialEq)]
pub struct Locked {
    /// The sitting the placement is from, then the one it is to.
    pub sittings: (Sitting, Sitting),
    /// The lock.
    pub by_hand: ByHand,
}

/// What the view says of a locked line-up, in lines.
#[must_use]
pub fn who_words(who: Who) -> Vec<String> {
    let said: &[&str] = match who {
        Who::Hand => &[BY_HAND],
        Who::FineTuned { fair: false } => &[FINE_TUNED],
        Who::FineTuned { fair: true } => &[FINE_TUNED, FAIR],
        Who::Guess => &[GUESS_LOCKED],
        Who::Volsa => &[VOLSA_LOCKED],
    };
    said.iter().map(|line| (*line).to_owned()).collect()
}

/// The lock kept for two sittings: as it was kept, or, kept the other way round, turned back.
#[must_use]
pub fn locked_for(state: &AppState, sittings: &(Sitting, Sitting)) -> Option<ByHand> {
    let (from, to) = sittings;
    state.besides.locks.iter().find_map(|kept| {
        let (one, other) = &kept.sittings;
        if (one, other) == (from, to) {
            Some(kept.by_hand)
        } else if (one, other) == (to, from) {
            Some(ByHand {
                placement: kept.by_hand.placement.inverse(),
                who: kept.by_hand.who,
            })
        } else {
            None
        }
    })
}
