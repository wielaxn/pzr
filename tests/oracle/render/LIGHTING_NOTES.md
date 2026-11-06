# Lighting work: working notes

Role: spec writer and harness author, Track C (the decompiled source, the shaders and the shipped Lua's behaviour were not read; numbers come from the oracle). Started 2026-11-05.
These notes let a fresh agent continue without the conversation. Refresh them after each round. Nothing here is committed; goldens and `.local/` stay local.
Last refreshed: 2026-11-06 (third pass, rounds 1 and 2 analysed: runs lt-r1 to lt-r14, lt-r17, lt-nd*, lt-ndw*; runs lt-r15, lt-r16 (torch drain) and `vlights3` (vehicle on the empty field) were queued and may be on disk).

## Files

- Spec: `spec/render/lighting.md` (DRAFT; rules Li1 to Li7 are the first pass, Li8 to Li26 the second pass; the "Open" section lists what is not closed).
- Model: `tests/oracle/render/model_light.py` (octagon lamp falloff, stacking, ground law, colour mix with alpha, red-blue reach, source constants, final-pass desaturation).
- Reader: `tests/oracle/render/light_reader.py` (per-square light listing of a shot from the sidecar `visibility.squares`: x, y, z, flags, r, g, b, objects; built on `common.Run`).
- Checker: `tests/oracle/render/check_lighting.py` (sections lamps, sweep, colours, place, alpha, natural, day, objects, finalpass, weather, source, switch, torch, interior, windows; `--list` shows the run of each, `--run NAME=ID` overrides,
  `--only` picks sections; "info" sections never change the exit status). Run: `python3 tests/oracle/render/check_lighting.py`.
- Older single-purpose checks written during the work (same folder): `check_lighting_lamps.py` (superseded by the section lamps).
- Scene generator: `tools/oracle/screen_scenes/make_light_scenes.py` (writes every `r_lt_*.json`; the files are generated, edit the generator and run it).
- Scene mod (client and server halves): `tools/oracle_mod/client_mods/pzr_screens/` (new keys listed in the header comment of `media/lua/client/PzrScreens.lua`); runner `tools/oracle/screens.py` (new: `clock` key and its checks, `phase_settle`, `trace`,
  `climate_colours`, phase `climate`, `lamps`, `acts`, `dark`). Documentation of the keys: the section "Lighting scenes" at the end of `tools/oracle/README.md`.
- Server probes (no client, no lock): `tests/oracle/sim/probes/l1_light_climate.lua`, `l2_light_weather.lua`, `l3_light_colours.lua`, `l4_light_moon.lua`, `l5_colour_alpha.lua`.
  Command: `python3 tools/oracle/sim.py --script tests/oracle/sim/probes/l1_light_climate.lua --id l1_light_climate --bot --fast-stop [--sandbox ClimateCycle=2]` (about 25 s; goldens `.local/golden/sim/<id>/`).
- Ledger rows `spec/ledger/render.tsv` (render.lighting.*), `spec/QUESTIONS.md` (entries dated 2026-11-05 at the end), `spec/PROVENANCE.md` (entry `spec/render/lighting.md`, second-pass paragraph), `docs/plans/roadmap.md` (INTERIM entry).

## The brief and where each item stands

1. Time of day (a sweep with a lighting colour per hour, outdoor and indoor, how it blends): ANSWERED in the form of a law plus a measured table. Li10 and Li11 give the ground light from the climate numbers (exact on 87 + 24 + 9 + 10 + 7 cases); Li21 has the
   table by client hour for the default date from the whole-day trace `lt-day3`. Indoor: Li19 (daylight steps) and Li17 (room lights). Pending: `lt-day4` (the same day with the colour alphas recorded) to check every sample (checker section day);
   the climate colour as a formula is open (R-lightcolours): only tables.
2. Season tint: ANSWERED (Li13): the final pass moves the picture toward its luma by the climate's desaturation value TIMES its daylight strength (the first measurement said 'half' because the daylight strength was overridden to 0.5; fixed with the January/July/October pair runs lt-p1b, lt-q7, lt-p10); F1's 0.1 constant stays; the value per month is in Li13 (server probe l1).
3. Weather: floats cloud, fog, rain, wind do not change square light (Li14); picture effects measured (cloud x(1-0.2c), fog blend, rain streaks, wind none); the server's weather moves ambient/desaturation/colour (server probe l2). Pending: natural
   rain/snow on the client (`r_lt_nw_*` in `lt-e12`).
4. Light sources: lamps (Li8, Li9 exact), wall lamp (Li15 exact), fire (Li16 exact), room light (Li17 exact), torch lobe (Li18 measured shape), generator: answered (Li24: replaces the grid); vehicle headlights: a short beam with the engine running and the lights on (Li25, shape open),
   campfire object, street lamps, lantern: not tried.
5. Windows and open doors, day and night: measured and partly modelled (Li19 to Li20); the exact flow rule is open (R-lightflow).
6. Darkness effect on what the player sees (V16): measured three points at night/dawn/NV (Li22); the full grid is in `lt-e11` (`r_lt_vc_plain`, `_ee`) and `lt-e12` (`r_lt_vc_nv`), analysis pending with `tests/oracle/vision/cone_angle.py`.
7. Night vision traits and ambient minimum: Night Vision lifts the ground light at night (47 to 83); Eagle Eyed pending; the ambient minimum is the ground law's 0.3 (76 bytes) and the night colour's 47 (game colour at night).
8. The 17 percent darker doorway door: ANSWERED by objects.md D2a (the sprite) plus Li12 (lit objects follow the square light to 0.004).
9. What the server needs: Li26 (climate values, power state, world clock; the cone terms; zombie sight by light is open).

## Golden runs (all under `.local/golden/screens/`, local only)

Valid and used by the checker: `lt-c1` (colour overrides, plain lamps), `lt-e5` (natural night, identity overrides), `lt-e6` (places, alpha, windows, objects, weather floats, final-pass-off field), `lt-e8` (lamps, sweep 87, rooms, torch, fire, switches),
`lt-e9` (night cone, dusk, dawn, Night Vision), `lt-e11` (final pass, cone grid plain and Eagle Eyed, sprites at three desaturations, generator), `lt-e12` (Night Vision grid, natural clear), `lt-e16` (cone dynamics), `lt-e17`, `lt-e19` (weather at noon and dusk),
`lt-e22` to `lt-e25` (vehicle, cone against the ambient and the colour), `lt-day3`, `lt-day4` (whole days), `lt-p1b`, `lt-p10`, `lt-q4`, `lt-q7`, `lt-q10` (season pairs: January, October, April, July, October worlds), `lt-w3`, `lt-w5` (endless rain, endless snow).
Invalid or discarded but used for exploration (consistent data; the reason is a script error that does not touch the light): `lt-e2`, `lt-e4`, `lt-e7`, `lt-g1`. Discarded and not used: `lt-day1/2`, the first `lt-e3`, `lt-p2`. Server goldens under
`.local/golden/sim/`: `l1_light_climate`, `l1_clear`, `l2_weather`, `l3_light_colours`, `l4_light_moon`, `l5_colour_alpha`.

## How to run (exact commands)

All from the repository root. The client run takes the exclusive lock `.local/client.lock` (shared with every other agent; the runner waits `--lock-wait` seconds, 1800 by default; use 21600 for a long queue), needs 8 GB free (the resource guard waits) and a server slot.
It is silent: private runtime directory, null audio, volumes 0, a watch that kills the client when a stream appears (docs/parity/oracle.md "Audio must be silenced"); nothing to set. A scratch profile and cache directory are made per run.

```
python3 tools/oracle/screen_scenes/make_light_scenes.py                      # regenerate the scene files after editing the generator
export PZR_CLIENT_LOCK_POLL_S=0.2                                            # poll the lock faster than the other agents (the default 2 s loses most races)
python3 tools/oracle/screens.py --accept-tos --sandbox DayLength=27 --run-id NAME --port 18277 --timeout 3300 --scene r_lt_x --scene r_lt_y     # held-clock and override scenes (DayLength 27: a game minute is a second)
python3 tools/oracle/screens.py --accept-tos --sandbox DayLength=1 --timeout 3000 --run-id lt-day4 --scene r_lt_dayA --scene r_lt_dayB       # the whole day (15 minutes), free clock
python3 tests/oracle/render/check_lighting.py [--run NAME=RUN_ID]
python3 tests/oracle/vision/cone_angle.py RUN --scenes r_lt_vc_plain__a000_n000 ...       # the cone from can-see flags (vision.md V27)
```

A queue script that runs several runs one after another is in the session scratchpad (`queue3.sh`): runs `lt-e11`, `lt-day4`, `lt-e12`. Do not start two runs with the same run id; stop a waiting run by its process id (not by a name pattern).

## Rules of thumb and traps (all met)

- **Run order inside one run matters.** Climate and colour overrides stay in force from scene to scene of a run. Name every channel a scene depends on; run natural scenes (no overrides) in a run of their own, first. `climate_colours: "off"` breaks the colour reading
  (the squares then read a white colour and the camera line shows 0) for the rest of the run; never send it in a natural scene.
- **The client's climate lags the server's.** With a free clock a jump of the hour reaches the client after one to two climate packets (37.5 s each): settle at least 3,000 frames after setting the hour, or read the client's own numbers from the trace line
  next to the light (the law holds between the client's numbers and the client's light at every frame). With the clock held (the default) the server's climate is frozen at the world's start values and the client's overrides are the only control.
- **The squares follow the ambient value, not the night strength.** The first pass overrode night, daylight and global intensity and saw nothing. Override `FLOAT_AMBIENT` and the global light colour (with its alpha: the game's own colours have alpha 0.4 to 0.8; an override
  with alpha 1 is darker than the natural colour of the same r, g, b).
- **Settle long enough.** The ground light follows an ambient change after up to about 100 frames; a phase settles 240 frames here (`phase_settle`). An earlier set of runs with 120 frames read some night states 19 bytes low; the 87-state sweep must be read from a run with 240.
- **A colour's red reaches the squares as blue.** Remember it when reading a sidecar next to a colour override.
- **Invalid runs.** The checks flag any script error of our mod (also one that a script catches), a missing frame in a grab window, a screenshot flatter than the floor (night scenes need `dark: true`). Do not call methods that do not exist
  (the engine logs the failed call even inside pcall): `setTorchStrength`, `getA` on a colour, the item factory global were such cases. A discarded run's data can be read for exploration, never quoted as valid.
- **Window size and memory.** The default window is 1280 by 720; the picture-based checks (objects, final pass) use that size. The guard waits for 8 GB free and 3 servers; a client run needs about 8 GB; waits of 5 to 20 minutes are normal while other agents run.
- **Weather control.** Client floats can be overridden (cloud, fog, precipitation, wind) for pictures; natural rain and snow need the server (`weather: "rain:0.6"`, a custom weather period; the client sees it after the packets) and about 130 s per scene at DayLength 27.
  Admin values on the server for fog and cloud do not move the colours.
- **Per-run randomness.** Doors, the state of room lights and the weather of the day are random per world; the window and switch scenes set the states they need with actions. The door of the doorway house is a glass door (closed or open it gives the same light).
- **The vision tools** (`tests/oracle/vision/`) read `.local/golden/screens/<run>/` and the facing of the scene file; the lighting must stay on for the darkness term (do not set the lighting-off debug option in a cone scene).
- Do not touch another agent's lock holder; wait.

## Decisions and reasons

- Overrides on the client for the law, a free clock for the natural cycle: the overrides give independent control of the inputs (exact fits), the free clock shows that the natural cycle follows the same inputs (the whole-day trace).
- The ground law is written as bytes in 32-bit floats with a floor, because the lamp scene's 169 for a third of 255 showed the float rounding; the sweep needed no other quirk.
- Plain light sources of the scene mod take whole-number colours (the constructor rounds), so the real objects' colours were measured on the real objects (wall lamp, fire).
- Sections of the checker that are not exact are marked "info" and never fail the run; the spec states their counts instead of claiming a rule.
- The history effect (R-history in the spec) is recorded and avoided by using fresh runs; not explained.

## What the checker does and does not cover

Covers (0 differ): Li8, Li9 (18,224 squares + 119 edge squares), Li10 sweep (87) and places (24), Li11 colours (9), alpha (10) and natural night (7), Li12 (5 light levels), Li14 floats (32), Li15 lamp (21), Li16 fire (225), Li17 room light (37).
Informational (counts only): Li13 final pass, Li14 cloud slope, Li15 blocked squares (78 of 101), Li18 torch lobe, Li19 daylight steps (112 of 132; 411 of 495), Li21 day trace (once `lt-day4` exists).
Not covered: cone value against ground light (Li22, 23), natural rain and snow, machines, the colour tables by month, the picture-level fog, any level above 0.

## Third pass (2026-11-06): what was answered and where the data is

Answered (spec rule, checker section): R-torch (Li18, `heldlight`: 5,659 + 6,495 squares), daylight/curtain flow (Li19, `flow`, model `flow_light.py`), R-history (the moon's float: lift = 0.15 x moon x N x (1-A), Li10; the sidecar camera now holds `moon` [float, phase], `day`, `month`),
sandbox night darkness (Li10, `nightdark`: base b = 0, 0.14, 0.30, 0.50 for options 1 to 4, rise (2-b) A), moon colour (Li21, `moon` info: grey = 0.25 + 0.08 moon), generator range 20 (Li24), vehicle lights with a seated driver (Li25, beam not closed),
zombie sight by light (Li26: no effect found), levels (Li27 partly), darkness term (Li22: steady law min(1-b, 0.9-D) + history, mechanism not found).
New runs (all `.local/golden/screens/`; `lt-r2` and `lt-r12`/`lt-r13` are not valid for numbers): lt-r1 (cone grids `r_lt_cd_g/f/c`, one phase with no frames: run in `discarded/`), lt-r5 (`r_lt_ce_d/n/g/a`), lt-r6 (`r_lt_cc`), lt-r8 (`r_lt_ch` history),
lt-r14 (`r_lt_ct` triggers), lt-r17 (`r_lt_ad` free clock), lt-r7 (torch: `r_lt_tl`, `r_lt_tlf`, `r_lt_tlg`, `r_lt_tdrain`; zoom 2/2.5), lt-r9/lt-r11 (R-history), lt-nd1/2/4 and lt-ndw1/2/4 (night darkness), lt-r10 (`r_lt_gen3`, `r_lt_gen3f`), lt-r4
(`r_lt_gen2`, `r_lt_up`), lt-r15/lt-r16 (`r_lt_tdrain2`, clock free, DayLength 27 and 1: read the `lightitem` rows: charge at the start and the end of each 3,000-frame phase), motion runs `.local/motion/vlights*` (`tests/oracle/render/vehicle_lights.lua` through
`vlights_suite.lua`), `slight*` (`senses_light_suite.lua`). Server probes: `l6_light_moon2` (moon by date, 1993 and 1994), `l1_nd1/nd4/nl1/nl5` (sandbox options; no change of the server's numbers).
New tools: `cone_darkness.py` (cone term per phase), `torch_lobe.py`, `torch_fit.py`, `flow_light.py`, `vehicle_lightmap.py`, `vehicle_fit.py`, `sight_by_light.py`; scene keys `pcolour` (phase colour override), `black_ok`, act `light` (arg `Item;hand;charge;state`), act `generator` (arg `on;fuel;condition`).

Traps learned this pass:
- **The picture's edge:** squares outside the window have no light reading (-1): the held-light lobe looked cut at 12 squares east until the scenes zoomed out (zoom factor 2 or 2.5 widens the window). Vehicle scripts zoom out with `doZoomScroll`.
- **Action arguments are split at `|`** by the scene file reader: arguments with several fields use `;` (the first light run lost its hand, charge and state fields that way).
- **A hung client holds the lock** (run lt-r12 sat 32 minutes at "client started" while other agents queued): kill that runner by pid.
- **Held clock = no drain:** a held clock stops the item charge; use a free clock for drain runs.
- **Run order matters for the cone term** (history, Li22): put one jump per series and repeat; never read a cone state right after a bright phase unless that is the question.
- Queue scripts: write `S=...` into them (a quoted heredoc leaves `$S` empty and the redirect fails silently).

Still to do (in order): analyse lt-r15/lt-r16 (drain per game minute: UseDelta of the item scripts is 0.006 for the hand torch; a candle lost 0.03 in 400 frames with the clock held), analyse `vlights3` (field runs: fit the beam), find what latches the cone's darkness
reading (ideas: a read of the lighting engine's player light that only updates on some events; try a player move through the real input, a door, a vehicle; read the term at several frames after a jump with a finer phase length), the north-east room gradient of Li19,
the wall lamp's lit set (Li15), upper floors with stairs (a house with a second floor, the player inside), street lamps and the campfire object, the effect of worn items on the picture.

## Remaining rounds before the third pass (kept for the record)

Done: `lt-e11` (constant 0.1 of F1 holds at d=0: total desaturation 1 - 0.9 (1 - d/2); Eagle Eyed leaves the ground unchanged; the cone follows one minus the ground light at settled states and is slow/stuck at dark states; a started generator restores the room
light with the grid off, 346 of 346 squares; the scripted vehicle lights nothing) and `lt-day4` (checker section day: 276 of 276 within 3 bytes of the law at the frame or the frame before, 226 exact; alpha 0.75 to 0.80 through the day).
Queue scripts (scratchpad of the session, `queue3.sh`, `queue4.sh`, `queue5.sh`; recreate them from the commands above): `lt-e12` = `r_lt_nw_clear`, `r_lt_nw_rain`, `r_lt_nw_snow`, `r_lt_vc_nv`; `lt-e16` = `r_lt_vd`; `lt-m1`, `lt-m10` = `r_doorway` with `--sandbox StartMonth=1|10`.
To do when they arrive: (a) natural rain and snow: compare the ground at the open square with the law on the client's own numbers (sections for `r_lt_nw_*`, same code as the section day); (b) Night Vision: the ground at the 13 states of `r_lt_vc_nv` against the law
(fit the lift: at ambient 0 night 1 game colour 83 vs 47), and its cone; (c) `r_lt_vd`: read the cone ten times in the same dark state (`cone_angle.py lt-e16`) to get the rate of the darkness term; (d) month runs: done for January, July, October (checker section season); April (`lt-q4`) and `lt-q10` pending; (e) add all of that to the checker, the spec (Li14, Li22, Li23, Li13) and the ledger notes.
Open questions that could still be attacked (see the spec's Open section): R-lightflow (an isolated test room of placed walls/windows/doors; many toggles of the doorway house), R-torch (other torch items), R-lightcolours (the weather period's cloud colours), vehicle headlights (needs a driven vehicle),
street lamps and the campfire object, levels above 0, the sandbox night options (`--sandbox NightDarkness=..`), R-history (alternate a free-clock scene and a held scene).
After each round: rerun `check_lighting.py`, refresh the Li numbers and counts in the spec, this file, the ledger notes, QUESTIONS, PROVENANCE, and append a roadmap entry. End: `cargo xtask check-tree`, `check-silence`, grep the spec for method-style names.


## Fourth pass (2026-11-06, after the spec writer's V16b to V16g)

The cone's darkness term is settled by `spec/render/vision.md` V16b to V16g and `tests/oracle/render/cone_darkness_model.py` (S, dead band, luma weights, min(S, 1 - D) outdoors). The oracle's part, all done and in the spec: stale reads were reads cut short (lt-r20 `r_lt_st`, `r_lt_stlong`; the front square is equal to the own square in the listings),
brightness weights confirmed directly (lt-r20 `r_lt_cw`), Night Vision = 36 x (1 - D) (lt-r21 `r_lt_tn_nv`; Eagle Eyed 36 x D, lt-r20 `r_lt_tn_ee`, no trait `r_lt_tn_p`), cadence one update in about 7 frames (lt-r22 `r_lt_cad`, `cone_cadence.py`), torch drain per 10 game minutes (lt-r15, lt-r16), fireplace object (lt-r23, lt-r25), tower levels (lt-r23), generator with the free clock (lt-r24),
vehicle beam on the empty field (`vlights4`, queued by `qr.sh` with `--lock-wait 21600`: analyse with `vehicle_fit.py` on the `field_*` states and fit the cone-light law of Li18 with two lamps; the street runs are cut by buildings).
Checker: section `conemodel` (hard: 391 of 392 with one phase listed as cut short; info: 422 of 478 over every run). Traps: a client run that waits for the lock longer than its `--lock-wait` gives up (client_motion default 1800 s); the oracle's `cone_darkness.rows` once took the player's square from the wrong level in two-level listings (fixed);
action arguments with several fields use `;`; the stored light of a square follows a climate change up to ~100 frames late and the swing takes up to ~190 frames more, so a cone phase must be at least 400 frames long (or repeated) to be a rest value.
Still open: the 7 phases of lt-r6, the first-phase history of lt-e9 and lt-e12, a server-made generator without fuel, a free-standing street lamp, the campfire object, closed upper floors.
