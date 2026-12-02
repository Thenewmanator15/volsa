// The colour table: 256 colours to a row and a row to each map, from the colour for the dark
// end of the window to the one for the light end. Whatever shader colours a value reads it
// through `coloured`, so that every picture of a scan is coloured the same way. `GROUP` is
// replaced by the number of the group the shader binds the table as.

@group(GROUP) @binding(0) var colours: texture_2d<f32>;

// The colour of a share of the window, from 0 at its dark end to 1 at its light end. `how.x` is
// the map's row and `how.y` is 1 when the map is read backwards. Row 0 is grey: the share
// itself, written as a slice has always been drawn, to the last bit. Any other row is read
// between its two nearest entries.
fn coloured(share: f32, how: vec4<f32>) -> vec3<f32> {
    let grey = select(share, 1.0 - share, how.y > 0.5);
    if how.x < 0.5 {
        return vec3<f32>(grey);
    }
    let last = i32(textureDimensions(colours).x) - 1;
    let along = grey * f32(last);
    let below = clamp(i32(floor(along)), 0, last);
    let above = min(below + 1, last);
    let row = i32(how.x + 0.5);
    let low = textureLoad(colours, vec2<i32>(below, row), 0).rgb;
    let high = textureLoad(colours, vec2<i32>(above, row), 0).rgb;
    return mix(low, high, clamp(along - f32(below), 0.0, 1.0));
}
