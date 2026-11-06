# Final pass: colour curve, resampling and tile sampling

Ledger ids: render.colour.final.001, render.sampling.final.001, render.sampling.tile.001
Tier: exact for the colour curve and the resampling kernel at zoom 1.0 (per pixel, residual at the level of the
sprites' own placement noise); the scaling from the zoom-1 picture at other zoom factors is a best fit
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The picture on the screen is not the scene as the tiles and characters were drawn. The scene is drawn into an off-screen
picture of the window's size, and a last full-screen pass reads that picture, blends each pixel with two of its
neighbours, and applies a fixed colour curve (a 10 percent desaturation and a contrast of 1.2 about a grey of 0.4). This
is why an unlit sprite's pixels on screen are not the pack's pixels (about 10 of 255 off on average, in both directions:
bright sprites are brighter, dark sprites darker), why the stock picture looks slightly softer than the sprites, and why
nothing in the scene is ever pixel-identical to its texture. A renderer that draws the scene faithfully and skips this
pass is "slightly lighter or greyer" in some scenes and darker in others, which is what the first renderer's pictures
showed (question R-colour, answered here). Provenance: `spec/PROVENANCE.md`, entry `spec/render/final-pass.md`.

## Inputs

The scene picture: one RGB value per window pixel, 0 to 1 per channel, after every tile, character and effect of the world
pass has been drawn and blended, lighting included. The window size. (Night vision, drunkenness, blur from glasses, the
search-mode circle and the colour desaturation of moodles change this pass; they are not measured: see Ranges.)

## Outputs

The picture shown (and saved by a screenshot). One RGB value per pixel.

## Rules

**Colour curve**

F1. For every output pixel, with `c` the (resampled, F2) scene colour in 0 to 1 per channel and `Y = 0.2126 R + 0.7152 G
    + 0.0722 B` its luminance:
    `d = 0.9 c + 0.1 Y` (the same Y added to each channel), then `out = clamp(1.2 (d - 0.4) + 0.4, 0, 1)`.
    In 0 to 255 units a grey pixel P becomes `1.2 P - 20.4`; a red-only change moves the other two channels through Y.
    Source: oracle, `tests/oracle/render/check_final_pass.py rend-g1`: 18 sprites placed on the grass at full light (`r_sprites`,
    lighting off, floors and plants left out), interior pixels (opaque area eroded by 3), the pack's pixels put through F1
    alone give a mean absolute error of 2.50 of 255 (worst sprite 5.9) and a median error between -2.2 and +2.2 per sprite;
    put through F2 and then F1 (as in the stock order, F3) the mean absolute error is 0.84 (worst sprite 4.3) and the median
    error of every sprite is within 1.4 (the mean error over all sprites is within 0.8 per channel). Without F1 the same
    pixels are off by 5 to 20 of 255. Source: class A, `media/shaders/screen.frag` (read as data: the contrast value 1.2,
    the desaturation 0.1, the grey 0.4 and the luminance weights are in it) and the oracle above.
F2. The pass reads the scene picture with a filter that, at a scale of one scene pixel per screen pixel, gives each
    output pixel the value of **two source pixels in each direction**: the pixel itself with weight 5/6 and its right
    neighbour with weight 1/6 horizontally, and the pixel itself with 5/6 and its upper neighbour with 1/6 vertically (the
    two directions combine as a product). In weights: centre 25/36 = 0.694, right 5/36 = 0.139, up 5/36 = 0.139, up-right
    1/36 = 0.028, all other pixels 0. The effect is a blur of one sixth of a pixel and a shift of the picture by one sixth
    of a pixel to the lower left (right and up neighbours leak in). It does not depend on where in the window the pixel is.
    Edges of a sprite therefore gain a faint one-pixel fringe on the right and above, and a thin dark seam between two
    sprites is filled in. Source: oracle, `check_final_pass.py rend-g1 rend-h1`. A 3 by 3 least-squares fit of the luminance of the screen
    (colour curve F1 undone) to the pack's pixels of a wall piece placed at 24 different places in the window (rend-h1
    `r_depth_pairs`, pixels where nothing covers the wall): in the 16 placements where the piece is not partly covered by the
    other wall of the frame, centre 0.693 to 0.697, right 0.136 to 0.140, up 0.135 to 0.139, up-right 0.027 to 0.030, every other
    weight below 0.002, weights sum 1.000 and residual standard deviation 0.0008 of 1.0 (mean kernel centre 0.694, right
    0.138, up 0.138, up-right 0.029; the model gives 0.694, 0.139, 0.139, 0.028); the other eight have residuals 0.003 to
    0.18 because a second wall covers part of the piece. The same on the 18 sprites of `r_sprites` (27,743 pixels, 5 by 5
    fit): weight outside the 2 by 2 block below 0.003, residual 0.0074. A symmetric blur [a, 1 - 2a, a] fits worse at
    every a (best a = 0.1: mean error 1.79 against 2.24 without blur and 2.05 at a = 1/6). Source: class A, `screen.frag`:
    the routine that emulates a smooth (cubic) filter with four texture reads is fed by a texture whose own filter is
    "nearest" (the client option `screenFilter` reads `nearest`), so each of the four reads returns one source pixel and the
    routine blends them with the weights above (this explains the shape; the numbers are the oracle's). Registered as Q063.
F3. Order: the filter F2 first, then the colour curve F1 (on the filtered colour). The grain of the shader (amplitude
    about 0.0015 at most, a few thousandths of a grey level in bright areas) is below one level of 255 and is not
    reproduced.
F4. The same holds for sprites placed anywhere in the window: the wall piece of `r_zoom` at zoom 1.0 (frame `z100_wall`) has
    a mean absolute error of 1.57 of 255 through F1 alone, and the 16 uncovered placements above fit the kernel to 0.0008 of 1.0.
    Source: oracle.

**Sampling of tile sprites**

S1. At zoom 1.0 (and, by S2, in the world picture at every zoom) a tile sprite is drawn as a quad on whole screen pixels (projection S1 gives integer coordinates because
    the camera offsets are whole numbers) and every screen pixel takes exactly one texture pixel: no filtering, no
    half-pixel offset. Measured: 23 of 24 sprites have best whole-pixel shift 0, 0 against the placement of projection S1;
    the fit of F2 needs no sub-pixel placement of the sprite itself. A renderer must snap sprite quads to whole pixels and
    sample with "nearest" (texel centre to pixel centre), including at the borders of a texture atlas (use the sub-texture's
    own pixel rectangle, never neighbouring atlas pixels). A thin seam or a bright speck between two abutting sprites is
    then impossible: their pixels meet exactly. Source: oracle (projection S1; `check_sprites.py`) and class A (the sprite
    shaders only multiply a texel by a colour).
S2. **At zoom factors other than 1.0 the picture is the zoom-1 picture scaled (rewritten 2026-11-03, renderer seam fix).** The
    world is drawn exactly as at zoom 1.0 (S1: whole-pixel quads, nearest) into a picture of the window's size times the zoom factor
    (the camera of projection C1 is the same, its offsets already count zoomed units), and that picture is scaled to the window
    by a triangle (tent) filter whose width is the pixel's footprint: for zoom above 1 (zoomed out, the world picture is larger than
    the window) each window pixel is the weighted mean of the world pixels within one zoom factor of its centre, weight falling
    linearly to 0; for zoom below 1 it is a plain bilinear read. Then F2 and F1 apply on the window-sized picture. Evidence: the
    wall piece of `r_zoom` (interior eroded by 3, mean absolute error of our frame against the stock frame after F2 and F1, rend-g1):

    | Zoom | Direct bilinear sprites (before) | Zoom-1 picture, triangle scale | Zoom-1 picture, nearest scale | Zoom-1 picture, box average |
    |---|---|---|---|---|
    | 2.5 | 2.26 | 1.04 | 3.37 | 1.80 |
    | 2.0 | 1.19 | 1.12 | 2.64 | 1.38 |
    | 1.75 | 1.95 | 1.39 | 2.91 | 2.20 |
    | 1.5 | 1.83 | 1.46 | 2.83 | 2.53 |
    | 1.25 | 1.82 | 1.66 | 2.70 | 2.66 |
    | 0.75 | 2.01 | 2.03 | 2.60 | 2.60 |
    | 0.5 | 2.81 | 2.84 | 2.96 | 2.96 |

    The triangle filter fits clearly best from 1.25 to 2.5 (the earlier best fit, an area average, was 1.99 at 2.5), and it equals the
    direct bilinear sampling of sprites where the window is the larger picture. Drawing at zoom 1 first also removes the seams
    that sprites sampled directly at other zooms have: the bilinear alpha ramp at the diamond edge of two abutting floor
    sprites left a one-pixel dark or dotted line along every floor diamond (visible on pavement and grass at zoom 2.0 and 0.75,
    absent in the stock frames), because two faint edge pixels composite to less than one covered pixel. It is also the likely reason
    zoomed pictures "fit no variant" in the first measurement. Not specified: zoom 0.5 and 0.25 show runs of two equal pixels in the stock
    (pixel doubling), a nearest read of the zoom-1 picture does not fit either (2.96); question R-zoomfilter stays open for zoom in. Source: oracle
    (rend-g1 `r_zoom`, fresh-cam `r_cam`, the zoom frames), `tests/oracle/render` style comparison on our offscreen frames.

**Zoom factors other than 1.0 (R-zoomfilter, added 2026-11-05)**

S2a. The stock draws the world into chunk pictures at the scale of zoom 1 (tile 128 by 64 pixels) and puts each picture on the screen at the zoomed size with a filter that
    depends on the zoom: **nearest** for every zoom except 0.75, where it is **linear**; for zooms above 1 a minification filter (a mip-mapped one when the picture's option is
    on; the triangle fit of S2 stands). A picture enlarged by nearest by the whole number 1/Z is a block of equal pixels: the final-pass filter F2 then makes each run of
    N equal pixels into a run of N - 1 equal pixels followed by one mixed pixel. Evidence (oracle, golden `fresh-cam`, centre region 480 by 320 pixels of the frames, horizontal
    runs of exactly equal RGB pixels): zoom 0.25 has runs of length 3 in 35.5 percent of runs, of length 1 in 55.2, of length 2 in 8.0 (a 4 times nearest enlargement after F2:
    runs of 3 and mixed singles); zoom 0.5: 97.8 percent runs of 1, 1.8 of 2 (a 2 times nearest enlargement after F2 has no equal pairs: consistent, and also with a bilinear
    enlargement); zoom 0.75, 1.25 to 2.5: 97.8 to 98.7 percent runs of 1 (smooth). Fit of our zoom-1 scene picture read by nearest at pixel phase (0, 0) (the sprite place at zoom Z is the zoom-1
    place divided by Z, truncated, as in projection C1) against the stock scene picture, on pixels where our zoom-1 picture agrees with the stock's within 6: zoom 0.25 error 7.38 (bilinear read 8.51), zoom 0.5 7.39 (bilinear 7.81;
    this margin is small: the table of S2 above gave the opposite order for 0.5 on a wall piece alone, so 0.5 is **unconfirmed**), zoom 0.75: bilinear 5.13, nearest 7.90. A
    phase of a quarter pixel makes the nearest fits 2.8 worse (10.18 at 0.25), so the grid of the enlarged blocks starts at the picture's own whole-pixel origin. Source: oracle (the
    frames), class E read (paths only: the frame-buffer render chunk source, the frame-buffer render levels source: the magnification filter is nearest unless the zoom is exactly 0.75, the
    picture is placed at its position divided by the zoom plus the camera's sub-pixel correction of edges-and-shadows.md E3, and a high-resolution picture variant exists for zoom below
    0.75 behind a debug option that these runs do not use: no doubling of detail inside the blocks was seen at 0.25 or 0.5).
    Rule for the implementer: draw the zoom-1 picture, then read it by nearest at zooms 0.25 and 0.5 (and 1.25 if the stock agrees, unconfirmed: its equal-run share is 1.4 percent), bilinear at 0.75, the
    triangle filter of S2 above 1, then F2 and F1. Not explained: zoom 1.25 shows more equal neighbours (10 percent of pixel pairs) than 1.5 to 2.5 (2 to 7 percent).

## Sharpness against the stock (measured 2026-11-04, question "ours looks blurrier")

The owner judged our pictures slightly blurrier than the stock's at zoom 1, and the first renderer (no final pass) far too sharp.
Measured, not argued: F2 as written is right, and on everything both pictures draw alike our picture is as sharp as the stock's. The
measure is `tools/sharpness.py` (variance of the Laplacian, mean and 90th percentile of the gradient, the 10 to 90 percent rise
width of edge steps, the power in four bands of the 1-D spectrum along rows and along columns, the share of equal neighbouring
pixels), run on the same rectangle of the stock frame and ours, and reported as the ratio ours / stock.

- **Same-content regions** (frame `fresh-doorway`, `r_doorway`; siding, brick, roof tiles, flat grass, pavement, the white-to-dark
  gutter edge; no square where the stock shows vegetation or wall dressing that we do not draw): Laplacian ratio 0.983 to 1.000,
  gradient ratio 0.993 to 1.000, 90th percentile of the gradient 0.993 to 1.006, every spectral band 0.91 to 1.03 (the highest
  horizontal band of the roof tiles is the lowest at 0.907), brick edge rise width 1.78 (stock) against 1.75 (ours) pixels. Mean
  absolute difference of luma in those regions 0.2 to 0.7 of 255.
- **Whole frames, same content only** (pixels that are not the stock's black, not near a square where the stock lists a plant, bush,
  tree or grass dressing that ours lacks, and where the 7 by 7 mean colours of the two pictures agree within 5 levels): ratio of the
  Laplacian energy 1.007 (r_doorway), 1.006 (r_house_out), 1.028 (r_roof_z1), 1.005 to 1.044 (r_cam), 1.019 to 1.08 (r_light_*),
  1.037 (r_indoor_full); the scene `r_indoor` is not comparable (3 percent of its pixels hold the same content).
- **Whole frames, only the stock's black areas excluded**: ratios 0.41 (r_roof_z1), 0.73 to 0.74 (r_cam), 0.63 to 0.74 (r_light_*), 0.98 (r_doorway),
  1.06 (r_house_out), 1.2 to 1.65 (r_indoor, r_indoor_full). The deficit is content: the stock draws trees (the outlined crowns of
  `r_roof_z1`), plants, bushes, flower beds, tall grass and ground cover that erosion would add and ours does not yet, all of them
  full of one-pixel structure; with those squares masked out the frame ratios are 0.37 for r_roof_z1, 0.73 for r_cam and 0.57 to 0.69 for r_light_* (what stays is
  other missing content: black unseen squares, the interior the stock draws roofless) and 1.00 to 1.08 once only agreeing pixels
  are kept. So the whole-scene impression of "blurrier" is the missing foliage and ground detail, not the final pass.
- **Strength of F2** (the same scenes rendered with the right and upper weight 0, 1/12, 1/6, 1/4 and 1/3; the other weight 1 minus it,
  everything else equal; Laplacian ratio in the same-content regions): 1.9 to 2.3 without blur (the first renderer's "far too
  sharp"), 1.4 to 1.6 at 1/12, 0.995 to 1.000 at 1/6, 0.65 to 0.74 at 1/4, 0.43 to 0.58 at 1/3. The highest horizontal spectral band
  ratio is 2.4 to 2.6 without blur, 0.94 to 1.01 at 1/6, 0.27 to 0.31 at 1/3. Changing F2's weight by 0.01 moves the Laplacian ratio
  by about 0.04, so the measure pins the 1/6 well inside any visible difference, and 1/6 is the stock's value.
- **Not a lower-resolution target and not edge-only**: neighbouring pixel pairs are equal in 0.1 to 0.2 percent of the stock's flat
  grass and pavement pixels, 0.4 percent on brick, as in ours (no pixel doubling at zoom 1); the spectrum above half the Nyquist
  frequency matches (ratios 0.98 to 1.01 on siding, brick, grass, pavement); the blur is the same on a flat plain texture as on an
  edge (grass and pavement ratios equal those of the gutter edge), and the colour of a sprite on a flat background is predicted
  within 0.3 to 0.5 of 255 by F2 then F1 for every sprite of `r_sprites`. Our path draws the world at zoom 1 with whole-pixel
  quads and nearest texel reads and does no resample at zoom 1.0 (the scale of S2 is skipped when the picture already has the
  window's size), so the only softening is F2.
- **What does differ in the same place**: small content differences, each one visible in a crop (`.local/renders/sharpness/`):
  door glass and window panes show another interior (the stock draws the room behind them), the bottom bracket of a drain pipe
  has other pixels, plants and shutters differ. They are not blur.

The harness (`render_scene`, `extra_checks.py`) keeps these ratios: same-content regions within 0.95 to 1.05 (Laplacian, gradient) and
0.90 to 1.10 (highest band), and a frame-wide limit per scene. Evidence files: `.local/renders/sharpness/` (stock, ours before, ours
after, and ours without F2, enlarged eight times with nearest neighbour).

## Quirks

F2 is a quirk of the original's final pass (the picture is blurred and shifted by a sixth of a pixel by a filter that was
meant to be smooth cubic filtering): Q063. The faithful profile has it; the clean profile draws F1 without F2.

## Ranges and edge cases

- Pixels at the right edge and the top row have no neighbour to leak in; the filter clamps to the edge pixel.
- A source pixel at 0 or 1 keeps the clamp of F1 (a sprite's white of 229 is 252 on screen; the pack's 255 is 255).
- UI drawn over the world (window frames, the clock, moodles) is not measured: the scenes hide it. It is probably drawn
  after this pass; question R-ui.
- Moodle effects (blur from glasses, drunkenness), night-vision goggles, the search-mode circle and a changed
  desaturation value change this pass; none of them is measured.
- At night the scene picture is darker before this pass; the curve F1 then pushes dark pixels further down (a pixel under
  0.067 goes to 0). Night is not measured (R-night).

## Randomness

None (the shader's grain is below one grey level, F3).

## Lua-visible API

None.

## Harness

Our renderer's version: render the scenes of `tools/oracle/screen_scenes` with the lighting off and compare each pair with
`tools/imgdiff.py`. Expected effect, measured by applying F2 and F1 to the first renderer's frames
(`.local/engine/render_scene`) against the old goldens: mean absolute difference 13.3 to 10.6 (`r_roof_z1`), 16.8 to 10.3
(`r_doorway`), 19.7 to 14.8 (`r_house_out`), 25.7 to 22.0 (`r_indoor_full`), the remainder being what the other specs list
(erosion, lit lamps, cut-away walls, black squares of the old goldens). A unit check: a sprite on a flat background through
F2 and F1 equals the stock frame's sprite pixels within 2 levels on at least 95 percent of its interior pixels
(`tests/oracle/render/check_final_pass.py` run on our frames: mean absolute error at most 1.0 of 255 over the 18 sprites).
