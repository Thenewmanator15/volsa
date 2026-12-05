//! The rules the model's lists must follow, checked as the folder is read: the same rules the
//! networks' outputs follow.

use super::{Lists, ModelError, Structure};

/// Checks the lists against the rules the networks' outputs follow, in this order. The error
/// holds the words of the first rule that fails.
pub(super) fn check_lists(lists: &Lists) -> Result<(), ModelError> {
    let (structures, flip) = (&lists.structures, &lists.flip);
    let mut labels: Vec<u32> = structures.iter().map(|part| part.label).collect();
    labels.sort_unstable();
    labels.dedup();
    let starts_at_zero = |parts: &[Structure]| parts.first().is_some_and(|part| part.label == 0);
    let has_label = |label: &u32| structures.iter().any(|part| part.label == *label);
    // A list that is its own undoing is a swap of each place from 0 to 32 with one place.
    let swaps = |(place, &other): (usize, &usize)| flip.get(other) == Some(&place);
    let rules = [
        (structures.len() == 33, "there must be 33 structures"),
        (
            starts_at_zero(structures),
            "the first structure must be label 0",
        ),
        (labels.len() == 33, "no two structures may share a label"),
        (flip.len() == 33, "the left-right swap must have 33 places"),
        (
            flip.iter().enumerate().all(swaps),
            "the left-right swap must hold each place from 0 to 32 once and undo itself",
        ),
        (
            (2..=16).contains(&lists.stage_classes),
            "the number of stage classes must be from 2 to 16",
        ),
        (lists.areas.len() == 69, "there must be 69 areas"),
        (
            starts_at_zero(&lists.areas),
            "the first area must be label 0",
        ),
        (
            lists.cortex.iter().all(has_label),
            "both cortex labels must be among the structures",
        ),
        (
            lists.score_class.len() == 33,
            "there must be one score class for each of the 33 structures",
        ),
        (
            lists
                .score_class
                .iter()
                .all(|&class| class <= lists.score_groups.len()),
            "no score class may be beyond the number of score groups",
        ),
        (
            lists.box_side.is_multiple_of(32) && (32..=512).contains(&lists.box_side),
            "the box must be a multiple of 32 from 32 to 512",
        ),
    ];
    match rules.into_iter().find(|&(holds, _)| !holds) {
        Some((_, why)) => Err(ModelError::Lists(why)),
        None => Ok(()),
    }
}
