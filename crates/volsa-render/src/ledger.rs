//! The ledger of the graphics card's memory: what each thing on the card holds, what the card
//! has left, and one rule for what gives way when something more is wanted.

/// What the card holds for the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnCard {
    /// The scan shown: the volume the scene and the slices drawn from the card read.
    Shown,
    /// The scan compared with the one shown.
    Compared,
    /// The labels open, and the table of how their parts look.
    Labels,
    /// The curve through the scan shown, for planes drawn smooth.
    Curve,
    /// The pictures of the 3D view averaged while it is still.
    Averaged,
}

impl OnCard {
    const ALL: [Self; 5] = [
        Self::Shown,
        Self::Compared,
        Self::Labels,
        Self::Curve,
        Self::Averaged,
    ];

    const fn at(self) -> usize {
        self as usize
    }
}

/// What gives way so that something wanted fits, or that nothing can.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// It fits beside everything held.
    Fits,
    /// It fits once the scan compared is let go of.
    WithoutCompared,
    /// It does not fit, whatever gives way.
    NoRoom,
}

/// What each thing on the card holds, in bytes, and what the card can hold in all where that
/// is known. Where it is not known, the device itself refuses what it cannot hold.
///
/// The one rule: the scan compared gives way before the scan shown, and the scan shown never
/// gives way. Nothing else gives way here: labels, the curve and the averaged pictures are
/// each let go of by what made them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ledger {
    /// The most the card can hold for the window, where that is known.
    room: Option<u64>,
    held: [u64; 5],
}

impl Ledger {
    /// A ledger of a card that holds at most `room` bytes for the window, where that is known.
    #[must_use]
    pub fn of(room: Option<u64>) -> Self {
        Self { room, held: [0; 5] }
    }

    /// The most the card can hold for the window, where that is known.
    #[must_use]
    pub fn room(&self) -> Option<u64> {
        self.room
    }

    /// Note what `what` holds now.
    pub fn set(&mut self, what: OnCard, bytes: u64) {
        if let Some(held) = self.held.get_mut(what.at()) {
            *held = bytes;
        }
    }

    /// What `what` holds.
    #[must_use]
    pub fn holds(&self, what: OnCard) -> u64 {
        self.held.get(what.at()).copied().unwrap_or(0)
    }

    /// What everything holds together.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.held.iter().sum()
    }

    /// What the card has left, where that is known.
    #[must_use]
    pub fn left(&self) -> Option<u64> {
        self.room.map(|room| room.saturating_sub(self.total()))
    }

    /// Whether `what` can hold `bytes` in place of what it holds now, and what must give way
    /// first if anything must. The scan compared may give way for anything else; nothing
    /// gives way for it.
    #[must_use]
    pub fn ask(&self, what: OnCard, bytes: u64) -> Answer {
        let Some(room) = self.room else {
            return Answer::Fits;
        };
        let others = |leaving: &[OnCard]| -> u64 {
            OnCard::ALL
                .iter()
                .filter(|other| **other != what && !leaving.contains(other))
                .map(|other| self.holds(*other))
                .sum()
        };
        if others(&[]).saturating_add(bytes) <= room {
            Answer::Fits
        } else if what != OnCard::Compared
            && others(&[OnCard::Compared]).saturating_add(bytes) <= room
        {
            Answer::WithoutCompared
        } else {
            Answer::NoRoom
        }
    }

    /// The most the scan compared may take, where the card's room is known: what is left
    /// when everything else is counted.
    #[must_use]
    pub fn room_for_compared(&self) -> Option<u64> {
        let others = self.total().saturating_sub(self.holds(OnCard::Compared));
        self.room.map(|room| room.saturating_sub(others))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1 << 20;

    /// Shows WP-06.
    #[test]
    fn the_scan_compared_gives_way_before_the_scan_shown_and_the_scan_shown_never() {
        let mut ledger = Ledger::of(Some(100 * MIB));
        ledger.set(OnCard::Shown, 50 * MIB);
        ledger.set(OnCard::Compared, 40 * MIB);
        ledger.set(OnCard::Labels, 5 * MIB);
        assert_eq!(ledger.left(), Some(5 * MIB));
        // A larger scan shown fits once the compared one gives way.
        assert_eq!(ledger.ask(OnCard::Shown, 90 * MIB), Answer::WithoutCompared);
        // The labels, too, may have the compared scan's room.
        assert_eq!(
            ledger.ask(OnCard::Labels, 30 * MIB),
            Answer::WithoutCompared
        );
        // Nothing gives way for the compared scan: the scan shown never does.
        assert_eq!(ledger.ask(OnCard::Compared, 60 * MIB), Answer::NoRoom);
        assert_eq!(ledger.ask(OnCard::Compared, 45 * MIB), Answer::Fits);
        assert_eq!(ledger.room_for_compared(), Some(45 * MIB));
        assert_eq!(ledger.ask(OnCard::Shown, 200 * MIB), Answer::NoRoom);
    }

    /// Shows WP-06.
    #[test]
    fn the_ledger_never_answers_that_more_fits_than_the_card_has() {
        let room = 64 * MIB;
        let mut ledger = Ledger::of(Some(room));
        for (shown, compared, labels) in [(10, 50, 3), (60, 1, 3), (0, 0, 0), (64, 0, 0)] {
            ledger.set(OnCard::Shown, shown * MIB);
            ledger.set(OnCard::Labels, labels * MIB);
            for asked in [0, 1, 10, 40, 63, 64, 65, 200] {
                let bytes = asked * MIB;
                ledger.set(OnCard::Compared, compared * MIB);
                let after = match ledger.ask(OnCard::Compared, bytes) {
                    Answer::Fits => ledger.total() - ledger.holds(OnCard::Compared) + bytes,
                    Answer::WithoutCompared | Answer::NoRoom => continue,
                };
                assert!(after <= room, "{shown} {compared} {labels} {asked}");
                let shown_after = match ledger.ask(OnCard::Shown, bytes) {
                    Answer::Fits => ledger.total() - ledger.holds(OnCard::Shown) + bytes,
                    Answer::WithoutCompared => {
                        ledger.total() - ledger.holds(OnCard::Shown) - compared * MIB + bytes
                    }
                    Answer::NoRoom => continue,
                };
                assert!(shown_after <= room, "{shown} {compared} {labels} {asked}");
            }
        }
        // A card whose room is not known refuses for itself.
        assert_eq!(
            Ledger::of(None).ask(OnCard::Compared, u64::MAX),
            Answer::Fits
        );
    }
}
