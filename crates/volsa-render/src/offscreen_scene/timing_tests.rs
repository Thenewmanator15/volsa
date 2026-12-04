//! A picture timed on a device with no window: by the device's own stamps where it has them,
//! and by the clock, and in neither case by waiting for it.

use std::time::Duration;

use egui_wgpu::wgpu;

use super::*;
use crate::camera::NamedView;
use crate::scene::Look;
use crate::testing::{SIDE, ball, headless_scene, scene_of};
use crate::timing::CardTimer;

/// Draw the ball into a small picture as a piece of work for `timer`, and hand it over.
/// Whether it is being timed.
fn timed_picture(gpu: &mut HeadlessScene, timer: &mut CardTimer) -> bool {
    let (device, queue) = gpu.device();
    let scene = scene_of(&ball(), NamedView::Anterior, Look::Vr);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("volsa timed picture"),
        size: wgpu::Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: crate::gpu::TARGET,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    gpu.pipeline.set_params(&queue, &scene, [SIDE as f32; 2]);
    let mut work = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = work.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("volsa timed picture"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: timer.pass_stamps(),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        gpu.pipeline.draw(&mut pass);
    }
    timer.submit(&device, &queue, work)
}

/// Ask `timer` for its time until it gives one or gives up, letting the device finish its
/// work between askings: the asking itself never waits.
fn time_from(gpu: &HeadlessScene, timer: &mut CardTimer) -> Option<Duration> {
    let (device, _) = gpu.device();
    for _ in 0..1000 {
        if !timer.is_waiting() {
            return None;
        }
        if let Some(took) = timer.took(&device) {
            return Some(took);
        }
        gpu.settle();
    }
    panic!("the time never came");
}

/// Shows NW-06.
#[test]
fn a_picture_is_timed_without_waiting_for_it_by_the_devices_stamps_or_by_the_clock() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    gpu.upload(&ball()).expect("uploads");
    let (device, queue) = gpu.device();
    let stamped = CardTimer::new(&device, &queue);
    let by_stamps = stamped.pass_stamps().is_some();
    for mut timer in [stamped, CardTimer::by_the_clock()] {
        assert!(!timer.is_waiting());
        assert_eq!(timer.took(&device), None, "nothing is being timed");
        gpu.settle();
        assert!(timed_picture(&mut gpu, &mut timer), "idle: timed");
        assert!(timer.is_waiting());
        assert!(
            timer.pass_stamps().is_none(),
            "one piece of work is timed at a time"
        );
        assert!(
            !timed_picture(&mut gpu, &mut timer),
            "a second is handed over and not timed"
        );
        let took = time_from(&gpu, &mut timer).expect("a time");
        assert!(took < Duration::from_secs(60), "{took:?}");
        assert!(!timer.is_waiting(), "the time is given once");
        assert_eq!(timer.took(&device), None);
        // And again: the stamps are let go for the next pass.
        assert!(timed_picture(&mut gpu, &mut timer));
        assert!(time_from(&gpu, &mut timer).is_some());
    }
    if !by_stamps {
        eprintln!("this device does not stamp its passes: timed by the clock alone");
    }
}

/// Shows NW-06.
#[test]
fn a_lost_device_is_not_waited_for_and_gives_no_time() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    gpu.upload(&ball()).expect("uploads");
    let (device, queue) = gpu.device();
    let mut timer = CardTimer::new(&device, &queue);
    gpu.settle();
    assert!(timed_picture(&mut gpu, &mut timer));
    gpu.gpu.lose();
    // Asked a few times, it either gave its time before it was lost or gives none.
    for _ in 0..3 {
        let _ = timer.took(&device);
    }
    assert!(
        !timer.is_waiting(),
        "nothing is left waiting on a lost device"
    );
}
