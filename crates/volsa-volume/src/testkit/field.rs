//! Noise for the made-up head: one value a voxel, and smooth fields that vary over some
//! millimetres, the same for the same seed every time.

/// Noise from -1 to 1 for one voxel, the same for the same seed and voxel every time.
pub(super) fn noise(seed: u64, index: u64) -> f32 {
    // SplitMix64, a well-mixed hash of the pair.
    let mut z = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(index)
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    #[expect(clippy::cast_possible_truncation, reason = "a share from -1 to 1")]
    let share = ((z >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0) as f32;
    share
}

/// A field from -1 to 1 that varies smoothly over about `scale` millimetres: noise at the
/// corners of a lattice `scale` apart, blended between them.
pub(super) fn smooth(seed: u64, [x, y, z]: [f64; 3], scale: f64) -> f32 {
    let [x, y, z] = [x, y, z].map(|v| v / scale);
    let [fx, fy, fz] = [x, y, z].map(f64::floor);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a lattice of a few hundred"
    )]
    let corner = |dx: f64, dy: f64, dz: f64| {
        let [across, down, through] = [fx + dx, fy + dy, fz + dz].map(|v| v as i64);
        let index = across
            .wrapping_mul(73_856_093)
            .wrapping_add(down.wrapping_mul(19_349_663))
            .wrapping_add(through.wrapping_mul(83_492_791));
        noise(seed, index.cast_unsigned())
    };
    #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
    let [tx, ty, tz] = [x - fx, y - fy, z - fz].map(|t| (t * t * (3.0 - 2.0 * t)) as f32);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let line = |dy, dz| mix(corner(0.0, dy, dz), corner(1.0, dy, dz), tx);
    let plane = |dz| mix(line(0.0, dz), line(1.0, dz), ty);
    mix(plane(0.0), plane(1.0), tz)
}
