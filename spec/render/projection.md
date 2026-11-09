# Projection: world position to screen position, and where a sprite is drawn

Ledger ids: render.projection.world.001, render.projection.camera.001, render.projection.sprite.001,
render.projection.zoom.001
Tier: exact (numbers); screenshots by tolerance metric (below, Harness)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The vanilla client draws the world in a fixed isometric (two-to-one dimetric) view. A world position (x, y, z) in
tiles, with x growing to the south-east on screen and y to the south-west, maps to a screen position by a linear
rule. The camera follows the player's own position (not the tile): the view is re-centred every frame so the player's
feet stay at one screen point. A tile sprite is a pre-drawn image whose bottom diamond covers the tile; it is placed
from the tile's north corner and the sub-texture's offsets inside its untrimmed frame. The zoom setting scales the
whole picture about the player's screen point.

This spec states the numbers a renderer must reproduce. They are measured on the real client with the screenshot
oracle (`tools/oracle/screens.py`, scenes `r_cam`, `r_zoom`, `r_sprites`, `r_roof_z1`), which logs the game's own
world-to-screen numbers per rendered frame next to a PNG of the same frame. Provenance: `spec/PROVENANCE.md`, entry
`spec/render/projection.md`.

## Inputs

- The player's position: x, y (fractions of a tile matter) and z (a level, 0 is the ground).
- The window size W by H in pixels (the game's own window; one player, no split screen).
- The zoom factor Z: 1.0 normal, larger shows more (zoomed out), smaller shows less (zoomed in).
- A sprite's sub-texture: its name, its trimmed image, its offset (ox, oy) inside the untrimmed frame and the frame
  size (`spec/data/texture-packs.md`, C4).

## Outputs

For every world point a screen position in "zoomed units" (exact) and in pixels of the final picture, and for every
tile sprite the top-left pixel of its trimmed image.

## Rules

Units: tile sizes are 128 by 64 units for the floor diamond of one tile at zoom 1.0, and one level is 192 units
high. "Exact" values are in zoomed units; a screen pixel is an exact value divided by Z.

**World to screen (before the camera)**

W1. For a world point (x, y, z): `wx = 64 * (x - y)` and `wy = 32 * (x + y) - 192 * z`. A tile (integer x, y) has its
    north corner (the top corner of its diamond) at `(wx, wy)` of the point (x, y); its diamond spans 128 units
    across and 64 down; the other corners are at (wx + 64, wy + 32), (wx, wy + 64) and (wx - 64, wy + 32).
    Raising z by one level moves the point up by 192 units (3 tile-diamond heights). Source: oracle,
    `tests/oracle/render/check_projection.py` over runs rend-g1 (61 shots, 81 points each on level 0) and rend-g3 (16
    shots, one on level 1, see W1a); residual 0 on every point.
W1a. Level 1: in `r_roof_z1` (rend-g3: the player on a flat roof at level 1, probes on level 1) the same rule holds with
     z = 1: every point on level 1 is exactly 192 units above the same x, y on level 0 (residual 0), and the camera
     keeps the player at the same screen point (C1 with pz = 1). Source: oracle, check_projection.py P1 and P2.

**Camera**

C1. The camera offsets are whole numbers (units, truncated toward zero), both in zoomed units:
    `offX = trunc(64 * (px - py) - W * Z / 2)` and
    `offY = trunc(32 * (px + py) - 192 * pz - H * Z / 2 - 56)`,
    where (px, py, pz) is the position of the player the camera follows (fractions included). Source: oracle,
    `check_projection.py` P2: exact on every shot of rend-g1 (17 positions and zooms, six sub-tile positions) and
    on the earlier runs final-gpu-1280, final-gpu-1920, r14.
C2. A world point's exact screen position is `(wx - offX, wy - offY)` and its pixel is that divided by Z. Source:
    oracle, P1 and P3 of the checker.
C3. Consequence: the player's feet (px, py, pz) land at x = W/2 exactly (for the whole-tile part of the position; the
    fractional truncation moves it by less than one unit) and at `y = H/2 + 56 / Z` pixels (56 units below the window
    centre, divided by the zoom), within one unit of truncation. Measured at six zoom factors (the player pixel is
    (640, 416.0) at 1.0, (640, 388.0) at 2.0, (640, 472.0) at 0.5, (640, 584.0) at 0.25 on a 1280 by 720 window).
    Source: oracle, rend-g1 `r_cam` (characters list).
C4. The camera does not smooth or lag in a held scene: all frames of a held scene have identical numbers. (While the
    player walks, the original moves the camera toward the target; that motion is not specified here.)
    **Corrected 2026-11-07 ([camera](camera.md) F2): the stock camera does not smooth or lag at draw time while the player walks either; the offsets are C1 of the
    player's current position in every frame, and only the update-time readers see the previous update's position (camera.md O2). The pan and the zoom are the smoothed parts.**
C5. Window size changes only W and H in C1. Checked at 1280 by 720 and 1920 by 1080. Other aspect ratios are not
    measured.

**Zoom**

Z1. (The complete rules of the zoom list, steps and automatic zoom are in [camera](camera.md) Z1 to Z12; the built-in list has ten levels, 2.25 included.) The reachable zoom factors in the stock options are 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0 and 2.5 (all nine
    measured; the shipped option list `zoomLevels2x` 50 to 200 plus the built-in 1.0 are the ones a player can pick).
    The screens scene sets the zoom with the scroll function until the game reports the wanted value. Source:
    oracle, rend-g1 `r_cam` and `r_zoom`.
Z2. Everything drawn in the world is scaled by 1/Z about the player's screen point: sprite size, offsets and tile
    spacing all divide by Z. (Corrected 2026-11-03: the picture IS the zoom-1 picture scaled to the window by a triangle filter,
    `spec/render/final-pass.md` S2; the bounding-box measurement below cannot tell the two apart, the wall piece's interior pixels
    can.) So compare the geometry, not the pixels. Source: oracle, rend-g1 `r_zoom`: the bounding box of a
    wall sprite's changed pixels equals the prediction of S1 with 1/Z scaling to within one pixel at all nine factors.

**Sprites**

S1. A tile sprite (floor, wall, door, window, furniture, roof, plant, fence and the like) belonging to tile (x, y) at
    level z is drawn at its default placement: the untrimmed 128 by 256 frame has its top-left unit at
    `(wx - 64, wy - 192)`, where (wx, wy) is the tile's north corner (W1, minus the camera). The trimmed image of the
    sub-texture is drawn with its top-left at `(frame left + ox, frame top + oy)` and at its own size: in pixels,
    `left = (wx - offX - 64 + ox) / Z`, `top = (wy - offY - 192 + oy) / Z`, size `w / Z` by `h / Z`. The tile's floor
    diamond therefore sits in the bottom 64 rows of a 256-row frame, the sprite's foot point is the south corner
    ((wx, wy + 64)) and a 128-wide frame is centred on the tile. Source: oracle, `check_sprites.py` on rend-g1
    `r_sprites`: 24 sprites (floors, walls, doors, windows, furniture, roofs, plants, a fence, a lamp) placed with best
    whole-pixel shift 0,0 in 23 cases (the plant `vegetation_foliage_01_0` shifts by 1 pixel at one edge); mask overlap
    0.84 to 0.99 (the rest is neighbouring tiles' shading and soft edges).
S2. Sprites larger than the default frame (the "jumbo" tree packs have 384 by 512 and 896 by 1024 frames) use the
    same anchor and the same offsets rule S1 (frame top-left at the tile's north corner minus (64, 192)); their drawn
    size is their own pixel size. Source: partial: the measured top edge of both trees' changed pixels equals the
    prediction (`top = -73` and `-184` relative to the corner), their other edges are cut by the tree fade (see
    `spec/render/draw-order.md`, rule A3); open question R-jumbo.
S3. A sprite's pixels are not resampled or filtered in a way that changes its extents: the sprite's opaque pixels cover
    the predicted rectangle (colour changes from lighting and blending are in `spec/render/lighting.md`). The colours on
    screen are the pack's colours put through the final pass: a one-sixth-pixel blend with the right and upper neighbours and a
    contrast curve (`spec/render/final-pass.md`, F1 to F3; this answers question R-colour: mean difference about 10 of 255
    on a wall was that pass, per-channel slope 1.18 to 1.20 with an intercept of -17 to -22). Source: oracle
    (`r_sprites` frames against pack pixels; `tests/oracle/render/check_final_pass.py`).
S4. Objects raised above the floor of their tile (an item lying on a table, anything with a height): the screen
    position is that of W1 with z increased by the object's height in levels (one level = 192 units up), and a floor
    item at the fractional position (x + fx, y + fy) uses the fractional position in W1. Source: W1 (the point rule);
    not measured for items because an item placed at a height falls to the floor within a few seconds in the scene
    (`r_order_items`: the hammer placed at height 0.45 was drawn high in the first frame and low in the later ones;
    question R-items).
S5. Moving characters (player, zombies) are not sprites: they are posed 3D models projected with the same
    isometric view, feet at the point of W1 for their exact x, y, z (not the tile's corner: the feet point is the
    character's own position, the centre of the tile for a character at fraction 0.5, 0.5). A standing player in the
    scene's default pose and outfit covers, relative to the feet pixel at zoom 1: x from -25 to +24 and y from -117 to
    +12 for the body (pixels differing by more than 60 of 255 from the background, 1,900 to 3,100 pixels), and the dark
    ellipse of its shadow widens that to x from -41 to +38 and y from -118 to +20. Identical at the four places in the
    tile (0.5/0.5, 0.5/0.95, 0.95/0.5, 0.5/0.05) because the camera follows the position (C1). Source: oracle, rend-g2
    `r_order` (frames `*_empty_hidden` and `*_empty_visible`). The model itself is in `spec/data/models.md`.

## Ranges and edge cases

- Camera offsets are truncated toward zero, so a position difference of less than one unit does not move the picture
  (measured: positions 10690.00 and 10690.50 in x with the same x - y give the same offX).
- Squares whose sprite frame is wholly off the window are not drawn; the margin is not measured.
- Fractional player positions move everything: moving the player 0.25 tile east changes offX by 16 units.
- Negative levels (basements): same rules with z negative; not measured here.

## Randomness

None. The scenes are deterministic: two frames of one held scene have identical numbers.

## Lua-visible API

Names only (class D): `IsoUtils.XToScreen`, `YToScreen`, `XToScreenExact`, `YToScreenExact` (world to screen, exact
variants subtract the camera offset), `IsoUtils.XToIso`, `YToIso` (screen to world on a level), `getCameraOffX`,
`getCameraOffY`, `getPlayerScreenLeft`, `getPlayerScreenTop`, `getPlayerScreenWidth`, `getPlayerScreenHeight`,
`getCore():getZoom(playerIndex)`, `getCore():doZoomScroll(playerIndex, delta)`, `getCore():getScreenWidth()`,
`getCore():getScreenHeight()`. The screen-to-world pair is the inverse of W1 and C2 on a given level and is used by
the UI to find the tile under the mouse (`screen -> iso`: `x = (sx + 2 sy) / 128 + 3 z` and `y = (sx - 2 sy) / -128 +
3 z`, with sx, sy the screen position plus the camera offsets; this is the exact inverse of W1 at level z, the shift
of `3 z` expressing that one level is the same as three tiles of both coordinates).

## Harness

`tests/oracle/render/check_projection.py RUN [RUN...]` (P1 to P3 over every sidecar) and
`tests/oracle/render/check_sprites.py RUN` (S1). Our renderer's version: a `render_projection` harness compares the
renderer's world-to-screen numbers for the same scene files exactly (integer units) with the sidecar `projection`
points and `camera` block, and the screenshot comparison uses a tolerance metric (spec/render/draw-order.md, Harness).
