//! Watching a graphics device for a loss, on devices destroyed to make them so.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use egui_wgpu::wgpu;

use super::*;
use crate::gpu::Gpu;
use crate::slice_pipeline::RenderError;

/// A device with no window, or `None` with a printed notice on a machine with no adapter or
/// when [`crate::testing::NO_GPU_TESTS`] is set.
fn started() -> Option<Gpu> {
    if crate::testing::no_gpu_tests() {
        return None;
    }
    match Gpu::start() {
        Ok(gpu) => Some(gpu),
        Err(RenderError::NoAdapter) => {
            eprintln!("skipped: no graphics adapter here, not even a software one");
            None
        }
        Err(other) => panic!("{other}"),
    }
}

/// A watch on the device, and how many times it has woken what waits on it.
fn watched(gpu: &Gpu) -> (DeviceWatch, Arc<AtomicU32>) {
    let woken = Arc::new(AtomicU32::new(0));
    let count = Arc::clone(&woken);
    let wake = move || {
        count.fetch_add(1, Ordering::SeqCst);
    };
    (DeviceWatch::on(&gpu.device, wake), woken)
}

/// Ask the device for a buffer that is to be used for nothing, which it refuses.
fn refused_a_buffer(gpu: &Gpu) {
    let _ = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("made-up"),
        size: 16,
        usage: wgpu::BufferUsages::empty(),
        mapped_at_creation: false,
    });
}

#[test]
fn work_that_panics_is_held_and_work_that_does_not_gives_what_it_made() {
    assert_eq!(held(|| 7), Some(7));
    let panicked: Option<u32> = held(|| panic!("made-up trouble"));
    assert_eq!(panicked, None);
}

#[test]
fn a_watch_hears_that_its_device_is_lost_and_wakes_what_waits_on_it_once() {
    let Some(gpu) = started() else { return };
    let (watch, woken) = watched(&gpu);
    assert!(!watch.is_lost());
    assert_eq!(woken.load(Ordering::SeqCst), 0);
    gpu.lose();
    assert!(watch.is_lost());
    assert_eq!(woken.load(Ordering::SeqCst), 1);
    gpu.lose();
    assert_eq!(woken.load(Ordering::SeqCst), 1, "once");
}

#[test]
fn an_error_from_a_device_that_answers_stops_the_program_where_it_happens() {
    let Some(gpu) = started() else { return };
    let (watch, woken) = watched(&gpu);
    let stopped = catch_unwind(AssertUnwindSafe(|| refused_a_buffer(&gpu)));
    let why = stopped.expect_err("the program was to stop at the refusal");
    let said = why.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(said.starts_with("wgpu error: "), "{said}");
    assert!(said.contains("usage"), "{said}");
    // It was a mistake of the program's, not a loss of the device's.
    assert!(!watch.is_lost());
    assert_eq!(woken.load(Ordering::SeqCst), 0);
}

#[test]
fn the_errors_that_follow_a_loss_are_dropped_without_a_sound() {
    let Some(gpu) = started() else { return };
    let (watch, _) = watched(&gpu);
    gpu.lose();
    refused_a_buffer(&gpu);
    refused_a_buffer(&gpu);
    assert!(watch.is_lost());
}

/// Shows SF-01.
#[test]
fn a_watch_for_room_says_nothing_ran_out_when_nothing_did() {
    let Some(gpu) = started() else { return };
    let room = RoomWatch::on(&gpu.device);
    let made = crate::volume_texture::texture(
        &gpu.device,
        "made-up",
        [4, 4, 4],
        wgpu::TextureFormat::R16Float,
    );
    assert!(!room.ran_out());
    made.destroy();
}

/// Shows SF-01.
#[test]
fn a_mistake_made_with_room_to_spare_still_stops_the_program_where_the_watch_ends() {
    let Some(gpu) = started() else { return };
    let stopped = catch_unwind(AssertUnwindSafe(|| {
        let room = RoomWatch::on(&gpu.device);
        refused_a_buffer(&gpu);
        room.ran_out()
    }));
    let why = stopped.expect_err("the program was to stop at the watch's end");
    let said = why.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(said.starts_with("wgpu error: "), "{said}");
    assert!(said.contains("usage"), "{said}");
    // And the watch is over: the next mistake is met as any other is.
    let (_, woken) = watched(&gpu);
    let again = catch_unwind(AssertUnwindSafe(|| refused_a_buffer(&gpu)));
    assert!(again.is_err());
    assert_eq!(woken.load(Ordering::SeqCst), 0);
}

/// Shows SF-01.
#[test]
fn on_a_lost_device_a_watch_for_room_says_nothing_was_made_and_stops_nothing() {
    let Some(gpu) = started() else { return };
    let (watch, _) = watched(&gpu);
    gpu.lose();
    let room = RoomWatch::on(&gpu.device);
    // A lost device makes nothing and says nothing of that; it objects to what is then asked
    // of what it did not make.
    let unmade = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("made-up"),
        size: 16,
        usage: wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&unmade, 0, &[0; 16]);
    assert!(room.ran_out(), "what was asked of it was not done");
    assert!(watch.is_lost());
}
