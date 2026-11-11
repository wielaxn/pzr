# How the light reaches the pixels

DRAFT 2026-11-08 (spec writer, Track C output; class E read, see `spec/PROVENANCE.md`, entry `spec/render/lighting-draw.md`). Siblings: `lighting-grid.md` (the numbers per square and vertex), `lighting-sky.md`, `lighting-sources.md`, `vision-darkening.md` (black and the vision polygon).
Older pictures-level rules: `lighting.md` Li12 (objects), Li13 (season tint), Li14 (weather), `final-pass.md`, `edges-and-shadows.md`, `characters.md` CH3.

Ledger ids: render.lighting.draw.001 to render.lighting.draw.016 (`spec/ledger/lighting.tsv`).
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`).

## Behaviour

There is no light texture and no lightmap pass. Every sprite and model is **multiplied by a colour at the time it is drawn**: floors and walls by four vertex colours (a gradient), ordinary objects by the colour of their square, dropped items and characters by an
interpolated colour. The vision polygon (`vision-darkening.md`) is drawn over the world after the floors and before the translucent objects. The whole frame then goes through the final pass (`final-pass.md`: contrast, filter, season tint, weather effects). Order, per camera level:
chunk floors and objects (cached per chunk and redrawn only when a square's light changes: a changed vertex colour or colour invalidates the chunk level), translucent floor objects, puddles, the water shore, rain splashes, the **shadows** of characters, **the vision polygon**, markers,
translucent objects, characters; after all levels, the final pass.

## Rules

LD1. **Floors: four vertex colours, a gradient.** A floor tile is drawn as the sprite times a colour interpolated from the four floor vertex colours of its square (`lighting-grid.md` LG3): vertex 0 (the map's north-west corner) is the top corner of the on-screen diamond, 1 (north-east) the right corner, 2 (south-east) the bottom corner and 3 (south-west) the left corner. A tile in a lit room
     next to a dark one fades from lit to black across its own width. A tile with a colour of 1 at every vertex is unchanged (Li1). Status: source only for the interpolation; Li12 (uniform light) verified.
LD2. **Walls: four colours as a quad.** A north wall (a sprite on the north edge of its square) is a quad whose lower corners take the floor vertices 0 (left) and 1 (right) and whose upper corners take the upper vertices 4 and 5 (a west wall: floor vertices 0 and 3, upper vertices 4 and 7; the corner piece draws both walls). **Two of the four corner colours are nudged** per wall piece: the floor vertex 0 is compared
     with the upper vertex 4 and the upper vertex 5 with the floor vertex 1 (for a west wall: 0 with 4 and 7 with 3); a nudged colour is multiplied by 1.045 where it is at least the one it is compared with and by 0.955 where it is lower, per channel, held to 1. At uniform light the two nudged corners are 4.5 percent brighter than the other two. Source: class E read; no picture confirms it yet (the measured Li12
     ratios were taken on floors and furniture). Status: source only (open: a wall at uniform light 0.5, `LD-Q1`).
LD3. **Ordinary objects: one colour per square.** Furniture, doors, windows, trees, vegetation and every non-wall, non-floor object is drawn with the colour of its own square (`getLightInfo`), not with the vertex colours; so a sprite is lit uniformly even where its picture overlaps squares of different light, and an object on a never-seen square is black
     (Li3). Li12 (median ratio within 0.004). Overlay sprites, attached sprites and blood on an object are drawn with the same colour. Status: verified (Li12).
LD4. **Wall attachments that "do not take wall lighting".** A tile with the flag `NoWallLighting` (some attached pieces and frames) is drawn with the square's colour instead of the wall quad's gradient. Source: class E read.
LD5. **Items on the floor and the corpses.** A world item (and a corpse, a mannequin) is drawn with the interpolation of the four floor vertices at its position inside the square (`lighting-grid.md` LG5), not with the square's colour. Source: class E read.
LD6. **Sprites that are not lit.** The picture of an on-sprite of a lamp (Li7), the muzzle flash model, the vision polygon and the selection and highlight colours are drawn at full strength: highlight colours (container outlines, the selected-object colour) replace the light colour while highlighted. Source: class E read for the highlight.
LD7. **No light-up of things drawn through the fog or snow.** The snow layer of a floor uses the same four vertex colours as the floor (source only).
LD8. **Characters (the model light).** A character's body is lit by: one ambient colour, the square's colour interpolated at the character's position (LG5), moved toward the target by one tenth of the gap per frame at game speed 1 (the step is the gap divided by 10 x the game speed multiplier); for a character a little above the floor (more than 0.2 above it) the colour is mixed
     with the interpolated colour of the square above by `(height - floor - 0.2) / 0.8`; outdoors and in a room the ambient is multiplied by 1.7 and given to two fill lights, one at (x - 2, y - 2, z + 1) and one at (x + 2, y + 2, z + 1), each at a quarter of it, radius 5000 (so the sun is two weak lights from the north-west and south-east, in map terms); and by up to four of the lights that
     reach the character's square (the engine's list of LG1), blended in over 1/60 and out over 1/60 of a game second at multiplier 1 per frame (the step is 1/(60 x multiplier) per frame, from black), sorted by their fade stage then by distance, each at 0.7 of its colour (a room light's light is placed at the character's own position at height 1 above the floor, radius from the room light), the other lights where they stand;
     a player with a torch and fewer than four lights gets a white light of radius 2 half a square in front at 0.25 above his own height. A character on a blacked-out square gets no lights and the ambient times `1 - fade` (`vision-darkening.md` VD9). Status: source only (the anim research notes the five slots; the picture of a character at three hours was identical in the oracle,
     which could not move the time: `anim.materials.light.001`, answered by LS12 now: use a solo world and `setTimeOfDay`).
LD9. **Vehicles** are drawn with the vehicle shader with the square's colour of the vehicle's own square and the vehicle's lights; not researched here (physics and render of vehicles are `models-vehicles.md`). Status: not covered.
LD10. **Shadows of characters.** Each character (and animal, corpse when the option `corpseShadows` is on, mannequin, vehicle) casts a soft ground shadow: a textured quad on the floor under it. There is **no sun direction and no time-of-day or moon dependence**: the quad's shape comes from the pose only (half width 0.45 square; length forward `(farthest foot or head
     projection ahead + 0.35) x 1.35` and backward likewise, at least 0.65 each way for people; 0.45, 1.4, 1.125 before the pose is known) and is smoothed by a tenth of the gap per frame; its darkness is `character alpha x mean(R, G, B of the square's colour) x 0.66`, so it darkens with the light of its square (black in the dark, none on an unlit square) and fades with the character; it fades out linearly as the
     character rises to 0.5 above the floor and is not drawn above that, in vehicles or for a hidden local player model. Skeletons cast half. Objects, trees and buildings cast no shadow in the stock (no shadow quad exists for them; the "shadows" in the pictures of walls at the edges of rooms are the vision polygon, `vision-darkening.md`). Source: class E read; measured silhouette: `models-scene.md` MS13 (90 by 43 pixels at zoom 1,
     eight facings the same). Status: source (shape numbers) and oracle (silhouette).
LD11. **The light switch overlay.** A lit light switch draws its on-sprite over its own (Li7), only if the player has seen its square, it is on and has power (`lighting-switches.md`). Status: verified (Li7).
LD12. **The rain, fog, snow and cloud effects** are separate full-screen or masked passes with their own numbers (the weather drawing item of `docs/plans/to-playable.md`; fog quality option 0 to 2, `fogQuality` in the options file); their measured effect on the picture is Li14 (cloud x (1 - 0.2 cloud); fog blends toward 230 of 255; rain streaks). This file does not specify them. Status: not covered here.
LD13. **Wetness.** No wet-floor multiply was found in the floor and wall draw that was read (they use the vertex colours only); puddles are their own pass with their own quality option (`puddlesQuality`). Status: source only (partial read).
LD14. **The final pass at night.** The frame's contrast curve and filter are the same at every hour (`final-pass.md` F1 to F3); the season tint of Li13 is the product of the desaturation and the daylight and so is 0 at night. Night goggles (debug only) replace the multiply by a full-screen green layer (colour 0.05, 0.95, 0.05, strength `1 - 0.9 x (1 - daylight)`). No other night curve exists: the night is the sky light of LS3 and the sources.
LD15. **Debug and quality switches.** The debug option that turns the lighting off (the scene files' `debug_options`, `tools/oracle/README.md`) forces every object colour to white; floors and walls keep their vertex colours (so never-seen squares stay black: Li5). The debug options for the floor and wall lighting draw the four vertex colours as red, red, blue, blue (floor) and the wall corners
     as six fixed colours instead of the light. The debug option for the vision polygon (default on, debug-only option: outside the debug mode the default holds, so the polygon is drawn in a normal client). The performance options are `lightFPS` (LG10), `viewConeOpacity` (`vision-darkening.md` VD7), `fogQuality`; the old "lighting quality" setter is a no-op (always 0), there is no brightness, contrast or gamma option in the options
     file of this build (the only brightness option is `worldMapBrightness`, for the map screen), and no low-quality lighting mode. Status: source (options), oracle (NoLighting, Li5).
LD16. **When a square's picture is redrawn.** The chunk-level picture of a square is redrawn when the engine reports a different colour, dark multiplier, light level or vertex colour for it, when its could-see flag changes (the cut-away flags), when a light source changes, and for every chunk when a building's doors or windows changed. Light does not "fade": the picture changes in one frame to the new colour (`lighting-grid.md` LG12).
     Status: source only.

LD6. **A sprite whose tile has the property `ForceAmbient` takes the sky's ambient as its light, not its square's.** The roof tiles of the stock sheets (2,166 tiles of 25 sheets: `roofs_01` to `roofs_05`, `roofs_30_01` to `_10`, `roofs_shallow_01`, the roof snow
     sheets, the burnt roofs, tents, trailer and bunker pieces) are drawn with one grey, the ambient of LS1 (not doubled), the same in every channel, whatever the light of the square under them is. Measured on the roofs of the house at the lower left of `r_indoor` and
     `r_co_night_a1` (stock pictures `lt2-indoor`, `lt2-co-night`): the stock's roof pixels are the unlit pixels times 0.848 and 0.874 where the climate rows of the sidecar say ambient 0.8211 and 0.8515 (`0.15 + 0.85 x ambient`); ours drawn with the square's light (255) were
     25 levels too bright, objects of `r_co_night_a1` 10 levels. The square's own light listed by the stock for the squares above the player is 0 (unseen) or the plain rules (seen 1.0, edge fractions 0.498 and 0.667), so the roofs are not lit by their squares; a level above the player has no
     seen rule of its own. A snow-covered roof reads the ambient times 1.2, held at 1 (source only, not drawn yet). Source: class E read (the property and its use in the draw), oracle (the roof pixels of two runs). Origin: ported. Status: verified on two scenes (roof pixel mean error 0.25 levels in `r_indoor`, 0.5 in `r_co_night_a1`).

## Edge cases

- A black vertex colour next to a lit one gives a gradient across the tile; an object (LD3) next to it is uniformly lit: the seam is visible. Not a quirk: the same in the stock.
- Zoom, window size and the gradient: none; the colours are per vertex.
- At light 1 the sprite is not changed (Li1); at light 0 it is black, not transparent.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:getVertLight`, `interpolateLight`, `getLightInfo`, `cacheLightInfo`; `getCore():getOptionCorpseShadows()`, `setOptionCorpseShadows(bool)`; `getCore():setOptionDisableLightningDuringStorms`; `getCell():renderShadows`, `renderDebugLighting`; `BaseVehicle:getShadowTexture`, `renderShadow`; `IsoGameCharacter:calculateShadowParams`, `renderShadow(x, y, z)`; debug option
setter `getDebugOptions():setBoolean(name, value)` (the oracle uses it).

## Harness

Floors, walls and objects: the pictures of `lighting.md` Li12 plus `check_lighting_new.py` section `floor` (the gradient across a floor tile lit on one side: not yet made). Shadows: `models-scene.md` MS13 and `characters.md` CH3.
