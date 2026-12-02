//! How long the lit Surface look takes beside the even one, on a made-up body as large as a
//! CT of the chest and belly: 512 x 512 voxels in 600 slices, in a picture of 1280 x 800.
//!
//! Each picture is handed to the device as a window hands one over, with nothing read back.
//! Two times are taken of each: what the thread that hands it over spends doing so, which is
//! all a window's own thread gives to a picture, and how long it is until the device has
//! drawn it.

use std::hint::black_box;
use std::time::{Duration, Instant};

use criterion::Criterion;
use volsa_core::{Affine, Point, Volume, WindowLevel};
use volsa_render::{Camera, HeadlessScene, Light, Lit, Look, NamedView, SceneParams};

use super::PICTURE;

/// The value of air, of the body's soft tissue and of its bone, as a CT has them.
const AIR: f32 = -1000.0;
const TISSUE: f32 = 60.0;
const BONE: f32 = 800.0;
/// The distance between voxels each way, in millimetres.
const MM: f64 = 0.7;

/// A made-up body from the hips to the head: a trunk, a head on it, an arm at each side
/// and a spine down the back. The arms stand clear of the trunk, so that each throws a
/// shadow on it from one side or the other, and the neck is a hollow between the two.
fn made_up_body(side: u16, slices: u16) -> Volume {
    let middle = |count: u16| (f64::from(count) - 1.0) / 2.0;
    let from = [-MM * middle(side), -MM * middle(side), -MM * middle(slices)];
    let to_patient = Affine::from_columns([MM, 0.0, 0.0], [0.0, MM, 0.0], [0.0, 0.0, MM], from);
    let mut values = Vec::with_capacity(usize::from(side).pow(2) * usize::from(slices));
    for slice in 0..slices {
        for row in 0..side {
            for col in 0..side {
                let voxel = Point::new(f64::from(col), f64::from(row), f64::from(slice));
                values.push(value_at(to_patient.apply(voxel)));
            }
        }
    }
    let dims = [u32::from(side), u32::from(side), u32::from(slices)];
    Volume::new(dims, values, to_patient).expect("the values fill the volume")
}

/// What the made-up body holds at a point of the patient.
fn value_at(at: Point<volsa_core::Patient>) -> f32 {
    let within = |[x, y, z]: [f64; 3], [a, b, c]: [f64; 3]| {
        ((at.x - x) / a).powi(2) + ((at.y - y) / b).powi(2) + ((at.z - z) / c).powi(2) <= 1.0
    };
    let trunk = within([0.0, 0.0, -50.0], [105.0, 75.0, 150.0]);
    let head = within([0.0, 0.0, 145.0], [55.0, 62.0, 60.0]);
    let arm = (at.x.abs() - 142.0).hypot(at.y + 10.0) <= 28.0 && (-190.0..=70.0).contains(&at.z);
    let spine = at.x.hypot(at.y - 45.0) <= 16.0 && at.z <= 100.0;
    if spine && (trunk || head) {
        BONE
    } else if trunk || head || arm {
        TISSUE
    } else {
        AIR
    }
}

/// How finely a picture is drawn, as a share of full, and the size of its picture.
type Drawn = (f32, [u32; 2]);

/// The sizes a picture is drawn at: whole, and at three quarters and a half of that each
/// way, each with the share it is of the whole.
const WHOLE: Drawn = (1.0, PICTURE);
const THREE_QUARTERS: Drawn = (0.75, [960, 600]);
const HALF: Drawn = (0.5, [640, 400]);

/// The cases measured: each a name, the light, and how finely it is drawn with the size of
/// its picture.
fn cases() -> Vec<(&'static str, Light, Drawn)> {
    let lit = |rough| Light::Lit(Lit { picture: 0, rough });
    vec![
        ("even, in full", Light::Even, WHOLE),
        ("lit, one picture of a still view", lit(false), WHOLE),
        ("lit, moving, rough shadows", lit(true), WHOLE),
        (
            "even, moving at three quarters",
            Light::Even,
            THREE_QUARTERS,
        ),
        (
            "lit, one picture of a still view at three quarters",
            lit(false),
            THREE_QUARTERS,
        ),
        (
            "lit, moving at three quarters, rough shadows",
            lit(true),
            THREE_QUARTERS,
        ),
        ("even, moving at a half", Light::Even, HALF),
        (
            "lit, one picture of a still view at a half",
            lit(false),
            HALF,
        ),
        ("lit, moving at a half, rough shadows", lit(true), HALF),
    ]
}

/// Time only what `timed` does, `iterations` times over, letting the device finish what it
/// was handed between one and the next without counting that.
fn timing(
    gpu: &mut HeadlessScene,
    iterations: u64,
    mut timed: impl FnMut(&mut HeadlessScene),
) -> Duration {
    let mut spent = Duration::ZERO;
    for _ in 0..iterations {
        let began = Instant::now();
        timed(gpu);
        spent += began.elapsed();
        gpu.settle();
    }
    spent
}

pub fn draw_lit(c: &mut Criterion) {
    let Ok(mut gpu) = HeadlessScene::new() else {
        eprintln!("skipped: no graphics adapter here, not even a software one");
        return;
    };
    let volume = made_up_body(512, 600);
    let halved = gpu.upload(&volume).expect("uploads");
    eprintln!("on {}, halved {halved} times", gpu.device_name());
    let viewport = PICTURE.map(|side| side as f32);
    // Turned a little, so that one arm's shadow falls across the trunk.
    let camera = Camera::fitted(NamedView::Anterior, &volume.corners(), viewport);
    let camera = camera.orbited([60.0, 30.0]);
    for (name, light, (share, size)) in cases() {
        let scene = SceneParams {
            // A smaller picture of the same scene: the camera sees further to the pixel.
            camera: camera.zoomed_about(share, [0.0, 0.0]),
            window: WindowLevel::new(100.0, 800.0),
            look: Look::Surface,
            cuts: Vec::new(),
            slice: None,
            quality: share,
            skip_empty: true,
            light,
        };
        c.bench_function(&format!("512 x 512 x 600, {name}, handed over"), |b| {
            b.iter_custom(|iterations| {
                timing(&mut gpu, iterations, |gpu| gpu.hand_over(&scene, size))
            });
        });
        c.bench_function(&format!("512 x 512 x 600, {name}, drawn"), |b| {
            b.iter(|| {
                gpu.hand_over(black_box(&scene), size);
                gpu.settle();
            });
        });
    }
}
