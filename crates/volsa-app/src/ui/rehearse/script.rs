//! What a rehearsal plays: the same things in the same order whatever the scan, each a thing a
//! person does, in stages that are timed apart.

use std::time::Duration;

use volsa_core::SeriesId;

use crate::action::Action;
use crate::compare::{CompareAction, HandAction};
use crate::pictures::Pictures;

/// How many times the window is changed, half of them one way and half back.
pub const WINDOW_STEPS: usize = 120;
/// How far one step changes the window's centre and its width, in the scan's own units.
const WINDOW_STEP: [f32; 2] = [2.0, 4.0];
/// How many times the 3D view is turned, and how far each time, in pixels across and down as
/// a drag of the pointer would turn it.
pub const TURNS: usize = 120;
const TURN: [f32; 2] = [4.0, 1.0];
/// How many places the pointer is put at as it crosses a slice or a plane.
pub const POINTS: usize = 60;
/// How many places the line is dragged to, across the picture and back.
pub const LINE_STEPS: usize = 120;
/// How long frames go on being drawn after the pictures are arranged anew, or the 3D view let
/// go, for the window to come to rest: long enough for the 3D view to be drawn in full detail,
/// which it is a moment after it stops moving, however fast the frames come.
pub const REST: Duration = Duration::from_millis(500);

/// A part of the pictures the pointer is put on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// The 2D viewports, of which a rehearsal has one.
    Slices,
    /// A plane, by its place among the three.
    Plane(usize),
}

/// One thing a rehearsal does in a frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// A change of state, as a key or a button gives it.
    Act(Box<Action>),
    /// Put the pointer on a part of the pictures, `at` being how far across and down it, each
    /// from 0 to 1: with the main button going down there, coming up there, or left as it was.
    Point {
        /// Which part.
        cell: Cell,
        /// How far across it and down it.
        at: [f32; 2],
        /// Whether the main button goes down (`true`) or comes up; `None` leaves it.
        button: Option<bool>,
    },
    /// Hold these keys, as Shift is held for a drag that turns, until another `Hold`.
    Hold(egui::Modifiers),
    /// Take the pointer off the window.
    Leave,
    /// Draw frames, doing nothing, for this long.
    Rest(Duration),
    /// Draw frames, doing nothing, until the scan shown is on the screen and, if it has a
    /// volume, on the graphics card.
    UntilShown,
    /// Draw frames, doing nothing, until the scan compared is whole on the graphics card and
    /// lined up, or could not be had.
    UntilCompared,
}

impl Step {
    /// The step that makes this change of state.
    pub fn act(action: Action) -> Self {
        Self::Act(Box::new(action))
    }
}

/// A run of steps that is timed together.
#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    /// What the stage does, in a few plain words: its name in the file.
    pub name: &'static str,
    /// What it does, a step a frame.
    pub steps: Vec<Step>,
}

/// What a script is written for: the series shown, how many slices it has, and another series
/// of the export to show and come back from, if there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    /// The series the first viewport shows.
    pub series: SeriesId,
    /// How many slices it has.
    pub slices: usize,
    /// Another series.
    pub other: Option<SeriesId>,
}

/// The script for a scan: through its slices one at a time, the window changed in small
/// steps, the pointer over a slice, the 3D view turned, the pointer over each plane and the
/// position moved on each, and another series shown and left again.
pub fn of(scan: &Scan) -> Vec<Stage> {
    let arranged = |name, pictures| Stage {
        name,
        steps: [vec![Step::act(Action::SetPictures(pictures))], rest()].concat(),
    };
    let mut stages = vec![
        through_the_slices(scan.slices),
        the_window(),
        over("move the pointer over a slice", &[Cell::Slices], false),
        arranged("show the 3D view alone", Pictures::Scene),
        Stage {
            name: "turn the 3D view",
            steps: vec![Step::act(Action::SceneOrbit { by: TURN }); TURNS],
        },
        Stage {
            name: "let the 3D view come to rest",
            steps: rest(),
        },
        arranged("show the planes", Pictures::Planes),
        over("move the pointer over each plane", &PLANES, false),
        over("move the position on each plane", &PLANES, true),
        arranged("show the slices again", Pictures::Slices),
    ];
    stages.extend(comparing(scan));
    stages.extend(another_series(scan));
    stages
}

/// The three planes.
const PLANES: [Cell; 3] = [Cell::Plane(0), Cell::Plane(1), Cell::Plane(2)];

/// Frames with nothing done, for the window to come to rest.
fn rest() -> Vec<Step> {
    vec![Step::Rest(REST)]
}

/// To the first slice, then on by one slice a frame to the last.
fn through_the_slices(slices: usize) -> Stage {
    let first = Step::act(Action::SetSlice {
        viewport: 0,
        slice: 0,
    });
    let on = Step::act(Action::Scroll {
        viewport: 0,
        delta: 1,
    });
    let steps = std::iter::once(first).chain(std::iter::repeat_n(on, slices.saturating_sub(1)));
    Stage {
        name: "step through the slices",
        steps: steps.collect(),
    }
}

/// The window changed a little a frame, half the steps one way and half back to where it was.
fn the_window() -> Stage {
    let [centre, width] = WINDOW_STEP;
    let by = |way: f32| {
        Step::act(Action::AdjustWindow {
            viewport: 0,
            d_center: way * centre,
            d_width: way * width,
        })
    };
    let half = WINDOW_STEPS / 2;
    let steps = std::iter::repeat_n(by(1.0), half).chain(std::iter::repeat_n(by(-1.0), half));
    Stage {
        name: "change the window",
        steps: steps.collect(),
    }
}

/// The pointer taken across each of `cells` in [`POINTS`] places, from near one corner towards
/// the other, and then off the window. With `held` the main button is held down across each,
/// which on a plane moves the position.
fn over(name: &'static str, cells: &[Cell], held: bool) -> Stage {
    let mut steps = Vec::new();
    for &cell in cells {
        for place in 0..POINTS {
            let along = 0.25 + 0.5 * place as f32 / (POINTS - 1) as f32;
            let button = match place {
                0 if held => Some(true),
                _ => None,
            };
            let at = [along, 0.3 + 0.4 * (along - 0.25) / 0.5];
            steps.push(Step::Point { cell, at, button });
        }
        if held {
            let (at, button) = ([0.75, 0.7], Some(false));
            steps.push(Step::Point { cell, at, button });
        }
    }
    steps.push(Step::Leave);
    Stage { name, steps }
}

/// The scan shown compared with the other, once it is whole on the card and lined up; the line
/// dragged across the picture and back, as a pointer drags it; a step through the slices
/// while comparing; and comparing stopped. Nothing when the export holds no other scan.
fn comparing(scan: &Scan) -> Vec<Stage> {
    let Some(other) = &scan.other else {
        return Vec::new();
    };
    let with = other.clone();
    let start = Action::Compare(CompareAction::Start { viewport: 0, with });
    let mut drag = vec![Step::Point {
        cell: Cell::Slices,
        at: [0.5, 0.5],
        button: Some(true),
    }];
    let across = (0..LINE_STEPS).map(|place| {
        let turn = place as f32 / (LINE_STEPS - 1) as f32;
        // From the middle to near the left, to near the right, and back to the middle.
        let x = 0.5 - 0.4 * (turn * std::f32::consts::TAU).sin();
        Step::Point {
            cell: Cell::Slices,
            at: [x, 0.5],
            button: None,
        }
    });
    drag.extend(across);
    drag.push(Step::Point {
        cell: Cell::Slices,
        at: [0.5, 0.5],
        button: Some(false),
    });
    drag.push(Step::Leave);
    let stepped = Stage {
        name: "step through the slices while comparing",
        ..through_the_slices(scan.slices)
    };
    vec![
        Stage {
            name: "compare with another scan",
            steps: vec![Step::act(start), Step::UntilCompared],
        },
        Stage {
            name: "drag the line",
            steps: drag,
        },
        by_hand(),
        stepped,
        Stage {
            name: "stop comparing",
            steps: vec![
                Step::act(Action::Compare(CompareAction::Stop(0))),
                Step::Rest(REST),
            ],
        },
    ]
}

/// Another series shown until it is on the screen and the card, then the first series again:
/// nothing when the export holds no other.
fn another_series(scan: &Scan) -> Vec<Stage> {
    let show = |name, series: &SeriesId| Stage {
        name,
        steps: vec![
            Step::act(Action::SelectSeries {
                viewport: 0,
                series: series.clone(),
            }),
            Step::UntilShown,
        ],
    };
    let Some(other) = &scan.other else {
        return Vec::new();
    };
    vec![
        show("show another series", other),
        show("show the first series again", &scan.series),
    ]
}

/// Line the scan compared up by hand: drag it across the picture, then turn it with Shift
/// held, a place a frame, and cancel, leaving the comparison as it was.
fn by_hand() -> Stage {
    let drag = |from: [f32; 2], to: [f32; 2]| {
        let ([x0, y0], [x1, y1]) = (from, to);
        let mut steps = vec![Step::Point {
            cell: Cell::Slices,
            at: from,
            button: Some(true),
        }];
        steps.extend((1..LINE_STEPS).map(|place| {
            let share = place as f32 / (LINE_STEPS - 1) as f32;
            let at = [x0 + (x1 - x0) * share, y0 + (y1 - y0) * share];
            Step::Point {
                cell: Cell::Slices,
                at,
                button: None,
            }
        }));
        steps.push(Step::Point {
            cell: Cell::Slices,
            at: to,
            button: Some(false),
        });
        steps
    };
    let hand = |action| Step::act(Action::Compare(CompareAction::Hand(action)));
    let mut steps = vec![hand(HandAction::Begin(0))];
    steps.extend(drag([0.3, 0.5], [0.6, 0.4]));
    steps.push(Step::Hold(egui::Modifiers::SHIFT));
    steps.extend(drag([0.3, 0.5], [0.6, 0.4]));
    steps.push(Step::Hold(egui::Modifiers::NONE));
    steps.extend([Step::Leave, hand(HandAction::Cancel(0)), Step::Rest(REST)]);
    Stage {
        name: "line the scan compared up by hand",
        steps,
    }
}
