//! More made-up pairs: stacks of slices in other planes, thin slabs of one sitting, and air
//! full of ghosts. Every number is made up.

use volsa_core::Volume;

use super::Rigid;
use super::cases::{Case, case, head_at, moved, on_plain};
use crate::testkit::{Head, centred};

/// A stack of slices `thick` millimetres apart along `axis` (0 sagittal, 1 coronal, 2 axial),
/// `apart` millimetres across within them, over the plain grid's field.
pub(super) fn stack(apart: f64, axis: usize, thick: f64) -> ([u32; 3], [f64; 3]) {
    let spacing: [f64; 3] = std::array::from_fn(|i| if i == axis { thick } else { apart });
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred"
    )]
    let dims = [256.0, 256.0, 200.0]
        .into_iter()
        .zip(spacing)
        .map(|(mm, step)| (mm / step).round() as u32);
    let dims: [u32; 3] = dims.collect::<Vec<_>>().try_into().expect("three");
    (dims, spacing)
}

/// The head placed by `placed` on a stack.
pub(super) fn on_stack(head: &Head, (dims, spacing): ([u32; 3], [f64; 3])) -> Volume {
    head.volume(dims, centred(dims, spacing)).expect("a volume")
}

/// A block of `apart` mm cubes against an axial stack of slices 6.5 mm apart, turned and moved.
pub(super) fn thick_axial(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 1, apart), apart);
    let second = on_stack(&head_at(moved(), 2, apart), stack(apart, 2, 6.5));
    case("cubes against 6.5 mm axial", first, second, Some(moved()))
}

/// A sagittal stack of slices 5 mm apart against an axial one, turned and moved.
pub(super) fn sagittal_axial(apart: f64) -> Case {
    let first = on_stack(&head_at(Rigid::NONE, 1, apart), stack(apart, 0, 5.0));
    let second = on_stack(&head_at(moved(), 2, apart), stack(apart, 2, 5.0));
    case(
        "5 mm sagittal against 5 mm axial",
        first,
        second,
        Some(moved()),
    )
}

/// As `turned`, the second's air full of ghosts of the head, a third as bright as it, and
/// of noise three times that of the first's: air that differs from scan to scan.
pub(super) fn ghosts(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 1, apart), apart);
    let second = Head {
        ghosts: 0.33,
        noise: head_at(moved(), 2, apart).noise * 3.0,
        ..head_at(moved(), 2, apart)
    };
    case(
        "ghosts in the air",
        first,
        on_plain(&second, apart),
        Some(moved()),
    )
}

/// A thin slab of the head, 150 x 200 x 64 mm in voxels of 0.4 x 0.4 x 1 at full size, against
/// the whole head of the same sitting: nothing moved between them.
pub(super) fn thin_slab(apart: f64) -> Case {
    let spacing = [0.4 * apart, 0.4 * apart, apart];
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred voxels"
    )]
    let dims = [150.0, 200.0, 64.0]
        .into_iter()
        .zip(spacing)
        .map(|(mm, apart)| (mm / apart).round() as u32);
    let dims: [u32; 3] = dims.collect::<Vec<_>>().try_into().expect("three");
    let low = centred(dims, spacing);
    let [x, y, z] = low.columns();
    let [ox, oy, oz] = low.origin();
    let grid = volsa_core::Affine::from_columns(x, y, z, [ox, oy, oz + 10.0]);
    let first = head_at(Rigid::NONE, 15, apart)
        .volume(dims, grid)
        .expect("a volume");
    let second = on_plain(&head_at(Rigid::NONE, 16, apart), apart);
    case("thin slab, same sitting", first, second, Some(Rigid::NONE))
}

/// As [`thin_slab`], the head much noisier, so that the two are little alike even lined up.
pub(super) fn noisy_thin_slab(apart: f64) -> Case {
    let Case { first, .. } = thin_slab(apart);
    #[expect(clippy::cast_possible_truncation, reason = "a few hundred")]
    let noisy = Head {
        noise: (500.0 / apart.powf(1.5)) as f32,
        ..head_at(Rigid::NONE, 16, apart)
    };
    case(
        "thin slab, noisy head",
        first,
        on_plain(&noisy, apart),
        Some(Rigid::NONE),
    )
}

/// As [`thin_slab`], the whole head first and the slab second.
pub(super) fn thin_slab_second(apart: f64) -> Case {
    let Case { first, second, .. } = thin_slab(apart);
    case(
        "whole head, then a thin slab",
        second,
        first,
        Some(Rigid::NONE),
    )
}
