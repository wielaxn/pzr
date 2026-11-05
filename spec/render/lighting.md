# Lighting and darkness (coarse, first pass)

Ledger ids: render.lighting.square.001, render.lighting.fullbright.001, render.light.switch.001
Tier: exact for the per-square numbers listed; the picture is compared by tolerance
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

Every floor and object the client draws is multiplied by the colour of light on its square. On a clear noon, a square
the player can see is at full light (1.0) and is drawn with its sprite's own colours; a square at the edge of the
player's field of view is partly dark and the darkness is smooth across the floor diamond; a square the player has
never seen is black. This first pass covers the numbers measured by the screenshot oracle at noon in clear weather and
records what could not be measured (night, dusk, torches, windows, lamp posts). Provenance: `spec/PROVENANCE.md`,
entry `spec/render/lighting.md`. The geometry of the field of view is in `spec/render/visibility.md`, rule F1.

## Inputs

The player's position and facing, the squares' flags (seen, can see, could see), the time of day and climate, light
sources (not covered).

## Outputs

A colour (r, g, b, each 0 to 1) for each square, the game's per-player light colour as read through the square's light
information; the picture multiplies the sprite's colour by it per vertex.

## Rules

Li1. A square inside the player's field of view and seen (flags 2, 4 and 8 all set) has light (1, 1, 1) at noon in
     clear weather. Where a whole neighbourhood has light 1, the pixels equal the pixels of the same frame with
     lighting switched off: measured on 52 squares of `r_light_E` (mean of the pixel ratio 1.000 in red and green, 0.981
     in blue because of one square with an object; standard deviation 0.002 in red and green). Source: oracle, rend-g3
     (`r_light_E`, `r_light_full`; the debug option that switches lighting off is `FBORenderChunk.NoLighting`).
Li2. At the edge of the field of view and next to unseen squares the per-square light takes the values 0.47, 0.50,
     0.67, 0.75 and the values near 0.23 and 0.31 as a group mean (flags 0 and 4: four squares and twenty-one squares
     within four tiles of the player in `r_light_dark`). The values 0.5, 0.67 and 0.75 are fractions with denominators
     2, 3 and 4 (an average over neighbouring squares' light, source only). The picture's brightness at the middle of such
     a square is about 59 percent (not seen, flag 0) and 76 percent (could see, flag 4) of its lighting-off colour: the
     relation between the square value and the pixels is not linear because the colour varies per vertex. Source:
     oracle, rend-g3 `r_light_dark` (listing and screenshot).
Li3. (quirk Q022) A square never seen and outside the cone has light 0 and is drawn black as to its floor; objects standing there are black
     or very dark (the fence at the top right of `r_light_dark` shows faintly), and tall objects whose picture reaches
     squares that are lit are only partly dark. Source: oracle (the black areas of `r_light_dark` against the flags;
     the object darkness is not measured, question R-lightobjects).
Li4. The sprite's colour at light 1 is not exactly its colour in the texture pack: the picture goes through a final pass
     (a contrast curve and a one-sixth-pixel filter) that moves bright pixels up and dark pixels down by about 10 of 255
     on average. The rule and its numbers are in `spec/render/final-pass.md` (F1 to F3); question R-colour is answered
     there. Lighting at full light multiplies by 1.0 before that pass.
Li5. (quirk Q022) Switching lighting off (`FBORenderChunk.NoLighting`, and the vision polygon with `FBORenderChunk.RenderVisionPolygon`)
     makes lit squares and the edge squares draw at full colour, but squares that were never seen stay black in the
     frame (so the field of view cannot be made wide enough to show a whole scene with these two options): record
     this limit. For all pixel measurements in the other specs the sprites were placed inside the cone (the squares
     south-east of the player when the player faces south). Source: oracle, rend-g3 `r_light_full` against
     `r_light_dark`. No further fullbright option was found in the game's debug options; a Lua call that would mark
     every square seen has not been found (question R-fullbright).
     Update 2026-11-03 (fresh-state runs, `fresh-*`): the black squares of a frame with the lighting off are squares that have not been
     inside the player's view cone since their chunk loaded; a fresh run does not remove them, it removes the history the old goldens
     carried (which is why black areas differ between old and fresh shots of the same scene). Setting the squares' seen flag from Lua
     does not change them (flag 8 set, light stays 0; a discarded fresh run of `r_doorway` with the flag set on all squares within 30 tiles
     had 20.5 percent black pixels). Turning the hidden player through north, east, south and west before the shot (scene key
     `look_around`, 70 frames each) helped in one scene only: `r_doorway` has 3.3 percent black pixels against 10.7 percent in the
     old golden; in the open scenes at 10690, 9377 (r_cam, r_order, r_light_*, r_tree_*) the black share is unchanged, and
     150 frames per direction on `r_sprites` still left 34.8 percent black (the squares north of the road, beyond about eight tiles).
     Measured black share, old / fresh: r_doorway 0.107 / 0.033, r_house_out 0.133 / 0.224, r_roof_z1 0.001 / 0.651, r_indoor_full
     0.054 / 0.137, r_indoor 0.054 / 0.390, r_sprites 0.004 / 0.348, r_zoom 0.002 / 0.117, r_cam, r_order, r_light_dark and r_tree_behind
     equal (0.189, 0.346, 0.389, 0.232). In the old runs the player had spent minutes at the same place in earlier scenes, and the squares
     that were seen then stay lit. So for pixel comparison of the ground and the sprites the old shots with little black (r_sprites,
     r_zoom, r_roof_z1) are the better ones and the fresh shots are the right ones for object state (roof alpha, doors); a scene that
     needs both must make the hidden player dwell at the place (not measured how long). Question R-seen stays open in that form.
     Source: oracle.
Li6. Night, dusk and light sources are not measured: setting the hour with the clock function and overriding the
     climate floats (`FLOAT_NIGHT_STRENGTH` 1, `FLOAT_DAYLIGHT_STRENGTH` 0, `FLOAT_GLOBAL_LIGHT_INTENSITY` 0) from client
     Lua changed the reported climate numbers (night 1, daylight 0) but not the per-square light or the picture
     (rend-g5, scenes `r_light_night2` and `r_light_dusk2`, pixel ratios identical to noon). The light of the world
     follows another input (probably the server's clock and the light engine); to measure night the scene must
     change the server's world time (question R-night).

Li7. **Lit light switches (wall lamps, ceiling lights).** A light switch object (listing type `LightSwitch`, tile type
     `lightswitch`, sprites of the `lighting_*` sets) that is switched on and has power draws a second sprite over its own:
     the sprite of the same tileset named with `on_` before the tile number (`lighting_outdoor_01_41` gets
     `lighting_outdoor_01_on_41`, a 44 by 212 pixel picture whose top rows hold the bulb and its halo, frame offset 15, 44 against
     the lamp's own 27, 56), at the same square, placed by projection S1 and blended with its alpha over the scene; the scene
     then goes through the final pass. The lit wall lamp at 10700, 9382 on the house east of the road (rend-g3 `r_doorway`,
     the picture in the stock frame has the bulb at 255 and a warm halo where the unlit sprite is grey) is reproduced by
     alpha-over of the on-sprite on the unlit scene: mean absolute error 6.8 of 255 over the 60 by 57 pixel box, 17.2 for the unlit
     lamp alone and 12.6 for adding the on-sprite instead (additive blending is wrong). Which objects count as lit: the sidecar
     `visibility.lights` rows (x, y, z, sprite, activated, shows_on_overlay; `fresh-doorway`): the wall lamp at 10700, 9382 is
     activated and shows its overlay (1, 1) at noon, like the lamps at 10693, 9380 and 10694, 9391 (`lighting_outdoor_01_37`,
     `_38`); the rule behind `shows_on_overlay` is source only: the square must have been seen by the player, and the switch
     must be activated and either run on a battery with charge or have electricity around it; a light that lights its whole
     room has the opposite sense (an unactivated room light shows its overlay while power is on), and street lights show only
     at night and with grid power. The grid power at the start of a default world is on (the sandbox shut-off day is after
     the start). Night is not measured (R-night): at noon the squares next to the lamp that are in view have light 1.0 like every square in
     view (the light colour cannot exceed 1.0 there), so no spill of the lamp's light can be seen; the lit lamp's own light
     on its surroundings is a night question.
     **Ordering and which lamps show (added 2026-11-03, renderer seam fix).** The on-sprite is ordered like any sprite of its own
     square: it comes after the square's other sprites and a nearer sprite covers it. A roof on the level above hides it
     as it hides the lamp itself (the owner saw a yellow-orange glow on dark roof tiles near the ridge in our frames: the first renderer
     drew the on-sprite over everything, ignoring that the roof covers the wall; stock frames where the house has no roof, `r_sprites`,
     `r_zoom`, show the glow, and the roof of ours covers it now). The sidecar rows `visibility.lights` of the fresh-state runs give
     `shows_on_overlay` per lamp: in `fresh-doorway` (player at 10700.5, 9383.5 facing south) only the wall lamp at 10700, 9382
     shows its overlay (1) and the lamps at 10693, 9380 and 10694, 9391 do not (0), although all three are activated (1); in the
     light scenes (player at 10690.5, 9377.5) the lamp at 10693, 9380 shows (1, 3.5 tiles away, in the circle) and the lamps at
     10700, 9382 and 10694, 9391 do not (0), the first being 10.5 tiles away behind the house, in the cone's angle but without a line
     of sight. Older runs of the same scenes (`rend-g3`, `ero-*`, `dwell-probe-*`) show 1 for lamps that the player had looked at
     earlier in the run. So `shows_on_overlay` is "the square is seen", which needs a line of sight past walls and remembers squares
     seen before; the renderer's cone without line of sight draws lamps the stock does not (the one at 10700, 9382 in the light
     scenes, now hidden by our roof but not in general). Not a quirk (a plain condition); the missing piece is the line of sight of
     `visibility.md` F1 (fog of war step). The statement above that the lamps at 10693, 9380 and 10694, 9391 show (1, 1) holds for
     the older run only.
     Checks (harness `render_scene`): zero glow pixels where a sprite of a level above the player covers the picture in every scene, and at
     least 800 glow pixels of the lamp beside the door in `r_doorway` (868 measured), so the lamp the stock shows is not lost with the ones it hides.
     Source: oracle (the frame and the listing) for the sprite, its placement, the blending and the three lamps; class E for the
     condition (marked above), not confirmed by a second oracle case.

## Ranges and edge cases

- Weather other than clear, fog and snow are not measured.
- The light values listed are for player 0 with one player and no split screen.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:getLightInfo(playerIndex)` (returns a colour with `getR`, `getG`, `getB`), `getClimateManager():getClimateFloat(id)`
with `setEnableOverride`, `setOverride`, `ClimateManager.FLOAT_*` ids, `getGameTime():setTimeOfDay(hour)`.

## Harness

Compare the per-square light listing of `r_light_dark` (and facings N, E, W) with the golden listing exactly for the
squares inside the cone and by 0.05 for the edge squares; compare screenshots by the tolerance metric of
`draw-order.md` Harness 3 over the mask of squares with light 1. Night and light sources wait for R-night.
