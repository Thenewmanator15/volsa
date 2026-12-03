//! The last step of a fit: a quadratic fitted to the likeness around where the search ended,
//! and a step to its top.
//!
//! A search along lines stops where no line from it leads up; on the finest copies the
//! likeness is smooth, but a thin slab or a small mask leaves a long, gently rising ridge
//! between the axes (a tilt about an axis in the slab's plane) that no single line follows.
//! The quadratic sees the ridge whole: its slopes and curvatures, from 28 likenesses a
//! millimetre apart, give the step to its top in one go.

/// How far apart the likenesses the quadratic is fitted to are, in voxels of the copies (a
/// turn counted at the corners): half a voxel, a millimetre on a head's finest copies, at
/// which they are smooth.
const APART: f64 = 0.5;

/// The longest step the quadratic may take, in voxels of the copies: beyond it the quadratic
/// is not to be trusted, and the search would have found the way.
const LONGEST: f64 = 2.0;

/// How many quadratics are fitted, one after another, each from where the last stepped.
const ROUNDS: usize = 4;

/// Step from `at` (where the likeness is `value`) to the top of the quadratic fitted around
/// it, on copies of voxels `size` millimetres across, while that pays. `None` when given up;
/// otherwise the place and its likeness, and the likenesses asked for.
pub(super) fn polish(
    score: &mut dyn FnMut(&[f64; 6]) -> Option<f64>,
    at: [f64; 6],
    value: f64,
    size: f64,
) -> Option<([f64; 6], f64, u32)> {
    let (mut at, mut value, mut asked) = (at, value, 0);
    let apart = APART * size;
    for _ in 0..ROUNDS {
        let (slopes, curves, used) = quadratic(score, &at, value, apart)?;
        asked += used;
        // The top of the quadratic: curves · step = -slopes, the curves negative everywhere.
        let negated = curves.map(|row| row.map(|v| -v));
        let Some(step) = solve(&negated, slopes) else {
            break;
        };
        let length = step.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !length.is_finite() || length > LONGEST * size || length < 1e-3 {
            break;
        }
        let mut there = at;
        for (number, part) in there.iter_mut().zip(step) {
            *number += part;
        }
        let reached = score(&there)?;
        asked += 1;
        if reached <= value + 1e-6 {
            break;
        }
        (at, value) = (there, reached);
    }
    Some((at, value, asked))
}

/// The slopes and curvatures of the likeness at `at`, by differences `apart` apart: 12
/// likenesses either way along each number and 15 for each pair.
fn quadratic(
    score: &mut dyn FnMut(&[f64; 6]) -> Option<f64>,
    at: &[f64; 6],
    value: f64,
    apart: f64,
) -> Option<([f64; 6], [[f64; 6]; 6], u32)> {
    let moved = |steps: &[(usize, f64)]| {
        let mut point = *at;
        for (axis, by) in steps {
            if let Some(number) = point.get_mut(*axis) {
                *number += by;
            }
        }
        point
    };
    let (mut ahead, mut behind) = ([0.0; 6], [0.0; 6]);
    for axis in 0..6 {
        let forward = score(&moved(&[(axis, apart)]))?;
        let back = score(&moved(&[(axis, -apart)]))?;
        if let (Some(a), Some(b)) = (ahead.get_mut(axis), behind.get_mut(axis)) {
            (*a, *b) = (forward, back);
        }
    }
    let slopes: [f64; 6] = std::array::from_fn(|i| {
        (ahead.get(i).copied().unwrap_or(value) - behind.get(i).copied().unwrap_or(value))
            / (2.0 * apart)
    });
    let mut curves = [[0.0; 6]; 6];
    for i in 0..6 {
        let (a, b) = (
            ahead.get(i).copied().unwrap_or(value),
            behind.get(i).copied().unwrap_or(value),
        );
        set(&mut curves, i, i, (a - 2.0 * value + b) / (apart * apart));
        for j in i + 1..6 {
            let both = score(&moved(&[(i, apart), (j, apart)]))?;
            let other = ahead.get(j).copied().unwrap_or(value);
            let mixed = (both - a - other + value) / (apart * apart);
            set(&mut curves, i, j, mixed);
            set(&mut curves, j, i, mixed);
        }
    }
    Some((slopes, curves, 27))
}

fn set(matrix: &mut [[f64; 6]; 6], row: usize, col: usize, value: f64) {
    if let Some(cell) = matrix.get_mut(row).and_then(|r| r.get_mut(col)) {
        *cell = value;
    }
}

/// The `x` with `matrix · x = right`, by Cholesky's method: `None` unless the matrix is
/// symmetric and positive definite, which for the negated curvatures means the quadratic
/// has a top and not a saddle.
fn solve(matrix: &[[f64; 6]; 6], right: [f64; 6]) -> Option<[f64; 6]> {
    let get = |m: &[[f64; 6]; 6], r: usize, c: usize| {
        m.get(r).and_then(|row| row.get(c)).copied().unwrap_or(0.0)
    };
    let mut lower = [[0.0; 6]; 6];
    for i in 0..6 {
        for j in 0..=i {
            let sum: f64 = (0..j).map(|k| get(&lower, i, k) * get(&lower, j, k)).sum();
            if i == j {
                let left = get(matrix, i, i) - sum;
                if left <= 0.0 || !left.is_finite() {
                    return None;
                }
                set(&mut lower, i, i, left.sqrt());
            } else {
                let below = (get(matrix, i, j) - sum) / get(&lower, j, j);
                set(&mut lower, i, j, below);
            }
        }
    }
    // Forward through the lower triangle, then back through its transpose.
    let mut y = [0.0; 6];
    for i in 0..6 {
        let sum: f64 = (0..i)
            .map(|k| get(&lower, i, k) * y.get(k).copied().unwrap_or(0.0))
            .sum();
        let r = right.get(i).copied().unwrap_or(0.0);
        if let Some(cell) = y.get_mut(i) {
            *cell = (r - sum) / get(&lower, i, i);
        }
    }
    let mut x = [0.0; 6];
    for i in (0..6).rev() {
        let sum: f64 = (i + 1..6)
            .map(|k| get(&lower, k, i) * x.get(k).copied().unwrap_or(0.0))
            .sum();
        let yi = y.get(i).copied().unwrap_or(0.0);
        if let Some(cell) = x.get_mut(i) {
            *cell = (yi - sum) / get(&lower, i, i);
        }
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quadratic_ridge_is_climbed_in_one_step() {
        // Narrow across the line where the first and fourth numbers are equal, gentle along
        // it, its top at 3 on both.
        let mut score = |at: &[f64; 6]| {
            let across = at[0] - at[3];
            let along = at[0] + at[3] - 6.0;
            let rest: f64 = [at[1], at[2], at[4], at[5]].iter().map(|v| v * v).sum();
            Some(-(50.0 * across * across + 0.1 * along * along) - rest)
        };
        let value = score(&[0.0; 6]).expect("a number");
        let (at, reached, asked) = polish(&mut score, [0.0; 6], value, 4.0).expect("not given up");
        assert!(
            (at[0] - 3.0).abs() < 1e-6 && (at[3] - 3.0).abs() < 1e-6,
            "{at:?}"
        );
        assert!(reached > value);
        assert!(asked <= 2 * 28, "{asked}");
    }

    #[test]
    fn a_saddle_or_a_far_top_is_not_stepped_to() {
        let mut saddle = |at: &[f64; 6]| Some(at[0] * at[0] - at[1] * at[1]);
        let (at, _, _) = polish(&mut saddle, [0.5; 6], 0.0, 2.0).expect("not given up");
        assert_eq!(at, [0.5; 6]);
        let mut far = |at: &[f64; 6]| {
            Some(-(at[0] - 50.0).powi(2) - at[1..].iter().map(|v| v * v).sum::<f64>())
        };
        let start = far(&[0.0; 6]).expect("a number");
        let (at, _, _) = polish(&mut far, [0.0; 6], start, 2.0).expect("not given up");
        assert_eq!(
            at, [0.0; 6],
            "fifty millimetres is beyond the quadratic's trust"
        );
    }

    #[test]
    fn a_polish_given_up_stops() {
        let mut score = |_: &[f64; 6]| None;
        assert!(polish(&mut score, [0.0; 6], 0.0, 2.0).is_none());
    }
}
