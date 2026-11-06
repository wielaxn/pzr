# Objects: where an object's sprite is drawn, which objects are lifted, and the order of furniture

Ledger ids: render.objects.place.001, render.objects.beds.001, render.objects.stack.001, render.objects.translucent.001, render.objects.door.001,
render.objects.depthhole.001, render.objects.door.open.001
Tier: exact for P1, P2, T3, T4 (numbers measured on whole scenes); T1 and T2 are measured as pixel outcomes (two models
compared, below); D1 to D3 are measured but not explained (open)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

Ordinary objects (furniture, appliances, fixtures, wall hangings, window and door frames, curtains) are drawn as flat
sprites at the default placement of `spec/render/projection.md` S1, with two exceptions this spec adds: an object that
stands on a table is lifted by the table's surface height (P2), and doors are drawn from a model, not from the flat
sprite, so a west-facing closed door differs from its sprite (D1 to D3). Furniture is also ordered by a rule of its own:
most furniture tiles are painted in a later pass, in square order, instead of by depth against each other (T1 to T4).
The measurements come from seven whole buildings seen from inside (scenes `r_int_*`, runs `int-g1`, `int-g2`), the doorway
scene (`fresh-doorway`) and the furniture pair scene (`r_furn_pairs`, run `pairs-g2`). What a placement rule left out in our
renderer shows in the owner's reports: the phone on its nightstand, lamps and televisions on tables, the chair leg next to
the table in `r_doorway`, the darker door of `r_doorway`. Provenance: `spec/PROVENANCE.md`, entry `spec/render/objects.md`.

## Inputs

- Per object: the sprite name, the sprite's properties (`IsTable`, `IsTableTop`, `IsSurfaceOffset`, `Surface`, `CounterTop` spelt as in
  `spec/data/tile-definitions.md`), and the tile companion data (`tileGeometry.txt` property `Surface`, property `Translucent`;
  `spriteModels.txt`), `spec/data/tile-definitions.md` C5, C6.
- The order of the objects of a square (`spec/data/map-files.md` O6, O14).

## Outputs

The screen position of each object's sprite (and of the sprites attached to it, `spec/render/overlays.md`), and the order they
are painted in.

## Rules

**Placement**

P1. The sprite of an ordinary object is placed by S1 of `spec/render/projection.md` and nothing else: top-left of the trimmed image at
    (north corner of the square) - (64, 192) + (the sub-texture's offsets), whole pixels, no fractional offset. Beds, multi-tile
    pieces (each tile of a table or a bed is its own object with its own sprite), wall hangings (clock, notices, flag,
    posters), window frames, curtains and sinks are placed this way. There is no extra offset for a wall-mounted object and none for a
    multi-tile object. Source: oracle, `tests/oracle/render/check_object_placement.py` (and its fractional version) on `int-g1`
    (seven buildings) and `fresh-doorway`: of 69 sprites that are fully visible (not faded, not covered) and are not doors, 63
    lie within 0.5 pixel of the S1 position (the search is in steps of 0.25 pixel; the final pass's one-sixth pixel shift,
    `spec/render/final-pass.md` F2, is 0.17 and is the baseline), and our renderer's frame of the same scene agrees with the
    stock on the same 63 (shift 0 for both). The other six are listed in P2 (two lamps) and in Ranges (a light switch, two unexplained).
    The owner's report that beds and clocks are placed wrong at sub-pixel level is **not confirmed for beds and clocks** (origin; the bed sprites themselves are checked in B1 to B4):
    `furniture_bedding_01_44` to `_47`, `furniture_seating_*`, `furniture_tables_*`, `location_community_school_01_33` (the
    clock) are at the S1 position in the stock and in ours to within a quarter pixel. What is wrong in ours is P2.
P2. (stack offset) **An object that stands on a table is drawn higher or lower than S1 by twice its height offset in pixels.**
    Per square, walk the objects in list order, keeping "the table" (none at first):
    - an object is *stackable* when it has `IsTable` and no `CounterTop`, or has `IsTableTop`;
    - `own` = the object's `Surface` when it has `IsSurfaceOffset`, else 0;
    - the height offset `h` of a stackable object is `h = h_table + surface_table - own` when a table was seen before it on the
      square, else `h = -own` (`h_table` and `surface_table` are the table's own `h` and its `Surface`); an object that is not
      stackable has `h = 0`;
    - an object with `IsTable` (counter tops included) becomes the table for the objects after it.
    The sprite, its overlay sprite and all sprites attached to it (`spec/render/overlays.md`) are drawn **2 h pixels higher**
    (screen y minus 2 h; h negative lowers the sprite; one unit is 1/96 of a level, 2 pixels at the base scale). The `Surface`
    of a sprite is the value the client holds after the companion file overrode it: a tile listed in `tileGeometry.txt` with a
    `Surface` property takes that value over the tile definition's (`spec/data/tile-definitions.md` C5: 1176 stock tiles). This
    is why a nightstand of the definition value 34 holds 35 and a phone (34) on it is lifted by 2 pixels, and why
    counters (35 to 36 in the file) leave a sink (34 to 36 in the file) unlifted. Examples measured on the stock (field `ry`
    of `visibility.squares[].objects`, listed by the game for every object): phone `location_business_office_generic_02_0` on the
    nightstand `furniture_storage_01_49`: h = 1; television `appliances_television_01_2` on a low table (18 in the file, 15 own): h = 3;
    the plant `vegetation_indoor_01_0` on a round table of 27 (34 own): h = -7; the stove `appliances_cooking_01_24` (32 own) on a
    counter of 36: h = 4; lamps `lighting_indoor_01_9` on storage furniture (23 in the file): h = -11; an object with
    `IsSurfaceOffset` and no table below it (`location_shop_mall_01_67`, 16): h = -16 (drawn 32 pixels lower).
    Source: oracle. (a) The prediction equals the game's own value for **16,568 of 16,568 objects** of the seven buildings of
    `int-g2`, 37 of them nonzero (`tests/oracle/render/check_stack_offsets.py int-g2`). (b) The pixels agree: phone -1.75
    (predicted -2), lamp `lighting_indoor_01_41` -1.75 (-2), lamp `lighting_indoor_01_11` -2.00 (-2), lamp `lighting_indoor_02_10`
    +2.25 (+2), each measured from the sprite in the frame at 0.25 pixel resolution with the final pass's 0.25 baseline
    taken off (error at the best offset 0.5 to 2.6 of 255 against 4.7 for the phone drawn unlifted in our frame); two televisions
    `appliances_television_01_7` (h = 3) at -6.00 (-6). Ours draws every one of these at h = 0: the phone sits 2 pixels low in
    ours (`tests/oracle/render` crop in the report).
P3. A sprite that takes another sprite's place when stacked (`StackReplaceTileOffset`, `spec/data/map-files.md` O14) is
    replaced before the offset is computed; the offsets use the replacement's `Surface`. Source: oracle (the listing shows
    the replacement's name).
P4. Removing the table from a square takes its `Surface` off the objects above it again; nothing is cached. Source only (game
    code), no stock scene removes a table.

**Beds and other multi-tile furniture (owner check, 2026-11-04)**

B1. The sprite drawn for each tile of a bed, sofa, wardrobe, double counter or table is the one the map file placed on that tile; nothing chooses a half, a mirror
    or a rotation at draw time. A bed is 2 by 2 tiles (large) or 1 by 2 (single, twin): each tile is its own object with its own sprite, the sprite grid
    (`SpriteGridPos`, `spec/data/tile-definitions.md` M6 to M8) and `Facing` only say which tile it is, and every bed of the seven buildings has all the tiles of
    its grid on the squares the grid names (`Large Oak` S: `_45` at (x, y) grid 0,0, `_44` at (x, y+1) 0,1, `_47` at (x+1, y) 1,0, `_46` at (x+1, y+1) 1,1; likewise
    `Large Modern` E `_30/_28/_31/_29`, `Fancy` N `_69/_68`, `Large Fancy` W `_82/_80/_83/_81` and S `_4/_7/_6`, `Blue` S `_9/_8`, `Twin` S `_38`). Source: oracle,
    `tests/oracle/render/check_beds.py int-g2 DIR` and the listing of `int-g2`.
B2. Measured on all 46 bed tiles of the seven buildings (7 stock listings, scenes `r_int_*`): **the sprite name of every tile is the same in our frames' squares listing
    (46 of 46)**; none of the 46 bed objects carries an overlay or attached sprite (`ov` and `at` empty), so no blanket or pillow sprite is chosen. Likewise 64 of 64
    sofa and chair tiles (`furniture_seating_indoor_*`), 61 of 61 storage and wardrobe tiles, 42 of 42 shelves, 78 of 78 counters, 59 of 59 tables, 85 of 85 appliances,
    21 of 21 sinks. So the bed, sofa and wardrobe **sprites, variants, rotations and halves in ours are right**.
B3. Pixels: of the 51,637 pixels of bed sprites that the stock frame shows as the bed's own colour (33 tiles fully inside the window), ours draws 26,833 alike; of the
    24,804 it does not, **24,701 (99.6 percent) lie under a wall, roof, ceiling or window sprite that ours draws and the stock cuts away** (cut-away walls, `visibility.md` B2,
    not implemented) and 103 pixels are other. Faded beds (current alpha 0.66, the cut-away furniture of the player's room) are drawn by the stock at that alpha (`draw-order.md` A1). Uncovered
    bed pixels differing by over 40 of 255: 0 to 25 per tile except a twin bed seen through a window (489 of 829, the window glass) and `Blue` `_9` (166 of 539).
    The same for other families (stock-visible pixels, share under ours' walls): sofas 48,659 (93 percent), storage 78,624 (99.9), shelves 19,405 (99.9), counters 45,598 (83),
    tables 41,660 (82), appliances 34,871 (75), sinks 3,365 (43): the rest is the stack offset (P2: sinks on counters, stoves, televisions) and overlays (`overlays.md`).
B4. What does differ on beds: (a) **floor items lying on beds**: 12 of the 46 bed tiles carry one (7 pillows, a paperback, a pair of socks, a toy, a T-shirt, a jacket, at the bed's
    surface height 0.302 level = Surface 29), the stock draws them (`items-on-surfaces.md`), ours draws none; so a made bed has its pillow in the stock and not in ours; (b) the
    cut-away walls in front of the bed; (c) the faded alpha of beds in the near room. There is no wrong-bed-sprite defect.
B5. Regression case `r_doorway`, window 2 (owner crop `.local/renders/interior/doorway_windows_stock_ours_7x.png`, box x 450 to 520, y 305 to 400): what shows
    behind the glass is **not a bed**: the sprites covering that box are the floor, the television `appliances_television_01_2` on the low table `furniture_tables_low_01_16` of (10699, 9385), the plant
    `vegetation_indoor_01_18` at (10699, 9384), the curtain `fixtures_windows_curtains_02_13` and the window frame, in stock and in ours alike (11 sprites; ours adds only the window detail sprites
    `fixtures_windows_detailing_01_24` and `_25`, which sit on the wall, outside the glass). The difference in the crop is the television: in the stock it is lifted by 6 pixels (height offset 3 from P2: table
    18 on the client against own 15; the listing of the same square in `int-g2` reads `ry=3`), ours draws it at 0, which changes the top-left edge of the white block. Its overlay name
    `appliances_television_01_18` is in no texture pack, so nothing is drawn for it in either (the television overlay names `_17`, `_18`, `_23` are missing textures, `overlays.md` V9).
    Source: oracle (sprite coverage of the box in both listings; the stack rule is exact for this square).

**Order of furniture (the translucent layer)**

T1. A tile whose companion tile geometry has the property `Translucent` (16,560 of 22,080 stock geometry tiles: nearly all furniture,
    appliances, containers, shelves, fixtures) is not drawn with the ordinary objects of its chunk. It goes into a later pass
    of the same level, which writes no depth and tests against the depth the earlier objects wrote. So two such objects
    never hide each other by depth: the one painted later covers the other wherever both have a pixel the depth test of the
    ordinary layer accepts. Source: class E read (layer choice by the depth flag bit 2; the translucent pass runs with the
    depth mask off); oracle for the effect (T3).
T2. Order inside that pass: chunk by chunk; inside a chunk the squares sorted by y, then by x (smaller first); for each square its
    translucent objects in list order, then its floor items, then its translucent objects attached to the south-east faces,
    then its cut-away outlines. Objects that fade (target alpha below 1) and objects that are not in the flagged tiles
    (windows, doors, curtains) are in the same pass. Source: class E read; oracle for the same-row case (T3). Open: the
    order of chunks against each other (question R-translucent-chunks), and floor items against objects (R-items-order).
T3. Measured outcome 1 (the `r_doorway` chair): the white plastic chair `furniture_seating_outdoor_01_17` at (10701, 9379) and
    the table piece `furniture_tables_high_01_47` at (10700, 9379) overlap in 18 pixels of the chair's left leg (screen x
    926, y 271 to 299 in `fresh-doorway`); the stock shows the chair in **all 18**. The model "every sprite writes depth,
    nearer wins" predicts the table in all 18 (this is what our renderer draws: the leg loses its left pixel column, 28
    pixels, luma 106 to 108 where the stock has 216 to 217). The model of T1 and T2 (the chair's square comes later in the
    row) predicts the chair in all 18. `tests/oracle/render/check_translucent_order.py fresh-doorway r_doorway 905 220 1010 345`.
T4. Measured outcome 2 (placed pairs): in `r_furn_pairs` (run `pairs-g2`; two furniture pieces, or a wall piece and a chair, on
    neighbouring squares, 56 frames, 20,618 pixels where both are opaque and of different colour) the depth model gives the
    stock's winner in 99.4 percent (20,492) and the T1 model in 99.8 percent (20,582); the 90 pixels the T1 model gains are
    in the pairs with the chair beside or behind a table piece in the same row or column (`chair_tbl` -1/0: 174 against 192
    of 192; `bed_chair` +1/0: 874 against 907 of 907). Our renderer's frames of the same scene equal the stock's (at most 25
    differing pixels in thousands per frame), so a regression test must use real map squares: the `r_doorway` chair, not the pair frames.
    `tests/oracle/render/check_furn_pairs.py`.
T5. (quirk Q070) The depth picture of a sprite can have a pixel with alpha 0; the game does not draw that pixel at all (no
    colour, no depth), so whatever is behind shows through. The chair `furniture_seating_outdoor_01_16` has one such pixel in
    the top rail, at picture cell (63, 148), which is sprite pixel (37, 8), screen (703, 308) in `r_doorway`: the sprite's own pixel there is opaque
    (171, 171, 158, alpha 255) but the brown wall behind shows in the stock and in ours (the reproduction is free when the
    depth picture is read as D2 of `draw-order.md` says: alpha 0 is not drawn). Source: oracle (stock pixel (96, 73, 47)).

T2a. **Order of chunks in the late pass (R-translucent-chunks, source only, 2026-11-05).** The late pass of one level draws the chunks that have such squares one chunk at a time, the whole set
    of a chunk (its squares in row then column order, T2) before the next chunk; the chunk order is the order in which the chunks were met in the frame's scan of the visible chunk grid:
    chunk column (x, west to east) as the outer loop and chunk row (y, north to south) as the inner one, so a chunk with a larger x is drawn after (over) one with a smaller x, and in
    one column a larger y is later. This is the order of the chunk grid, not the screen order. Pieces on two sides of a chunk border therefore cover each other by that order, and the late
    pass of a chunk does not see the other chunk's objects. Oracle status (2026-11-05, `tests/oracle/render/check_latepass_members.py` does not test it; a script of the session did): in 1,058 pairs of late sprites on squares of two neighbouring chunks, seen in 10 golden runs (639 differing in chunk x only, 346 in chunk y only, 73 diagonal with the same sign), the sprite on the later square (larger chunk x, or larger chunk y) is the one shown in 76.5, 74.9 and 70.0 percent of the pixel-wise decided pairs, against 72.1 percent for pairs inside one chunk (4,124 pairs): the same rate, so nothing here contradicts T2a, and nothing confirms it either, because all three orderings agree on every pair that exists in the frames. **No pair with chunk x larger and chunk y smaller (opposite signs) exists in any frame**, which is the case that tells T2a (x outer) from y-outer or from a global row order; it needs a purpose-built scene (open, `R-translucent-chunks`). Source: class E (paths only: the frame-buffer render cell source, the chunk scan and the late-pass loop).

**Doors**

D1. Doors and door pairs with a sprite model (`spriteModels.txt` rows `runtime = standard_door ...` and `pair_door ...`,
    `spec/data/tile-definitions.md` C6) are drawn from the model, lit by the model shader, not as the flat sprite. For a closed
    **north-edge** door (`standard_door n closed`) the pixels equal the flat sprite put through the final pass: nine doors,
    `fixtures_doors_01_5` (three), `_13`, `_45`, `_53` (three), `_57` (error 2 to 6 of 255, luma difference -7 to +2, lit and unlit squares alike). Source: oracle.
D2. For a closed **west-edge** door (`standard_door w closed`, `pair_door ... w closed`) the pixels are **not** the flat sprite: the luma is
    higher by 25 to 28 of 255 (five doors outside any cut-away wall: `fixtures_doors_01_44` three times, sprite 181, stock 206 to 208, ours 180.9;
    `_36`: 29 to 55; `fixtures_doors_02_4`: 47 to 74), per row band of `_44` +33 to +39 of 255 after the final pass (a fit before the pass
    gives +0.12 to +0.14 of 1 with a slope of 0.92 to 0.98), and the picture does not
    equal the sprite at any whole-pixel shift (error 25 to 37 of 255 at the best shift). The stock door of `r_doorway` is
    17 percent brighter (206.9 against 171.8 over x 595 to 628, y 330 to 395) than ours; the siding beside it (146.5 against 146.9) and the
    brick (157.9 against 162.4) agree, so this is the door only, not the light. The extra brightness does not follow the square's light value in the sidecar (squares of light 1.00 gain +25 and +27, 0.67 gains +25, 0.94 gains +27, 0.00 gains +28); whether the stock draws the door twice is not measured. The brightness is not a gain on the sprite (a
    dark door gains as much as a light one: additive), and with the lighting off the model shader's ambient is full, so the
    light does not explain it. The cause is D2a (answered 2026-11-05); do not
    tune a constant into the flat sprite. Open doors (target alpha 0.6, `standard_door ... open`) and doors seen through a
    cut-away wall differ more and are not specified. Source: oracle (seven closed west doors in `fresh-doorway`,
    `fresh-house-out`, `int-g1`; the cut-away doors and the doors the cut-away walls cover are excluded).
D2a. **Why the closed west door is brighter (R-doormodel answered).** A door with a sprite model is drawn as a 3D mesh (the install's
    `media/models_X/IsoObject/door_w_se.glb` for the west edge, `door_n_sw.glb` for the north edge; pairs use the `door_pair_*` meshes) skinned
    with **one sprite of its sheet: the sprite two places after the first of its group of four** (the group is a row of the sheet in blocks of four
    columns: west closed, north closed, west open, north open, as the `runtime = standard_door ...` lines of `spriteModels.txt` list them), whatever
    the edge or state; so the skin of every door of a group is the picture of its **west open** sprite. The model is drawn with its own shader
    (`media/shaders/door.frag`: texture times tint times the clamped sum of ambient and lights, alpha applied to the colour). With the lighting
    switched off (the debug option of these scenes) the ambient is full and no light is set, so the mesh shows the skin's colours unshaded.
    Now the sprite pictures: the flat **north closed** sprite is the picture of the same mesh with the same skin, so it has the skin's brightness, but
    the flat **west closed** sprite was drawn darker (shaded as a face turned from the light), so the model shows a brighter west door than the
    flat sprite. Evidence: over the 29 door groups of the two sheets `fixtures_doors_01` and `_02` that have all of the four sprites, the mean luma of the skin sprite
    (opaque pixels) minus that of the north closed sprite is -0.7 (10th and 90th percentile -1.5 and +0.2), minus that of the west closed sprite is
    +19.3 (13.0 and 39.9); for `fixtures_doors_01_44` (the `r_doorway` door) the skin `_46` has luma 196.5, `_45` 196.9, `_44` 168.5, and the
    stock door measures 198.4 (scene picture, opaque interior eroded by two, `fresh-doorway`; 197.9 to 198.4 in 24 more frames whatever the
    square's light value from 0.498 to 1.0), that is the skin plus 1.9 and the flat sprite plus 29.9 (the earlier +25 to +28 was on the
    final-pass picture). `_4` (skin 74.6, flat 56.9): stock 75.9 to 77.2; `_36` (skin 55.7, flat 40.9): stock 63.7. A fit of the stock door
    pixels on the flat sprite gives slope 0.99 and an offset of +31 (residual 6.4): the difference is additive because the shading
    baked into the west sprite is a dark wash, not a gain. The north closed sprite mirrored left to right and placed at the west door's place is
    within a mean absolute error of 7.0 of the stock door (the flat west sprite: 30.5), so the model's picture is close to that mirror. Source:
    oracle (the frames above, `tests/oracle/render/check_edges.py`-style inversion; the sprite luma table is computed from the pack), class A
    (`SpriteModel` runtime rows in `spriteModels.txt`, `door.frag`), class E read for the skin index (confirmed by the luma table above) and the model parameters (source only: scale 0.6667, translate
    (-0.469, 0, -0.375) and turn 90 degrees for the west mesh, (-0.383, 0, -0.445) and no turn for the north mesh; the animation `Open` at time 0 for
    a closed door), `media/models_X` data.
    Lit frames: with the lighting on the same shader adds one directional light (a quarter of the square's ambient times 1.5, from the front) to the
    ambient and clamps the sum to 1, so a door on a fully lit square equals the skin and a darker square is the skin times the square's light (source only,
    not measured; the only lit frames with a visible west door have the door on a square of light 0).
    Verdict: **not a deliberate brightening rule**; an emergent result of drawing a model whose skin is brighter than the hand-shaded flat
    picture of one of its states. It is nevertheless what the stock shows at every closed west door in every frame (every frame measured), so a faithful renderer draws the door from the skin, not from the flat west sprite. Open doors and doors seen through a cut-away
    wall are not measured.
    **Built (2026-11-05, implementer; ledger `render.objects.door.001`, switch `west_doors_from_skin`):** a closed west-edge door sprite (the tiles whose
    `spriteModels.txt` runtime text ends in `w closed`) keeps its own shape, alpha and depth picture and takes its colours from the closed north-edge sprite of its
    group (the next tile of the group of four), turned left to right about the middle of the 128 pixel frame and moved 2 pixels to the left (the west sprite's left edge lies
    2 pixels left of the mirror of the north sprite's in 19 of 29 groups of `fixtures_doors_01` and `_02`, 1 pixel in 7, 3 in 2, 0 in 1, and its right edge 2 pixels in 26; the best fit on the `r_doorway` door is 2:
    mean absolute error 9.0, 7.1, 8.3 per channel at 1, 2, 3). Pair doors use the same rule (their west closed and north closed sprites sit in the same places of the group).
    Only doors drawn whole and at alpha 1 take it; fading doors and doors seen through a cut-away wall keep the flat sprite (not measured). Result on `r_doorway`, door patch
    x 595 to 627, y 330 to 394: mean luma 206.6 stock, 171.8 flat sprite, 203.9 now; mean absolute error per channel 34.8 to 7.1; pixels more than 40 of 255 off the stock 745 to 8.
    Not built: the mesh itself; the stock's extra +2.7 luma over the skin (D2a "skin plus 1.9"); open doors.
D3. Classification for the registry: this is behaviour of the original's model path, not an accident of its sprite path, so the
    faithful result is the stock's brighter door; a clean implementation that draws only the sprite would draw the darker door.
    Registry row Q076 (updated 2026-11-05: cause known, kept).

**Doors at world start: which are open (R-dooropen answered 2026-11-05)**

D4. The map files hold every door closed: the placed sprite of each of the 55 map doors in the scenes is a closed picture. A door that is open at world start
    shows the picture two places after the placed one in its sheet (placed `fixtures_doors_01_0` shows `_2`, `_1` shows `_3`, `_4` shows `_6`, `_5` shows `_7`, `_13`
    shows `_15`, `fixtures_doors_02_4` shows `_6`); the open pictures carry the tile flag `open` in the tile data (`tiles_dump`), the closed ones do not. Seen in 148 open
    door states (door in run): 0 to 2 in 56, 1 to 3 in 24, 4 to 6 in 30, 5 to 7 in 16, 13 to 15 in 11, 02_4 to 02_6 in 11. Double doors (offset 4) and garage doors (offset 8) are
    in no scene (source only). Source: oracle, `tests/oracle/render/check_door_open.py` over 77 golden runs (`int-g1` to `int-g3`, `cut-g1` to `cut-g5b`, `ero-*`, `dwell-*`, `fresh-*`).
D5. The state is drawn once per run. Every scene of one run lists the same state for a door (214 door-run pairs seen in two or more scenes, 0 differ), while different runs
    of the same world seed (`pzr`) differ: the state is not part of the map or the seed. Example: the seven interior doors of the house `r_int_house_b2` read, over 24 runs (a few
    saw only three or five of them), every seen door closed in 7 runs, and between 1 and 7 open in the other 17. Source: oracle (same checker; the table of door by run is `check_door_open.py --doors`).
D6. A door is **never opened by this pass** (counts are door-runs, doors in brackets): in a building that holds a spawn point of the map's `spawnpoints.lua` (the player's
    own start house; 227 door-runs, 0 open, 11 doors), in a building without a room named `bedroom`, `bathroom` and `kitchen` or `livingroom` (offices, garages, sheds, storage;
    158 door-runs, 1 open, 19 doors), and a door between the building and outdoors (one side has a room, the other has neither a room nor a roof above it; 142 door-runs, 1 open,
    7 doors). A porch with a roof over it counts as inside, so the door from a roofed porch into the house is an interior door (`02_4` at 10659, 9417 is open in 6 of 6 runs; 10660, 9391 in 3 of 7).
    The 2 exceptions (a shed-greenhouse door in one run, a house back door in one run of 34) are the rare other building stories of the game, which can open doors, and are
    not part of the rule. Source: oracle (counts), class E read for the building conditions (spawn house, the three room names, exterior test; confirmed by the counts).
D7. Every other door (an *eligible* door: 18 doors in 4 buildings, 261 door-runs, 146 open) is, per building and run, either left alone or drawn independently:
    in 8 of 49 building-runs (16 percent) every eligible door of the building stays closed; in the other 41 building-runs each eligible door is open with probability
    about 0.66 (measured 129 of 183 = 0.705, standard error 0.034; the per-building-run counts of open doors are 1 of 3 in 4 runs, 2 of 3 in 12, 3 of 3 in 7; 3, 4 of 5 in 3 and 3;
    3, 4, 5, 6 of 7 in 2, 3, 1, 6). The 0.66 and the 16 percent are consistent with the game's rule read in class E (each interior door of a house is toggled with probability 66 percent when
    the building is first seen; about one house in nine gets another story instead; the "all closed" runs also include houses that are unlucky or ruled out) but the 16 percent
    is a measurement with a wide interval (8 of 49: 7 to 29 percent), not a confirmed constant. Locked doors are toggled too (the lock is separate). A barricaded door is not
    toggled (no scene holds one). Source: oracle for the numbers; class E read for the 66 percent and the building choice.
D8. When it happens: the first time the building is seen by the server while a player is in the world and no one has been inside it. So in an engine the state belongs to the
    world generation of a building (`pz-world`, with the other random building contents), not to the renderer, and a loaded save keeps what it saved. A render scene that wants
    the stock's picture for a given run reads the states from that run (`check_door_open.py --states RUN` prints x, y, z, placed sprite, listed sprite, open for every door of
    the run); a render scene that wants any plausible picture draws D7. Parity of the states is statistical (distribution D7), not exact.
D9. How an open door is drawn: the open picture, blended at about 0.6 although the object listing shows current alpha 1.000 and target 0.6 at the time of the shot. Fit of
    the stock scene picture on the open sprite's opaque pixels (luma slope, unoccluded doors): 0.57, 0.69, 0.56, 0.47, 0.48, 0.75 (mean 0.59) with a positive offset (the floor behind
    shows through); the 8 other measured open doors are partly covered by other sprites. Target alpha of an open non-garage door is 0.6 on a square the player sees (`cutaway.md` C11; in
    the interiors 40 of 46 listings), 0.4 or 0 on cut squares, and 1.0 in frames where the door is far from the player (`ero-e0`). The door model of D2a does not apply to open doors in
    the scenes (an open door swings in the doorway, its picture is the sheet's open sprite). Unmeasured: the fade-in time of a door that has just opened.
D10. Ours: draws every door closed (D2a brightness, closed picture), which makes `r_int_house_b2`, `r_int_office`, `r_int_items_office` and `r_indoor` differ by the open doors
    (RMSE 7.6 to 8.2, 9.6, 5.3, 18.9). Implementation plan: read the per-run states (D8) for the harness scenes, draw the open picture at alpha 0.6 (D9), and give `pz-world` the
    building pass of D6 and D7.

## Quirks

T5 is Q070 (kept; confirmed here: the pixel is a hole in the depth picture, not in the sprite). D2 is Q076. The stack offset (P2) is not a quirk. The one-pixel-higher light switch in Ranges is open (R-switchpx).

## Ranges and edge cases

- A light switch `lighting_indoor_01_1` (the west-wall switch, switched on) is drawn 1 pixel lower in the stock than S1 in both
  scenes it appears in (`r_int_house_a` 10694, 9382 and `r_int_house_b6` 10654, 9374); the north-wall switch `_0` is not. Cause not known (the on and off
  pictures of a switch are two sprites; question R-switchpx).
- `industry_01_11` (office, 10631, 9387) is +1.0 px right and +1.0 low in the stock; one instance, not explained.
- Objects not in a square of the player's view (outside the loaded area), and faded objects (cut-away furniture of the player's room
  at target alpha 0.66), were left out of all counts above.
- A table with nothing on it leaves `h = 0` for every other object. Two tables in one square chain (the second table's offset adds the
  first's surface).

## Randomness

None in the rules above. The overlay choice of `overlays.md` is a pure function of the square's coordinates.

## Lua-visible API

Names only (class D): `IsoObject:getRenderYOffset()`, `getSprite():getProperties():getSurface()`, `getItemHeight()`, `isTable()`,
`isTableTop()`, `isSurfaceOffset()`, `getStackReplaceTileOffset()` (`spec/data/tile-definitions.md` G4), `IsoObject:getAlpha(i)`,
`getTargetAlpha(i)`.

## Harness

Scenes of `tools/oracle/screen_scenes/` (generated by `make_render_scenes.py`; run `screens.py --dwell`): `r_int_house_a`, `r_int_house_b2`
to `b6`, `r_int_office` (golden `int-g1`, without `objinfo`; `int-g2`, the same with `objinfo`, which lists `ry`, `sf`, overlay and attached sprites per
object), `r_int_items_b3`, `_b5`, `_office` (`int-g3`), `r_furn_pairs` (`pairs-g2`), and the existing `r_doorway` (`fresh-doorway`).
Checkers (own code, Python 3.11, numpy): `check_object_placement.py` (P1, per-sprite best shift for stock and ours),
`check_stack_offsets.py` (P2, exact against `ry`), `check_translucent_order.py` (T3), `check_furn_pairs.py` (T4). Our renderer's
version: `vanilla_offscreen --scene r_int_<name>` and the same checkers with `--other`. The list of scenes, the measured state of ours
and the limits are in `tests/oracle/render/interior_scenes.tsv`; the numbers in this spec are the "stock" column. Targets for the
implementer: P2 exact (every `ry` of the sidecar reproduced, the four reliable sprites within 0.25 pixel), T3 zero missing chair pixels
(28 now), P1 unchanged (63 of 69 and the same six).
