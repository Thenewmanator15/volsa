# Lit 3D: a 3D view that looks like the thing itself

2 December 2026. Chosen by the owner from four candidates as the feature that should make a
person say "wow" in their first ten seconds. It follows the four parts of
[the stage](2026-12-02-volsa-stage-design.md) now being built, because it shares their files.

## Why

The Surface look lights every surface from the viewer's own eye, as a headlamp does. That
shows shape, but flatly: no part throws a shadow on another, folds do not darken, and
nothing says which thing is in front. The pictures people call striking (the "cinematic"
renderings scanners' makers show) differ in exactly three ways: a light from the side, soft
shadows, and darkness gathering in hollows. All three can be drawn by the card in the time
Volsa already allows a picture, and sharpened while the view is still.

It needs no labels, no model and no set-up, so every scan a person opens gets it.

## What a person sees

- The Surface look is lit from the upper left of the picture, a little in front. The light
  turns with the view, so a scan never falls into darkness as it is turned.
- Parts throw soft shadows on what is behind them; folds and hollows are darker.
- A lit surface is mostly one pale tone, as a cast of it would be, whatever grey the scan
  has there. The face of a cut and the slice drawn in the scene still show the scan's own
  greys, and so does Even.
- While the view moves the picture is as it is now drawn while moving, with a rougher
  shadow. When it comes to rest it sharpens over about a second, then stops: nothing is
  drawn again until something changes.
- **Light** in the 3D tab: **Lit** (the default where the card keeps up) or **Even**, which
  is today's picture to the pixel. One key switches between them.
- A picture drawn lit says so in its corner text, on the screen and when saved.

## How it is drawn

All of it is in `volume.wgsl`, from the volume the card already holds. Nothing is worked
out on the processor and nothing new is sent to the card but a few numbers.

1. **The light.** One direction, fixed to the camera (up, left and towards the viewer), with
   a weaker even light so that nothing is black. Where the shader now takes how far a
   surface faces the viewer, it takes how far it faces the light, with a small highlight
   where the surface mirrors the light to the eye.
2. **The place a pixel shows.** As a line of sight is followed, the point where half the
   light has been stopped is kept, with the way the surface faces there. Shadows and hollows
   are worked out once a pixel, at that point, not at every step.
3. **Shadow.** From that point a second line is followed towards the light, through the
   same texture and with the same solidity, in steps that lengthen as it goes. What it
   passes through stops the light; the pixel is darkened by what did not arrive. It starts a
   little off the surface so that a surface does not shade itself, and it steps over empty
   blocks as the line of sight does.
4. **Hollows.** A few short lines are followed outward from the point, spread about the way
   the surface faces. The more of them are stopped nearby, the darker the even light there.
5. **Sharpening while still.** Each picture moves the start of its lines, the light (within
   a small disc, which is what makes a shadow's edge soft) and the short lines, by a
   different fixed amount. While the view is still the pictures are averaged in a texture
   with room for the sums (16-bit floats), each new one counting for one part in as many as
   have been drawn, up to 48; the picture shown is copied from that. After the 48th nothing
   is asked to be drawn again. Any change (the view, the window, a cut, the look) starts
   again from one.
6. **Keeping up.** The pacing that already chooses how finely a moving picture is drawn
   times lit pictures as it times any; a card that cannot draw a lit picture within the
   moving budget draws shadows with fewer steps while moving, then the picture smaller, as
   now. A device drawing in software starts on Even.
7. **One tone.** Along the line of sight a lit surface gathers not the grey the window makes
   of each value but a tone four fifths of the way from that grey to white. On a real scan
   whose skin is dark, as it is in many kinds of MRI, the scan's own grey left the lit
   picture dark and its shape hardly showed; the light is there to show shape, as it does
   on a cast. The face of a cut and the slice drawn in the scene are not lit and keep the
   window's greys, and even light is untouched.

The Parts look (labelled solids) keeps its own lighting for now. It is the next to take the
same light, and "peel the head" would be built on that.

## Budgets

On the made-up 512 x 512 x 600 CT at 1280 x 800:

- a moving lit picture within the 8 ms budget on a discrete card, at full size;
- each sharpening picture within 16 ms on a discrete card, so the window stays free while
  it sharpens; on an integrated card the same through a smaller picture;
- the window's own thread spends no longer on a lit picture than on an even one (it only
  hands over numbers);
- no memory but the one averaging texture, the size of the picture.

Measured with the stopwatch's rehearsal and `benches/raycast.rs`, and recorded in
`docs/measurements/`.

## Approaches considered

- **Path tracing, as the scanner makers do.** The most real, and far beyond a frame's
  budget without many seconds of sharpening and noise meanwhile. Not chosen.
- **Shadow and hollows worked out for the whole volume into a second texture, then read.**
  Cheap to draw, but it doubles the card's memory, must be made again when the window or a
  cut changes, and stalls on large scans. Not chosen: it breaks the bounded-memory rule.
- **Once a pixel, at the place the pixel shows, sharpened over still frames (chosen).**
  Costs one extra line and a few short ones a pixel, no memory to speak of, and gets soft
  edges from averaging, not from many samples a frame.

## Safety and quality

- A shadow is drawn, not measured, and could be taken for darker tissue. So: Even is one
  key away and is today's picture exactly; a lit picture says it is lit, on the screen and
  in a saved file; the planes, the slices and every measurement are untouched; picking a
  point in 3D is unchanged.
- Requirements (numbered `LT`), each with its test: Even is identical to the Surface look
  before this change; the side towards the light is brighter than the side away; a ball
  held over a slab darkens the slab beneath it and not elsewhere; hollows are darker than
  open surface of the same value; sharpening stops at 48 pictures and asks for no more;
  any change starts it again; the picture after 48 differs from the picture after 24 by
  less than a set amount; the pacing's choices are unchanged for the same times.
- Risk register: a shadow read as tissue; a default look that changes what people saw
  before (the changelog and the help say so); a slow card (falls back, never stalls).
- Usability file: whether a first-timer notices the light at all, and finds Even.
