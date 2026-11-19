# Characters in the frame: pass order, depth key, shadows

Ledger ids: render.characters.pass.001, render.characters.shadow.001, render.characters.depth.001
Tier: the pass order and the shadow quad are source only (class E read, not yet measured by an oracle run); the depth key is unresolved
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Status: **partly specified, source only.** This pass found no new oracle result for the characters (the session's client runs went to
the cut-away walls and vision, `cutaway.md`, `vision.md`). What follows is what the game's code does for the three questions of the task,
with the numbers it holds, each marked source only until a scene reproduces it. Question R-chardepth stays open.

Update 2026-11-08 (spec writer): the whole 3D model system is now specified in [models-scene](models-scene.md) (pass order MS1: players are drawn first, then corpses and items, then
all other moving objects; camera MS3; depth MS6 and its open offset MS7; shadow MS13; fade MS16) and its sibling specs. Where this file differs, models-scene wins; CH1's
single pass and "after the translucent layer" wording is corrected by MS1, CH2 is MS6, CH3 is MS13 with a measured silhouette.

## Behaviour

The chunks are drawn first (floors, then the wall and object layers with depth, then the translucent layer); then the moving characters are
drawn on top in a separate pass, each with its shadow first. A character is drawn with a depth value so that nearer tile pixels can still cover
it; the shadow is a flat textured quad on the floor.

## Rules

CH1. (source only) After all levels and the translucent layer of the chunks are drawn, every moving object that is on screen, has a
     square with light information, and whose square is drawn, is drawn in list order of the world's moving objects: first its shadow
     (when the shadow option is on), then the object. The local player's own model is not drawn in this pass (it is drawn with the
     player's own pass); a hidden player (alpha 0 and target 0) draws no shadow. Vehicles draw their own shadow in the same
     way. So all characters are drawn after all tile sprites, and a tile pixel can cover a character pixel only through the depth test.
CH2. (source only) **Depth values.** The depth of a point (x, y, z) in the frame's depth buffer (smaller is nearer): the chunk part plus
     the in-chunk part, in-chunk part = ((8 - x mod 8) + (8 - y mod 8)) / 16 times 0.023093667 plus (2 - (z - level base)) times 0.0028867084,
     where the level base is the even level at or below z (z rounded down to a multiple of 2: 0 for levels 0 and 1, 2 for levels 2 and 3; for negative z the even level below, -2 for -1 and -2). The chunk part is
     (20 - dwx - dwy) times 0.011546834 minus the level base times 0.0028867084, where dwx and dwy are the chunk's coordinates (floor of
     x / 8, floor of y / 8) minus the camera character's chunk's (one chunk step along x or y changes the depth by 0.011546834, which is eight
     squares of the in-chunk part, 0.0014433542 per square along x or y). The
     constants are 0.023093667 per chunk (the whole in-chunk term) and 0.0028867084 per level step. A tile
     pixel's own depth is its square's depth start plus the picture's depth value d (the grey of the depth picture, `draw-order.md` D2)
     times the square's depth extent. **Not verified**: whether the character's pixel depth is this value for its feet position
     (the withdrawn first rule of `draw-order.md` O3 used a linear key that no pixel test supported; this formula is not linear
     in the sense of that test because it is relative to the camera chunk).
CH2a. (ours, 2026-11-18, BUG-PLAYER-OVER-ZOMBIE) **Body against body.** The stock draws every body into the one depth buffer, so of two bodies the nearer one covers the other
     (CH2). Ours draws each body whole over the canvas in a list order and tests it against the canvas's sprites only, so the order is the rule: the window sorts the
     played body and the other bodies of the game together by one key, `x + y + 2 z` of the feet (farthest first, the played body after the bodies of an equal key). A body one
     square south of the played one (nearer the camera) therefore covers it and a body one square north is covered by it, with the played body in the canvas or drawn by the window
     (while the camera moves, and at every zoom that draws bodies at the window's scale). Looked at, not measured against a stock picture of two characters: `window_checks.py order`,
     pictures `.local/ui/ours_today/order_after/order_sheet.png` (before the change `order_before/`, where the played body was always drawn last at the zoom levels that draw
     it by the window). Bodies that overlap in depth (feet less than a square apart) are ordered whole, where the stock orders per pixel.
CH3. (source only) **Character shadow.** A shadow is drawn for a character that is not hidden, not seated in a vehicle and not more than
     half a square above the floor. It is a quad on the floor under the character, with half width w across the character's facing and
     extents fm in front and bm behind the character's position, all in squares; the stock default of the game for a character
     whose skeleton is not ready is w = 0.45, fm = 1.4, bm = 1.125, and the quad is never narrower or shorter than 0.65 (w, fm and bm are raised
     to at least 0.65), so the default quad is 1.3 wide and 2.525 long. For a ready skeleton the values come from the feet and head bones
     (the distance of the feet and head from the line through the position along the facing: front extent from the points ahead, back
     extent from the points behind) and smooth toward the new values by 10 percent of a thirtieth-second step per update (a walking
     pose changes them). The shadow's alpha is the character's alpha (half for a skeleton zombie), reduced linearly to 0 as the character rises half a
     square above the floor, times the average of the square's light colour, times 0.66. The shadow colour is the square's light colour.
     A fake-dead zombie draws its shadow at alpha 1 before the same factors.
CH4. (source only) A character is fully drawn only when its own alpha is above 0; the local player's own alpha is forced to 1 each frame
     when the player is the camera character (hidden players in the oracle scenes set it to 0 after).
CH5. Dead bodies and floor items are drawn with the objects of their square in the chunk passes (not in the moving objects' pass): see
     `items-on-surfaces.md` I4 for the items; corpses use a layer of their own drawn after the floor of their square.

## Ranges and edge cases

- The depth of characters against walls, doors and furniture (R-chardepth): open. A test with this formula on the overlap pixels of `r_order`
  and `r_order_zombie` was not run in this pass. The next step is a check script that takes the golden frames of `rend-g2`/`fresh-order` and
  computes for each overlap pixel of a character and a depth-pictured tile which one the stock shows, then compares with the formula of CH2
  for the character's feet position (the sidecar lists characters' screen positions).
- A standing zombie's pose changes from frame to frame; the hidden-player ghost has no shadow and no body: both handled as before
  (`draw-order.md` Ranges).

## Randomness

None.

## Lua-visible API

`IsoGameCharacter:getAlpha(playerIndex)`, `setAlphaAndTarget(playerIndex, a)`, `getCurrentSquare():getLightInfo(playerIndex)`.

## Harness

None yet; the shadow quad is checked by a scene with a standing zombie on bare ground (floor pixels with and without the zombie, scene `r_order_zombie`
phases `A_empty_visible` against the hidden one), measuring the dark ellipse's extents and alpha against CH3.
