// Draws a colour bar: one map of the colour table laid along the bar, the colour of the low
// end of the window at the left and of the high end at the right, read through `coloured` as
// the pictures read it (colours.wgsl, which is put before this file).

struct Bar {
    // The row of the colour table shown, and 1 when it is read backwards.
    how: vec4<f32>,
}

@group(0) @binding(0) var<uniform> bar: Bar;

struct Corner {
    @builtin(position) position: vec4<f32>,
    // 0 to 1 across the bar, y downwards.
    @location(0) across: vec2<f32>,
}

// One triangle that covers the whole bar.
@vertex
fn vertex(@builtin(vertex_index) index: u32) -> Corner {
    let across = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var corner: Corner;
    corner.position = vec4<f32>(across.x * 2.0 - 1.0, 1.0 - across.y * 2.0, 0.0, 1.0);
    corner.across = across;
    return corner;
}

@fragment
fn fragment(corner: Corner) -> @location(0) vec4<f32> {
    return vec4<f32>(coloured(clamp(corner.across.x, 0.0, 1.0), bar.how), 1.0);
}
