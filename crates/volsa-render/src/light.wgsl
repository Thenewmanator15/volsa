// The surface look lit from the side: a light fixed to the camera, up, to the left and
// towards the viewer, with a weaker even light so that nothing is black. Joined to
// volume.wgsl, whose `scene`, textures and functions it uses. `fragment_lit` at the end
// draws a lit picture; `fragment` in volume.wgsl, which draws every other, is left word
// for word as it was before there was a choice of light, so that even light is the same
// picture to the pixel.

// How bright the even light is, which falls on everything alike, and how bright the light
// from the side is on a surface that faces it squarely. Together a little over 1, so that
// the side towards the light is as bright as the whole picture is in even light.
const EVEN_LIGHT: f32 = 0.34;
const SIDE_LIGHT: f32 = 0.84;
// How bright the highlight is where a surface mirrors the light to the eye, and how
// quickly it falls away to either side: the higher, the smaller the highlight.
const GLINT: f32 = 0.12;
const GLINT_TIGHT: f32 = 24.0;
// How far a lit surface is drawn in one pale tone, as a cast of it would be, and not in the
// grey the window makes of its own values: 0 is the scan's greys, 1 the one tone. A surface
// that is dark in the scan (skin, in many kinds of scan) would otherwise stay dark however it
// is lit, and the light is there to show shape.
const ONE_TONE: f32 = 0.8;

// The tone of tissue of a texture value in the side light, 0 to 1.
fn toned(value: f32) -> f32 {
    return mix(windowed(value), 1.0, ONE_TONE);
}

// How far each picture of a still view moves its lines on from the picture before, as a
// share of a step: far enough that no two pictures of the 48 fall together.
const MOVED_ON: f32 = 0.61803399;

// Where in its first step a line starts in this picture of a still view, given where it
// starts in the first. The first picture is left as it is.
fn moved_on(first: f32) -> f32 {
    return fract(first + scene.mirror.w * MOVED_ON);
}

// How brightly the light from the side falls on a surface. `into` is the way the values
// rise fastest there, of length 1: into the tissue, straight away from the way the surface
// faces.
fn side_light(into: vec3<f32>) -> f32 {
    let facing = max(dot(-into, scene.light.xyz), 0.0);
    // Only a surface the light reaches can mirror it.
    let mirrored = pow(max(dot(-into, scene.mirror.xyz), 0.0), GLINT_TIGHT) * min(8.0 * facing, 1.0);
    return SIDE_LIGHT * facing + GLINT * mirrored;
}

// The grey of a pixel in the side light. `even` and `side` are what the even light and the
// light from the side would each show of it at full strength.
fn lit_from_the_side(even: f32, side: f32) -> f32 {
    return min(EVEN_LIGHT * even + side, 1.0);
}

// How much of the light must be stopped along a line of sight for the place where that
// happens to be the place the pixel shows.
const HALF_STOPPED: f32 = 0.5;
// How far off the surface a line towards the light starts, in voxels along the way the
// surface faces, so that a surface does not shade itself: clear of the voxel or two over
// which its own values rise.
const LIFTED: f32 = 2.5;
// The least of the light that counts as any arriving: below it the line is given up.
const DARK: f32 = 0.02;
// How far each picture of a still view moves the light across its disc, and the lines that
// look for hollows about the way the surface faces: two amounts that fill a square evenly
// when taken together, however many pictures there are.
const SPREAD: vec2<f32> = vec2<f32>(0.75487767, 0.56984029);

// A point of the patient as a place in the texture.
fn in_texture(point: vec3<f32>) -> vec3<f32> {
    return turned_into_texture(point) + vec3<f32>(scene.to_u.w, scene.to_v.w, scene.to_w.w);
}

// How long a voxel is along a direction of length 1 in the patient, in millimetres.
fn voxel_along(direction: vec3<f32>) -> f32 {
    let voxels_a_mm = length(turned_into_texture(direction) / scene.voxel.xyz);
    return 1.0 / max(voxels_a_mm, 1.0e-6);
}

// Whether a point of the patient lies in what the cuts have removed. What is not drawn
// throws no shadow.
fn cut_away(point: vec3<f32>) -> bool {
    for (var c = 0; c < i32(scene.planes.x); c++) {
        if dot(scene.cuts[c].xyz, point) - scene.cuts[c].w > 0.0 {
            return true;
        }
    }
    return false;
}

// Two numbers from 0 to 1 for this pixel, different for each `which`: a fixed pattern over
// the pixels, moved on by a fixed amount for each `nth` in turn, so that the numbers of
// one pixel fill a square evenly as `nth` goes up.
fn spread(pixel: vec2<f32>, which: f32, nth: f32) -> vec2<f32> {
    let one = scattered(pixel + vec2<f32>(31.0, 59.0) * which);
    let other = scattered(pixel + vec2<f32>(113.0, 7.0) * which);
    return fract(vec2<f32>(one, other) + nth * SPREAD);
}

// How much of the light gets along a line through the volume, from 1, all of it, to 0. The
// line starts at `start` in the patient and goes `towards`, of length 1, in `steps` steps:
// the first `first` millimetres long and each `growth` times the one before, so that what
// is near is followed finely and what is far cheaply. Each step is read `part` of the way
// along it, so that lines with different parts between them read all of the line.
// Tissue stops the light as it does along a line of sight, and blocks with nothing in them
// are stepped over as there.
fn gets_along(
    start: vec3<f32>,
    towards: vec3<f32>,
    first: f32,
    growth: f32,
    steps: i32,
    part: f32,
) -> f32 {
    let begin = in_texture(start);
    let step = turned_into_texture(towards);
    let columns = between_faces(begin.x, step.x);
    let rows = between_faces(begin.y, step.y);
    let slices = between_faces(begin.z, step.z);
    // Where the line comes into the volume, if it starts outside, and where it leaves:
    // nothing before or beyond can stop the light.
    let enter = max(max(columns.x, rows.x), slices.x);
    let leave = min(min(columns.y, rows.y), slices.y);
    let skipping = scene.planes.z > 0.5;
    let block_start = begin * scene.grid.xyz;
    let block_step = step * scene.grid.xyz;
    var along = max(enter, 0.0);
    var stride = first;
    var left = 1.0;
    for (var i = 0; i < steps; i++) {
        var here = along + part * stride;
        if skipping && here < leave {
            here = past_the_empty(block_start, block_step, here, leave, 0.01 * first);
        }
        if here >= leave {
            break;
        }
        if !cut_away(start + here * towards) {
            let solid = solidity(value_at(begin + here * step));
            left *= exp(-scene.window.z * solid * stride);
            if left < DARK {
                return 0.0;
            }
        }
        along = here + (1.0 - part) * stride;
        stride *= growth;
    }
    return left;
}

// The way to the light from this pixel in this picture: towards a point of the light's
// disc, a different one each picture, which is what makes the edge of a shadow soft.
fn to_the_light(pixel: vec2<f32>) -> vec3<f32> {
    let across = normalize(cross(scene.light.xyz, scene.forward.xyz));
    let up = cross(scene.light.xyz, across);
    let spot = spread(pixel, 1.0, scene.mirror.w);
    let out = scene.shadow.w * sqrt(spot.x);
    let turn = 6.2831853 * spot.y;
    return normalize(scene.light.xyz + out * (cos(turn) * across + sin(turn) * up));
}

// How much of the light from the side arrives at the place a pixel shows, from 1, all of
// it, to 0, in the shadow of something. `place` is in the patient and `into` the way the
// values rise fastest there, of length 1.
fn arriving(place: vec3<f32>, into: vec3<f32>, pixel: vec2<f32>) -> f32 {
    let start = place - LIFTED * voxel_along(into) * into;
    let part = fract(scattered(pixel + vec2<f32>(7.0, 19.0)) + scene.mirror.w * MOVED_ON);
    return gets_along(
        start,
        to_the_light(pixel),
        scene.shadow.x,
        scene.shadow.y,
        i32(scene.shadow.z),
        part,
    );
}

// How much of the even light is left in the deepest hollow, as a share of what there is in
// the open.
const HOLLOW_DARKEST: f32 = 0.25;
// How much longer each step of a short line is than the one before. The same as
// HOLLOW_GROWTH in light.rs.
const HOLLOW_GROWTH: f32 = 1.6;

// How open the place a pixel shows is, from 1, with nothing near it, to 0, deep in a
// hollow. A few short lines are followed outward from it, spread about the way the
// surface faces, more of them near that way than far from it, and each a different way in
// each picture; what stops them is near enough to keep the even light out.
fn open_about(place: vec3<f32>, into: vec3<f32>, pixel: vec2<f32>) -> f32 {
    let start = place - LIFTED * voxel_along(into) * into;
    // Two directions across the way the surface faces.
    let along_x = abs(into.x) > 0.7;
    let aside = normalize(cross(into, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), along_x)));
    let other = cross(into, aside);
    let lines = i32(scene.hollow.y);
    let part = scattered(pixel + vec2<f32>(7.0, 19.0));
    var open = 0.0;
    for (var line = 0; line < lines; line++) {
        // Each line of each picture has a place of its own in the pattern.
        let nth = scene.mirror.w * scene.hollow.y + f32(line);
        let here = spread(pixel, 2.0, nth);
        let out = sqrt(here.x);
        let turn = 6.2831853 * here.y;
        let towards = out * (cos(turn) * aside + sin(turn) * other) - sqrt(1.0 - here.x) * into;
        open += gets_along(
            start,
            towards,
            scene.hollow.x,
            HOLLOW_GROWTH,
            i32(scene.hollow.z),
            fract(part + nth * MOVED_ON),
        );
    }
    return open / max(scene.hollow.y, 1.0);
}

// How much of the even light reaches a place that is this open.
fn in_a_hollow(open: f32) -> f32 {
    return mix(HOLLOW_DARKEST, 1.0, open);
}

// How far to either side of a point, in voxels, the values are read that a lit surface's
// facing is worked out from: twice as far as in even light. Lit from the side, the steps
// between one voxel and the next and the noise in a scan would otherwise show as fine
// lines, each step with a facing of its own.
const FACING_OVER: f32 = 2.0;

// Which way, in the patient, the values rise fastest about a point of the texture, and how
// fast, as `slope_at` gives it, taken over `FACING_OVER` voxels to either side.
fn wide_slope_at(at: vec3<f32>) -> vec3<f32> {
    let reach = FACING_OVER * scene.voxel.xyz;
    let u = vec3<f32>(reach.x, 0.0, 0.0);
    let v = vec3<f32>(0.0, reach.y, 0.0);
    let w = vec3<f32>(0.0, 0.0, reach.z);
    return (value_at(at + u) - value_at(at - u)) / (2.0 * reach.x) * scene.to_u.xyz
        + (value_at(at + v) - value_at(at - v)) / (2.0 * reach.y) * scene.to_v.xyz
        + (value_at(at + w) - value_at(at - w)) / (2.0 * reach.z) * scene.to_w.xyz;
}

// Draws the surface look lit from the side for one pixel. It follows the line of sight as
// `fragment` in volume.wgsl does, step for step: the same box, cuts, sheet, empty blocks and
// solidity. What differs is the light. The even light and the light from the side are
// gathered apart along the line; the place where half the light has been stopped is kept,
// with the way the surface faces there; and shadow and hollows are worked out once, at that
// place, and not at every step.
@fragment
fn fragment_lit(corner: Corner) -> @location(0) vec4<f32> {
    let black = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let pixel = corner.across * scene.view.xy;
    let on_plane = scene.top_left.xyz + pixel.x * scene.across.xyz + pixel.y * scene.along.xyz;
    let start = in_texture(on_plane);
    let step = turned_into_texture(scene.forward.xyz);
    let columns = between_faces(start.x, step.x);
    let rows = between_faces(start.y, step.y);
    let slices = between_faces(start.z, step.z);
    var enter = max(max(columns.x, rows.x), slices.x);
    var leave = min(min(columns.y, rows.y), slices.y);

    // The line starts where it comes out of the removed side of the last cut it crosses.
    var on_a_cut = false;
    for (var c = 0; c < i32(scene.planes.x); c++) {
        let cut = scene.cuts[c];
        let removed_by = dot(cut.xyz, on_plane) - cut.w;
        let leaning = dot(cut.xyz, scene.forward.xyz);
        if abs(leaning) < ALONGSIDE {
            if removed_by > 0.0 {
                return black;
            }
            continue;
        }
        let meets = -removed_by / leaning;
        if leaning > 0.0 {
            leave = min(leave, meets);
        } else if meets > enter {
            enter = meets;
            on_a_cut = true;
        }
    }
    if leave <= enter {
        return black;
    }
    if on_a_cut {
        // A cut through tissue shows the scan on its face, as a 2D slice would: unlit, in no
        // shadow, and hiding what is behind it.
        let value = value_at(start + enter * step);
        if solidity(value) > 0.0 {
            let face = windowed(value);
            return vec4<f32>(face, face, face, 1.0);
        }
    }

    // The 2D slice is an opaque sheet: the line of sight ends on it.
    var on_the_sheet = false;
    var sheet_value = 0.0;
    let leaning = dot(scene.sheet.xyz, scene.forward.xyz);
    if scene.planes.y > 0.5 && abs(leaning) >= ALONGSIDE {
        let meets = -(dot(scene.sheet.xyz, on_plane) - scene.sheet.w) / leaning;
        if meets >= enter && meets <= leave {
            leave = meets;
            on_the_sheet = true;
            sheet_value = value_at(start + meets * step);
        }
    }

    let stride = max(scene.view.z, (leave - enter) / MAX_STEPS);
    let steps = i32(ceil((leave - enter) / stride));
    // Each picture of a still view starts its lines a different share of a step in.
    let first = moved_on(scattered(corner.position.xy));
    var first_step = 0;
    var end_step = steps;
    if scene.planes.z > 0.5 {
        let block_start = start * scene.grid.xyz;
        let block_step = step * scene.grid.xyz;
        let nudge = 0.01 * stride;
        let met = past_the_empty(block_start, block_step, enter, leave, nudge);
        first_step = max(i32(ceil((met - enter) / stride - first)) - 1, 0);
        if met < leave {
            let left = past_the_empty(block_start, block_step, leave, enter, nudge);
            end_step = min(i32(floor((left - enter) / stride - first)) + 2, steps);
        } else {
            end_step = 0;
        }
    }

    var stopped = 0.0;
    // What the even light and the light from the side would each show of the pixel at full
    // strength, and how brightly the side light falls on the surface last met, which carries
    // on into the even tissue behind it.
    var even = 0.0;
    var side = 0.0;
    var into = scene.forward.xyz;
    var side_shade = side_light(into);
    // The place the pixel shows: how far along the line half of the light has been stopped,
    // or the last of the tissue if it never is, and which way the values rise there.
    var placed = false;
    var halfway = false;
    var shows = 0.0;
    var shows_into = into;
    for (var i = first_step; i < end_step; i++) {
        let along = min(enter + (f32(i) + first) * stride, leave);
        let at = start + along * step;
        let value = value_at(at);
        let solid = solidity(value);
        if solid <= 0.0 {
            continue;
        }
        let slope = wide_slope_at(at);
        let steep = length(slope);
        if steep > scene.window.y * LEAST_SLOPE {
            into = slope / steep;
            side_shade = side_light(into);
        }
        let stops = 1.0 - exp(-scene.window.z * solid * stride);
        let tone = toned(value);
        even += (1.0 - stopped) * stops * tone;
        side += (1.0 - stopped) * stops * tone * side_shade;
        stopped += (1.0 - stopped) * stops;
        if !halfway {
            placed = true;
            halfway = stopped >= HALF_STOPPED;
            shows = along;
            shows_into = into;
        }
        if stopped > SOLID {
            break;
        }
    }

    var arrives = 1.0;
    var open = 1.0;
    if placed {
        let place = on_plane + shows * scene.forward.xyz;
        open = open_about(place, shows_into, corner.position.xy);
        if side > 0.0 {
            arrives = arriving(place, shows_into, corner.position.xy);
        }
    }
    var light = lit_from_the_side(even * in_a_hollow(open), side * arrives);
    if on_the_sheet {
        // What was in front of the sheet is drawn over it; the sheet itself is unlit.
        light += (1.0 - stopped) * windowed(sheet_value);
    }
    return vec4<f32>(light, light, light, 1.0);
}
