//! Graphics devices for this crate's tests, and the way to leave out the tests that draw on
//! them.

/// The variable `cargo xtask check --no-gpu-tests` sets for the test programs, as
/// `volsa-render`'s tests also read it. With it set, every test that would start a graphics
/// device skips its work, saying so: the Windows job of CI sets it, as its only device there
/// is slow software graphics and the Linux job runs those tests.
const NO_GPU_TESTS: &str = "VOLSA_NO_GPU_TESTS";

/// Whether [`NO_GPU_TESTS`] is set, saying that the test skips its work when it is.
fn no_gpu_tests() -> bool {
    let set = std::env::var_os(NO_GPU_TESTS).is_some_and(|value| !value.is_empty());
    if set {
        eprintln!("skipped: {NO_GPU_TESTS} is set, so nothing is drawn on a graphics device");
    }
    set
}

/// A graphics device with no window and its queue, as the window's are, or `None` with a
/// printed notice on a computer with no graphics adapter, not even a software one, or when
/// [`NO_GPU_TESTS`] is set. An adapter that will not start is not a reason to skip a test,
/// and stops it.
pub fn a_device() -> Option<(egui_wgpu::wgpu::Device, egui_wgpu::wgpu::Queue)> {
    if no_gpu_tests() {
        return None;
    }
    match volsa_render::HeadlessScene::new() {
        Ok(scene) => Some(scene.device()),
        Err(volsa_render::RenderError::NoAdapter) => {
            eprintln!("skipped: no graphics adapter here, not even a software one");
            None
        }
        Err(other) => panic!("{other}"),
    }
}

/// Lose a graphics device, as a test may: destroy it, and wait for what it was doing to end,
/// which is when a destroyed device says so. A real reset is never provoked.
pub fn lose(device: &egui_wgpu::wgpu::Device) {
    device.destroy();
    let _ = device.poll(egui_wgpu::wgpu::PollType::wait_indefinitely());
}

/// The graphics device as the window has it, made on the one adapter every device with no window
/// shares; `None` with a printed notice on a computer with no graphics adapter, not even a
/// software one, or when [`NO_GPU_TESTS`] is set. An adapter that will not start is not a
/// reason to skip a test, and stops it.
pub fn a_render_state() -> Option<egui_wgpu::RenderState> {
    if no_gpu_tests() {
        return None;
    }
    match volsa_render::render_state_without_a_window() {
        Ok(render) => Some(render),
        Err(volsa_render::RenderError::NoAdapter) => {
            eprintln!("skipped: no graphics adapter here, not even a software one");
            None
        }
        Err(other) => panic!("{other}"),
    }
}
