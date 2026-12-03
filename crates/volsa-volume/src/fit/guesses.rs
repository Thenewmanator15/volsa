//! The places a fit found besides the one it chose, kept so that a refused fit can be shown
//! as a best guess, labelled, and stepped through.

use super::{FitOutcome, PROBE_MM, Rigid};

/// The most guesses a fit hands back: the place it chose and up to two others.
pub const MOST_GUESSES: usize = 3;

/// A place a fit found: the turn and move, and how alike the two scans are there on the finest
/// copies (see [`super::Fit::after`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guess {
    /// The turn and the move from the first scan to the second.
    pub rigid: Rigid,
    /// How alike the scans are with it, from 0 to 1.
    pub likeness: f64,
}

/// Up to [`MOST_GUESSES`] places a fit found: the one it chose first, then the others by how
/// alike the scans are there, best first. Held in a fixed array so that it stays [`Copy`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Guesses([Option<Guess>; MOST_GUESSES]);

impl Guesses {
    /// No guess: nothing to offer.
    pub const NONE: Self = Self([None; MOST_GUESSES]);

    /// Up to [`MOST_GUESSES`] of `guesses`, in the order given.
    pub fn of(guesses: impl IntoIterator<Item = Guess>) -> Self {
        let mut held = [None; MOST_GUESSES];
        for (slot, guess) in held.iter_mut().zip(guesses) {
            *slot = Some(guess);
        }
        Self(held)
    }

    /// How many guesses there are.
    pub fn len(&self) -> usize {
        self.0.iter().flatten().count()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The guess at `at`, counting from 0 for the best.
    pub fn get(&self, at: usize) -> Option<Guess> {
        self.0.iter().flatten().nth(at).copied()
    }

    /// Every guess, best first.
    pub fn iter(&self) -> impl Iterator<Item = Guess> + '_ {
        self.0.iter().flatten().copied()
    }
}

/// A fit's outcome and the guesses it found on the way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guessed {
    /// How the fit ended.
    pub outcome: FitOutcome,
    /// The places it found, the one it chose first; none where there is nothing to offer.
    pub guesses: Guesses,
}

/// Of places ranked best first, those more than twice [`PROBE_MM`] (in the move and the turn
/// at the corners) from every one kept before them: a place close to a better one is the same
/// hill.
pub(super) fn far_apart(ranked: &[[f64; 6]]) -> Vec<[f64; 6]> {
    let mut kept: Vec<[f64; 6]> = Vec::new();
    for place in ranked {
        let far = |other: &[f64; 6]| {
            let gap: f64 = place.iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum();
            gap.sqrt() > 2.0 * PROBE_MM
        };
        if kept.iter().all(far) {
            kept.push(*place);
        }
    }
    kept
}

#[cfg(test)]
mod tests;
