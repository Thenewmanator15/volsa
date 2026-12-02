// Copies the average of a still view's lit pictures into the picture that is shown. The
// average is kept in 16-bit floats, with room for the sums; the picture shown has 8 bits,
// and takes each pixel as it stands, the two being the same size.

@group(0) @binding(0) var averaged: texture_2d<f32>;

// One triangle that covers the whole picture.
@vertex
fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let across = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(across.x * 2.0 - 1.0, 1.0 - across.y * 2.0, 0.0, 1.0);
}

@fragment
fn fragment(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(averaged, vec2<i32>(at.xy), 0);
}
