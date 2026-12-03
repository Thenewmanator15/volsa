//! Every fixed sentence and name the window says of two scans compared, for the wording tests.

use super::by_hand::ADJUSTING;
use super::by_hand::why::{
    ADJUSTING_ALREADY, FINISH_FIRST, NOT_ADJUSTING, NOT_COMPARING, NOTHING_TO_UNDO, TUNING_NOW,
    WAIT_FOR_SCAN, WAIT_FOR_VOLSA,
};
use super::lining::{ALREADY, COULD_NOT, ELSEWHERE, FAIR, GUESS, LINED_UP};
use super::{
    AS_SCANNED, CHOOSE_THIS_VIEW, COMPARED, HALF_DETAIL, IN_COLOUR, LINING_UP, NEWER, NO_OTHER,
    NOT_LINED_UP, NOT_PLACED, NOTHING_SHOWN, OLDER, ONE_OF_SEVERAL, READING, REDUCED,
    RIGHT_OF_THE_LINE, SHOWN, STILL_READING, TWO_PEOPLE,
};

/// Every fixed sentence and name the window says of two scans compared.
pub(crate) const SAID: [&str; 34] = [
    RIGHT_OF_THE_LINE,
    ELSEWHERE,
    STILL_READING,
    AS_SCANNED,
    NOT_LINED_UP,
    LINING_UP,
    LINED_UP,
    COULD_NOT,
    FAIR,
    ALREADY,
    GUESS,
    HALF_DETAIL,
    TWO_PEOPLE,
    READING,
    NOTHING_SHOWN,
    CHOOSE_THIS_VIEW,
    REDUCED,
    NO_OTHER,
    IN_COLOUR,
    ONE_OF_SEVERAL,
    NOT_PLACED,
    OLDER,
    NEWER,
    SHOWN,
    COMPARED,
    ADJUSTING,
    NOT_COMPARING,
    WAIT_FOR_SCAN,
    WAIT_FOR_VOLSA,
    ADJUSTING_ALREADY,
    NOT_ADJUSTING,
    TUNING_NOW,
    NOTHING_TO_UNDO,
    FINISH_FIRST,
];
