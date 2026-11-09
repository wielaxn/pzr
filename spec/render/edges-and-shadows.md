# Edges, sub-pixel placement and outlines: what the stock draws at sprite borders

Ledger ids: render.edges.alpha.001, render.edges.latepass.001, render.edges.tree.001 (outline E5; the fade E6 moved to render.treefade.* and tree-fade.md), render.edges.shadow.001
Tier: exact for the blend rule (E1, E2) and the tree outline (E5); statistical for the sub-pixel shift (E3: the amount is a fit, the
members of the group are only partly known); the shadow numbers (E7) are a measured profile
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The owner finds our edges cleaner than the stock's (Q081). The characterisation found that the cause is **not** a different blend at
the border of an ordinary sprite: the stock blends straight alpha and reads one texel per pixel exactly like ours (E1, E2). What differs
is that part of the scene is drawn **half a pixel lower than the whole-pixel grid and read with a bilinear filter** (E3, E4), that
trees are drawn as faded canopies with a **dark one-pixel outline** inside a screen zone (E5, E6), and that a character casts a soft
dark ellipse (E7). So the `faithful.render.sampling` setting has three parts to build, not a global change of the blend:
(1) the late-pass shift and filter, (2) the tree outline and its fade, (3) the shadow ellipse. Everything else the heatmaps show at
edges of `r_ero_c` is content (a sprite we do not draw or draw elsewhere, season tint) and is listed in "What is not an edge effect".
Provenance: `spec/PROVENANCE.md`, entry `spec/render/edges-and-shadows.md`.

All numbers below are measured on the **scene picture**, the picture before the final pass: the stock frame is put back through the
exact inverse of the colour curve F1 and of the filter F2 (final-pass.md), so edge pixels are compared before the blur of F2 mixes them.
The method is in `tests/oracle/render/check_edges.py` (the inversion is stable: the filter's recursion shrinks its own error by 5 per step).

## Inputs

- The sprite's pixels (colour and alpha, class A) and its place by projection S1.
- Whether the object is drawn into the chunk picture (cached) or each frame in a later pass (E3 membership, open).
- For trees: the sprite, its alpha channel, the fade state and the screen zone around the camera character (E5, E6).
- For characters: feet position, the soft shadow picture `media/textures/NewShadow.png`.

## Outputs

The scene picture before the final pass.

## Rules

**Ordinary sprites (cached)**

E1. **Straight alpha.** A sprite pixel with alpha a and colour C over a background B gives `a C + (1 - a) B`, per channel, with the
    colour of the texel itself (not multiplied by alpha first). Measured on the 17 sprites of `r_sprites` (run `fresh-sprites`, the
    empty frame as background B, both frames brought back to the scene picture): edge pixels (0 < alpha < 255) of the sprites that
    stand on plain ground have a mean absolute error of 1.0 to 1.5 of 255 (carpentry_01_0 253 pixels 1.15; fencing_01_0 80 pixels
    1.13; fixtures_doors_01_0 77 pixels 1.01; fixtures_windows_01_0 1,499 pixels 1.16; fixtures_windows_01_1 1,496 pixels 1.49;
    roofs_02_1 426 pixels 1.17; walls_commercial_01_0 8,290 pixels 1.06; opaque pixels of the same sprites 0.5 to 2.1). The
    premultiplied model (colour added without the factor a) is wrong by 11 to 101 on the same pixels. Source: oracle
    (`check_edges.py alpha`). Our renderer already does this (`tile.wgsl`, blend source alpha, one minus source alpha).
    The remaining sprites of the scene have larger edge errors (3.4 to 12.3: bedding, seating, tables, lamp, roofs_02_0, the two plants)
    because a neighbour, a shadow or another late object overlaps them in the frame, not because of the blend (their opaque pixels
    are off by the same amount, 1.4 to 16.6).
E2. **One texel per pixel, no filter, whole-pixel quads.** Cached sprites sit on whole pixels and read their own texel with nearest
    (final-pass.md S1). Measured above: the straight model fits to the level of the quantisation of the frame. Bilinear or mip-mapped
    reads of cached sprites do not occur. Two overlapping partly transparent layers composite in draw order, not by depth: 441 of 461
    decided pixels of three-layer stacks (floor, two translucent tufts, `r_ero_c`) follow our draw order (the other 20 are noise).
    Source: oracle.

**Objects drawn each frame (the late pass): half a pixel lower, bilinear**

E3. **Sub-pixel shift.** Some objects are drawn each frame instead of into the chunk picture, and the stock draws them **0.44 of a
    pixel lower** than the whole-pixel place of S1 (no shift sideways), reading the sprite with a **bilinear filter**. The effect is
    that every edge and every one-pixel structure of those sprites is a little softer and the sprite sits a hair lower; both are
    part of the original's look and are what the heatmaps show as thin outlines on these objects. Evidence:
    - `r_ero_c` against `ero-e0`: blocks of 12 by 12 pixels whose error falls by more than 40 percent when our scene is moved down
      by 0.5 pixel: 573 of 6,360 blocks (the rest of the best shifts: (0, 0.25) 4 blocks, every shift with a sideways part 23
      blocks together, so the shift is vertical). Outside the masked barn and fence area: 447 blocks are explained, 37 percent of the
      error energy of the region, and their mean absolute error falls from 5.26 to 1.19 of 255. Fine fit over the hedge blocks
      (441 blocks, 0.01 steps): minimum at 0.44 (error 1.189; 0.42: 1.222; 0.46: 1.259; 0.50: 1.552); sideways 0.1 either way is worse.
    - The pallet (5,491 pixels of its sprite): interior pixels, 3,199 after eroding by two, mean error 3.62 with no shift, 0.74 at the
      best shift (0.45 down, none sideways) with bilinear reading.
    - Other frames: `r_cam` (six camera positions, fractions 0, 0.25, 0.5, 0.75 of a square in x and y, `fresh-cam`): 42 to 61
      blocks per position with the best vertical shift 0.45 (median) in every one; `r_tree_far` (a flowering bush, 40 by 90
      pixels): best 0.40 to 0.44, 0 sideways. The amount did not change with the camera's sub-tile position, so it is a constant at zoom 1.
      Other zoom factors: not measured (unconfirmed; the amount may scale with the zoom).
    - Objects seen shifted: a pallet (`construction_01_5`), floor trash (`trash_01_35`, `trash_01_50`), twigs (`d_generic_1_11`),
      flowers and small plants (`d_plants_1_*`, bushes `f_bushes_1_*`), a hedge, tyres, window and door glass of a building, the wall
      pipes, white fence posts, a flowering bush (`r_tree_far`). Objects seen **not** shifted: floors, walls, `e_newgrass_1_*` tufts,
      roof tiles, and every sprite of `r_sprites` (which the scene script places at run time: the best fit of 14 sprites including
      the furniture, window, door and fence is 0, 0; the 0.44 shift makes their edge error 3 to 27 times worse).
    Source: oracle (`check_edges.py shift` and `shift-fit`, golden `ero-e0`, `fresh-cam`, `fresh-tree-far`, `fresh-sprites`).
    Class E (source only): the code draws sprites that are not in a chunk picture with an added correction that aligns them with the
    smooth 3D projection of the camera (the model passes use the float camera, the sprite passes the truncated offsets); the amount is
    the difference at the corner of the camera character's chunk, so it may depend on the chunk and on the zoom; the constant 0.44
    is the oracle's. The same correction is added to the position of every chunk picture, but the chunk picture is read by nearest and 0.44 is under half a pixel, so cached sprites keep their whole-pixel look (class E, and the oracle's 0 shift for floors and walls); only sprites drawn one by one with a bilinear read show it. Membership of the group: rule E3a below (answered 2026-11-05).
E3a. **Who is shifted (R-latepass-members answered).** Measured per sprite instance with `tests/oracle/render/check_latepass_members.py RUN` (two predictions of the scene picture, the
    sprite at the whole-pixel place and moved down by 0.44 with the premultiplied bilinear read; only pixels opaque in both and differing by over 30 vote; an instance is shifted at 80 percent
    of its votes or more, plain at 20 percent or less, at least 25 votes). Over `int-g2`, `int-g3`, `cut-g2`, `cut-g4`, `fresh-doorway`, `fresh-house-out`, `ero-e0` (about 3,700 instances with enough votes),
    by the class of the object (first match):
    | class | shifted | plain | unclear |
    |---|---|---|---|
    | tile with the geometry property `Translucent` (`tileGeometry.txt`: furniture, appliances, counters, sinks, containers, fences, trash, pallets, hedges, lamps, curtains) | 863 | 21 | 533 |
    | window (`fixtures_windows_01_*`, flag `windowW`/`windowN`) | 97 | 0 | 21 |
    | any other object that is fading (current or target alpha below 1 in the listing: cut-away walls, objects covering the player) | 71 in the interiors (`int-g2`, `int-g3`, `cut-g2`: 18, 12, 41), 8 in `ero-e0` | 10 in the interiors, 63 in `ero-e0` (tufts with a seasonal alpha below 1, which are ground cover and plain) | 497 |
    | door (`fixtures_doors_*`, closed picture) | 8 | 22 | 22 |
    | everything else (floors left out; walls, door frames, ground cover, roofs, `e_newgrass_*`, `d_plants_*`, `d_generic_*`) | 228 (mostly interior walls that are fading, see the line above, whose listed alpha is 1) | 1,214 | 1,100 |
    So the late pass of draw-order O1 is the group that is shifted: the tile property `Translucent` (97.6 percent of the decided instances, 863 of 884), windows (97 of 97) and what the
    game moves into the late pass because it fades. Not members: walls and door frames, floors, roofs, ground cover (`e_newgrass_1_*` 0 of 47 decided in `ero-e0`, 0 of 260 plain/shifted
    over all runs; `d_plants_1_*` 0 of 10), closed doors (the door picture is the mesh of D2a of `objects.md` for closed doors). Corrections to the E3 list above: pallet (`construction_01_5`), trash
    (`trash_01_*`), fences, the hedge (`vegetation_ornamental_01_*`) and the window and door glass are members through the geometry property (the earlier note that they "carry no such property" was
    wrong: it looked at the tile definitions, not at the companion file `tileGeometry.txt`); `d_plants_1_*` and `d_generic_1_11` are **not** shifted (the earlier list was wrong for them); furniture is shifted
    in the interiors (the P1 check of `objects.md` allowed 0.5 pixel, which contains 0.44). The `r_sprites` scene is a contradiction that stays open: its sprites are put on the map by the scene script after
    the world is loaded, carry the geometry property, and fit no shift (14 sprites, best 0, 0); a plausible reading is that the shift belongs to objects that were part of the chunk when it was built
    and not to objects added later at run time, but this was not tested (needs a scene with the same sprites once on the map and once placed). Exceptions inside the group (21 plain instances of
    the geometry class: curtains `fixtures_windows_curtains_01_25` and `_02_31`, `fencing_01_8/9`, `furniture_tables_high_01_58`, `lighting_indoor_01_11`, `furniture_tables_low_01_17`) are single
    instances with 25 to 60 votes, probably covered by other sprites; no sprite is plain in every instance. Source: oracle (the checker), class A (`tileGeometry.txt`); class E read (layer predicates of
    the cell renderer, paths only: the frame-buffer render cell source, the tile geometry file source) for why the group is what it is: its late-pass layer is chosen by the geometry
    property, the window, the open-door and fire states, animation, wind and fading, and agrees with the measured table.
E4. **Bilinear reads weight the colour by alpha.** At the shifted objects' edges the colour of a transparent texel does not leak:
    the predicted edge pixel (shifted by 0.44, premultiplied interpolation: interpolate alpha and alpha times colour, divide) has a
    mean error of 1.88 of 255 on the 372 edge pixels of the pallet (90th percentile 3.1), against 5.40 (90th percentile 16.4) when
    colour and alpha are interpolated separately with black under the transparent texels, and 10.15 with no shift. Note: the colour
    stored under a transparent texel of the pack is not known (the probe lists drawn texels only), so this is a fit of the
    behaviour "interpolate colour weighted by alpha", which an implementer reproduces exactly by premultiplied interpolation.
    Source: oracle.

**Trees: outline and fade**

E5. **The tree outline.** Where a tree is faded (inside the see-through picture, tree-fade.md TF6 and TF12) the stock draws, after the faded canopy, a dark outline made
    from the sprite's own alpha channel: for each texel the value `4 a - a(left) - a(right) - a(above) - a(below)` is formed from the
    texel and its four neighbours one texel away in the page (a is alpha 0 to 1; outside the sprite alpha is 0), multiplied by 0.8,
    clamped to 0 to 1, and used as the alpha of the colour (25.5, 25.5, 25.5) of 255 (grey 0.1). Negative values draw nothing.
    So a pixel of the silhouette with one transparent neighbour gets 0.8 of the dark colour, one with two or more gets 1.0, a
    half-transparent edge pixel gets a proportional share, and pixels outside the silhouette get nothing: the outline is one pixel wide
    and lies inside the silhouette. The tree is read with nearest (no filter) and sits on whole pixels, not shifted (E3 does not apply:
    the fit of the outline to the stock puts the sprite at the S2 place, offset 0, 0 of the search of plus or minus 40 pixels with
    peak overlap 0.355 against 0.09 at 2 pixels off, and the outline pixel error is 10.2 at that place against 25 to 27 at one
    pixel off). Measured on the carolina silverbell sprite `e_carolinasilverbellJUMBOXXL_1_3` at (10667, 9406) in `r_ero_c`
    (6,700 pixels in the bins from 0.20 up, 3,200 more below): the stock darkening toward grey 25.5, by the model value of the pixel, median: model 0.20 to 0.40: 0.267;
    0.40 to 0.60: 0.480; 0.60 to 0.79: 0.686; 0.79 to 0.81: 0.800; 0.81 to 0.99: 0.879; 0.99 to 1.01: 1.006 (`check_edges.py outline`,
    golden `ero-e0`). Source: oracle for the rule and the numbers; the shader of `media/shaders/vboRenderer_Tree.frag` (class A) has the
    same form (a four-neighbour difference of alpha, colour 0.1 grey with strength 0.8 as constants set by the caller, step one texel
    of a 1024 page) and the 0.8 and 0.1 are confirmed by the oracle above.
E6. **Which trees fade, where, and how much: replaced by `spec/render/tree-fade.md` (2026-11-08, second pass).** The first pass fitted the
    fade by rules of thumb to pictures of trees at known places (scenes `r_tf_ord`, `r_tf_xxl`, `r_tf_zoom_*`, run `tf-grid-1`,
    `check_tree_fade.py`). The second pass read the stock's own numbers at every frame and found the cause of each fit; the fits stay as
    measurements and the rules are those of tree-fade.md. What each earlier item turned out to be:
    a. *"east and south, near, whole at 0.05; near = at most 13 squares and x minus y between -10 and 7.5".* The flag is the player's square
       (tree-fade TF3: tree x and y not below the floor of the player's x and y) and the "near" edge is the edge of the stock's see-through
       picture (TF5): a faded tree is faded in the pixels the picture covers and whole elsewhere, so "faded at (9, 3), whole at (9, 0)" is the
       picture's lower right edge. The alpha 0.05 is the lowest fade value (TF9).
    b. *"far fade by the ground square of the pixel, 7.5 east and 7.5 south".* The same picture's edge, seen as two lines through the ground
       squares; no ground-square rule exists. A ground square is not read anywhere.
    c. *"cut crown: a tall tree's pixels higher than 220 units above its foot, inside an ellipse of 880 by 440 units, are not drawn".* That is
       the crown piece of a `JUMBOXL` or `JUMBOXXL` tree, not drawn (alpha 0) while the player is near a building (within 9 squares of the
       tree's square, with a room of the map within 20 squares of the player) or inside one; the trunk piece (the lowest 220 units, rows 804 to 1,024
       of an XXL frame) stays (TF13, TF14). The ellipse is the 9-square circle seen in the projection. The ordinary `JUMBO` trees are not
       cut (the first pass's threshold of 512 units of frame height included them: their frame is 512 high, XL is 768).
    d. *"the leaf layer is outlined, the bare branches under it are not".* Kept (tree-fade TF12).
    e. *"the edge is stippled".* It is the picture's own speckle (TF6), a binary dither of 2 by 2 pixel cells; not a blend.
    f. *"time not measured".* TF8 to TF11: 0.045 times the 30-frame multiplier a frame, linear both ways, from 1 to 0.05 in 43 frames at 60 frames
       a second; a new tree appears by a 44-frame fade from nothing.
    Source: oracle, as listed in tree-fade.md; class E for the reading that led to the second pass (provenance entry of tree-fade.md).

**What is not an edge effect (the same heatmaps)**

E7. The dark soft ellipse under a character (blob shadow): at the player's feet the stock darkens the ground by a factor that falls
    smoothly from the centre. Measured from frames of the same scene with the player hidden and visible (`fresh-order`,
    `r_order__A_empty_*`, player feet at (640, 416)): the ratio visible over hidden of the scene picture along the row y = 416 is
    0.99 at x = 590, 0.95 at 596, 0.90 at 602, 0.81 at 608, 0.70 at 614, 0.58 at 620, 0.47 at 626, then the legs and shoes cover the
    middle (the mirrored right side: 0.98 at 686, 0.94 at 680, 0.87 at 674, 0.77 at 668, 0.67 at 662); and down the column x = 638 below the
    feet 0.51 at y = 424, 0.68 at 428, 0.82 at 432, 0.92 at 436, 0.98 at 440, 1.00 at 444; so the ellipse reaches x from about 590 to
    688 and y from about 392 to 442 and darkens the ground to a factor of at most 0.47 where it can be seen (alpha 0.53 at 13 pixels
    left of the feet; the centre is under the body). It is drawn before the character's
    pixels (the body covers it). The shape and strength fit the source's quad (a texture of soft shadow, alpha times the light
    factor times 0.66, drawn before the character; characters.md CH3); the exact picture and quad size are not measured separately.
    There is no shadow of any other object (trees, plants, furniture, walls) in these scenes: ground shadows under plants in the
    heatmaps are the sprites' own dark pixels. Source: oracle (profile), class E for the quad (see characters.md).
E8. Other contributions to the `r_ero_c` heatmap, so that nobody looks for a sampling cause: (a) on the ground floor sprites of
    that run the stock is brighter in blue by 1.8 of 255 (fit stock = 1.013 b + 1.35 on blue; red 0.994 r + 0.51; green 0.998 g - 0.08;
    15,885 single-layer opaque pixels, residual 0.6 to 0.8): the season light of R-seasonlight, not an edge; (b) the stock draws
    sprites we do not (the large tree, the second fence, stock-only items 25 in the listing), (c) the barn and fence are cut-away and fog
    of war content. After applying E3 only to its blocks, the mean absolute scene error of the unmasked region falls from 1.82 to 1.30.
    The ordinary-sprite part of the remaining error (grass tufts and plants not shifted) is not explained by any alpha, order or
    shift rule tested: single tufts over the floor match the straight model with median ratio 0.99 to 1.00 (12 draws with at least 10 pixels each), and
    the order of two partly transparent layers matches draw order in 96 percent. Unconfirmed: a depth tie rule between flat ground-cover
    sprites of neighbouring tiles (draw-order.md R-flat, O4b).

## Quirks

E3, E4 and E5 are the original's rendering accidents that players see as aliasing and as the dark tree edges: registry Q081
(`fix-sampling-quality`, now with its parts: `faithful.render.sampling.late-shift`, `.tree-outline`, `.character-shadow`); E3's amount
and membership are the part an implementer can only approximate. The clean setting draws the late pass on whole pixels and nearest.

## Ranges and edge cases

- Zoom other than 1: E3 not measured; E1 and E2 hold in the zoom-1 picture that S2 of final-pass.md scales.
- The shift moves the sprite's whole picture, including its depth pixels: the depth picture of a shifted sprite is not shifted
  (not measured); at 0.44 of a pixel the nearest depth sample is the unshifted one.
- Pixels at the screen border: the shift clamps like F2.
- E5 needs the sprite's alpha at one texel around it: a sprite that touches the border of its page treats outside as 0.

## Randomness

None.

## Lua-visible API

None.

## Harness

`tests/oracle/render/check_edges.py` (`alpha`, `shift`, `shift-fit`, `outline`). Our renderer's version: render `r_ero_c`, `r_ero_b`,
`r_tree_far`, `r_cam` with `faithful.render.sampling` on and run `check_edges.py shift` against the goldens named above: the share of
fitting blocks must fall to near 0 and the explained blocks' error must reach about 1.2; `check_edges.py outline` on our frame must reproduce
the table of E5 within 0.05; E1 is a no-regression check on `r_sprites`.
