//! A locked line-up as it is kept on this computer: six numbers and who lined it up, nothing
//! from the files. Read back, every number is checked: a file changed by hand gives no lock
//! rather than a wrong one.

use serde::{Deserialize, Serialize};
use volsa_volume::Rigid;

use crate::compare::{ByHand, Who};

/// The farthest a kept lock may move the scan compared, in millimetres: far past any scan, and
/// still a number that can be worked with.
pub(crate) const FARTHEST_LOCK_MM: f64 = 1000.0;

/// A locked line-up: the turn about the patient's origin, in radians about x, y and z, the move
/// after it, in millimetres, and who lined it up as a small number (0 by hand, 1 fine-tuned and
/// sure, 2 fine-tuned and fair, 3 Volsa's guess, 4 Volsa's line-up).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct KeptLock {
    pub turn: [f64; 3],
    pub shift: [f64; 3],
    pub who: u8,
}

impl KeptLock {
    /// The six numbers of a lock, its turn read back about the patient's origin; `None` when
    /// any is not a number, which the file has no way to hold, or when the lock would not be
    /// taken back on reading ([`KeptLock::taken`]): what is written is what is read.
    pub(crate) fn of(by_hand: &ByHand) -> Option<Self> {
        let about_origin = Rigid::from_affine(&by_hand.placement.first_to_second(), [0.0; 3])?;
        let finite = about_origin
            .turn
            .iter()
            .chain(&about_origin.shift)
            .all(|n| n.is_finite());
        let kept = finite.then_some(Self {
            turn: about_origin.turn,
            shift: about_origin.shift,
            who: who_number(by_hand.who),
        });
        kept.filter(|kept| kept.taken().is_some())
    }

    /// The lock read back; `None` for a number that is not finite, a turn past half a turn, a
    /// move past [`FARTHEST_LOCK_MM`] or a `who` this Volsa does not know.
    pub(crate) fn taken(self) -> Option<ByHand> {
        let finite = self.turn.iter().chain(&self.shift).all(|n| n.is_finite());
        let turned = self.turn.iter().all(|t| t.abs() <= std::f64::consts::PI);
        let [x, y, z] = self.shift;
        let near = x.hypot(y).hypot(z) <= FARTHEST_LOCK_MM;
        let who = who_of(self.who)?;
        (finite && turned && near).then_some(ByHand {
            placement: Rigid {
                turn: self.turn,
                about: [0.0; 3],
                shift: self.shift,
            },
            who,
        })
    }
}

/// Who lined a lock up, as the file writes it.
const fn who_number(who: Who) -> u8 {
    match who {
        Who::Hand => 0,
        Who::FineTuned { fair: false } => 1,
        Who::FineTuned { fair: true } => 2,
        Who::Guess => 3,
        Who::Volsa => 4,
    }
}

/// Who lined a lock up, as the file wrote it; `None` for a number this Volsa does not know.
const fn who_of(number: u8) -> Option<Who> {
    match number {
        0 => Some(Who::Hand),
        1 => Some(Who::FineTuned { fair: false }),
        2 => Some(Who::FineTuned { fair: true }),
        3 => Some(Who::Guess),
        4 => Some(Who::Volsa),
        _ => None,
    }
}
