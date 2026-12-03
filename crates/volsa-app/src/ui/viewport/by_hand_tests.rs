//! Lining up by hand in a view: the axes of the picture in the patient, and the pointer's
//! drags and the keys turned into steps. Every number is made up.

use egui::{Rect, pos2, vec2};
use volsa_render::ViewTransform;

use super::by_hand::view_axes;
use super::*;
use crate::testing::thick_scan_compared;

/// The view of the first viewport set to `view`, and the convention to `radiological`.
fn viewed(view: ViewTransform, radiological: bool) -> AppState {
    let mut state = thick_scan_compared(true);
    state.viewports[0].view = view;
    state.radiological = radiological;
    state
}

fn length(v: [f64; 3]) -> f64 {
    v.iter().map(|part| part * part).sum::<f64>().sqrt()
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = length(v);
    v.map(|part| part / n)
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

#[test]
fn the_axes_of_a_view_point_as_its_picture_does() {
    let fitted = ViewTransform::fit();
    let views = [
        (fitted, false),
        (
            ViewTransform {
                flip_h: true,
                ..fitted
            },
            false,
        ),
        (
            ViewTransform {
                flip_v: true,
                ..fitted
            },
            false,
        ),
        (
            ViewTransform {
                quarter_turns: 1,
                ..fitted
            },
            false,
        ),
        (fitted, true),
    ];
    for (view, radiological) in views {
        let state = viewed(view, radiological);
        let cell = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
        let pane = pane(&state, 0, cell);
        let (_, [right, down]) = from_card::picture_in_patient(&pane).expect("placed");
        let axes = view_axes(&state, 0).expect("placed");
        let said = format!("{view:?} {radiological}");
        assert!(close(axes.right, unit(right)), "{said}");
        assert!(close(axes.down, unit(down)), "{said}");
        assert!(close(axes.out, cross(axes.down, axes.right)), "{said}");
        for v in [axes.right, axes.down, axes.out] {
            assert!((length(v) - 1.0).abs() < 1e-9, "{said}");
        }
    }
}

#[test]
fn a_mirrored_view_turns_its_axes_as_its_picture_is_turned() {
    let plain = view_axes(&viewed(ViewTransform::fit(), false), 0).expect("placed");
    let mirrored = ViewTransform {
        flip_h: true,
        ..ViewTransform::fit()
    };
    let flipped = view_axes(&viewed(mirrored, false), 0).expect("placed");
    assert!(close(flipped.right, plain.right.map(|v| -v)));
    assert!(close(flipped.down, plain.down));
    assert!(close(flipped.out, plain.out.map(|v| -v)));
}
