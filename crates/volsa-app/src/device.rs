//! The graphics device the window asks for: the card's own limits for volumes, and 16-bit
//! normalised textures where it has them, so that a volume is held as stored and in as few
//! pieces as the card allows. With `VOLSA_ADAPTER=software` the window asks for the system's
//! software graphics instead, for checking Volsa as it runs where there is no usable card.

use std::sync::Arc;

use egui_wgpu::wgpu;

/// The variable that asks for the system's software graphics.
const ADAPTER: &str = "VOLSA_ADAPTER";

/// The variable wgpu reads to be told which backends to look on.
const BACKENDS: &str = "WGPU_BACKEND";

/// Set the window's graphics options to ask for what volumes need. On Windows and Linux,
/// where a card answers on Vulkan, the window looks on Vulkan alone, the backend it chose
/// among them all: looking on the others too loads every card's DirectX or OpenGL driver, on
/// Windows about 85 MB with two cards, for devices that are never chosen (see
/// [`volsa_render::has_a_vulkan_card`]). `WGPU_BACKEND`, when set, has the last word.
pub(crate) fn ask_for_what_volumes_need(options: &mut egui_wgpu::WgpuConfiguration) {
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        setup.device_descriptor = Arc::new(descriptor);
        let software = std::env::var(ADAPTER).is_ok_and(|asked| asked == "software");
        let chosen = std::env::var_os(BACKENDS).is_some();
        let near = cfg!(any(windows, target_os = "linux"));
        if near && !software && !chosen && volsa_render::has_a_vulkan_card() {
            setup.instance_descriptor.backends = wgpu::Backends::VULKAN;
        }
        if software {
            setup.native_adapter_selector = Some(Arc::new(|adapters, _| {
                let software = |adapter: &&wgpu::Adapter| {
                    adapter.get_info().device_type == wgpu::DeviceType::Cpu
                };
                let found = adapters.iter().find(software).cloned();
                found.ok_or_else(|| "no software graphics adapter".to_owned())
            }));
        }
    }
}

/// What is asked of a device on `adapter`: what egui asks for, with the card's own limits
/// for volumes, what [`features`] names of what it offers, and memory set aside as
/// [`memory_hints`] says.
fn descriptor(adapter: &wgpu::Adapter) -> wgpu::DeviceDescriptor<'static> {
    let base = if adapter.get_info().backend == wgpu::Backend::Gl {
        wgpu::Limits::downlevel_webgl2_defaults()
    } else {
        wgpu::Limits::default()
    };
    wgpu::DeviceDescriptor {
        label: Some("egui wgpu device"),
        required_limits: limits(&base, &adapter.limits()),
        required_features: adapter.features() & features(adapter.get_info().device_type),
        memory_hints: memory_hints(adapter.get_info().device_type),
        ..Default::default()
    }
}

/// What the window's device on an adapter of `kind` is asked for, where the adapter offers it:
/// 16-bit normalised textures, so that a volume is held as stored, and on a graphics card the
/// stamps of the time at the start and end of a pass, by which the 3D picture is timed with
/// nothing waiting for the card. With the system's software graphics the window asks for no
/// more than it did in 0.8.0, and a picture there is timed by the clock.
pub(crate) fn features(kind: wgpu::DeviceType) -> wgpu::Features {
    if kind == wgpu::DeviceType::Cpu {
        wgpu::Features::TEXTURE_FORMAT_16BIT_NORM
    } else {
        volsa_render::wanted_features()
    }
}

/// How the window's device on an adapter of `kind` is asked to set its memory aside: in small
/// blocks on a graphics card, as every device with no window is; with the system's software
/// graphics, as wgpu does by default, as in 0.7.0. Small blocks there set aside about 200 MiB
/// less, but one run in 31 of the made-up study with them stayed busy and never drew, and none
/// in 31 with wgpu's own way did; until that is understood the window keeps wgpu's own way
/// there (risk R-LS-05).
pub(crate) fn memory_hints(kind: wgpu::DeviceType) -> wgpu::MemoryHints {
    if kind == wgpu::DeviceType::Cpu {
        wgpu::MemoryHints::Performance
    } else {
        volsa_render::memory_hints()
    }
}

/// egui's limits (`base`, with its 8,192 for pictures, for a depth buffer at 4K and more),
/// with the card's own longest side of a 3D texture and largest buffer.
pub(crate) fn limits(base: &wgpu::Limits, card: &wgpu::Limits) -> wgpu::Limits {
    wgpu::Limits {
        max_texture_dimension_2d: 8192,
        max_texture_dimension_3d: card.max_texture_dimension_3d,
        max_buffer_size: card.max_buffer_size,
        ..base.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows LS-08.
    #[test]
    fn the_window_sets_memory_aside_in_small_blocks_on_a_card_and_as_wgpu_does_on_software_graphics()
     {
        let small = |kind| matches!(memory_hints(kind), wgpu::MemoryHints::MemoryUsage);
        for card in [
            wgpu::DeviceType::DiscreteGpu,
            wgpu::DeviceType::IntegratedGpu,
            wgpu::DeviceType::VirtualGpu,
            wgpu::DeviceType::Other,
        ] {
            assert!(small(card), "{card:?}");
        }
        assert!(
            matches!(
                memory_hints(wgpu::DeviceType::Cpu),
                wgpu::MemoryHints::Performance
            ),
            "software graphics keep wgpu's own way, as in 0.7.0"
        );
    }

    /// Shows NW-06.
    #[test]
    fn a_card_is_asked_for_stamps_to_time_its_pictures_by_and_software_graphics_are_not() {
        let stamps = wgpu::Features::TIMESTAMP_QUERY;
        let as_stored = wgpu::Features::TEXTURE_FORMAT_16BIT_NORM;
        for card in [
            wgpu::DeviceType::DiscreteGpu,
            wgpu::DeviceType::IntegratedGpu,
            wgpu::DeviceType::VirtualGpu,
            wgpu::DeviceType::Other,
        ] {
            assert_eq!(features(card), stamps | as_stored, "{card:?}");
        }
        assert_eq!(features(wgpu::DeviceType::Cpu), as_stored, "as in 0.8.0");
    }

    /// Shows LS-08.
    #[test]
    fn the_cards_own_longest_side_and_largest_buffer_are_asked_for() {
        let card = wgpu::Limits {
            max_texture_dimension_3d: 16384,
            max_buffer_size: 1 << 34,
            ..wgpu::Limits::default()
        };
        let asked = limits(&wgpu::Limits::default(), &card);
        assert_eq!(asked.max_texture_dimension_3d, 16384);
        assert_eq!(asked.max_buffer_size, 1 << 34);
        assert_eq!(asked.max_texture_dimension_2d, 8192, "as egui asks");
        let default = wgpu::Limits::default();
        assert_eq!(
            asked.max_bind_groups, default.max_bind_groups,
            "the rest as egui's"
        );
    }
}
