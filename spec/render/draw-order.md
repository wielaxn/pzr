# Draw order: what is in front of what

Ledger ids: render.order.depth.001, render.order.sametile.001, render.order.character.001, render.order.layers.001,
render.order.alpha.001
Tier: exact for the depth rule (per pixel, measured agreement 96 to 100 percent per case, see Harness); the layer
sequence and the alpha rules are marked source only where no oracle run exists
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The vanilla client does not paint tiles back to front. It draws sprites into a depth buffer: every pixel of a tile
sprite carries a depth taken from a depth picture shipped with the game, and the nearer pixel wins where two things
overlap. Characters are 3D models and sit in the same depth buffer. Objects on the same tile are the exception: they
are painted in the order they were added to the tile, the later one on top. Some objects (windows, doors that show
through, objects that fade, trees) are drawn in a second pass with the depth test but without writing depth, so that
their transparency shows what is behind them.

This spec gives the depth rule the renderer must reproduce, the same-tile rule, the measured outcomes of controlled
scenes (a standing character against wall pieces; pairs of furniture on one tile) and the fade targets seen in the
object listings. Provenance: `spec/PROVENANCE.md`, entry `spec/render/draw-order.md`.

## Inputs

- For tile sprites: the tile's coordinates (x, y) and level z, and the sprite's depth picture (below).
- For characters: the position (cx, cy, cz) of the feet and the pose (the model's pixels).
- The order of objects in a tile's object list (`spec/data/map-files.md` for the order a map stores; objects added at
  run time go to the end).
- Per object: the layer classification (rule O1) and its alpha.

## Outputs

For every screen pixel the winning object, hence the picture. Colour, lighting and alpha blending are in
`spec/render/lighting.md` (written separately) and rule A below.

## Depth pictures (class A input, read at run time)

D1. `media/depthmaps/DEPTH_<tileset>.png` are 8-bit palette images, 219 files. Each holds the depth of the tiles of one
    tileset (or of a shared "preset") in 128 by 256 pixel cells laid out like the tileset's sprite sheet (the cell of
    sprite number n is column n mod 8, row n div 8 for the preset picture that is 1024 pixels wide).
    `media/tileDepthTextureAssignments.txt` (VERSION 1, flat `sprite = sprite` list, 31,700 entries, format in
    `spec/data/tile-definitions.md`) says which depth cell a sprite uses: the cell of the sprite it names (the walls
    `walls_exterior_house_01_0` to `_3` name `preset_depthmaps_01_4` to `_7`). The pixel value divided by 255 is the
    depth value d of that pixel; d = 0 marks a pixel that is not drawn at all (the shader discards it). Measured: the
    two wall pieces in the controlled scenes have 12,928 (`preset_depthmaps_01_4`) and 13,121 (`_5`) pixels with d > 0,
    values 3 to 193, which matches the number of opaque pixels of the wall sprites (12,542 opaque pixels for
    `walls_exterior_house_01_1`). Source: class A files read as data; the use is rule O2 below.
    Sprites with no assignment: how they are ordered is not specified yet (question R-flat).

## Rules

**Depth key**

O1. Within one frame the renderer has these object layers, in this order of drawing for one chunk level (source
    only for the names and the order; the effects are observed): floor; ground cover that is flattened into the floor
    (grass, bushes marked removable, attached floor decals); ordinary objects (walls, furniture, fences, doors that do
    not show through); sprites attached to the south or east face of a wall; items lying on the floor; corpses. After
    all chunks of the visible levels: characters and their shadows, vehicles, then per level from the ground up the
    translucent floor objects, shadows, the vision polygon (on the player's level only), markers and the translucent
    objects (windows, doors with a see-through flag, any object that currently fades, trees, animated objects, anything
    with a wind sway). Source: class E for the lists (layer predicates and the per-frame sequence); observed: all of the
    layers appear in the controlled frames, the translucent pass is observed through the alpha targets (rule A).
O2. A tile sprite pixel of tile (x, y, z) with depth value d > 0 has the depth key
    `K = (x + y + 2 z) + 4 (1 - d)`.
    Larger K is nearer to the viewer. Meaning: the tile's depth box runs from its far corner (x, y, z) to its near corner
    (x + 1, y + 1, z + 1); one tile step in x or in y is one unit of key, one level of z is two units; d = 1 is the far
    end of the box and d near 0 the near end. The key is a plain sum, so it also orders across chunk and level
    borders (the original stores the same quantity scaled into a small range per chunk; that scaling is an
    implementation detail). Source: oracle, `tests/oracle/render/check_depth.py` on rend-g2: 26,349 of 27,418 overlap
    pixels (96.1 percent) agree with this rule between the player and the two wall pieces in 10 configurations;
    the reverse reading `K = ... + 4 d` agrees on 71.0 percent, and on cases that decide (A c1, A c3, D c1, C c4 and the
    like) the rule gives 98.5 to 100 percent and the reverse 0 to 80 percent. Constants: 4, 2, 1 from the source's
    depth scale and reproduced by the oracle in these cases.
O3. A character's pixel has the key `K = cx + cy + 2 cz + 2 u / 192` where u is the number of screen rows (zoom 1
    pixels) the pixel lies above the feet row: the character is treated as a thin upright slab through its feet whose
    height counts two units of key per level (192 pixels). Measured: with the player at the four places A (0.5, 0.5),
    B (0.5, 0.95), C (0.95, 0.5) and D (0.5, 0.05) of its tile and one wall piece at a time (O4), 96 to 100 percent of
    the 2,000 to 4,700 overlap pixels per case match. The remaining 0 to 4 percent are at the model's edges and
    where limbs reach far from the body line. Source: oracle, check_depth.py (rend-g2 `r_order`). For zombies see O6.
O4. The nearer key wins per pixel. Tie: the pixel drawn later wins (the depth test accepts equal depth). Source: oracle for
    the same-tile case (O5), which is the equal-key case for objects of one tile.

**Outcomes for a character against a wall piece (reference table)**

O4a. Wall pieces used: `walls_exterior_house_01_1` (a wall on the north edge of its tile, "N") and
     `walls_exterior_house_01_0` (west edge, "W"); the character stands on tile (0, 0); the place inside the tile
     (fx, fy) is the fraction of the tile. The share of the overlap in which the wall piece is in front, by the rule O2
     to O3, equals what the oracle shows within the tolerance of O3:

     | Wall piece at tile | Character at (fx, fy) | Overlap px | Observed: wall in front | Reading |
     |---|---|---|---|---|
     | N at (0, 0) | (0.5, 0.5) | 2123 | 0.95 | the wall covers the character even though the character stands south of the wall line: the wall's pixels are as near as the whole tile's depth box |
     | N at (0, 0) | (0.5, 0.05) | 4693 | 0.85 | |
     | N at (0, 1) | (0.5, 0.5) | 2014 | 1.00 | wall one tile south of the character: covers it |
     | N at (0, 1) | (0.5, 0.95) | 4232 | 0.99 | |
     | N at (0, 2) | (0.5, 0.95) | 77 | 1.00 | |
     | N at (0, -1) | (0.5, 0.05) | 3419 | 0.01 | wall one tile north: behind the character |
     | W at (0, 0) | (0.5, 0.5) | 1211 | 0.99 | |
     | W at (0, 0) | (0.95, 0.5) | 3145 | 0.00 | only at the east edge of the tile the character is in front of the wall on the tile's west edge |
     | W at (1, 0) | (0.5, 0.5) | 2926 | 0.96 | |
     | W at (1, 0) | (0.95, 0.5) | 4713 | 0.88 | |

     Source: oracle, `tests/oracle/render/check_order.py rend-g2 r_order` (frames of rend-g2: `r_order__*`). Lighting is
     off in these scenes (debug option), the player's own camera follows the position inside the tile (projection C1).

**Objects on one tile**

O5. Objects of one tile are painted in the order of the tile's object list: where two sprites of the same tile overlap,
    the one later in the list is on top, whatever their depth pictures say. Measured on six pairs on one tile: table
    then chair (chair on top in 100 percent of 1,921 overlap pixels), chair then table (table on top, 100 percent),
    bed then chair (chair on top, 96 percent of 1,997), chair then bed (bed on top, 99 percent), table then wall piece
    (wall on top, 100 percent of 1,772), wall piece then table (table on top, 100 percent). Source: oracle,
    `check_stack.py rend-g2` (scene `r_order_stack`). For a real map the list order is the order the map file stores
    (floor, walls, then furniture, which is why furniture covers its own tile's walls).
    Open: whether this holds for all depth pictures (tables, beds and chairs use their own pictures), for objects
    with a height (question R-sametile).

**Characters**

O6. Zombies and the player follow O3 and O4. A standing zombie's pose changes between frames (its arms move), so
    two frames of the same scene differ and the pixel test is weaker: the zombie against the N wall on its own tile
    agrees in 79 percent of 2,425 overlap pixels, against the W wall one tile east in 100 percent of 4,024 (the wall
    is wholly in front in both frames). Source: oracle, check_depth.py (rend-g2 `r_order_zombie`).
O7. A soft dark ellipse is drawn under a character (the blob shadow, see pictures `r_order__A_empty_visible`); its
    extents are not measured here. Corpses, floor items and other shadows: not measured (questions R-items, R-shadow).
    An item lying on a square that also holds furniture is not drawn at its own place in the observed scene (it
    disappears behind the table); `r_order_items` cannot settle item heights because a placed item at a height falls
    to the floor after a few seconds (question R-items).

**Alpha and fades (objects of the translucent pass)**

A1. Every object has a current alpha (0 to 1) and a target alpha for the player; the picture uses the current alpha and
    the current alpha moves toward the target every frame. Observed targets in the object listings of the
    `r_indoor`, `r_doorway` and `r_roof_z1` scenes (golden rend-g3, field `visibility.squares[].objects`):
    - a door and its door frame in a wall that is cut away for a player inside the room: target 0.4 (two objects at
      the east wall of the room, alpha still 1.0 in the frame: the listing shows the object, not the pixel);
    - roof sprites of the building above and around a player who stands inside or on a roof: target 0.05 (the
      lowest value, 24 sprites in `r_roof_z1`, 15 in `r_indoor`);
    - windows: targets of 0.1, 0.308 and 0.412 (varies by window; the dependence is not specified: question
      R-windowalpha); curtains behind a window 0.412;
    - furniture in the room that stands in front of the player (south-east side of the room): 0.66 (a sofa, a table
      and a television at the room's near corner; one object type's value is common to the room's near objects);
    - everything else 1.0.
    Source: oracle (values read from the game); the reasons are source only.
A2. Source only (no oracle run yet): an open door (door or openable thumpable that is open) has target 0.6, except
    garage doors; a cut-away door or window whose room has not been seen has target 0; fading objects move toward the
    target by a fixed step per frame (up: 0.07 times the game-speed multiplier per frame, doubled inside a room; down:
    0.02 times the multiplier per frame; the multiplier is 1 at normal speed). The lowest value an object fades to is
    0.05. These constants are read from the original and must be reproduced by a timed oracle scene before use
    (question R-fadespeed).
A3. A tree that stands between the camera and the player fades: when the player stands behind a tree (tile (x + 1,
    y + 1) relative to the player, in `r_tree_behind` of rend-g4) the tree's pixels are almost gone (mean colour
    distance to the tree's own pixels 112 against 31 for a tree beside the player in `r_tree_aside`); the fade is
    toward 0.05 at 0.045 per 30th of a second (source only) and back toward 1 when the player moves away. A tree
    counts as "between" when its tile has x and y not smaller than the player's and its picture overlaps the
    player's stencil area (source only; the area's size is not measured: question R-tree).

## Ranges and edge cases

- Characters on a level above or below an object: the key of O2 and O3 includes 2 z, so a character one level up is
  two units nearer than the same x, y on the lower level. Not measured; no case in rend-g1 to g4.
- A pixel with d = 0 in the depth picture is not drawn (O2). Sprites that have no depth picture: R-flat.
- Roof and upper-level objects: see `spec/render/visibility.md`.
- Equal keys between a character and a tile pixel: the character's pixel wins if drawn later; the order of characters
  against tiles is a separate pass in the original, so treat equality as a rare tie (not measured).

## Randomness

None. A zombie's idle pose changes between frames (not random in distribution terms that matter here).

## Lua-visible API

Class D names that touch these rules: `IsoObject:getAlpha(playerIndex)`, `getTargetAlpha(playerIndex)`,
`setAlpha(playerIndex, value)`, `setAlphaAndTarget`, `IsoGridSquare:getObjects()` (the order of rule O5),
`IsoGridSquare:AddTileObject`, `RemoveTileObject`, `getDebugOptions():setBoolean(name, value)` (needs a client started
with the debug flag; the names `FBORenderChunk.NoLighting`, `FBORenderChunk.RenderVisionPolygon`).

## Harness

Our renderer's version: render the scene files `r_order`, `r_order_stack`, `r_zoom` of `tools/oracle/screen_scenes/`
and compare:
1. Depth: per pixel in the overlap of two things, the same winner as the oracle in at least the measured share of
   rule O2 and O3 (threshold: 95 percent per case; 99 percent for N and W pieces at the decisive places).
   `tests/oracle/render/check_depth.py RUN` is the reference implementation of the comparison; it already runs on our
   frames if the renderer writes `<scene>__<phase>.png` and the same sidecar format.
2. Same tile: `check_stack.py` (at least 95 percent for each of the six pairs).
3. Screenshots in general: a tolerance metric (mean absolute difference of the luma, blurred with a 3 by 3 box,
   over the mask of pixels that no particle, animation or UI changes, at most 4 percent per frame; the two display
   routes of the oracle itself differ by 4 percent RMSE) and no pixel-exact comparison; the screen-position numbers
   of `spec/render/projection.md` are compared exactly.
