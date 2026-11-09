# The light grid: what the lighting engine holds for each square

DRAFT 2026-11-08 (spec writer, Track C output; class E read, see `spec/PROVENANCE.md`, entry `spec/render/lighting-grid.md`). Siblings: `lighting-sky.md` (where the ground light comes from), `lighting-sources.md` (every light source),
`lighting-draw.md` (how the colours reach the pixels), `vision-darkening.md` (seen, could see, can see, black). The measured per-square laws of `lighting.md` (Li1 to Li28) stay valid; this file adds the vertex colours, the
update behaviour, the edge rules and the caps, which `lighting.md` did not have.

Ledger ids: render.lighting.grid.001 to render.lighting.grid.010 (`spec/ledger/lighting.tsv`).
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`).

## Behaviour

The stock client keeps, for each local player and each square of the loaded map, a small record that the game's lighting engine (a native library, not observable except through the numbers it hands back) fills
once per lighting update: the three visibility flags, the square's light colour, a "dark multiplier" and its target, a light level, **eight vertex colours** (four at the floor corners and four at the top of the wall) and the
list of the up to six light sources that reach the square. The renderer never recomputes light: floors and walls are drawn with the vertex colours, other objects with the square's colour, characters and dropped items with an
interpolation of the vertex colours (`lighting-draw.md`). The engine itself is told, every update, which squares exist, how sight and light cross their edges, where the lights are, and what the sky light is.

## Inputs

Per square: the eight "sight passes to this neighbour" bits (`vision.md` V1 to V2, V31), whether there is a floor above and below, whether a stair makes the floor elevated, the seen flag of the player, the building and room it
belongs to, whether it is open to the sky, and the *light transmission* of its four edges (LG7). Per source: position, colour, radius, whether it is on, the building it is local to (LG8). The sky light of `lighting-sky.md` LS3, the player's position, facing and
vision cone (`vision-darkening.md` VD6), the held torches (`lighting-sources.md` LT8), the vehicle lights.

## Outputs

Per square and player (all readable from Lua): `getLightInfo(playerIndex)` (the colour), `getVertLight(i, playerIndex)` (i = 0 to 7), `getDarkMulti(playerIndex)`, `getTargetDarkMulti(playerIndex)`, `getLightLevel(playerIndex)`,
`isCanSee(playerIndex)`, `isCouldSee(playerIndex)`, `getSeen(playerIndex)`.

## Rules

LG1. **What a square holds** (list above). `getLightLevel(playerIndex)` returns the red channel of the square's colour as a fraction 0 to 1 (693 of 693 squares read in `lg-probe1`: the open field 344, the house 349); the engine hands the other two channels only through `getLightInfo`. Status: verified.
LG2. **Sky light.** Every square open to the sky takes the sky light of `lighting-sky.md` LS3 as its ground light (when it is seen: `vision-darkening.md` VD3), and the engine floods it into buildings (`lighting.md` Li19: the value of a square inside is the largest value of its
     four orthogonal neighbours minus 16 bytes, an edge passes light by the transmission of LG7). Status: verified (Li10, Li19).
LG3. **The eight vertex colours.** Index 0 is the north-west corner of the square (x, y), 1 the north-east (x + 1, y), 2 the south-east (x + 1, y + 1), 3 the south-west (x, y + 1); indices 4 to 7 are the same four corners at the top of the wall.
     `getVertLight(i, playerIndex)` returns a colour as one integer, alpha 255 in the high byte, then blue, green, red: opaque white is -1 and opaque black is -16777216; a half grey (127) is -8421505 and two thirds (170) is -5592406.
     **On open ground a floor vertex is the largest light of the four squares that share that corner** (the square's own colour of LG1; a missing square is left out): 888 of 888 vertices of the open field in `lg-probe1` (facing east, seen squares, edge squares and unseen ones together).
     Inside a house the same rule holds for 862 of 900 vertices; the 38 others are lower (the vertex reads 0 where the largest neighbour is 191 to 239); all 38 are inside the house where a dark room touches a lit one, so the reading is that **a vertex does not take light from a square on the other side of a wall edge**
     (not derived: which squares count at a vertex is the engine's own rule; an implementation takes the maximum over the squares the vertex's walls do not separate and checks the 862). Status: verified in the open, measured indoors.
LG4. **The upper vertices.** For the 361 squares of the open field the four upper vertices equal the four floor vertices (361 of 361); in the house box 346 of 361 do, the other 15 differ at squares next to walls. Status: measured.
LG5. **Interpolation inside a square.** For anything drawn at a position inside a square (a dropped item, a character) the colour is the bilinear mix of the four floor vertices at the position's fraction (fx, fy), x first (north edge between vertices 0 and 1, south edge between 3 and 2), then y:
     `IsoGridSquare:interpolateLight(info, fx, fy)` (fractions held to 0..1). Status: source only.
LG6. **Levels below the camera (not applied in the default build).** The refresh code of the old, non-chunk renderer multiplies the vertex colours of a square one level below the player's level by 0.85 (the four floor vertices; the top four unchanged) and those of squares two or more levels below by 0.85 on all eight. The chunk renderer, which the build uses by default (the performance setting for chunk picture caching is on), takes the engine's vertex colours
     unchanged: **no level factor applies**. Source: class E read (both refresh paths). Status: source only; an implementer ignores the factor; no scene with a basement was measured.
LG7. **How light crosses an edge (the transmission).** The engine is told, per square edge (west, north, east, south), a transmission factor and a colour filter, from the objects on the edge:
     a shut curtain 0.33 with the filter colour black (the tile property set `LightFilter*`, `LightFilterIntensity` and `LightFilterMix` can override it; no stock curtain tile carries one: 0 of 212 curtain tiles); a shut door with no curtain 0.15; a shut door with a shut curtain 0.33; a barricaded window or door
     `1 - 0.15 x planks` (metal sheet 0, metal bars 1) and it blocks sight when the barricade does; an open door, an open or smashed window, a glass door or an open curtain does not reduce the light. Source: class E read.
     Oracle: the shut curtain's third is measured exactly (`lighting.md` Li19: 82 at the ground 249, 25 at 76, 34 at 105, 54 at 163). **The 0.15 for a shut door is not confirmed and Li19 measured shut inner doors as stopping the flow**: open question LG-Q1 (a lamp and a shut inner door scene).
     Status: curtain verified, door and barricade source only.
LG8. **Caps of the engine.** A light source's colour channels are doubled and held at 1 before the engine sees them, its radius is held at 20 squares, a player has at most four held lights (hands first, then attached items), a vehicle at most ten lights, a square lists at most six sources that reach it, a character's
     model is lit by at most five (`lighting-draw.md` LD8). A source "local to a building" lights only squares of that building (the room lights of `lighting-sources.md` LT4). Status: source only for the counts, verified for the colour doubling (`lighting-sources.md` LT2).
LG9. **The squares just ahead of the player.** A square that is could-see but not can-see, and lies within two squares of the player's own square, is counted as can-see when it is one of ten listed offsets for the direction the player faces. The offsets (dx, dy), y growing to the south, for the eight facings:
     north (-1,0) (-1,-1) (0,-1) (1,-1) (1,0) (-2,-2) (-1,-2) (0,-2) (1,-2) (2,-2); north-west (-1,1) (-1,0) (-1,-1) (0,-1) (1,-1) (-2,0) (-2,-1) (-2,-2) (-1,-2) (0,-2); west (0,1) (-1,1) (-1,0) (-1,-1) (0,-1) (-2,2) (-2,1) (-2,0) (-2,-1) (-2,-2);
     south-west (1,1) (0,1) (-1,1) (-1,0) (-1,-1) (0,2) (-1,2) (-2,2) (-2,1) (-2,0); south (1,0) (1,1) (0,1) (-1,1) (-1,0) (2,2) (1,2) (0,2) (-1,2) (-2,2); south-east (-1,1) (0,1) (1,1) (1,0) (1,-1) (2,0) (2,1) (2,2) (1,2) (0,2);
     east (0,1) (1,1) (1,0) (1,-1) (0,-1) (2,-2) (2,-1) (2,0) (2,1) (2,2); north-east (-1,-1) (0,-1) (1,-1) (1,0) (1,1) (0,-2) (1,-2) (2,-2) (2,-1) (2,0). This keeps the squares a step in front of the player visible whatever the narrow cone says. Source: class E read (the eight lists; this
     file's table is checked by `FORCED_VIEW` in `check_lighting_new.py` against the source's table, and every list is symmetric about its facing). Not measured separately: in the open-field scenes no square within two squares of the player is could-see and not can-see (0 of 361 in `lg-probe1`).
     Status: source only.
LG10. **When the engine recomputes.** The lighting engine runs on its own thread at the lighting rate (client option `lightFPS`, file only, 5 to 60, default 15 updates a second; the engine clamps 1 to 120). The main thread reads a square again only when the engine's update counter for the player has moved and the square is
      marked dirty. A global relight (all squares, the "dirty global lights" counter) is requested by: any change of the sky light level, the night strength crossing 0.5 (the flag the street lamps follow), the grid power turning on or off, a light source added, removed, recoloured or switched, a change of a building's doors, curtains or windows, and the room lights'
      power. A change of the ambient value is followed by the squares after up to about 100 frames and then in one step (`lighting.md` Li10; at 60 frames a second and 15 updates a second this is the engine's relight taking several updates). Visible-room data is refreshed at most two updates after a building changed. Status: source only for the
      triggers, measured for the delay.
LG11. **The dark multiplier.** The "dark multiplier" (`getDarkMulti`) and its target (`getTargetDarkMulti`) are the engine's fade state of a square, used by the renderer only for the window and curtain targets of `spec/render/cutout-audit.md` CO-O2 and CO-O3 and for room fading that the shipped Lua never switches on (`vision-darkening.md` VD9). Measured (`lg-probe1`, 20 phases of the open
      field and a house at noon, `lg-probe2` at night): squares that are seen have multiplier 1 and target 1 whether or not they are in view and whatever the hour (the seen square 2 east of the player had 1 and 1 at every one of the 17 hours); squares never seen have target 0 and a multiplier of 0, or the edge fraction 0.5, 0.667 or 0.75 (the same
      fractions as the square's own light, Li2) when the squares around them are seen. The multiplier changes in steps, not by a fade (a square entering the view went 0, then 0.5 or 0.67, then 1 over 4 to 6 updates: 24 and 30 frames after a turn by day, updates 37 and 41 at night). Status: verified.
LG12. **A square's colour vanishes in one step, not by a fade.** Turning the player so that a seen square leaves the cone changes nothing in its colour (seen squares keep their ground light, by day and by night, `vision-darkening.md` VD4); a never-seen square that enters the cone goes from its edge fraction to the full ground within 6 updates.
      There is no timer-based fade-out of explored squares in the stock. Status: verified for the day (turn trace, 150 frames, 7 squares), night in `lg-probe2` (see `vision-darkening.md`).

## Edge cases

- Squares of unloaded chunks have no record: their colour reads black and a chunk is not drawn until the engine has lit it once (`cutout-audit.md` CO-L9).
- A tree on the player's own square makes the whole view black (`vision-darkening.md` VD8); the grid itself is unaffected.
- Squares with no floor and nothing on them have a record (the engine treats them as air).

## Randomness

None in the grid.

## Lua-visible API

`IsoGridSquare:getLightInfo(playerIndex)`, `getVertLight(i, playerIndex)`, `setVertLight(i, color, playerIndex)` (writes the cache only; the next engine update overwrites it), `getDarkMulti`, `getTargetDarkMulti`, `setDarkMulti`, `setTargetDarkMulti`, `getLightLevel(playerIndex)`, `getLightLevel2`, `interpolateLight(info, x, y)`,
`GetRLightLevel`, `GetGLightLevel`, `GetBLightLevel`, `getLampostTotalR`, `getLightInfluenceR` (old accumulation fields; read 0 in the stock path), `isCanSee`, `isCouldSee`, `getSeen`, `isSeen`, `setCanSee`, `setCouldSee` (setters write the cache only), `isSeenByAnyLocalPlayer`; `getCell():getLightInfoUpdate()`, `PerformanceSettings` getters `getLightingFPS`, `getLightingQuality` (always 0).

## Harness

`python3 tests/oracle/render/lighting/check_lighting_new.py` sections `vertex` (LG3: the max rule over the squares of `lg-probe1`, open field 888 of 888), `dm` (LG11, LG12). Our implementation: the same scene's squares with their light values, compared vertex by vertex with `getVertLight`.
