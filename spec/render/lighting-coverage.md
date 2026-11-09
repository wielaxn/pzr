# Lighting, night and vision darkening: what was examined and what was not

DRAFT 2026-11-08 (spec writer, Track C output). The completeness argument of the research of `docs/plans/to-playable.md` phase 1 item 5 and of the owner's light-switch report. Files: `lighting.md` (earlier measured laws, Li1 to Li28), `lighting-sky.md`, `lighting-grid.md`, `lighting-sources.md`, `lighting-draw.md`, `lighting-switches.md`, `vision-darkening.md`; ledger `spec/ledger/lighting.tsv` (60 rows);
checkers `tests/oracle/render/lighting/`. "Source searches" are by name over the decompiled tree (class E, paths in the gitignored `.local/class-e-reads/lighting-2026-11-08.txt`).

## What each rule group rests on

| group | rules | oracle | source reads (grouped) |
|---|---|---|---|
| sky light, time of day, season, weather, moon, night darkness | LS1 to LS12, Li10 to Li14, Li21, Li23 | 138 climate rows over 17 hours; Li10 sweeps; five desaturation phases; the whole-day traces of `lighting.md` | the render settings, the game clock's sky light, the weather manager's accessors; searches: `getSkyLightLevel`, `getAmbient`, `NightDarkness`, `AlwaysDayCheat`, `NightVision` |
| grid, vertices, update rate | LG1 to LG12 | 722 squares (361 open, 361 house), vertex rule 888 of 888, multiplier traces | the engine's Java side (inputs and per-square refresh), its thread loop; searches: `getVertLight`, `darkMulti`, `lightFPS`, `dirtyGlobalLights` |
| sources | LT1 to LT14 | 33 squares of colour test, the street lamp colour (255, 160, 40) and night rule, the tile data, earlier Li8 to Li28 | every place a light source is made (lamp posts, switches, fires, fireplaces, televisions, thumpables, vehicles, characters on fire, muzzle flash); searches: `new IsoLightSource`, `addLamppost`, `addTempLight`, `lightSource` |
| drawing | LD1 to LD16 | Li12, Li1 to Li5, pictures of the polygon runs | floor, wall, object, item and model light code; shadows module; searches: `getVertLight`, `interpolateLight`, `BlackedOut`, `NoWallLighting`, `renderShadow` |
| vision darkening | VD1 to VD14 | seen/unseen light of 1,266 squares, the black-out distance run, the polygon on/off pictures | the vision polygon module and its shaders; the black-out check in the chunk renderer; searches: `DrawPlayerCone` (dead code), `viewConeOpacity`, `RenderVisionPolygon`, `configRoomFade` |
| switchable lights | LS-S1 to LS-S11 | 328 rooms (62 on), 408 lamps, the grid, generator and power results of Li24 and `electricity-generators.md` | the light switch object in full, the room and meta-grid readers, the cell loader, combat's lamp shooting; searches: `lightsActive`, `canSwitchLight`, `bulbItem`, `setHydroPowerOn` |

## Data files and tables

Tile light properties (1,352 tiles with `lightR` and relatives; 3,682 with `streetlight`) from the tile dump; the sandbox variables `NightDarkness`, `NightLength`, `ElecShut`, `ElecShutModifier`, `GeneratorTileRange`, `GeneratorVerticalPowerRange`, `LightBulbLifespan`, `DayNightCycle`, `MaxFogIntensity`, `FogCycle` (`spec/data/sandbox-options.tsv`); the client options `lightFPS`, `viewConeOpacity`, `fogQuality`, `corpseShadows`, `disableLightningDuringStorms`, `worldMapBrightness`
(`spec/data/client-options.tsv`); the shader files of the vision polygon (class A). The vehicle scripts' light parts and the item scripts' light numbers are in Li18 and Li25 (measured).

## API (Lua-visible)

Collected in the "Lua-visible API" section of each file: squares (`getLightInfo`, `getVertLight`, `getDarkMulti`, `getTargetDarkMulti`, `getLightLevel`, `interpolateLight`, flags), sources (`IsoLightSource.new`, `addLamppost`, `removeLamppost`), switches, items (`getLightStrength`, `getLightDistance`, `getTorchDot`, `isTorchCone`, `isEmittingLight`), the climate manager and the game time (`getSkyLightLevel`, `setTimeOfDay`, float and colour getters and overrides, `getThunderStorm():triggerThunderEvent`, `launchFlare`), player cheats and traits,
vehicles, the world's power switch, performance getters. The names were checked against the API dump (`.local/golden/api_dump`) and `python3 tools/spec_names.py --check` (0 class B names).

## Not covered, and why

- **The native lighting engine's internal algorithm** (the exact flood and fall-off beyond Li8 and Li19, the edge-fraction function of VD4, the vertex rule next to walls, the update scheduling): the library is not part of the decompiled tree; only its inputs (class E) and outputs (the oracle) are specified. Open: `render.vision.dark.003`, LG-Q1.
- **Weather drawing** (rain, fog, snow masks and shaders, cloud shadows, the fog quality option): item 6 of `to-playable.md`; only their effect on the light (none) and the picture-level numbers of Li14 are here.
- **Vehicles' light shape beyond Li25, the light bar, the television's light, flares, goggles, the muzzle flash, burning characters, the thumpable lamp**: source only (LS8, LS9, LT7 to LT12) because the oracle could not make them headless (no firearm, flare or television object; goggles are debug only).
- **The vision polygon's exact pixels** (VD7): the effect is measured as a picture difference with the first runs (hides the squares behind sight-blocking walls, no effect elsewhere); the shader's alpha and the depth interplay are source, not separated by a lighting-off pair of the same world: open `render.vision.dark.005`.
- **Characters' model light and shadows** beyond the silhouette (LD8, LD10, source only): the stock picture of a character at three hours could now be taken in a solo world (LS12); not done.
- **Split screen, multiplayer sync of light state, saves of the room flag, upper floors and basements** (LG6, LS-S10): source only or not measured.
- **Seed independence of the room light roll** (LS-S1): source (unseeded generator) and per-world statistics (25.7 percent); a same-spawn repeat is open (`render.lighting.switch.002`).
- **A shut door's light transmission** (LG7): open `LG-Q1`.
- **Brightness, contrast and gamma options, low-quality lighting modes**: none exist in 42.22 (checked in the option files and the performance settings; `lightFPS` and `viewConeOpacity` are the only light-related file options).

## Checks run for the files of this research

`python3 tools/spec_names.py --check` (0 class B names), `python3 tools/check_tags.py` (0 problems), `python3 tests/oracle/render/lighting/check_lighting_new.py` (sections sky 138 of 138, vertex 888 of 888, tiles 2 of 2, lampcol 33 of 33, desat 5 of 5).
