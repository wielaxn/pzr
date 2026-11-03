# Lighting and darkness (coarse, first pass)

Ledger ids: render.lighting.square.001, render.lighting.fullbright.001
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
Li3. A square never seen and outside the cone has light 0 and is drawn black as to its floor; objects standing there are black
     or very dark (the fence at the top right of `r_light_dark` shows faintly), and tall objects whose picture reaches
     squares that are lit are only partly dark. Source: oracle (the black areas of `r_light_dark` against the flags;
     the object darkness is not measured, question R-lightobjects).
Li4. The sprite's colour at light 1 is not exactly its colour in the texture pack (mean absolute difference about 10 of
     255 on walls, more on floors); see `spec/render/projection.md` S3 (question R-colour).
Li5. Switching lighting off (`FBORenderChunk.NoLighting`, and the vision polygon with `FBORenderChunk.RenderVisionPolygon`)
     makes lit squares and the edge squares draw at full colour, but squares that were never seen stay black in the
     frame (so the field of view cannot be made wide enough to show a whole scene with these two options): record
     this limit. For all pixel measurements in the other specs the sprites were placed inside the cone (the squares
     south-east of the player when the player faces south). Source: oracle, rend-g3 `r_light_full` against
     `r_light_dark`. No further fullbright option was found in the game's debug options; a Lua call that would mark
     every square seen has not been found (question R-fullbright).
Li6. Night, dusk and light sources are not measured: setting the hour with the clock function and overriding the
     climate floats (`FLOAT_NIGHT_STRENGTH` 1, `FLOAT_DAYLIGHT_STRENGTH` 0, `FLOAT_GLOBAL_LIGHT_INTENSITY` 0) from client
     Lua changed the reported climate numbers (night 1, daylight 0) but not the per-square light or the picture
     (rend-g5, scenes `r_light_night2` and `r_light_dusk2`, pixel ratios identical to noon). The light of the world
     follows another input (probably the server's clock and the light engine); to measure night the scene must
     change the server's world time (question R-night).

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
