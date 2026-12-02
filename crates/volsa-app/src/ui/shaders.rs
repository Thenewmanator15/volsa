//! The shaders the slices, the planes and the colour bars draw with, and the colour table they
//! all read, each made once for the window's device and shared by every viewport and every
//! plane panel, however many there are.

use egui_wgpu::RenderState;
use volsa_render::{ColourBarShader, ColourTable, PlaneShader, SliceShader};

/// The colour table on `render`'s device, put there the first time it is asked for.
pub(super) fn colours(render: &RenderState) -> ColourTable {
    shared(render, || ColourTable::new(&render.device, &render.queue))
}

/// The slice shader for `render`'s device, compiled the first time it is asked for.
pub(super) fn slice(render: &RenderState) -> SliceShader {
    let colours = colours(render);
    shared(render, || {
        SliceShader::new(&render.device, render.target_format, &colours)
    })
}

/// The plane shader for `render`'s device, compiled the first time it is asked for.
pub(super) fn plane(render: &RenderState) -> PlaneShader {
    let colours = colours(render);
    shared(render, || {
        PlaneShader::new(&render.device, render.target_format, &colours)
    })
}

/// The colour bar's shader for `render`'s device, compiled the first time it is asked for.
pub(super) fn bar(render: &RenderState) -> ColourBarShader {
    let colours = colours(render);
    shared(render, || {
        ColourBarShader::new(&render.device, render.target_format, &colours)
    })
}

/// The one `T` kept with the device's renderer, made by `make` if there is none yet.
fn shared<T: Clone + Send + Sync + 'static>(render: &RenderState, make: impl FnOnce() -> T) -> T {
    let mut renderer = render.renderer.write();
    let kept = &mut renderer.callback_resources;
    if let Some(found) = kept.get::<T>() {
        return found.clone();
    }
    let new = make();
    kept.insert(new.clone());
    new
}
