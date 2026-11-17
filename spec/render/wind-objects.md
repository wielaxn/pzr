# Wind and weather on the objects of the world: the sway of trees, bushes and plants, and what does not move

Ledger ids: render.wind.sprites.001, .shared.001, .motion.001, .pixels.001, .hit.001, .smoke.001, .vehicle.001, .others.001, .options.001, .rate.001, audio.wind.list.001, render.weather.splash.001
(`spec/ledger/weather.tsv`); answers QUESTIONS `render.weather.windsway.001`. Tier: statistical for the motion (a random walk of targets: the distribution and the time scale are compared, not a sequence), exact for which objects, which corners and the units. **Status: specified from source; the numbers of Parts 2 and 3 await a stock run (Status of the evidence).**
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/wind-objects.md". Companions: [weather](../time/weather.md) (WP17: the gust, the wind angle), [weather-draw](weather-draw.md) (the layers that follow the same wind), [tree-fade](tree-fade.md) (trees drawn every frame),
[objects](objects.md), [erosion](erosion.md) (which picture a tree, bush or grass tuft gets), [frame-time-multiplier](../time/frame-time-multiplier.md) (the update's multiplier), [tile-definitions](../data/tile-definitions.md) (`MoveWithWind`, `WindType`).
Written by a spec writer who read the decompiled source (class E: the object-effects class and the draw paths that use it, paths only in `.local/class-e-reads/wind-objects-2026-11-15.txt`). The stock run that was to reproduce the numbers (a probe that reads the effect values of watched objects, and pictures; scenes, probe and
analysis in `tests/oracle/wind/`) could not start in this session (see "Status of the evidence"); one stock picture series (run `wo-1`, option at its default) is measured. Marks: **M** measured on the stock, **S** source only (extra review).

## Behaviour

**With the stock's default settings nothing in the world sways in the wind.** The option "Wind Sprite Effects" (`doWindSpriteEffects`) is **off** by default (and forced off when an old `options.ini` is read). With it on, every tree and every plant picture whose tile
definition carries the property `MoveWithWind` leans and wobbles: the top of the picture shifts sideways (and a little up and down) while the foot stays fixed, a new random target every half second to five seconds, eased with a cosine, the size and the speed
set by the wind (the gust of weather WP17c, not the plain wind channel), the direction by the sign of the wind angle intensity. Stiffer plants (`WindType` 2 and 3) start to move only at higher wind. Rain and snow, the season and the time of day do not change the sway; the weather acts only through
the wind value the stages raise (weather WP10: storms 0.2 + 0.5 w, blizzards 0.75 + 0.25 w, tropical storms 0.4 + 0.6 w).

Independently of the option, **hits shake the object**: a character walking into a tree or a bush makes it rustle (a few hundredths of its size), a weapon hit shakes a tree, a thump shakes a door (WO11). These use the same four-corner shift and run with the option off (the door shake has its own option, default on).

The fire's **smoke does not bend with the wind** (WO13), **vehicle windows get no rain drops** (WO14), and no clothes line, flag or other tile object moves with the wind: the list of what does react to the wind in the world is WO15. Clouds, fog, rain, snow, puddle ripples, water ripples and
flares drift with the wind and are specified elsewhere (WD2 to WD9) or listed in WO15.

## Inputs

- the client option `doWindSpriteEffects` (default false, `options.ini`, the options screen's display page, label "Wind Sprite Effects") and `doDoorSpriteEffects` (default true, "Door Shaking on Hit"); both client-only;
- the gust `windTickFinal` (weather WP17c: `clamp01(wind + gust)`), and **only the sign** of the wind angle intensity (negative: left; zero or positive: right); neither is read on a dedicated server;
- the update's multiplier of the game's plain form `getMultiplier()` (1.6 times the thirty-frame form of frame-time-multiplier), which includes the game speed (a sleeping character: 200 x 30 / frame cap, so the sway runs fast);
- the tile definition of the object's picture: `MoveWithWind` (a flag) and `WindType` (1, 2 or 3; absent means 1), class A data (`media/tile_definitions/*.tiles`);
- whether the picture is a bush (the pictures `f_bushes_1_0` to `f_bushes_1_31`) or the object is a tree: these are the *tree-like* class, everything else with `MoveWithWind` is the *plain* class;
- the object's square and its two diagonal neighbours (WO3).

## Outputs

Per object with an effect, four corner shifts `(x1, y1)`, `(x2, y2)`, `(x3, y3)`, `(x4, y4)` (top left, top right, bottom right, bottom left) in units of the picture's size (see WO8); with the wind only `x1 = x2` and `y1`, `y2` are non-zero, the bottom corners stay 0. The draw moves the corners by them.

## Rules

### Part 1. What sways (WO1 to WO3)

- **WO1 Which objects (class A data: the install's tile definitions, counted by `tools/oracle/pztiles.py`).** An object has a wind effect when its picture has `MoveWithWind`. The tile definitions of the pinned build give it to: the ordinary tree pictures `e_<species>_1_0` to `_7` (the four growth steps and their second
  set), the three jumbo sizes of every species (`..JUMBO_1`, `..JUMBOXL_1`, `..JUMBOXXL_1`), grass `e_newgrass_1_K` for the columns 0 to 5 of each row (not 6 and 7), the bushes `f_bushes_1_0` to `_31` (the bush base pictures) and parts of the rows from 64 on, the plants `d_plants_1_0` to `_23` and
  `_32` to `_39`, `_48` to `_55`, `d_generic_1` (59 pictures), `d_streetcracks_1` (96 pictures: the weeds in cracks), `vegetation_farm_01` (19), `vegetation_foliage_01` (13), `blends_grassoverlays_01` (54) and `fencing_burnt_01` (4). **The seasonal leaf pictures of a tree (attached
  pictures, indices 8 to 31) have no `MoveWithWind` of their own: they are drawn with the tree's own effect**, so the crown sways as one with the trunk; the same holds for every attached picture of a plant (bush flowers, grass). Counts by `WindType` (pictures): tree sheets 409, of which type 1 (no property): the ordinary and first jumbo pictures of
  `carolinasilverbell`, `riverbirch` and `virginiapine`; type 2: those of `americanlinden`, `cockspurhawthorn`, `dogwood`, `easternredbud`, `redmaple`, `yellowwood`; type 3: those of `americanholly` and `canadianhemlock`; **the extra large and extra extra large jumbo pictures of every species are type 3**.
  Grass: columns 0 to 5 of the row 0 (step 2) are type 1, of the row 1 type 2, of the row 2 type 3 (`K = 24 b + 8 j + c`, erosion R32: the grown grass of step 2 is the stiffest to move: type 1 is the *most* mobile); bushes `f_bushes_1_0` to `_7` and `_16` to `_23` type 2, `_8` to `_15` and `_24` to `_31` type 1;
  `d_plants_1_0` to `_15` type 2, the others type 1; `d_streetcracks_1` type 2; `d_generic_1` 32 of type 1, 10 of type 2 and 17 of type 3. The engine reads both properties from the data; this list only tells what to expect.
- **WO2 Option (M).** With `doWindSpriteEffects` off (the default) the shared effects stay at zero (every new target is zero) and no object is drawn with them. *Measured* (run `wo-1`, scene `r_wind_trees`, the option at its default, wind 0 to 0.7 in 17 pictures at 1,280 x 720, a positive wind angle, the
  whole world including the natural trees in view): **no pixel of any picture differs from the wind-0 picture by more than 8 of 255 grey levels** (the pictures differ from each other in about 195,000 pixels by 1 to 8 levels everywhere: the picture's own grain, also between two wind-0 pictures). Switching the option redraws the trees and the plants at once. Trees and plants with the option on
  are drawn every frame (WO17); with it off they are part of the cached chunk pictures.
- **WO3 Shared effects and who gets which (S, D).** The game keeps **15 effects for each of 3 wind types for each of 2 classes**: 90 in all, shared by every object. An object takes the *next* effect of its class and its picture's wind type from a global round-robin counter (one counter for the tree-like class, one for the plain class, counting over the
  wind types) when it is added to the world and whenever its picture changes; so neighbours often move in step and two objects of one wind type hold one of 15 phases. The assignment is not reproducible (it depends on the load order): parity is statistical, **the phase of an object is uniform over the 15 effects of its type**.
  An object gets **no effect** when (a) the square to the south-west of its own square (x - 1, y + 1) is not exterior and holds a wall on its north edge, or (b) the square to the north-east (x + 1, y - 1) is not exterior and holds a wall on its west edge: a plant next to a building's corner stays still (S: not measured, QUESTIONS `render.wind.wall.001`).
  An object whose picture lacks `MoveWithWind` (after a change of picture) loses its effect.

### Part 2. The motion (WO4 to WO7)

All effects are updated once per update of the client's world (not on a dedicated server), in this order of units: the "updates" below are *multiplier units* (every update adds the plain multiplier; at 60 frames per second and game speed 1 that is 0.8 per update, so **48 units per second**; M, `windprobe` rows give the multiplier of
each update). An effect moves toward a target for a *segment*, then draws a new target.

- **WO4 Inputs per update (S).** `w` = the gust `windTickFinal` (not the plain wind: at plain wind 0.5 the gust varies between about 0.45 and 0.55, at 1.0 it is at most 1.0); `angle` = +1 for a wind angle intensity of 0 or more, else -1. The class table:

  | class | wind type | calm below (wind) | skew `s` | vertical skew `v` |
  |---|---|---|---|---|
  | tree-like | 1 | 0.08 | 0.6 | 0.04 |
  | tree-like | 2 | 0.15 | 0.3 | 0.06 |
  | tree-like | 3 | 0.30 | 0.15 | 0.04 |
  | plain | 1 | 0.02 | 0.575 | - |
  | plain | 2 | 0.20 | 0.375 | - |
  | plain | 3 | 0.60 | 0.175 | - |

  The *scaled wind* `w'` is 0 when `w` is at or below the calm value `c`, else `(w - c) / (1 - c)`. (S: the numbers are read from the game's source; the probe run that reproduces them is open, see Harness.)
- **WO5 A segment of a tree-like effect (S, statistical).** When the segment ends (the elapsed units reach its length), draw the new length `L` uniformly from `[20 + 100 (1 - w'), 70 + 200 (1 - w')]`. If `w'` is 0.01 or less (or the option is off) the new target is zero in all four numbers. Otherwise
  `shake = 0.6 w' + 0.4 w'^2`, and a *gust state* (one flag per effect, starting off) decides the horizontal target: **while the flag is on**, `x = U(-0.1 + 0.6 w', 1) x angle` and the flag stays on with probability `P(U(0,1) <= U(0, 0.75 w'))`; **while it is off**, `x = U(-0.1, 0.2) x angle` and the flag
  goes on. Then `x1 = x2 = x s shake`, and `y1`, `y2` are drawn independently, each `U(-1, 1) (0.01 + v shake)`; `x3 = y3 = x4 = y4 = 0`.
- **WO6 A segment of a plain effect (S, statistical).** The same with: `L` uniform in `[20 + 50 (1 - w'), 60 + 100 (1 - w')]`; calm limit 0.05 (`w'` at or below it gives zero targets); `shake = 0.55 w' + 0.45 w'^2`; flag on: `x = U(-0.1 + 0.9 w', 1) angle`, stays on with probability `P(U(0,1) <= U(0, 0.95 w'))`; off: `x = U(-0.1, 0.2) angle`, flag on;
  `x1 = x2 = x (0.025 + s shake)`; **`y1`, `y2` are 0 unless `w' > 0.5`**, then each `U(-1, 1) 0.05 shake`.
- **WO7 Interpolation (S).** Between segments the four numbers go from the last target to the new one by a cosine ease of the elapsed share `t = elapsed / L`: `a (1 - e) + b e`, `e = (1 - cos(pi t)) / 2`; the elapsed units grow by the multiplier of each update; at the end of a segment the last target is the finished one. A calm effect eases back to 0 over its segment (it
  does not snap). The values are shared: every object of one effect shows the same numbers. Expected values (the model `tests/oracle/wind/model_sway.py`, 60,000 updates each, gust ignored; the probe's measured table follows in WO8): the mean horizontal shift `mean |x1|` (fraction of the picture's width) of a tree-like effect of type 1 is 0.002, 0.015, 0.030, 0.075, 0.139 and 0.290 at the
  wind 0.1, 0.2, 0.3, 0.5, 0.7 and 1.0 (maximum 0.60 at 1.0); of type 2: 0, 0.003, 0.011, 0.032, 0.064, 0.145 (maximum 0.30); of type 3: 0 up to 0.3, 0.010, 0.026, 0.073 (maximum 0.15); of a plain effect of type 1: 0.015, 0.028, 0.047, 0.100, 0.176, 0.365 (maximum 0.60), of type 2: 0 up to 0.2, 0.016, 0.047, 0.098, 0.244 (maximum 0.40), of
  type 3: 0 up to 0.5, 0.018, 0.122 (maximum 0.20). The mean segment is 45 units (0.9 s) at wind 1.0 and about 195 units (4 s) in calm for the tree-like class, 40 and 115 units (2.4 s) for the plain class. The time scale and the table above are **source only until the probe run `wo-2` reproduces them** (the probe `tests/oracle/wind/mod/pzr_windprobe` reads each watched object's four numbers every second update; the first run's probe wrote nothing because it waited for an event that did not come, the second waited 40 minutes for the client lock).

### Part 3. How the numbers move the picture (WO8)

- **WO8 Pixels (S).** The four numbers shift the four corners of the picture; the picture is stretched between them, so with the wind the top moves and the foot stays. **A plain object:** the corner shift is the number times the **drawn width** (x) or **drawn height** (y) of the picture in screen pixels (after the
  object's own scale; the 64 by 128 pictures are drawn double); `x1` is to the right for the top left corner, positive down for `y`. **A tree:** the tree is drawn upright in the world (not as a flat sprite) in the frame of the texture's own pixels: the shift of a top corner is `x x 128` pixels horizontally and `y x 256` pixels vertically **whatever the texture's size**
  (a 128 by 256 ordinary tree shifts by `0.6 x 128` = 77 pixels at most; a 640 pixel wide jumbo shifts by the same pixels, so it sways less relative to its size); both its textures (the base picture and the attached leaf picture) and the two halves of the jumbo (trunk, crown) take the same numbers. Nothing is applied for an all-zero effect.
  The shift is per corner and linear, so the picture shears; the shadow of the object, its light and its depth are not changed. S: not yet measured (the pictures of run `wo-2` and `analyze_wind.py shear` are the gate of task W11b); the direction (positive `x` to the right) is source only.

### Part 4. The hit effects, same machinery (WO9 to WO11)

- **WO9 Dynamic effects (S).** An object can also hold one *dynamic* effect of its own beside the shared wind one (the three kinds below). Its numbers are drawn the same way (a segment, a target, the cosine ease) and **when the option is on the dynamic effect starts from the object's wind numbers and adds them at every update**, so a rustle rides on the sway.
  The effect is removed when its time is out. Drawing a dynamic effect invalidates the cached chunk picture of the object's square twice (start and end).
- **WO10 Random rustle of the trees (S).** Independent of the player and of the option (but drawn only with the option on, because only then the shared effects are shown), one rustle at a time is added to one of the 15 shared effects of a random wind type of the tree-like class: the next one starts a time `U(400 + 400 (1 - w), 1200 + 3200 (1 - w))`
  units after the last started (about 17 to 92 s at wind 0, 8 to 25 s at wind 1), runs 45 to 60 units and is the vegetation rustle of WO11, with the *small* numbers when `w > 0.45` and `U(0,1) < U(0, 0.8 w)`. It is the shared effect that twitches, so every tree of that slot does.
- **WO11 Hits (S, the numbers are source only; the trigger is M by the stock's playing).**
  - *Vegetation rustle*: when a character's own square or the square one feeler step ahead holds a tree or a bush (and the character is on the lower half of the level), every tree and every bush on it starts a rustle unless it already has a dynamic effect. Length `U(45, 60)` units. Segments `2 + 6 t` units (t: the elapsed share of the whole length), targets `x`, `y` each `U(-0.015, 0.015)` (a tree of the size 5 and more (jumbo): `U(-0.00625, 0.00625)`), times 0.6 when the gust is below 0.15; ends with 3 units to 0 in x (the y target stays until the effect is removed). On a tree the shift is in the tree's pixels (WO8).
  - *Tree shudder*: a weapon hit on a tree (and a vehicle hitting one) starts a shudder (reused when one runs): length `U(45, 60)`, segments `3 + 15 t`, `x1 = x2 = U(-0.02 - 0.16 (1 - t), 0.02 + 0.16 (1 - t))` (a jumbo tree: half), end 10 units to 0.
  - *Door hit*: a thump or a hit on a door, window, thumpable or barricade (the option `doDoorSpriteEffects` must be on) starts a hit: length `U(15, 30)`, segments `1 + 2 t`, all four corners the same `x = U(-0.005, 0.005)`, `y = U(-0.0075, 0.0075)`, end 3 units to 0.
  Needed to close: the three effects' size on screen, a probe like `tests/oracle/wind/` with a placed character (`render.wind.hit.001`).

### Part 5. What does not react to wind (WO12 to WO14)

- **WO12 Season, rain and snow (S).** The sway has no input from the season, the precipitation, the snow cover or the fog, except that the wind value itself rises in stages (weather WP10) and that the object's picture changes with the season and has its own `WindType` (WO1). A tree stripped of leaves in winter keeps its trunk picture and its wind type; the leaf picture (attached) goes.
- **WO13 Smoke (S).** Fire and its smoke are looped sprite animations (frames of the picture sheets `Fire` and `Smoke`, 30 frames, the smoke tinted grey at 0.3 alpha) attached to the fire object: they have no wind effect and **no bend**. The game also has a GPU particle system for fire and smoke that reads the wind (a vector `(sin 6a, cos 6a) x wind`);
  it is **never drawn in play** (only the shader programs are loaded by a debug state; nothing calls its draw). Chimneys, barbecues, fireplaces and burning objects use the same fire object. (S for the draw; the scene `r_wind_fire` is the check, not run.)
- **WO14 Vehicles (S; the shaders are class A data).** A vehicle's windows show **no rain drops, no wipers and no water**: the window panes reflect the sky box (the time-of-day picture), the same in rain and clear weather (the vehicle shaders have no rain input). Rain's only effects on a vehicle: the engine-and-rain ambience loop `VehicleAmbiance` plays while it is
  raining and the vehicle is outside a room within 20 squares of the listener, and the tyre grip factor falls by 0.3 while it rains (sim, `sim.vehicles.*`). Nothing to draw: the later vehicle work needs no weather pass.

### Part 6. Everything else the wind moves (WO15, list; each its own spec or S)

- **WO15** (a) rain streaks and snow flakes: slant and speed (WD2 to WD6); (b) the cloud sprites and the row fog drift (WD2, WD7); (c) puddle ripples: the offset accumulates `(sin 6a, cos 6a) x wind x 0.05` per update (WD9); (d) water ripples (the shore and river shader): `(sin 6a, cos 6a)` times
  `wind x 5` times 0.05 (x) and 0.15 (y), by `mult / 1.6` (S, no water pass built); (e) the sky box clouds: the wind angle and intensity are shader inputs (lighting-sky, S); (f) flares (signal flare drift): `windSpeed / 60 x wind x (sin, cos) of the wind angle in radians` per update (S, flares not built);
  (g) the queue screen's windsock and Beaufort text (UI); (h) the player's animation variables `Windspeed` and `WindForce` exist and **no shipped clip reads them**; (i) gameplay: wind chill, the firearm hit penalty `wind x (penalty - 0.x aiming) x distance` outdoors, the thrown or dropped lit torch? (no), fishing (`wind >= 0.5` ends a bite),
  the moodle of wind chill (`sim.body.temperature.001`, `sim.traits.effects.001`, `sim.fishing.*`); (j) **not wind:** the ground rain splash, see `render.weather.splash.001` below.

### Part 7. Rate and cost (WO16, WO17)

- **WO16 Update, not frame (S for the sway; the update rate itself is measured, time-and-determinism).** The effects advance in the world update (one per frame on the client, by the multiplier), so on a 144 Hz display the sway steps with the frame rate but its speed in wall time is the same; the picture reads the newest numbers at every frame.
- **WO17 What is drawn per frame (S).** With the option on, every tree (also one with no effect) and every plant with an effect is excluded from the cached chunk pictures and drawn each frame; a rustling or shuddering object is also drawn each frame while the effect runs. With it off, trees are cached except those faded, translucent or
  shaking. The cost of the option on the church lot at zoom 1, uncapped, was about +0.35 ms per frame in a third-party measurement (PZ_Optimization `findings-foliage-sway`; not ours).

### Part 8. For the audio pass (list only; the sound is not specified here)

- **WO18** The global parameter `WindIntensity` (the wind intensity cut to three decimals; weather-draw WD13); the sound of walking through trees and bushes (a per-square rustle source added for each tree or bush square a character enters within 20 squares of the listener); wind in the weather ambience events (the bank's own parameters; `audio.cat.weather.001`).
  The sway itself makes no sound.

### Part 9. The ground rain splash (not wind; for the weather task)

- **`render.weather.splash.001` (S, not specified further).** On every exterior, vegetation-free, solid floor square the player could see, while it rains, a 4-frame splash picture (`RainSplash_00_0` to `_3`, tinted 0.8, 0.9, 1.0 times the light, alpha 0.6) starts at a random place of the square (0.1 to 0.9) with a chance per frame of
  `1 / (floor(5 / intensity) x 100)` (adjusted for the frame rate) and runs 12.5 frames at the 30 frames per second rate; `intensity` is 1 to 5 by the rain strength. This is not in weather-draw. Listed in QUESTIONS; it is a smaller piece than the sway.

## Status of the evidence

**M (measured on the stock): only WO2** (the option off: no picture changes with the wind, 17 pictures, 0 pixels over 8 grey levels) **and the class A counts of WO1** (the tile definitions of the install). **Everything else in Parts 2 to 7 is source only (S)**, written from the decompiled game and
cross-checked against a third-party description of the option (the PZ_Optimization findings file, which says the same: top corners offset by one of 15 shared random-target lerps per wind type, objects drawn every frame, characters start a rustle). The tooling to measure it is built and checked (`tests/oracle/wind/`: scenes, probe mod, wrapper that runs the screens oracle with it,
the reference model, the analysis with a shear estimator that recovers synthetic shifts to 0.2 px); the stock run did not happen in this session (client lock held by other oracle runs for 30 minutes at over 8 GB free). **The numbers are therefore to be checked by the first run before the implementer relies on them**; the gate of W11c is written against the model, and W11b against the shear table of the run.

## Ranges and edge cases

Wind below the calm limits gives still objects (type 3 trees below 0.30, plain type 3 below 0.60). A negative wind angle gives the mirror picture of the same sway with the same sizes. Game speed 2 or more advances the effects faster (they are in multiplier units); a sleeping character's 200-fold multiplier makes them whirl (not drawn: the
screen is dark). The effects are global and never freed; an object taking one does not give it back. An object near a building corner (WO3) has none. A tree whose size changes (erosion) changes its picture and takes a new effect. Two players (split screen) share the same effects and draw them in both views. The effect is client-only: it is not saved, not sent, not in the sandbox.

## Randomness

The target, its length and the gust state of each of the 90 shared effects are random per client and per run, from the game's own random stream (not the world's). Parity is by distribution: the mean and the 95th percentile of `|x1|`, the maximum and the mean segment length per class, wind type and wind
(WO7, measured in WO8), never the pattern. The phase of an object is uniform over its 15 effects (WO3).

## Lua-visible API

`IsoObject:getWindRenderEffects()`, `getObjectRenderEffects()`, `getObjectRenderEffectsToApply()`, `setRenderEffect(type[, reuse])`, `removeRenderEffect(effect)`; the effect object's public numbers `x1, y1, x2, y2, x3, y3, x4, y4`; `IsoSprite:isMoveWithWind()`; `getCore():getOptionDoWindSpriteEffects()`, `setOptionDoWindSpriteEffects(bool)`,
`getOptionDoDoorSpriteEffects()`, `setOptionDoDoorSpriteEffects(bool)`; `ClimateManager.getWindTickFinal()`, `getClimateManager():getWindIntensity()`, `getWindAngleIntensity()`. The shipped Lua calls none of the effect functions; it only has the two option check boxes.

## Harness

`python3 tests/oracle/wind/make_wind_scenes.py` then `python3 tests/oracle/wind/run_wind.py --run-id wo-1 --scene r_wind_trees --scene r_wind_plants --scene r_wind_fire` and `--windfx 0 --scene r_wind_off` (the probe mod `tests/oracle/wind/mod/pzr_windprobe` logs the effect numbers; the wrapper patches the screens runner in memory, nothing in `tools/` is changed);
analysis `python3 tests/oracle/wind/analyze_wind.py series wo-1` (the time series against `model_sway.py`) and `shear wo-1 r_wind_trees` (the picture shear against the probe at the grab). Gates for ours: W11b/W11c in `docs/plans/agent-queue.md`.
