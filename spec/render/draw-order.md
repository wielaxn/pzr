# Draw order: what is in front of what

Ledger ids: render.order.depth.001, render.order.sametile.001, render.order.character.001, render.order.layers.001,
render.order.alpha.001
Tier: exact for the depth rule between tiles (per pixel, 99.4 percent of 126,381 overlap pixels, rend-h1; rewritten
2026-11-03 after the first reading of the depth pictures was found wrong); the character rule is open (R-chardepth); the layer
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

D1. (quirk Q024) `media/depthmaps/DEPTH_<tileset>.png` are 8-bit palette images, 219 files. Each holds the depth of the tiles of one
    tileset (or of a shared "preset") in 128 by 256 pixel cells laid out like the tileset's sprite sheet (the cell of
    sprite number n is column n mod 8, row n div 8 for the preset picture that is 1024 pixels wide).
    `media/tileDepthTextureAssignments.txt` (VERSION 1, flat `sprite = sprite` list, 31,700 entries, format in
    `spec/data/tile-definitions.md`) says which depth cell a sprite uses: the cell of the sprite it names (the walls
    `walls_exterior_house_01_0` to `_3` name `preset_depthmaps_01_4` to `_7`).
D2. **How a picture is read (corrected 2026-11-03).** The depth value of a pixel is its **grey level as a graphics card
    samples it, d = grey / 255** (the palette entry the index points to, red channel), not the palette index. In the 187
    palette pictures the entry for index 0 is black and means "not drawn" (the shader discards the pixel: no colour, no
    depth); index 1 is grey 254, and the entries fall by about one grey level per index to grey 61 at index 193. The
    first reading of this spec used the index; that reading is wrong. Numbers: (a) the pictures encode the planes they
    depict. For a wall on the north edge of its tile, a wall on the west edge and a floor, the key `x + y + 2 z` of the
    point each pixel shows (projection W1 and S1) equals `4 (1 - d)` with d = grey / 255 to within rms 0.156 (N wall,
    13,121 pixels), 0.095 (W wall, 12,928) and 0.020 (floor, 4,096), the error being almost a constant offset (+0.155,
    +0.095, +0.020); with d = index / 255 the same comparison is off by rms 1.66, 1.63 and 2.19 (up to 4.0), and on the
    floor the key would fall from 4 at the north corner to 2 at the south corner, the wrong way round. (b) Between tiles:
    in 126,381 overlap pixels of two wall pieces on different squares (42 pair frames, rend-h1 `r_depth_pairs`) the
    grey reading with rule O2 gives the winner in 99.4 percent, the index reading in 93.7 percent, and for squares one
    step apart in x + y (where the picture's slope decides) 98.9 and 98.8 percent against 80.9 and 82.8 percent. Source:
    oracle (`tests/oracle/render/check_depth_pairs.py rend-h1`), class A (the shader `chunkShader.frag` adds the picture's red
    channel to a per-chunk depth and the nearer, smaller value wins; read as data). The other pictures (grey-alpha, colour,
    single grey) are not measured: the renderer takes the red or grey channel the same way and treats alpha 0 as "not
    drawn" (question R-depthmodes, narrowed to those 31 pictures).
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
O2. A tile sprite pixel of tile (x, y, z) with depth value d = grey / 255 > 0 (D2) has the depth key
    `K = (x + y + 2 z) + 4 (1 - d)`.
    Larger K is nearer to the viewer; as a depth-buffer value (smaller wins) this is `chunk term + d` with 0.25 of depth per
    unit of K. Meaning: the tile's depth box runs from its far corner (x, y, z) to its near corner (x + 1, y + 1, z + 1);
    one tile step in x or in y is one unit of key, one level of z is two units; d near 1 is the far end of the box and d
    near 0 the near end. The key is a plain sum, so it also orders across chunk and level borders (the original adds a
    per-chunk term; that is an implementation detail). Source: oracle. Tile against tile: 126,381 overlap pixels, 99.4
    percent (D2 b); the fitted step is at least 0.24 of depth per unit of x + y (0.20 gives 97.5 percent, 0.125 gives 90.9
    percent) and the pictures' own slope gives 0.245 per unit (floor: grey 254 to 129 over 2 units), so 0.25 is used. A
    tile one step in front (x + y larger by one) wins in 98.8 percent of the overlap pixels even though the wall pictures
    slope by up to 0.74 of depth, because the slope runs with the geometry (D2 a). Not measured against the game's own frames: pairs on different levels and pairs across chunk
    borders. The weight 2 for one level of height comes from the wall pictures (D2 a: a wall's key rises by 2 over
    its height of one level, rms 0.156 over 25,000 pixels); a level of z shifts a sprite up by 192 pixels (W1).
O2a. **One tile step is 64 depth levels (added 2026-11-03, renderer seam fix).** Counted in levels of the depth picture's grey
    (0 to 255), the depth of a tile sprite pixel is `64 (x + y + 2 z) + (255 - grey)` (larger is nearer): the same as O2 with the
    step per unit of the key taken as 64 levels, 0.2510 of the depth range, instead of 63.75 levels, 0.25. Two tiles one step apart
    on one plane then have equal depth at the same screen pixel, an exact tie (a roof plane read from tile A at grey g and from
    its neighbour one step on at grey g + 64 gives the same number). Evidence by experiment on `r_doorway` against the stock frame
    `fresh-doorway`: with 63.75 the planes of neighbouring roof tiles differ by a quarter level in the depth pictures, so a faint
    sprite edge pixel (alpha 1 to 12 of 255, depth level present) of a tile drawn first is nearer than the opaque pixel of the
    next tile by 0.004 key and blocks it; the wall behind then shows through as a pixel of the wrong colour, and the roof gets a
    dotted diagonal grid of light dots at every tile edge that the stock does not have (132 pixels of a 200 by 100 pixel roof crop of
    `r_doorway` differ from the stock by more than 30, summed over the channels). Any step of 64 levels or more per key (tried 64 to
    64 + 2.5 percent) leaves 42 such pixels in the crop, all single dark-edge pixels about 15 levels too light; 63.75 to 63.97 levels
    keeps the grid (the effect switches between 63.97 and 64.0 levels per step). The pair measurement of D2 cannot tell the two apart (99.4 percent either way). Source: oracle (frame
    comparison, `tools/parity/render_scene/seams.py` and the roof crops in `.local/renders/seams/`); the number 64 is a fit, class A
    gives no value (the shader only adds the chunk term to the picture's red channel). The tie itself follows O4 (later drawn wins).
    A pixel the sprite draws with a faint alpha counts as drawn for depth like any other: raising the cut-off for depth writes to
    an alpha of 0.1 to 0.9 was tried and made the global scores worse (soft shadows, grass edges and glass blend in the stock).
O3. **Withdrawn (2026-11-03): the character key of the first pass.** The first pass gave a character the key
    `cx + cy + 2 cz + 2 u / 192` (u: pixels above the feet row) and reported 96 percent agreement with the frames of
    `r_order`. Re-measured: of the 20,637 overlap pixels of the player with a wall piece, the wall piece wins in
    98.9 percent whatever the place, and the old rule (with the index reading of D1) agreed only because it predicted
    "wall wins" for all of them (character wins predicted: 0 percent). With the corrected reading (D2) the same character
    key agrees in 71.5 percent and predicts the character in front in 27.5 percent. No linear key of the character's feet
    position and screen row separates the winners (best class-balanced agreement 0.51 over a grid of offsets and slopes).
    What the frames do show is listed in O4a: a wall piece on the character's own tile covers the part of the character
    that overlaps its picture, wherever in the tile the character stands (0.95 at the middle of the tile, 0.85 at its
    north edge), a wall piece one tile north does not, and a wall piece on the tile to the east wins about 0.9. How a
    character's depth is formed (a 3D model is drawn into the same depth buffer) is not specified: question R-chardepth.
    The renderer draws no characters in M1, so nothing depends on it yet.
O4. The nearer key wins per pixel. Tie: the pixel drawn later wins (the depth test accepts equal depth); with O2a the pixels of
    neighbouring tiles on one plane tie exactly, tiles being drawn back to front, so the nearer tile's pixel shows. Source: oracle for
    the same-tile case (O5), which is the equal-key case for objects of one tile.

O4b. **Exact ties and near ties between tiles (added 2026-11-04, from pixel pairs of `fresh-doorway`, `fresh-house-out`, `rend-g3`
    `r_roof_z1`, `fresh-indoor-full`, `fresh-light-full`).** O2 and O4 give the right winner where the depth values differ by a whole level.
    Three places where they were not enough, each seen as a stray pixel and each settled by the stock frames:
    (a) *A tile beside its west neighbour.* Of two tiles on one level that are one step apart in x, the one with the larger x wins
        over the pixels the other drew, whatever the depth pictures say, where the two overlap. Pairs of opaque pixels of two
        ground-level tiles one step apart in x, the two sprites' colours clearly different and the stock showing exactly one of
        them (6,177 pairs in `fresh-doorway` and `fresh-house-out`): the larger-x tile shows in 99 percent, also in the 34 pairs where
        the key rule says the smaller-x tile is nearer by 1 to 32 levels (the stock shows the larger-x tile in all 34). One step
        apart in y there is no such rule (the later tile shows in about 70 percent, whatever the depth). The visible case: the
        viewer-left leg of the right plastic chair, whose leftmost pixel column has the far end of its depth picture (grey 255) and lay
        21 to 32 levels behind the table leg on the tile one step west; the stock draws the chair's pixels there (244 white leg pixels,
        ours had 217; 27 wrong pixels of 140 in the leg's strip, 0 after the rule). The rule covers sprites with a depth picture only;
        the flat ground of a tile does not take part. It was not measured for sprites two or more tiles apart. A depth key that simply
        weighs x more (1.5 or more per tile step) was tried and rejected: it fixes the chair leg and made `r_roof_z1` (roofs against
        the ground of other tiles) far worse (109,912 to 165,822 pixels more than 40 of 255 off the stock).
    (b) *Roof-edge sprites win exact ties.* The sprites of the sheets `roofs_accents_*` (the dark band, gutter and eave along the edge of a
        roof) win an exact depth tie against the wall pixels of neighbouring tiles, and among themselves the tile further north wins.
        Seen on the lower roof edge of `r_doorway` and `r_house_out`: one pixel per tile step along the edge where a wall pixel
        (grey 124 in its picture, one tile step behind) and the accent pixel (grey 60) have exactly equal depth: ours showed the wall
        pixel (light yellow, 113 of 255 against the stock's 36) at 8 places on `r_doorway` and 6 on `r_house_out`; the stock shows the
        accent. The stock also has one faint accent pixel (alpha 12) that blocks the opaque accent pixel of the next tile on the
        overhang (frame pixel (515, 285)), which the "northern accent wins" part reproduces.
    (c) *Level above wins ties.* A pixel of an upper level wins an exact tie against a pixel of the level below (385 of 385 exact ties
        in `r_roof_z1`; `fresh-doorway`: ceiling against wall).
    Open (question R-tieorder): other exact ties between opaque ground-level pixels one step apart in y. In the sample of 27 (four
    scenes) 23 went to the earlier tile in the stock; which sprite pairs they are, and whether a rule like (b) covers all of them, is
    not known. Tried and rejected: giving every ground-level tile a vanishing southward disadvantage (fixes the same 8 + 6 specks but
    leaves about 500 pixels of the other roofs and wall tops worse and about 110 better), and pushing faint (alpha below 1) pixels half a
    level farther (made `r_doorway` worse by 36 pixels). Effect of (a) to (c) on the harness: the 8 and 6 specks and the chair leg's wrong
    pixels go to 0; the thin-line score of `r_doorway` goes 40.1 to 39.3 and of `r_house_out` 36.0 to 35.3; no shot's RMSE or SSIM got
    worse. Source: oracle (`fresh-doorway`, `fresh-house-out`, `rend-g3`, `fresh-indoor-full`, `fresh-light-full`; the pairs were
    counted with the `--ties` and `--probe` options of the offscreen example and `tools/parity/render_scene/`), class A (depth pictures).

**Outcomes for a character against a wall piece (reference table)**

O4a. (observations; the rule behind them is open, O3) Wall pieces used: `walls_exterior_house_01_1` (a wall on the north edge of its tile, "N") and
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

O6. Zombies and the player are drawn alike (O3, open). A standing zombie's pose changes between frames (its arms move), so
    two frames of the same scene differ and the pixel test is weaker: the zombie against the N wall on its own tile
    agrees in 79 percent of 2,425 overlap pixels, against the W wall one tile east in 100 percent of 4,024 (the wall
    is wholly in front in both frames). Source: oracle, check_depth.py (rend-g2 `r_order_zombie`).
O7. A soft dark ellipse is drawn under a character (the blob shadow, see pictures `r_order__A_empty_visible`); its
    extents are not measured here. Corpses, floor items and other shadows: not measured (questions R-items, R-shadow).
    An item lying on a square that also holds furniture is not drawn at its own place in the observed scene (it
    disappears behind the table); `r_order_items` cannot settle item heights because a placed item at a height falls
    to the floor after a few seconds (question R-items).

**Alpha and fades (objects of the translucent pass)**

A1. (quirk Q025) Every object has a current alpha (0 to 1) and a target alpha for the player; the picture uses the current alpha and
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
    - everything else 1.0; in a fresh world (nobody has stood inside the building) every roof sprite is at alpha 1.0 with target 1.0
      (65 of 65 roof objects in `fresh-doorway`), where the old golden of the same scene shows 24 of 65 left at 0.06 by earlier scenes of
      its run (question R-roofhistory answered: the alpha of an object nobody faded is 1.0; how fast a faded one comes back is
      still R-fadespeed).
    Source: oracle (values read from the game); the reasons are source only.
A2. (fade steps now measured for windows and roofs: `spec/render/cutaway.md` C16; targets of cut objects C11 to C14.) Source only (no oracle run yet): an open door (door or openable thumpable that is open) has target 0.6, except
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
1. Depth between tiles: render the scene `r_depth_pairs` and run `tests/oracle/render/check_depth_pairs.py` on our frames
   (it reads `<scene>__<phase>.png` only): the winner in each overlap pixel must be the oracle's in at least 99.0 percent of
   the pixels per x + y difference and 99.4 percent overall (the measured values; thresholds only tighten). The character
   comparison `check_depth.py` is withdrawn with O3 (it still reads the index).
2. Same tile: `check_stack.py` (at least 95 percent for each of the six pairs).
3. Screenshots in general: a tolerance metric (mean absolute difference of the luma, blurred with a 3 by 3 box,
   over the mask of pixels that no particle, animation or UI changes, at most 4 percent per frame; the two display
   routes of the oracle itself differ by 4 percent RMSE) and no pixel-exact comparison; the screen-position numbers
   of `spec/render/projection.md` are compared exactly.
