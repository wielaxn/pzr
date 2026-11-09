# 3D models in the 2D frame: camera, size, depth, lighting, shadows, fade, outlines, culling

Ledger ids: anim.scene.pass.001, anim.scene.camera.001, anim.scene.size.001, anim.scene.depth.001, anim.scene.state.001, anim.scene.light.001,
anim.scene.shadow.001, anim.scene.alpha.001, anim.scene.outline.001, anim.scene.cull.001, anim.scene.atlas.001, anim.scene.chunkcorpse.001
Tier: exact for the camera, the unit conversions, the size, the shadow silhouette and its scaling (checked against the projection and measured on run `char-g1`); the depth rule is
derived from shader files (data) and the source and measured against 33,500 pixels of stock frames: formula exact, **one offset parameter left (about 1.1 key units, 0.8 to 1.3)**
(MS7); lighting, fade and the other rules are source only unless a measurement is named
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/models-scene.md". Answers question R-chardepth (partly) and supersedes the source-only rules CH1 to CH5 of
[characters](characters.md) where they differ. Related: [projection](projection.md), [draw-order](draw-order.md), [lighting](lighting.md),
[edges-and-shadows](edges-and-shadows.md), [final-pass](final-pass.md), [cutaway](cutaway.md), [vision](vision.md), [models-materials](models-materials.md),
[models-assembly](models-assembly.md), [animation-clips](animation-clips.md).

Measurements in this file are read from stock client frames: `rend-g2` and `dwell-order` (scene `r_order`), `.local/golden/screens/`, checkers
`tests/oracle/anim/check_chardepth.py` and the ones named. Scenes added for this spec are written by `tools/oracle/screen_scenes/make_char_scenes.py`
(`r_char_depth`, `r_char_zoom`, `r_char_face_*`, `r_char_lit_*`); their runs are listed in "Oracle runs" at the end.

## Behaviour

Tiles are drawn first as sprites with a depth picture; moving objects with 3D models (characters, animals, vehicles, a few map objects) are drawn afterwards
into the same depth buffer by an orthographic camera that reproduces the tile projection exactly. A model pixel carries a depth value computed from its
own 3D position, so a tile pixel nearer than that wins and the model shows through where nothing nearer covers it. A character is drawn with its alpha,
lit by the square's light and the lamps around, and a flat shadow is drawn on the floor under it before it.

## Pass order

MS1. **Order of the frame after the chunk pictures** (class E, the frame routine of the cell renderer; replaces the single "moving objects" pass of characters.md CH1): (1) the
     tiles of all visible chunks and levels; (2) **players**: each local player (in a networked game every player of the connected-players list), for a player that is in the
     object list, has a square with light information, is within the view and whose square passes the cut-away building test ([cutaway](cutaway.md)): its shadow, then its model;
     (3) corpse shadows and mannequin shadows; (4) corpses lying on squares when they are not drawn into the chunk pictures (the stock setting draws them there); (5) puddles when
     their quality setting is low; (6) floor items when they are not in the chunk pictures; (7) the "opaque objects" Lua event; (8) **all other moving objects** in the order of
     the cell's object list - zombies, animals, vehicles and remote characters: for each one that has a square, is on the screen, has light information and passes the
     square test: its shadow (vehicle shadows for vehicles) and then its model; (9) water, animated attachments, flies and the highlights of objects. Everything is tested
     against the depth the tiles left; the late pass of translucent objects ([draw-order](draw-order.md) O4e) is part of the chunk stage; its place relative to the models is not measured. Source: class E, not re-measured; the order
     (2) before (8) is why a zombie never covers the player by draw order but only by depth.
MS2. Corpses are not part of this pass: a dead body is drawn together with the objects of its square, into the chunk's picture, with the same depth formula
     relative to the chunk (MS6). Source: class E.

## Camera, units and size (tier exact)

MS3. The models are drawn with an orthographic camera: the view is the tile projection of [projection](projection.md) W1 to C3, produced as the product of: scale
     `s = (sqrt(2)/2/10)/1.5 = 0.0471405` (a constant of the game); a tilt of 30 degrees about x; a turn of 135 degrees about y; the translation of the character's
     position relative to the camera character in tiles, the height difference times **2.44949** (that is `sqrt(6)`: one level up is 2.44949 model-height units)
     and then, for a person, a scale of (-1.5, 1.5, 1.5) (x mirrored), a turn by the body angle plus a half turn, and a downward shift of 0.48 model units
     (0.72 after the scale); for a vehicle the scale is (-1, 1, 1) and there is no shift. The orthographic window is `W/1920 by H/1920` units wide with near and far
     planes at -10 and 10, so one tile along x is 64 pixels horizontally and 32 vertically on screen at zoom 1, like the sprites. Source: class E; the
     pixel conversion below checks it against projection W1.
MS4. **Units.** A person's mesh is authored in model units where the body is about one unit tall (the stock male body mesh spans y from -0.0009 to 0.9799, the
     female from 0.0003 to 0.9682, `pzmodel_read.py`). One model unit is 1.5 tiles-heights in the camera, which is **117.6 pixels** at zoom 1 (a level is 192
     pixels = 2.44949 height units; one height unit is 78.38 pixels; 1.5 of them is 117.6), so the male body is 115.2 pixels tall plus hair; measured: a standing player covers 98 to 114 pixels above the feet row depending on the facing (N 102 rows -102..-5, NE, E, SE, SW 113 to 114, S 111, W and NW 107; x -21 to +21: 42 pixels wide, `check_charfaces.py`) and, at the zooms 1.25 to 2.5 where the frames are not disturbed by tree fades, 105 to 106 pixels times the zoom (`check_charsize.py`); draw-order, projection S5: `y` -117 to +12 including the shadow. A vehicle's model unit is one tile
     height unit, its sizes come from the vehicle script's `modelScale`. At zoom `Z` every pixel size divides by `Z` (same as sprites, projection Z2) because the
     window of the orthographic camera is the offscreen size, which is the window size times `Z`. Source: class E, data (meshes), oracle (S5).
MS5. **Feet.** The model's origin is at the feet; with the shift above the origin lands at the screen point of W1 for the character's position: the feet
     pixel at zoom 1 is (W/2, H/2 + 56) for the camera character, and for any other character the feet are at the W1 point of its own (x, y, z) relative to the
     camera character, `exact = (64 (x - y) - offX, 32 (x + y) - 192 z - offY)` ([projection](projection.md) C2); the +56 pixels = the 0.72-unit shift times 78.38. So
     models and sprites agree to the pixel without any fudge. A character that is seated on furniture is moved to the seat first. Source: class E, oracle (C3).

## Depth (R-chardepth)

MS6. **Rule (derived from the shader and the source).** The vertex shader writes `depth = clip_z + (targetDepth - 0.5)` where `clip_z` is the vertex's own value
     in the camera above (a vertex that is nearer to the viewer has a smaller value) and `targetDepth` is a per-character constant. The game sets
     `targetDepth = squareDepth - (z_o + 1) / 2 + 0.5 - 0.0001` with `z_o` the camera-space z of the model origin, so the depth of a vertex is
     `squareDepth - 0.0001 + (z_v - z_o) / 2`. In the camera of MS3 one unit of the key `x + y + 2 z` (tiles along x, along y, levels times 2) changes `z` by
     `-0.0288675 / 10` and so the depth by **0.0014433542** (exactly the depth of one tile step: 0.023093667 per chunk of 16 tile-steps), and a vertex's key relative to
     the origin is its 3D offset `dx + dy + 2 dz` in the units of the camera (the model's own height counts 0.6124 levels per model unit, so 1.2247 key units
     per model unit). `squareDepth` is the formula of [characters](characters.md) CH2 for the character's float position (chunk term relative to the camera
     character's chunk, plus the in-chunk term `((8 - x mod 8) + (8 - y mod 8)) / 16 * 0.023093667` plus `(2 - (z - level base)) * 0.0028867084`), with the camera's
     sub-pixel correction (the position shifted by the camera's fix for jiggling, under half a pixel). So **the depth of a character pixel is the depth of its feet
     square position, minus 0.0001, minus 0.0014433542 times the 3D key of that pixel's surface point relative to the feet** (a vertex 1 key unit nearer is
     0.00144 nearer). Corpse models drawn into a chunk picture use `squareDepth` minus the chunk's own depth, and when the chunk picture is the high-resolution
     one the offset of each vertex from the origin is halved. Source: shader file `basicEffect.vert` (data), class E for `targetDepth` and the camera.
MS7. **Where the body's pixels lie against tile pixels (R-chardepth; measured, one parameter left).** A tile pixel's key is `x + y + 2 z + 4 (1 - d)` for the depth
     picture's grey `d = g/255` ([draw-order](draw-order.md) D2, O2), measured only *between tiles*. Two stock experiments put the body against wall pieces:
     (a) scene `r_order` (runs `rend-g2`, `dwell-order`, `fresh-order`; 20,602 pixels where the body and a full-height wall piece overlap, `check_chardepth.py`): the wall piece
     wins at 20,387 of them; where the piece of the player's own square overlaps the body with the feet at the middle of the square it wins at every one of 2,003 (north
     piece) and 1,197 (west piece) pixels, down to a wall key 0.94 below the key `x + y` of the feet; (b) scene `r_char_depth` (run `char-g1`, 12,933 pixels, **all wall pieces
     in this run were drawn as low cut-away stubs**, not full height: the same wall objects, the same square; the cut-away flags of the stock client are worked out when the player's square changes and can be stale (the screen oracle has a scene option `wiggle` that recomputes them); why the flags differ between these runs is not known, a run with `wiggle` and one without would tell; the stub pixels keep the wall's depth picture): with `rel` = wall key minus `x + y` of the feet and `u` the rows above the feet,
     at the middle of the square the **body wins at every pixel whose wall is at least 1.0 behind the feet** (`rel <= -1.0`: 360 of 361 north piece, 99 percent of the pieces
     two squares back) and the **wall wins at every pixel with `rel >= +0.5`** (527 of 527, 65 of 65, 558 of 558); in between, for rows `u` of 20 to 60 (legs, trunk) the
     body wins when `rel < a + 2u/192`, with **a = -0.58 to -0.84 for the north piece on the player's square, -1.02 for the west piece on it, -1.00 for the west piece at
     the south edge (place B), -0.72 for the north piece at the east edge (place C)** (agreement 98 to 99.7 percent per configuration), while at the north edge (place D)
     and for the west piece one square east the pose, not a plane, decides (agreement 76 to 82 percent at the best offset +0.4 to +0.6). MS6 predicts `a = 0.069`
     (the body at its feet plane plus 0.0001). (c) a standing zombie (feet at 0.89, 0.05 of its square) against the same full-height pieces (`rend-g2`, `r_order_zombie`, 6,700 pixels): the piece behind it (one square north) is covered by the zombie at 349 of 367 pixels, the piece in front (one square east) never, and for the north piece on its own square the best offset is **a = -1.18** (21 percent of 2,393 pixels won by the body; agreement 79 percent). So the body lies **about one key unit (0.8 to 1.3) behind the feet plane of MS6**: use `c = 1.1` (a body pixel's key is
     `x + y + 0.069 + 2u/192 - c`) as the default and refit on `r_char_depth` for the exact figure and the N/W difference (0.3) which may be the depth pictures'
     own offsets of D2 (+0.155 for the north piece, +0.095 for the west piece). A body wins over the **upper** part of a full-height wall on its own square in no frame; where
     full-height and stub frames differ (wall wins at `rel = -0.94`, `u` 30 in (a), body wins there in (b)) the stub is drawn with a depth of its own (the cut-away
     shaders), so the full-height figure `c >= 1.33` of (a) is the one for walls that are not cut. Source: oracle (the counts above), class E (formula).
MS8. Depth test of a model pixel: passes when its depth is **less** than the buffer's (strictly nearer); models write depth; the tile pass stored depth in the
     same buffer, so a tile pixel with smaller depth stays on top. Equal depth: the tile stays (the model loses). Models do not depend on the order in which
     they are drawn except where two models are exactly equal. The character pass runs with the alpha-test threshold 0.01. Source: class E.

## Render state

MS9. Per mesh: back faces are culled (the default) unless the model script's `cullFace` says `None` (cull off), `Front` or `Back`; depth test on, depth write on;
     alpha test (alpha above 0.01); alpha blending `source alpha, one minus source alpha`; the shader's colour is premultiplied by the character alpha
     (models-materials MM14), so with the blend the model composes as colour `alpha * c * src_alpha + dst * (1 - src_alpha)`; the model is skipped when its alpha is
     below 0.01 or it has no animation player yet. Source: class E.
MS10. The skin palette (60 bone matrices) and the five lights, the ambient colour, the tint, the hue shift and the alpha are uniforms per mesh; static meshes (items,
      hair attached to bones) use one transform. Instanced drawing of equal models exists but is off in the stock settings. Source: class E.

## Lighting of a model

MS11. The shader arithmetic, the ambient scale 0.45, the light directions, falloff and the slots (room, lamp, torch, sky fill) are in
      [models-materials](models-materials.md) MM14 to MM16. This pass takes them as the character's `ambient` and `lights`; the 2D light grid itself is
      [lighting](lighting.md). Characters are **not** darkened by the vision cone's black (they are drawn only when their square is seen): the cone's effect on a
      character is its alpha (MS16). Source: class E; check: the lit frames `r_char_lit_12/22/06` (below).
MS12. A character on a square whose building is *blacked out* (a closed room during the story event that darkens rooms) has its lights cleared and its ambient
      scaled by one minus the room's fade ratio. Source: class E.

## Shadows

MS13. The shadow of a character is a textured quad on the floor of its square, drawn before the character (CH3 of [characters](characters.md)): half width `w`,
      front extent `fm` and back extent `bm` in tiles, never below 0.65; the default (skeleton not ready) is `w = 0.45`, `fm = 1.4`, `bm = 1.125`; with a skeleton
      the values follow the feet and head bones and approach the new values by 10 percent of a 30th-second step per update. Alpha = the character's alpha
      (half for a skeleton zombie), linearly to 0 as the character rises half a square above the floor, times the mean of the square's light colour, times 0.66;
      colour = the square's light colour. Not drawn: hidden, seated in a vehicle, or more than half a square above the floor. Animals use the `shadoww`, `shadowfm`,
      `shadowbm` of their definition times their size ([models-assembly](models-assembly.md) MA20). **Measured silhouette** (run `char-g1`, scenes `r_char_zoom` and `r_char_face_*`, lighting off, noon, player on a gravel
      road; `check_charsize.py`, `check_charfaces.py`): the dark region under the feet is 90 pixels wide at zoom 1 (x -46 to +43 around the feet column in all eight facings) and
      from the feet row minus 4 to plus 23 rows, **independent of the facing direction** (8 of 8 within 1 pixel), and **90.0 pixels times the zoom at all nine zoom
      factors** (0.25 to 2.5: 90.8, 91.0, 90.8, 90.0, 90.0, 90.0, 89.2, 90.0, 90.0), so the shadow scales exactly with the picture; mean luma change -50 to -65 of 255 in the core
      (earlier frames `rend-g2`: 90 by 43 pixels). The silhouette equals a floor circle of radius about 0.5 tile; the quad of rule MS13's first sentence is larger than the
      visible blob, so its texture must fall off to nothing before the quad's edge (texture `media/vehicleShadow.png` is the vehicle's, the character's blob is
      a texture of the pack: not identified, R-shadow). Source: class E
      (numbers), oracle (silhouette).
MS14. **Vehicle and corpse shadows**: a vehicle's by its script box ([models-vehicles](models-vehicles.md) MV13), a corpse's by the shadow parameters stored when
      the body was posed (the same quad with `calculateShadowParams`, ragdoll bodies recalculated) and drawn with the corpse in the chunk picture; the client
      option "corpse shadows" (`corpseShadows`, default true) turns it off. Source: class E, data ([client-options](../data/client-options.tsv)).
MS15. Shadow and model use the same square for light and depth. A shadow does not cast onto walls or other characters. Source: class E.

## Alpha, fade, outline and culling

MS16. Each character has an alpha per local player that moves toward a target every update by the routine that fades every object: up by `0.28 * multiplier * m` and down by
      `0.28 * multiplier / 14` per update, where `m = 0.25` (0.07 per update at multiplier 1), doubled inside a room, halved for a short-sighted camera character and
      multiplied by 1.5 for an eagle-eyed one; down is 0.02 per update. The player's own alpha is forced to 1 when it is the camera character; a fake-dead zombie is at 1;
      a newly created character starts at 0. The target is 1 for a character in a seen square the player could see and 0 for one the player cannot see (the vision
      system, [vision](vision.md)). A character therefore fades in over about 14 updates and out over 50 at multiplier 1. The step sizes 0.07 and 0.02 are the ones
      [cutaway](cutaway.md) C16 measured for objects; for characters they are source only.
MS17. **Behind walls**: there is no special rule for a character behind a wall: it is hidden by the depth test where the wall is nearer (MS7) and by its alpha
      going to 0 where the player cannot see its square. Cut-away walls hide only the wall objects, not characters. Source: class E.
MS18. **Highlight outline.** A character with the outline-highlight flag for a player (aimed at in melee with the `meleeOutline` option, a friendly target, a
      hit target) is drawn with a coloured silhouette: first the model is drawn as flat colour into a side buffer, blurred horizontally and vertically, and blitted
      over the screen; the colour is the highlight colour the character holds; it is drawn behind the model when the character lies on the floor or its position is
      nearer the screen's top than the camera character's. Shaders `aim_outline_solid`, `aim_outline_h`, `aim_outline_v`, `aim_outline_blit`. Source: class E, data
      (shaders).
MS19. **Imposters.** A zombie can be drawn as a small card (a pre-rendered picture of the model) when the developer option for imposters is on and the zombie is
      far; it is off in the stock settings and in release builds. Source: class E.
MS20. **Culling and limits.** A model is built when its character comes into the view (MA23) and released after leaving it. A character is drawn when its square is
      within the visible chunk range and has light information, MS1. There is **no limit** on the number of drawn zombies other than the population and the "max
      active ragdolls" option; the model slots of characters out of view are freed. Option `maxActiveRagdolls` (default 20, 5 to 60): [animation-ragdoll](animation-ragdoll.md) AR3.
      Source: class E, data (client-options).

## Performance options that change model drawing (tier exact for the option rows)

MS20b. Client options ([client-options](../data/client-options.tsv)): `simpleClothingTextures` (default 1, range 1 to 3): 1 = composed clothing textures for everyone, 2 = simple
       (uncomposed, MM8) for zombies only, 3 = simple for everyone; `simpleWeaponTextures` (default false): weapons use their plain texture, no blood layers (MA11); `maxTextureSize`
       (default 1, range 1 to 4) and `maxVehicleTextureSize` (default 2): the largest side of a model texture and of a vehicle texture, the option
       values 1, 2, 3, 4 mean 256, 512, 1024 and 2048 pixels (the door-and-fence texture sheet is exempt); `textureCompression` (default false) and `modelTextureMipmaps` (default false: no mip-maps on model
       textures); `corpseShadows` (default true); `usePhysicsHitReaction` (true) and `maxActiveRagdolls` (20, 5 to 60: animation-ragdoll AR2). None of them changes where a model is or which
       model is chosen. The pixel mapping is source only. Source: data (rows), class E.

## Atlases for dead bodies and world items

MS21. A corpse's model and each world item model (`WorldStaticModel` of a floor item) can be drawn into a sheet once and the sheet's region drawn as a sprite
      at the object's place; the sheet resolution is fixed, so a drawn item is a picture of its model in the angle of the isometric view, and its depth is one
      value for the whole picture (like a tree, [draw-order](draw-order.md) O4c). Items therefore have no per-pixel model depth. Source: class E; see
      [items-on-surfaces](items-on-surfaces.md) for placement and height.
MS22. The 3D object renderer draws the map objects that have models (doors, gates, fences with glb/fbx models in `models_X/IsoObject`; the door shader of
      [objects](objects.md) D2a) through the same camera and depth rule with the object's tile centre as position. Source: class E, data.

## Oracle runs and results

MS-R. Run `char-g1` (2026-11-08, `.local/golden/screens/char-g1`, valid: 12 scenes, 93 frames, no Lua error, silent): scenes `r_char_depth` (53 frames), `r_char_zoom` (18), `r_char_face_*`
(16), `r_char_lit_12|22|06` (6). Results: MS7 (depth), MS13 (shadow silhouette and its exact scaling with the zoom), MS4 (body size), and for the faces: the eight idle silhouettes
have the same shadow and a body 42 pixels wide whose height depends on the facing (the arms and the held pose differ: N 102 rows, NE to SE 113 to 114, S 111, W and NW 107; mirror
overlap of E/W 0.47, NE/NW 0.59, SE/SW 0.36, so the idle pose is **not mirror symmetric**: a renderer cannot fake a facing by mirroring). **Lit scenes inconclusive:** the three hours (12, 22 and 6
with the free clock) gave identical pixels (body mean colour 65/56/47, background 112/111/62), although the sidecar's daylight and global light differ: the client's time-of-day
override did not reach the picture (the known night limitation R-night of [lighting](lighting.md)); the model lighting rules MM14 to MM16 therefore remain source only.
Analysis: `check_chardepth.py`, `check_charsize.py`, `check_charfaces.py`.

## Not covered

Split screen (a second local player's camera), the world-map and UI 3D previews (`UI3DModel`, the character creation screen), the editor views, the sprite
model editor, the particle effects of fire and smoke, the exact blend of the muzzle flash, the high-resolution chunk picture's use (an option of the chunk
renderer), the sky box and water.

## Randomness

None.

## Lua-visible API

`IsoGameCharacter:getAlpha(playerIndex)`, `setAlphaAndTarget(playerIndex, a)`, `getTargetAlpha`, `setAlpha`, `getCurrentSquare():getLightInfo(playerIndex)`,
`isOutlineHighlight`, `setOutlineHighlight(playerIndex, bool)`, `setOutlineHlAttached`, `getOutlineHighlightCol`, `hasActiveModel()`, `isAddedToModelManager()`,
`getCore():getZoom(playerIndex)`, `IsoUtils` conversions of [projection](projection.md); `getCore():getOptionSimpleClothingTextures`/`...WeaponTextures`/`...CorpseShadows`
(client options).

## Harness

`tests/oracle/anim/check_chardepth.py RUN` (MS7, MS-R), scenes of `tools/oracle/screen_scenes/make_char_scenes.py` through `tools/oracle/screens.py`. Our
renderer's model pass is compared in the same scenes: per pixel winner against the stock frames at least as good as the tile-against-tile figure (99.4 percent),
shadow silhouette within 2 pixels of MS13's measured extents, body bounding box within 1 pixel of the stock at every zoom.
