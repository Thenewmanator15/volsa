// The surface look lit from the side: a light fixed to the camera, up, to the left and
// towards the viewer, with a weaker even light so that nothing is black. Joined to
// volume.wgsl, whose `scene`, textures and functions it uses.

// How bright the even light is, which falls on everything alike, and how bright the light
// from the side is on a surface that faces it squarely. Together a little over 1, so that
// the side towards the light is as bright as the whole picture is in even light.
const EVEN_LIGHT: f32 = 0.36;
const SIDE_LIGHT: f32 = 0.74;
// How bright the highlight is where a surface mirrors the light to the eye, and how
// quickly it falls away to either side: the higher, the smaller the highlight.
const GLINT: f32 = 0.12;
const GLINT_TIGHT: f32 = 24.0;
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
