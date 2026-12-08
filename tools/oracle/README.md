# Oracle runner

Starts the stock dedicated server from `.local/oracle-install/` headless, with a fresh scratch `-cachedir`, loads
the probe mod in `tools/oracle_mod/`, collects its JSON lines and applies the validity checks from
[oracle](../../docs/parity/oracle.md). Python 3.11+, standard library only. Paths come from `.local/config.toml`.

```
python3 tools/oracle/run.py --scenario smoke --samples 4 --every-ticks 200
```

Options: `--timeout S` (default 180), `--port P` (UDP game port, P+1 also used; default 16261), `--tick-rate R`
(check measured updates/s against R), `--retry-once` (repeat one failed run once; both are recorded),
`--keep-scratch`. Exit status is 0 only for a valid run. A run takes about 15 s to the first line, then
`samples * every_ticks / 10` s.

## What it does

1. Creates `.local/scratch/<run-id>/` with `Server/pzr_oracle.ini` (map `Muldraugh, KY`, `Mods=pzr_oracle`,
   `PauseEmpty=false`, `UPnP=false`), the mod under `mods/pzr_oracle/42/`, and `Lua/pzr_oracle_scenario.txt`
   (scenario id, sample spacing, sample count; read by the mod).
2. Runs `start-server.sh -cachedir=<dir> -servername pzr_oracle -adminpassword ... -nosteam`, console on a pipe.
3. Waits for the mod's `kind:"end"` line (or timeout / server exit), then writes `quit` on the console; falls back
   to SIGTERM and SIGKILL of the process group.
4. Writes `.local/golden/<scenario>/<run-id>/{snapshots.jsonl,meta.json,server.log}`. A run that fails a check goes
   to `.local/golden/<scenario>/discarded/<run-id>/` and the reason is printed.

Checks: scenario started and reached its end line; scenario id on every line; required fields typed, in range,
monotonic; `*** SERVER STARTED ****` in the log and no fatal log pattern; jar SHA-256 equals `research-lock.json`
and the logged version matches; tick rate equals `--tick-rate` when given.

## Snapshot line

`scenario, kind (start|tick|end), sample, ticks (normal tick event), ptick (always-firing tick event), ms
(wall clock, unix ms), year, month (0-11), day (0-30), hour (float 0-24), zombies`.

## Scenario `luavm` (roadmap step 2.5)

`python3 tools/oracle/run.py --scenario luavm` runs the Lua VM probe battery inside the stock server. The battery is
`tools/oracle_mod/media/lua/server/PzrLuaVm.lua` (about 770 small snippets of our own); the mod runs it once on
`OnServerStarted` and writes one line per probe (`kind:"probe"`, `sample`, `name`, `result` as a string), then one
`kind:"order"` line per marker file (the order the game loaded the files in `server/PzrOrder/` and
`shared/PzrOrder/`), two `kind:"seen"` lines, and the end line with the probe count. A probe that takes the host VM
down is recorded as `host-abort: ...` and the run continues after it. Validity: the usual checks, plus every probe
present once and counted by the end line. Probe errors are logged by the game even inside `pcall`, so only fatal log
patterns apply to this scenario. The same Lua file runs in `spikes/lua-load` (`lua-load-spike --probe-only`, built
with `--features lua51` or `luajit`) and `python3 tools/oracle/luavm_compare.py` diffs the game against both. Two
back-to-back valid runs gave identical results (object addresses are masked).

## Scenario `items_dump` (roadmap step 3.2)

`python3 tools/oracle/run.py --scenario items_dump` writes one `kind:"item"` line per item the script manager holds
after boot (sorted by full type): `full`, `props` (every getter that can be called with no arguments, found through
the object's metatable, not hand-picked), `script` (raw lines the manager kept) and `bodies` (source id and text of
each definition). Values are encoded as strings: `b:`, `n:` (the engine's own number text), `s:`, `o:`, ordered lists,
`{"set":[...]}` for unordered collections, nested `{"class","props"}` objects one level deep. The leading `meta` line
lists the readable getter names and the ones that need arguments. Left out: identity hashes, random draws and the
absolute install path. Validity: the usual checks plus item count in range and equal to the meta and end lines, no
duplicate full type, lines sorted, required properties present, no failed part, and equality with the previous valid
run of the same jar (identical lines for `items_dump`). `items_dump_inst` adds the runtime object each item makes
(its values include random draws, so it is not compared; it feeds `tools/oracle/derive_item_map.py`).
The `explore` scenario runs a Lua file given with `--probe-lua` and `--extra-mod DIR` loads extra scratch mods.

## Scenario `recipes_dump` (roadmap step 4.1)

`python3 tools/oracle/run.py --scenario recipes_dump` (mod file `PzrRecipesDump.lua`) writes a `meta` line (counts and
the readable getter names per object kind), one `kind:"recipe"` line per craft recipe (`getAllCraftRecipes`,
`source:"craftRecipe"`) and per entity recipe (`getAllBuildableRecipes`, `source:"entity"`), sorted by full name:
`full`, `name`, `order` (position in the game's list), `props` (zero-argument getters, input and output lines
nested two levels, references to other script objects by name: `o:Item:<full type>`, `o:Fluid:<name>`, ...),
`extra` (values read through indexed getters, and every line text in reading order) and `bodies`; then one
`kind:"item"` line per item with the six recipe-derived item values, read in a fixed order. Validity: the usual
checks, counts equal to the meta and end lines, lines sorted and unique, required properties present, no failed
read, and identical lines to the previous valid run of the same jar. Harness: `tools/parity/data_recipes/`.

## Scenario `fluids_dump` (roadmap step 4.1)

`python3 tools/oracle/run.py --scenario fluids_dump` (mod file `PzrFluidsDump.lua`, which uses the encoder of
`PzrRecipesDump.lua`) writes one line per fluid definition (`kind:"fluid_script"`), fluid object (`kind:"fluid"`) and
energy definition (`kind:"energy_script"`), sorted by name, with `order`, `props` and (script lines) `bodies`. Same
validity checks as `recipes_dump`. Harness: `tools/parity/data_fluids/`.

## Scenario `scripts_dump` (roadmap step 4.1)

`python3 tools/oracle/run.py --scenario scripts_dump` (mod file `PzrScriptsDump.lua`, which uses the encoder of
`PzrRecipesDump.lua`) writes a `meta` line (the count of every script kind, the readable getter names per class) and
one line per script object of the kinds `evolved_recipe`, `fixing`, `timed_action`, `model`, `sound` and
`sound_category`, sorted by name: `name`, `order` (position in the game's list), `props` (zero-argument getters),
`extra` (kind-specific values read through calls that need arguments: the items that joined an evolved recipe, the
recipes offered for its items, the fixings `getFixes` returns, model attachments, sound clips found by 400 draws of a
random clip, category lists) and `bodies`. Added 2026-11-03: `vehicle` (241) and `vehicle_template` (69), `mannequin`
(30), `sound_timeline` (5, with the position of every key name found in the scripts), `animation_mesh`,
`physics_shape`, `clock`, `engine_rpm`, `runtime_animation` (names, bodies and versions only: these scripts have no
Lua view of their values), `ragdoll` and `physics_hit_reaction` (looked up by the names in the script texts; the 24
ragdoll anchors are not in the game's table), `trait` (97) and `profession` (25) (the definitions of
`CharacterTraitDefinition.getTraits()` and `CharacterProfessionDefinition.getProfessions()`, experience boosts written
sorted). A vehicle line reads the script through its counts and indexed getters (areas, wheels, passengers, models,
attachments, physics shapes, crawl offsets as the shortest text of each 32-bit number, steering clamp at six speeds)
and the parts of a vehicle object made from the script with `BaseVehicle.new` (not added to the world): ids, item
types, container values, tables, function names, animation ids, models, skins. Which part tables, animation ids and
function keys to ask for comes from the runner: it writes `Lua/pzr_names.txt` (`table`, `anim`, `func`, `timeline`,
`ragdoll`, `hitreaction` names found in the script texts of the install and the extra mods; only names, the values
come from the game). `PzrRecipesDump.lua` skips the getters that need an index or an id (they raise an error `pcall`
cannot catch). More kinds are added to the `KINDS` table of the Lua file. Validity: the
usual checks, counts equal to the meta and end lines for every kind, lines sorted, unique and numbered, no failed
read, and identical lines to the previous valid run of the same jar for the kinds both runs hold. About 25 s.
Harness: `tools/parity/data_scripts/`; rule checkers `tests/oracle/script_kinds/check_rules.py` and
`check_experiments.py`. For experiments the `explore` scenario can call `PzrScriptsDump.marked(kind, marks, emit)`.

## Scenario `tiles_dump` (roadmap step 4.1)

`python3 tools/oracle/run.py --scenario tiles_dump` (mod file `PzrTilesDump.lua`) writes a `meta` line (sprite count,
name table size, the `IsoFlagType` and `IsoObjectType` names in index order) and one `kind:"sprite"` line per entry
of the sprite manager's name table, sorted by name: `name`, `id`, `values` (fixed list of sprite getters), `props`
(property names and values in the game's order), `flags`, `grid` (sprite grid members only). The dump runs at
server start, after the shipped Lua's own start handlers. Validity: the usual checks, counts equal to the meta and
end lines, lines sorted and unique, no failed read, and identical sprite lines to the previous valid run of the same
jar. About 27 s. Harness: `tools/parity/data_tiles/`; rule checker `tests/oracle/tiles/check_rules.py`.

## Scenario `map_dump` (roadmap step 4.2)

`python3 tools/oracle/run.py --scenario map_dump` (mod file `PzrMapDump.lua`) writes a `meta` line (lot directories,
world and meta grid bounds, sizes, counts, sample constants), one `kind:"cell"` line per meta grid cell (room and
building counts, the 1024 unadjusted zombie intensities), one `building` and one `room` line per building of the meta
grid's list and its rooms, then, spread over server updates (ten chunks per update), one `chunk` line per sampled
chunk and one `square` line per square of it that holds objects (sample rules in spec/data/map-files.md, Harness).
Chunks are created from the map files with a fresh chunk object; no player is needed. The runner starts the server
with `-no-worldgen -no-foraging -no-attachment -seed=pzr`, writes `ZombieVoronoiNoise = false` into the server's
sandbox file, an empty basement placement file into the new save and the debug option that turns the native pathfinder off (set to false) into
`debug-options.ini` (the native pathfinder keeps a growing buffer per created chunk while no player is connected and
runs out of its 2 GB after about 120 chunks); the exception the quit handler then logs about the unstarted native
pathfinder is ignored for map scenarios. Validity: the usual checks, counts equal to the meta and end lines, numbered
lines, no failed chunk load, no repeated square or building id, and identical body lines to the previous valid run
of the same jar. About 66 s. `map_dump_basements` is the same with the stock basements placed (experiment only).
`--map NAME` sets the server's `Map` setting; `--map-setup` gives another scenario (explore) the map_dump settings.
Harness: `tools/parity/map_files/`; reference reader `tools/oracle/pzmap.py` (cell files; `dump` predicts the whole
golden), `pzmap_chunkdata.py`, `pzmap_zones.py`, `pzmap_pzby.py`, `pzmap_worldmap.py` (the other map folder files).

`map_basements` (2026-11-04) is `map_dump_basements` with a sampler for the chunks a placed basement or an access stamp can
change (every third chunk of each basement building, the chunks near the stair of each `Basement` zone, and the list a scratch
mod gives in the global `PzrBasementTestChunks`). Options added to `run.py` for map experiments: `--save-file NAME` (copy a
file of the run's save folder, for example `map_basements.bin` and `map_worldgen.bin`, into the golden folder), `--seed TEXT`
(the world seed; a second `-seed=` on `--server-arg` is ignored by the server), `--sandbox Name=value`, `--basements-file PATH`
(give the new world that placement file), `--keep-basements` and `--server-ini Key=value`. Memory: about 3100 sampled chunks
exhaust the server's 2 GB heap; keep a sampled list below 2700 chunks. Checkers: tests/oracle/maps/README.md (E50 to E56).

## Scenario `world_region` (format: docs/dev/tool-formats.md, section 3)

`python3 tools/oracle/run.py --scenario world_region --region X0,X1,Y0,Y1,Z0,Z1` (mod file `PzrRegionDump.lua`; default region
`10688,10703,9376,9391,0,1`, at most 100 chunks) writes a world snapshot of the box: a `header`, one `square` line per
existing square that holds an object (sorted by z, y, x; objects, merged square flags, containers with items, floor items),
a `character` line per zombie in the box, and a `footer`. It uses the `map_dump` server setup and loads the chunks fresh
from the map files, so there is no loot, no zombie and no vehicle. Validity: the usual checks, header region equal to the
request, lines sorted, unique and inside the box, footer counts equal to the lines, no chunk error, no Lua error, and
identical lines to the previous valid run of the same region and jar. About 20 s.

## Screenshot oracle `screens.py` (roadmap step 8.2a)

`python3 tools/oracle/screens.py --accept-tos` runs the stock **client** (not just the server) in controlled scenes and
saves screenshots, so rendering rules (projection, draw order, light, UI layout) can be specified from numbers and
images. Python 3.11+, standard library plus `gamescope`, `Xwayland`, `Xvfb`, `xdotool` and ImageMagick (`import`,
`identify`) from the system.

```
python3 tools/oracle/screens.py --accept-tos                          # the scenes grass, building, street
python3 tools/oracle/screens.py --accept-tos --scene grass --size 1920x1080
python3 tools/oracle/screens.py --accept-tos --scene building_ui      # UI shown, zoom 2.0 (the option example)
python3 tools/oracle/screens.py --accept-tos --software --scene grass # software GL on Xvfb instead of the GPU
python3 tools/oracle/screens.py --accept-tos --scout 10640,9400,0,6   # list the tiles around a place (to choose scenes)
python3 tools/oracle/screens.py --accept-tos --scene grass --discover # also list the API names the mod can call
```

Options: `--scene NAME` (repeatable; default `grass building street`), `--size 1280x720|1920x1080` (the game window and
the compositor size), `--gpu` (default) or `--software`, `--hold-s S` (still time before the grab, default 2), `--port P`
(default 18261; the protocol capture uses 16261), `--timeout S`, `--lock-wait S` (default 1800), `--wait-foreign S`,
`--run-id`, `--keep-scratch`. `--accept-tos` writes `termsOfServiceVersion=1` into the **scratch** profile only (owner
decision 2026-11-03); without it a fresh profile stops at the terms dialog.

**Display routes** (owner decision 2026-11-03: the real GPU may be used if nothing shows on the desktop and audio stays
silent). `--gpu`: the client runs inside `gamescope --backend headless` (its own Wayland socket in a private runtime
directory and its own Xwayland on a free display number, never the owner's `:0`); `glxinfo` and the client log report the
NVIDIA GL driver (RTX 5080) and `LIBGL_ALWAYS_SOFTWARE` is unset. gamescope's X root window stays black, so the grab
is `import -window <game window>` found with `xdotool search --name Zomboid`. `--software`: a private Xvfb, Mesa
llvmpipe (the libLLVM of `.local/protocol/llvm22`, see docs/plans/spikes/protocol-capture.md), grab of the root
window. Measured on this machine (2026-11-03, other agents' clients running at the same time): client start to world
34 to 36 s on **both** routes (GPU 35.1 s, 36.1 s at 1920x1080; software 34.6 s); the first scene is ready about 6 s
later and each further scene about 10 s later (settle 300 frames plus the hold). A 3-scene run is about 100 s including
the server start (about 30 s). The two routes' `grass` frames differ by RMSE 4 percent (GL driver differences; the
GPU frames are the golden ones). The game's loading screen waits for a click, which the runner sends with `xdotool`
(a press and release at least 0.3 s apart; a faster click is ignored).

**How it works.** A stock no-Steam dedicated server (scratch cachedir, `-no-worldgen -no-foraging -no-attachment
-seed=pzr`, no cars, zombie population multipliers 0, admin account from `-adminpassword`) and the stock client join
over loopback. `tools/oracle_mod/client_mods/pzr_autojoin` connects; joining reloads the client's Lua with the **server's**
mod list, which drops every client mod the server does not list (why the auto-join alone stalled after
"connected"), so the mod `tools/oracle_mod/client_mods/pzr_screens` (client and server halves, installed in both scratch
profiles and listed by the server) presses Next on the spawn, occupation and appearance screens. Then, for each scene,
it teleports the player (the stock admin account, so any square can be reached), waits for the squares, asks its
server half to place the scene's zombies and floor items, holds the clock (server and client) and the weather (cleared
by a client-side override of cloud, fog, precipitation and wind), draws the scene's tiles on the client only, hides the
UI (every UI element set invisible each frame) or leaves it, sets the zoom with the scroll function, fades the player
out and removes any zombie the game made by itself, waits `settle_frames` frames, and holds still. While it holds it
writes one JSON line per rendered frame (`Lua/pzr_screens_out.txt`) with the camera numbers and the projected screen
position of every probed square. The runner grabs the frame, then writes the scene name into `Lua/pzr_screens_ack.txt`
so the mod cleans up and moves on. Until the world is reached a diagnostic `progress_NN.png` is saved every 40 s.

**Scene file** (`tools/oracle/screen_scenes/<name>.json`): `x, y, z` (player square), `zoom` (the game's zoom factor:
1.0 default, 2.0 is zoomed out, 0.5 zoomed in; only values of the game's zoom list are reachable), `hour` (0 to 24),
`weather` (`clear`), `ui` (false hides all UI), `player` (`hidden` or `visible`), `facing` (player direction, default `S`;
it decides the vision cone, the black area in the screenshots), `settle_frames`, `objects` (`{kind, x, y, z, arg}`; kinds
`zombie` (arg = outfit; stands still, appearance random), `item` (arg = full item type, lies on the floor) and `tile`
(arg = sprite name, any wall, tree or furniture tile; drawn on the client only)) and `probes` (`{label, x, y, z}` extra
squares for the projection dump). A 9 by 9 grid around the player and every object are probed in any case.

**Output**, `.local/golden/screens/<run-id>/` (a failed run goes to `.local/golden/screens/discarded/<run-id>/`):
`<scene>.png`; `<scene>.json` (the scene, resolution, zoom, game hour, zombie count, wall-clock span of the grab, the
projection, the server report and the checks); `meta.json` (run checks, events, route, timing, jar hash);
`mod_output.jsonl` (every mod line); `client.log`, `server.log`, `client_options.ini`. **Projection**: `points` are
`[label, x, y, z, iso_x, iso_y, exact_x, exact_y, pixel_x, pixel_y]` for every probed square and `camera` has `offX, offY,
zoom, screenW, screenH, left, top, width, height, hour, daylight, night, globalLight, fog, cloud, precipitation, wind,
px, py, pz, playerAlpha`. `exact_x, exact_y` (the game's own world-to-screen conversion for player 0) are in zoomed
pixel units; `pixel = exact / zoom` is the north corner of the square's floor diamond in screenshot pixels (checked on
three placed objects in the images). `fit` records that, on level 0 at zoom 1, `exact_x = 64 * (x - y) + c` and
`exact_y = 32 * (x + y) + c` with residual 0 over every probed square (a square is 128 by 64 pixels at zoom 1).

**Checks** (all must pass): build equals `research-lock.json`; server started; the client reached the world; no mod
error or fatal log line; **no Lua error from our mods in the client or server log and no red ERROR box in any screenshot** (see
"Lua errors of our own mods" below); **no audio stream** (the launcher of `tools/protocol/capture.py` is reused: private runtime
dir, ALSA null, OpenAL null backend, all volumes 0, voice off, and a watch on the real sound server that kills the
client if a stream of its processes appears); no leftover process using the run's directories; per scene: PNG size
equals the resolution and is not blank, the projection is linear with residual below 0.5 px, frames were logged during
the grab and the camera and projection were identical in all of them, the player is at the scene square (and hidden when
the scene says so), the hour, zoom and resolution equal the scene's, the server placed its objects, the client sees all
objects and no other zombie.

**One client at a time.** The run takes an exclusive `flock` on `.local/client.lock` (it waits `--lock-wait` seconds, then
fails and names the holder; `tools/protocol/capture.py` takes the same lock). Game clients of someone who does not use the
lock are only noted (separate ports, X displays and scratch directories under `.local/scratch/screens-<run-id>/` keep the
runs apart); `--wait-foreign S` waits for them. Never touches `~/Zomboid`, the real display or the real audio server.

**Known limits.** The screenshots include the stock vision cone: squares the (hidden) player cannot see are black, so
a scene is dark away from the player (light values are in the sidecar). A zombie's clothes are random. A stray radio
text (`<fzzt>`) can appear in a house. Only level 0 at zoom 1.0 and 2.0 and clear weather were exercised. Scenes are
chosen around Muldraugh (10640 to 10710, 9290 to 9400) from `--scout` listings. The world is the stock one with a fixed
seed; chunks the player has not seen load fresh, so squares hold what the map files place.


### Render scenes (roadmap step 8.2, 2026-11-03)

`tools/oracle/screen_scenes/make_render_scenes.py` writes the scene files `r_*.json` (run it again after editing; the files
are generated). New scene keys (all optional): `phases` (a list of `{name, zoom, ox, oy, player, tiles}`: the scene is held once
per phase and gives the shot `<scene>__<phase>`; `tiles` are `{x, y, z, sprite}` drawn on the client for that phase only),
`ox`, `oy` (the player's place inside the square, 0 to 0.99), `vis` (`{radius, zmin, zmax}`, and `verts: true` adds the eight vertex colours of every listed square, the game's packed colours, as a ninth field of the `squares` rows: after each phase the sidecar
`visibility` lists every square in range with flags (1 exists, 2 can see, 4 could see, 8 seen, 16 outside, 32 room), light
colour and every object's alpha and target alpha, and the characters' screen positions), `debug_options` (a map of the
game's debug option names to booleans, for example the lighting-off option (see the scene files under `screen_scenes`); any scene with it starts the client with the
debug flag), `climate` (a map of `ClimateManager.FLOAT_*` names to values, overridden on the client). The runs of the first
rendering spec are `.local/golden/screens/rend-g1` (r_cam, r_zoom, r_sprites), `rend-g2` (r_order, r_order_zombie,
r_order_stack), `rend-g3` (light, indoor, doorway, roof, tree), `rend-g4` (trees at the right place), `rend-g5` (climate
night and dusk; the light does not follow the override). Checkers under `tests/oracle/render/`: `check_projection.py RUN...`,
`check_sprites.py RUN`, `check_order.py RUN r_order`, `check_depth.py RUN`, `check_stack.py RUN` (the numbers they print are
quoted in `spec/render/`). Limits: lighting off still leaves never-seen squares black; item heights fall; a standing zombie's pose
changes from frame to frame.

### Fresh-state goldens, erosion surveys and the depth pairs (roadmap step 8.2, 2026-11-03, second pass)

New scene keys (all optional): `look_around` (frames per direction: while the scene settles the hidden player turns through N, E, S
and W; this clears black squares near the player only, see the list of stale goldens below; the settle must be
longer than four times the number, `make_render_scenes.py` uses 70 and a settle of 420 for every scene with the lighting off except
`r_light_full`), `season_table` (a year: the mod writes the erosion season of every day of it, from a copy of the game's season object and
from the live one, as `seasons` and `seasons_live` lines of `mod_output.jsonl`), and in the sidecar `projection.camera.erosion` (the
erosion clock, season id, day in the season, season length, date) and `visibility.lights` (every light switch object in range: x, y, z,
sprite, activated, shows its on-sprite). New runner options: `--sandbox KEY=VALUE` (repeatable; extra sandbox variables of the scratch
server, for example `StartMonth=1`, `TimeSinceApo=7`, `ErosionDays=-1`) and `--seed NAME` (world seed). New scenes: `r_depth_pairs`
(two wall pieces, or a wall piece and a floor, on squares at offsets from -2 to 2: the tile-against-tile depth test), `r_ero_a`,
`r_ero_b`, `r_ero_c` (every square within 28 tiles of 10690, 9377 / 10657, 9300 / 10650, 9400 with its objects, `visibility.squares`).
Checkers under `tests/oracle/render/`: `check_depth_pairs.py RUN` (D2: the grey reading, geometry of the pictures, 99.4 percent),
`check_final_pass.py RUN [RUN2]` (final-pass.md F1 to F3), `check_erosion.py RUN SCENE [world_region dump]` (erosion.md).

Runs (golden under `.local/golden/screens/`): `rend-h1` (r_depth_pairs, 118 frames), `ero-e0` (default world, three surveys), `ero-e1` to
`ero-e6` (month 1, 4, 10, seed `other`, `TimeSinceApo=7`, `ErosionDays=-1`), `ero-m1`, `-m4`, `-m7`, `-m10`, `-m12` (one survey per
start month, with the erosion clock and the season table), and the fresh-state set `fresh-*` (one client run per scene or small group of
scenes of one place, started from the world's spawn and teleported once; `look_around` on; roofs are in the state of a world nobody has
walked in; black squares are not removed, see below). Map-only listings for the surveys: `python3 tools/oracle/run.py --scenario world_region --region 10662,10718,9349,9405,0,0`
and `--region 10629,10685,9272,9328,0,0`.

**Which older goldens are stale, and for what.** Fresh state fixes object history: the roof sprites of the house south of the player are
at alpha 1.0 in the `fresh-*` runs (65 of 65 in `fresh-doorway`), where `rend-g3` `r_doorway` has 24 of 65 left at 0.06, and the g1 to g3
shots of r_house_out, r_indoor and r_doorway show the faded roof. It does **not** fix black squares: they are squares never inside the
view cone, which the old runs had seen through minutes at the same place. Black share old / fresh: r_doorway 0.107 / 0.033, r_house_out
0.133 / 0.224, r_roof_z1 0.001 / 0.651, r_indoor_full 0.054 / 0.137, r_indoor 0.054 / 0.390, r_sprites 0.004 / 0.348, r_zoom 0.002 / 0.117,
r_cam, r_order, r_light_dark, r_tree_behind equal. Stale for object state (roofs, doors; use the fresh run): `rend-g1` shots that include
the house (r_cam, r_zoom, r_sprites, r_order*: the house south of the player has no roof, the fresh ones have it), `rend-g2`, and `rend-g3`
r_house_out, r_indoor, r_indoor_full, r_doorway, r_light_*. Better in the old run for black squares (little black): r_sprites, r_zoom,
r_roof_z1 of `rend-g1` and `rend-g3`. Kept: all projection numbers (identical in old and fresh: maximum position difference 0 over every
probed square of 109 compared shots), `rend-g5`, `rend-h1`, the `ero-*` runs. Fresh runs: fresh-doorway, -house-out, -roof, -indoor-full, -indoor,
-light-dark, -cam, -sprites, -zoom, -order (r_order, r_order_zombie, r_order_stack), -tree-behind, -tree-aside, -tree-far, -light-n, -light-e,
-light-w, -light-full. The checkers of the first pass read both old and fresh runs.

## Interior scenes, furniture pairs and object listings (2026-11-04, interior spec writer)

New scenes in `make_render_scenes.py` (re-run it after editing): `r_int_house_a`, `r_int_house_b2` to `b6`, `r_int_office` (seven whole buildings seen from a bare floor square at their
south-east side, so the building is collapsed to the player's level and cut away, lighting off), `r_int_items_b3`, `_b5`, `_office` (floor items on tables, counters and beds) and
`r_furn_pairs` (two furniture pieces, or a wall piece and a chair, on neighbouring squares, 66 frames). Run them with `--dwell` (the dwell warm-up above) so no square is black.
New scene key `objinfo` (with `vis`): after a `#` each object in `visibility.squares[].objects` lists, separated by `;`, `ry` (the game's render height offset, `getRenderYOffset`),
`ov` (overlay sprite), `at` (attached sprite names in list order), `sf` and `ih` (the Surface and ItemHeight the client holds for its sprite, which include the companion file's
override) and, for a floor item (`WorldInventoryItem`), `it` (full type), `wx`, `wy`, `wz` (place in the square, height in levels). Format `name:alpha:target#key=value;key=value`;
readers split on `#` first. Runs (golden, `.local/golden/screens/`): `int-g1` (r_int_*, no objinfo), `int-g2` (r_int_*, objinfo), `int-g3` (r_int_items_*), `pairs-g2` (r_furn_pairs; `pairs-g1` was
discarded for one frame that failed `camera_still`, its other frames are consistent). Checkers in `tests/oracle/render/`: `check_object_placement.py RUN SHOT [--other OURS.png]` (best whole-pixel shift
of every object's sprite, stock and ours), `check_stack_offsets.py RUN`, `check_tile_overlays.py RUN`, `check_translucent_order.py RUN SHOT X0 Y0 X1 Y1`, `check_furn_pairs.py RUN --ours DIR`;
`interior_scenes.tsv` lists scenes, measured state of ours and limits. Findings: `spec/render/objects.md`, `overlays.md`, `items-on-surfaces.md`.

## Erosion numbers by debug reflection (2026-11-04, spec research)

The server oracle can read the per-square erosion record, the draw table, the soil table and the noise layers: the dedicated server
started with `-Ddebug=true` (the tools pass it through `JAVA_TOOL_OPTIONS`) lets the Lua helpers `getNumClassFields`, `getClassField` and
`getClassFieldVal` read every field of a Java object. Tools live in `tests/oracle/erosion/` (Python 3.11+, numpy; Lua probes in
`probes/`), output in `.local/golden/erosion/` (not committed). `run_probe.py PROBE.lua` runs a probe in the `explore` scenario in debug
mode; `dump_region.py NAME X0 X1 Y0 Y1 [--date D,M0,Y] [--sandbox K=V] [--clock-steps N] [--jopt=-Duser.timezone=UTC]` dumps the squares
of a box (at most 100 chunks) after the game's own per-square erosion call; `dump_calendar.py NAME FIRST LAST` dumps the season
calendar of a year range; `compare_client.py DUMP RUN SCENE` compares a dump with a client survey. Reference models and checks
(`noise_model.py`, `check_noise.py`, `check_calendar.py`, `check_spawn_model.py`, `check_growth_model.py`) are spec-writer checks, not
engine code. Clock above 100: sandbox `ErosionDays=1` and `--clock-steps` (144 timer calls are 100 erosion ticks). A fresh chunk has
no neighbours, so wall overlays cannot be dumped this way. Findings: `spec/render/erosion-research.md`.

## Client update and frame rate `client_rates.py` (2026-11-04)

`python3 tools/oracle/client_rates.py --accept-tos --label NAME --phase NAME:SECONDS[:ZOMBIES[:CAP[:VSYNC[:RING[:SPEED]]]]] ...`
runs the stock client (GPU route, silenced, scratch profile, the same launcher and `.local/client.lock` as `screens.py`, which
it imports) against a scratch dedicated server (`--mode server`, default) or on its own world (`--mode solo`: the client mod
presses Play on the Solo screen and Next on the creation screens, no server), with the client mod
`tools/oracle_mod/client_mods/pzr_rates` (a server half places and removes zombies; `PzrRate.lua` runs in the same server).
Each phase sets the frame cap and vertical sync through the options object at its start (`CAP` is the index the game's own
frame-rate list uses, not frames per second: 1 unlimited, 2 244, 3 240, 4 165, 5 144, 6 120, 7 95, 8 90, 9 75, 10 60, 11 55, 12
45, 13 30, 14 and up 24; measured, see time-and-determinism), removes the zombies and, after 3 s, places `ZOMBIES` of them on a ring
of `RING` tiles around the player, then measures for `SECONDS`. Per phase (the first 12 s are left out): stamps of the client's
update (`OnTick`), render (`OnRenderTick`, `OnPreUIDraw`, `OnPostRender`) events, the game's frame-time multiplier at each update,
game clock, thirst, hunger and fatigue per game hour, tracked zombies' path length per wall second, and the server's update rate
during the same time. `--option KEY=VALUE` lines go into the profile's `options.ini` (written before the start), `--sandbox`,
`--ini` and `--zombie-speed N` into the server (solo: the sandbox object). `--discover` lists API names (`pzr_rates_api.txt`).
`client_rates.py table [LABEL...]` prints the results. Results: `.local/rates/client-<run-id>/` (gitignored).

## Client motion oracle `client_motion.py` (2026-11-05, harness author)

`python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label NAME --script tests/oracle/motion/SUITE.lua`
runs the stock **client in its own solo world** (no server: about 4 to 5 GB; GPU route on hidden gamescope, silenced, scratch profile, the same launcher and
`.local/client.lock` as `screens.py`, which it imports) with the client mod `tools/oracle_mod/client_mods/pzr_motion`. The mod runs a **scenario script**
(Lua, `tests/oracle/motion/*.lua`, copied into the profile with its `lib.lua`) as a coroutine and writes, at **every client update**, a JSON row: the update
number and wall time, the game's frame multiplier (30 times the update's frame time), the player's position, facing, state name, animation name, speed
variables (`WalkSpeed`, `RunSpeed`, `WalkInjury`), flags, endurance, and for the tracked zombies position, facing, state, target, vision flags, speed type.
`mod_output.jsonl` has the rows; `result.json` the checks (valid only if the script reached `Pz.done()`, no audio stream appeared and no Lua error of our mods is
in the client log).

- **Driving the player.** The script asks the runner (file `pzr_motion_keys.txt`, acknowledged in `pzr_motion_keys_ack.txt`) to press real keys on the hidden display
  with `xdotool`: W, A, S, D (screen directions; W+D is north in the world, S+D east), Left Shift (run), Left Alt (sprint), C (crouch toggle), Left Ctrl (aim) and
  `Pz.mouse(x, y)` for the mouse position (the aimed player faces it). The game takes these as keyboard input, so the movement is the player's own update and
  animation. A script may also teleport the player (`Pz.tpHold`: the position is set at every update until the squares around are loaded; a single set far away is undone),
  make and track zombies (`Pz.addZombie`, `Pz.track`), make one notice the player (`z:spotted(player, true)`), set sandbox options, hold the clock (`M.holdHour`), set
  statistics, and record under a tag (`Pz.rec`). Helpers: `Pz.wait(n)`, `Pz.dofile`, `Pz.lib`, `Pz.log`.
- **REPL.** `--repl` keeps the client until `<scratch>/motion-<run-id>/client/Lua/pzr_motion_stop` appears and runs Lua snippets that are written to
  `pzr_motion_cmd.txt` (first line `#id`, then code; the answer is `pzr_motion_repl_out.txt`): exploration with the world alive. A snippet that calls a missing method
  makes a counted Lua error, so an exploration run is `valid: false`; the golden runs are scripts only.
- **Things learned the hard way.** `next` and `pcall` around a yielding call do not work in this Lua (a coroutine cannot yield through `pcall`); a method called with the wrong
  argument count (`isTargetInCone` wants two) is a counted error every update; `setNoClip` is reset each update outside debug mode; the world keeps making
  zombies when chunks load whatever the population options say, so scripts call `M.quiet()` (population multipliers 0 and every untracked zombie removed at every update);
  the position is float and the world is near 10,000, so a 144 Hz step is quantised to 1/1024 tile.
- **Noise (2026-11-05).** The mod also logs every world sound as a `kind: snd` line (position, radius, volume, `src` = the kind of the maker) under the current record tag, and `Pz.button(down)` presses the left mouse button. A script in another folder (`tests/oracle/noise/`) is copied with the shared `lib.lua`. Scripts, readers and the golden step are described in `spec/sim/noise-hearing.md` ("Harness"). A script error ends the script but not the run: pass a tight `--seconds` or touch `<scratch>/motion-<run-id>/client/Lua/pzr_motion_stop`.
- **More things learned the hard way (2026-11-05, motion follow-up 2).** A REPL snippet that needs to wait must `Pz.spawn` a thread, and two threads that move the player must never
  run at once (the second snippet of an exploration hid the player under the first one's zombies and the player died: always wait for the thread's own "done" event before the next
  snippet; the answer line of the REPL starts with the `#id` of the command). A script thread must not call a Java method that fires game events at once (a door's toggle
  does): the mod's tick resumes the same coroutine from inside itself ("Can not resume coroutine that is in status: normal") and the run counts thousands of Lua errors; reading
  the door is safe, and holding the interact key (`e`) makes the character open or climb by itself. `tpHold` waits until the squares around the spot are loaded: on an upper
  floor pass a radius of 1, or it waits its full 1,800 updates. A zombie stays hidden from `isTargetVisible` only when the game's line test says "Blocked" (a tall fence or a
  glass front does not block it; a windowless exterior wall does). The player's first sprint stretch through bush squares falls (a bumped state) and the falls wound the legs
  (see `spec/sim/client-rates.md`, terrain section): start such a section last, or in its own run.
- Analysis: `tests/oracle/motion/summarize.py` (gait speeds), `caps_report.py`, `turn_report.py`, `zombie_report.py`, `zspeed_report.py`, `senses_report.py`,
  `memory_report.py`, `memory3_report.py` (hidden-player memory), `terrain2_report.py` (climbs, stops, stairs); golden summary written by `golden.py` to `.local/golden/motion/`, checked by `tests/oracle/sim/check_motion.py`.

**Fight measurements (2026-11-07, harness author).** The motion oracle also ran the zombie fight scripts `tests/oracle/motion/fight_field.lua` (knock-down lying time, stagger, hit counter), `fight_chase.lua` (distances of a lunge and attack, eating the downed player), `fight_stagger.lua` (stagger by weapon and Strength, the hit count for 150 s) and `fight_doors_wounds.lua` (thump intervals at a door and a window by zombie kind, the wound of a real attack part by part); the server side (door, gate, window, wall and barricade damage by strength) is `tests/oracle/zombies/thump_strength.lua` through `zrun.py lua --debug`. Analysis: `tests/oracle/motion/fight_report.py`; harness `tools/parity/zombie_fight`; results in `spec/sim/zombie-behaviour.md` "Fight measurements". Things learned: an invulnerable player still ends in the lying state when its wounds pile up, and then every later trial is void (restore the body between trials: `RestoreToFullHealth` and `setHealth`); the runner calls a run invalid when many rows show the player down, even when that was the point of the trial; the square's body getter found the body of a zombie killed on the spot in one smoke trial and in neither of the two real ones.

## Known limits

- The server runs one update loop paced at 10 passes per second at most; the rate cannot be pinned, only measured. It measured
  10.00 updates/s empty, with bots, zombies and cpu load, and drops only when a pass itself takes more than 100 ms
  (`tools/bench/rates.py`, [time-and-determinism](../../docs/design/time-and-determinism.md)). The client's update rate is its
  frame rate (default cap 60).
- `PauseEmpty=false` is required: with the default the normal tick event never fires on an empty server.
- No player or zombie population yet, so `zombies` is 0. Scenario steps beyond "sample every N updates" are not
  implemented; the scenario file only carries id, spacing and count.
- Stock `ERROR` lines (missing icons, thump sounds) are normal and only counted (`stock_error_lines`).
- The retry is manual (`--retry-once`); nothing is retried silently.
- Mod files are not checked for the Build 42 `common/` + `42/` layout beyond what the game accepts.

## Cut-away, vision and texture probes (2026-11-04, spec writer)

New scene keys and options of `screens.py` and the client mod `pzr_screens`: the sidecar `visibility` now also holds `cuts` (per square with a room, a
cut flag or a wall property: x, y, z, cut flag 1 north / 2 west, room named by its rectangle `x,y,w,h,level,name`, building x, y, w, h, wall flags
`cutprops`) and `player_dir`; `wiggle` (`{dx, dy}`: the player steps aside for 60 frames in the settle and back); per phase `px`, `py` (the player's square in
that phase; the `player_at_scene` check follows it) and `watch` (a list of `{x, y, z}`: while the phase settles every frame writes a `fade` line of
`mod_output.jsonl` with alpha and target alpha of every object of those squares); `--texture-names FILE` (the client mod calls the game's texture lookup for
each name, `textures` lines: found, size, trimmed offsets, frame size, place in the page as fractions, page size). New scenes in `make_render_scenes.py`:
`r_cut_*` (21 places inside the seven buildings of `r_int_*`, with facings), `r_cutout_*` (13 places outside house_a), `r_fade_house_a`. Runs: `cut-g1`
(first inside runs, room as a 64 bit number: neighbouring rooms collide, use only for squares), `cut-g3a`, `cut-g5a`, `cut-g5b` (inside, rooms named by
rectangle; run with `--dwell`), `cut-g4` (outside), `fade-g1`, `tex-g1`. Checker: `tests/oracle/render/check_cutaway.py RUN` (flags), `check_texture_lookup.py RUN`.
Findings: `spec/render/cutaway.md`, `vision.md`.

## Sim runner `sim.py` (2026-11-05)

`python3 tools/oracle/sim.py --cases tests/sim/cases/items/capacity.jsonl --id items_capacity --bot` runs a file of simulation scenarios
(`pzr-sim-scenario/1`, one per line, [scenario-format](../../spec/sim/scenario-format.md)) inside the stock server with one protocol bot connected, and
writes `.local/golden/sim/<id>/<run-id>/{out.jsonl,meta.json,server.log,bot.log}` (`discarded/` when a check fails). `--script FILE` (repeatable) runs a Lua
script instead (probes in `tests/oracle/sim/probes/`; the script gets `ctx.emit`, `ctx.tick(n)`, `ctx.player()`). The driver mod is
`tools/oracle_mod/media/lua/server/PzrSim.lua` (inert unless its config file exists); the standard case runner is `tests/oracle/sim/runner/`. Server setup:
seed `pzr`, zombie multipliers 0, sandbox `MetaEvent` and `Helicopter` never, private ports (`--port`, default 27620), scratch cache directory. A run takes
about 15 seconds plus the script; 300 cases about 20 seconds. Checks: script started and ended, no fatal log pattern, jar equals the lock, every case answered
once, the bot's square loaded. Limits and rules: [oracle-capabilities](../../spec/sim/oracle-capabilities.md). Checkers: `tests/oracle/sim/check_items.py`,
`check_body.py`, `check_random.py`.

`sim.py` options added 2026-11-05 (skills pass): `--bot-profession TYPE` and `--bot-trait TYPE` (repeatable) make the protocol bot create its character with that profession and those traits (default: the bot's own unemployed character with no trait), so a probe can read what the server does with a create request (`tests/oracle/skills/s2_bot_player.lua`, sweeps `tests/oracle/skills/run_create_sweep2.sh`; spec/sim/skills-traits.md rule C). The bot is the only way to reach the server's character creation: a character made by a script does not go through it.

**Vehicle probes** (2026-11-05): `tests/oracle/vehicles/run.sh PROBE.lua RUNID [port] [--data NAME=PATH ...]` runs one probe of `tests/oracle/vehicles/probes/` (`vlib.lua` is the spawn helper every probe loads
through `--data`) with `sim.py --script` behind the resource guard (role `vehicles`, one slot, fast-stop). A vehicle is made by name with the debug spawn call on a square next to the bot; check that its mass is above
zero before using it (an unfinished spawn comes back with mass 0). An unattended vehicle is static to the physics, so probes that need movement cannot run here. Case lists: `python3 tests/sim/gen_vehicles.py`;
checker: `python3 tests/oracle/sim/check_vehicles.py` (spec `spec/sim/vehicles.md`).

## Scenarios `api_dump`, `api_signatures`, `lua_globals` (roadmap steps 6.2 and 6.3)

`python3 tools/oracle/run.py --scenario api_dump` (mod file `PzrApiDump.lua`) lists the Lua-visible API of the plain server:
one line per class (`kind:"class"`, the method names of its `__classmetatables` entry), per class table
(`kind:"classtable"`, global and nested, members with kinds), per global function (`kind:"global_function"` with `origin`)
and per event, sorted; the end line carries the counts. `--scenario api_signatures` starts the server with `-Ddebug=true`
(the reflection helpers answer only then), finds one instance per class (constants, enum values, `new()`, global getters,
one instance of each item type, zero-argument `get...` getters of reached objects) and writes the declared methods
(modifiers, types, parameter counts) and fields of each class that has one, and `no_instance` lines for the rest;
`via` lines say how an instance was found and are not compared. `--scenario lua_globals` lists every global at the server
start event (name, type, entries, class) and resolves the data-script callback names that the runner scans from the install
(`pzr_callbacks.txt`). The three use the map_dump server setup, need no clock, and are checked for identical body lines against
the previous valid run. A getter that aborts or hangs the server stops the run; the step being run is in `Lua/pzr_trace.txt`
of a scratch folder kept with `--keep-scratch`. Harnesses: `tools/parity/lua_api_surface/`, `tools/parity/lua_boot_globals/`.

`--scenario lua_values` (2026-11-06; `runValues` in `PzrApiDump.lua`, spec `spec/lua-api/boot-values.md`) records, at the server start
event, the printed text and class of every Java-value constant of the class tables (`kind:"constant"`, about 15,800 lines), the members
of the engine-made tables to eight levels (`kind:"shape"`: the package tables, `Hook`, `CoopServer`, `VoiceManager`, `array` and a few
more), 22 `kind:"probe"` lines (results of calls the shipped Lua makes while it loads: roles, holders, `copyTable`, the system count)
and the events that fired before the start event (`kind:"event_fired"`, the weather events left out). Only this scenario adds
handlers to the events (the file checks the scenario id when it loads). Addresses in texts become `@ADDR`; two runs are identical.
`python3 tools/gen_lua_api/gen_lua_api.py` copies the constants, shapes and event order into the local surface list.

## Real mods in batches (HB-06, step 6.4)

`python3 tools/oracle/mods_load.py batch --label L --ids a,b,c` or `all --size 20` starts the stock server once per batch of installed
Workshop mod ids (`explore` scenario, probe `tests/oracle/mods/probe_load.lua`), with a scratch cache folder that links every Workshop mod folder and
copies the enabled ones (a linked enabled mod kills script loading). A batch whose server dies is split in halves. Results go to
`.local/golden/mods_load/batches/<label>/`; `tools/parity/mods_load_baseline/{survey,analyze,compare}.py` turn them into the table and the check.
See `tools/parity/mods_load_baseline/README.md`.

## Lua errors of our own mods (2026-11-04, harness author)

The game writes every Lua error to its log and counts it in the red `ERROR <count>` box at the bottom-right of the window (100 by 36
pixels at x 1180..1279, y 684..719 of a 1280x720 shot, border colour 204, 0, 0), **also when a script catches the error with `pcall`**.
A guard has to prevent the error: check for nil (`local room = sq:getRoom(); if room then ... end`) and call only methods that exist in
this build (the list of a class is in `.local/golden/api_dump/`). `screens.py` therefore fails a run (it is discarded) when
`tools/oracle/lua_errors.py` finds an error of a mod named `PZR ...` in `client.log` or `server.log` (check `no_lua_errors_from_our_mods`,
its detail names the count and the three most frequent message and site pairs) or when a screenshot's corner shows the box
(`no_error_box`). `python3 tools/oracle/lua_errors.py LOG...` counts the errors of logs; `--box PNG...` tests screenshots;
`python3 -m unittest tests/oracle/test_lua_errors.py` is the self-test (it also lints the sources of `pzr_screens` for the calls
below). Stock game errors are not counted (they are not ours); they would still show in the box.

Causes found in the goldens before this guard (the errors per run are in the roadmap log): `p:setLx/setLy/setLz` in `teleport` do
not exist (the player has `setLastX..Z`, `setLlx..z`), removed because the call never did anything; `sq:getRoom():getRoomDef()` on
a square outside a room (room is nil), now guarded; `PropertyContainer:Is(IsoFlagType)` in `squareCutRow` does not exist, the
method is `has(flag)`, so the `cutprops` column of the `cuts` rows was 0 on every square in every golden before this fix (now read
with `has`); `o:getItem()`, `getWorldPosX/Y/Z` called on objects that are not floor items in `objectExtras` (now only for
floor-item objects); `t:getTextureId():getName()/getWidth()/getHeight()` in the texture probe: the page object is not a
Lua-visible class, so the `page`, `pw` and `ph` fields never held data (removed); `sq:getRoom():getName()` and the sprite-name
fallbacks of the scout listing (guarded); `zed:setLx/setLy` of the server half (removed).

## Vision scenes (2026-11-04, harness author: `make_vision_scenes.py`)

`python3 tools/oracle/screen_scenes/make_vision_scenes.py` writes the `r_vis_*` scene files of `spec/render/vision.md` (third pass): an empty field at (10652, 9311) (a 29 by 29 box with no wall, fence or solid
object but one tree), `vis` listing of every phase. Run them with `--dwell`. New in the client mod and the runner:

- **Special tiles.** A phase tile (or scene tile) whose argument is `kind:sprite:edge:state` (`door:fixtures_doors_01_1:N:closed`, `curtain:...:N:open`, `window:...`) is made by the game's own constructor (`IsoDoor`, `IsoCurtain`,
  `IsoWindow`), added as a special object of this client's square and toggled to the wanted state; plain tiles are now made from the sprite manager's sprite so they carry the tile's properties (solid, wall pieces), which the
  game's could-see reads (a client-only object changes the client's flags: measured). Each object of the `vis` listing that is a door, curtain or window carries `#op=1` (open) or `#op=0` (closed) as the game holds it.
  A curtain made closed by the toggle has no sprite name in the listing (only `Curtain`); build a closed curtain from the open sprite and toggle it.
- **Player state.** Scene keys `stats` (`{"FATIGUE": 0.5}`, names of the game's stat list: FATIGUE, INTOXICATION, PANIC ...) and `traits` (`["NIGHT_VISION"]`, `EAGLE_EYED`): applied to the hidden player every frame (stats) or once (traits).
- **Server could-see.** Scene key `server_sight: true`: in every phase the client asks the scratch server for its own flags of the `vis` box (server command `sight`); rows `server_sight` in `mod_output.jsonl`.
- **Check.** `phase_tiles_placed` (the client placed every tile of the phase).
- Checkers: `tests/oracle/vision/check_vision.py` (phases are `scene__phase`), `diag_report.py` (boundary variants on `r_vis_diag_*`), `doors_report.py`, `cone_angle.py` (cone half angle bracket of a scene), `check_server_sight.py`, `geometry.py`.

## Resource use, the guard and faster runs (2026-11-05, harness author)

Why: on 2026-11-04 nine agents ran servers, clients and fuzzers at once (58 of 60 GB in use) and one runner of `run.py` (a call-depth probe whose
Lua errors flood the log) held 19.5 GB itself. Cause, reproduced in pieces: the server log grew by about 100 MB a second (a stack trace per Lua
stack overflow); the runner's cap stopped *waiting* at 256 MB but then sent `quit` and waited up to 60 s for a server stuck in the recursion, so the
log reached 6.9 GB; the checks then read it whole (`read_text`, `splitlines`, a list of every matching line: 2.6 times the log size, measured 837 MB for a
318 MB log, so 19.5 GB is a 7.5 GB log). A Java server takes 3.2 GB resident (2 GB heap, ZGC), the runner normally 20 to 50 MB.

**The guard** (`tools/oracle/resource_guard.py`, used by `run.py`, `sim.py`, `mods_load.py` and `screens.py`; `client_rates.py` is not wired yet, wrap it with `resource_guard.py run`):

- *Server slots*: at most 3 stock servers at once, machine wide (`flock` files `.local/slots/server-N.lock`; the lock goes away with the process, so a
  killed run frees its slot; a nested runner that a guarded runner starts does not take a second one). A run that finds all slots taken prints who holds
  them and waits (message every 30 s), up to 3600 s, then exits with status 75 and starts nothing.
- *Memory guard*: a server starts only when `MemAvailable` minus the share that servers started in the last 150 s are still expected to grow into is at least
  8 GB. The wait is announced with the numbers; the wait time and what it waited for go to the run's meta (`resources.guard`).
- Settings (environment, then `[limits]` in `.local/config.toml`, then default): `PZR_ORACLE_MAX_SERVERS` (3; 0 = no slot limit), `PZR_ORACLE_MIN_FREE_GB`
  (8; 0 = no memory wait), `PZR_ORACLE_SLOT_WAIT_S` (3600), `PZR_ORACLE_SERVER_GB` (3.5), `PZR_ORACLE_RUNNER_MB` (4096),
  `PZR_ORACLE_COUNT_UNGUARDED` (0; 1 = servers of launchers without the guard use up slots too). `PZR_ORACLE_GUARD=off` or `--no-guard` turns it all off.
- Launchers that do not use it yet (`tests/oracle/zombies/zrun.py`, `tests/oracle/ownership/own_run.py`, `tools/protocol/capture.py`, `tools/bench/*.py`,
  the combat runner): put them behind a slot without editing them: `python3 tools/oracle/resource_guard.py run --role zrun -- python3 tests/oracle/zombies/zrun.py ...`
  (inside the program the same is `with guard.ServerSlot(role="x", label="y"):` around the server's life). With `PZR_ORACLE_COUNT_UNGUARDED=1` guarded runs
  also wait for those launchers' servers; turn it on once the launchers use the guard. It never kills a process it did not start.
- *Safety nets in the runner*: SIGTERM, SIGINT and SIGHUP (a `timeout 280 python3 ...` wrapper sends SIGTERM) now end the server this run started, by its exact
  process group id (before, the Java process was left running); a watchdog thread ends the run, killing that server, when the runner passes 4096 MB
  resident (`--max-runner-mb`) or after `--timeout` + 240 s in all (`--hard-timeout S`); exit status 70.
- *Bounded reads*: the wait loop no longer re-reads and re-parses the whole snapshot file every second (it reads the new bytes only; a 100 MB `map_dump`
  file was parsed 60 times); snapshot files are read as a stream with a per-line cap (64 MB) and a total cap (256 MB, `PZR_ORACLE_SNAPSHOT_CAP_MB`): what is
  cut counts as an unparseable line (so `scenario_reached_last_step` fails) and `resources.snapshots_truncated` says what; server logs are streamed: the first and
  last 4 MB are kept and every line in between that matches a validity pattern (up to 2000), so no check loses a line it needs; `resources.log` says how much
  was left out. A log over 256 MB (`log-cap`) now ends the server at once (SIGKILL of its group) instead of asking it to quit. `screens.py` reads its logs with
  a 512 MB cap and fails a run (`logs_read_completely`) whose logs are longer. Results are written line by line, not joined into one string.
- *Meta*: `meta.json` of `run.py` and `sim.py` has an additive `resources` object: server peak and runner peak resident MB, server start-up phases in seconds
  from the server's own clock (`mod_load`, `assets_start`, `assets_end`, `world_start`, `server_started`, `last_stamp`), the log and snapshot cut records,
  the load average and the guard record (slot, wait, memory at start). Existing keys and the snapshot files are unchanged.

**Faster and lighter (opt-in flags of `run.py`; `sim.py` has `--fast-stop`)**:

- `--fast-stop`: after the end line, send `quit`, wait for the server's "Saving finish" line and end its process group by pid. The pinned build idles about 5 s
  between saving and exiting; the stop dropped from 6.1 s to 0.4 to 1.1 s (stop method `fast-stop`, exit status -9). Saved files (`--save-file`) are on disk by
  then. Not default because exceptions that the server logs after the save are no longer seen by the checks (the runner already ignores the known one).
- `--jvm-profile lite`: `-Xms256m -Xmx2048m -XX:+UseSerialGC` instead of the install's `-Xms2048m -Xmx2048m -XX:+UseZGC`: server resident 2.1 GB instead of 3.2 GB,
  same start-up time, api_dump and map_dump bodies identical to the previous valid runs. The 2 GB ceiling stays: a plain api_dump already holds 1.25 GB live (ZGC log),
  so a smaller heap is not safe. Serial pauses are longer than ZGC's: use it for data and map dumps, not for scenarios that depend on frame timing. `--jvm-flags`
  replaces the flags (experiments). Tried and rejected: a class-data archive (the game's class path contains the directory `./`, which the JVM refuses to archive;
  changing the class path could change what is loaded) and a smaller start heap with ZGC (no change in resident size).
- Not done: a prepared world template (the "Loading world" phase is 2.7 s of 20, about 13 percent; the saved world is a small part of it) and batching the dump
  scenarios in one session (needs a multi-scenario mode in `PzrOracle.lua` and one output file per scenario; the sim runner and `mods_load.py` already batch).

**Where a run's time goes** (stock flags, api_dump, load average 17 to 24): JVM start to the first mod line 1.4 s, to the start of asset loading 3.5 s, assets 6.3 s,
world load 2.7 s, scenario body 1.5 to 2.5 s (dumps) or the sim script, shutdown 6.1 s. About 12 s of 21 are fixed start cost per server run, which is why
batching cases in one session (as `sim.py` does) is the largest lever.

**Tools**: `python3 tools/oracle/status.py [--json] [--watch S]` lists servers, clients, runners and display processes with memory and age, the slots, free memory
and the biggest other processes, and counts servers started without the guard; `python3 tools/oracle/measure.py --label L -- COMMAND...` runs a command and
records wall time, peak resident memory of Java, Python and other child processes, and the server phases (`.local/measure/` holds the 2026-11-05 runs).

## Fire, power and fluid probes (2026-11-05, spec writer)

`tests/oracle/fire_power_fluids/run.sh RUNNAME PORT PROBE.lua...` joins the probe files (always `probes/lib.lua` first) and runs them in one stock server session behind the guard (`sim.py --script`, one slot, bot, fast stop);
`run_cases.sh RUNNAME` runs `tests/sim/cases/fire_power_fluids/all.jsonl`. Lint a joined script with `luac -p` before starting: a syntax error discards the whole run after the wait for a slot. Inside a probe, `ctx.tick` must not be called
inside `pcall` (the coroutine cannot yield there). Specs: `spec/sim/fire-power-fluids.md` and its three parts; checker `python3 tests/oracle/sim/check_fpf.py`.

## Animals and crops probes (2026-11-05, spec writer)

`tests/oracle/animals/run.sh PROBE.lua RUNNAME [port] [sim.py options]` runs one probe of `tests/oracle/animals/probes/` (or a joined file made by `tests/oracle/animals/probes/session.py OUT.lua PROBE...`, which wraps each probe in its own block so one server start runs several) with `sim.py --script` behind the resource guard (role `animals`, one slot, fast-stop); `--data alib.lua=tests/oracle/animals/probes/alib.lua` hands the helper (add an animal by kind, read its numbers, step the clock one hour per update) to probes that load it. Things learned: the server stops an animal's hourly step at one per update, so a probe moves the clock one hour per update (`ctx.tick(1)` is enough; a jump of several hours is one step); the ten-minute event fires only when the clock's minute bucket changes, so a script that moves the clock by whole hours fires no ten-minute event (crops stand still: farming probes move the clock by 10 minutes per update); an animal's age set by a script freezes its growth unless the hours-lived counter is set to 24 x age too; the world holds no animal around the bot's spawn (10819, 9437), so a probe adds its own. Checkers: `python3 tests/oracle/sim/check_animals.py`, `check_farming.py`; case lists `python3 tests/sim/gen_animals.py`; crop tables `python3 tests/sim/gen_crops.py`. Specs: `spec/sim/animals-farming.md`, `spec/sim/farming.md`.

## Doors, windows, barricades, containers and moveables probes (2026-11-05, spec writer)

`tests/oracle/doors_containers/run.sh RUNNAME PORT probes/lib.lua probes/<probe>.lua...` joins the probe files (always `probes/lib.lua` first) and runs them in one stock server session behind the guard (`sim.py --script`, role `doors`, one slot, bot, fast stop); `DC_EXTRA="--data NAME=PATH ..."` hands data files to `ctx.read_lines` (the sprite lists made by `tests/oracle/doors_containers/make_lists.py` from the golden tiles_dump, under `.local/scratch/dc/`). `run_cases.sh RUNNAME` runs `tests/sim/cases/doors_containers/all.jsonl` (2,152 cases, generator `tests/sim/gen_doors_containers.py`); `show.py RUN [kind...]` prints the lines of the newest run. Things learned: **pick a private port** (the default ports of the sibling runners collide: a server that cannot bind its port leaves the runner waiting for its timeout and the other agent's bot connects to the wrong server; use 27850 to 27880 and check `ss -lun`); the loaded squares are not all there when the script starts, so `lib.lua` waits 150 updates and then finds the largest clear outdoor block (8 to 17 squares on a side) by dynamic programming; the sim server's call that adds zombies returns an empty list (every form tried), so zombie routes need `tests/oracle/zombies/zrun.py` or the client; a script-made character does not change its current square when its coordinates are set, so "which side of a building door" cannot be tested that way; a window that is only constructed has a random permanent-lock flag that adding it to a square clears; the direct damage call does nothing to a door. Client script `tests/oracle/doors_containers/client/zdoor.lua` (run it with `resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label NAME --script ... --seconds 1100`): a zombie that is only sent to a noise stands idle at a closed door, so the script closes the door after the zombie has seen the player. A motion run that waits for `.local/client.lock` already holds a server slot: run it only when no server run of yours is queued. Specs: `spec/sim/doors-windows.md`, `spec/sim/containers-moveables.md`; checker `python3 tests/oracle/sim/check_doors_containers.py`.

## Injury and medicine probes (2026-11-05, spec writer)

`tests/oracle/injury/run.sh RUNNAME PORT PROBE.lua...` joins the probes (`probes/lib.lua` first: fresh scenario player `newp`, a part snapshot `snap`, `breathe()` to let the server run an update after 250 ms of script) in one stock-server session behind the guard (`sim.py --script`, role `injury`, one slot, bot, fast stop); `run_cases.sh RUNNAME` runs `tests/sim/cases/injury/all.jsonl` (made by `python3 tests/sim/gen_injury.py`); `show.py RUNNAME [kind...]` prints the emitted rows of the newest run. Things learned: a call of a Java method with the wrong number of arguments stalls the script thread for the rest of the run (the rows already written stay), so probes call only argument counts that were seen to work; a Lua call that passes two values from `string.gsub` is one such call. A server run can end by itself with exit 0 (run `inj_f`, 29 s in); the runner sets the run aside and the rows before the end are complete. The script-made character does not run the zombie infection (it is not in the world's update list); the connected bot's own character does (`i19_botinfect.lua`). Spec: `spec/sim/injury-medicine.md`; checker `python3 tests/oracle/sim/check_injury.py`.

## Clothing probes (2026-11-05, spec writer)

`tests/oracle/clothing/run.sh RUNNAME PORT PROBE.lua...` runs probes in one stock server session behind the guard (it joins the shared helpers of `tests/oracle/fire_power_fluids/probes/lib.lua`, then `tests/oracle/clothing/probes/lib.lua`
with `newp`, `wear`, `set_m`, then the given probes); `run_cases.sh RUNNAME [PORT]` runs the case families of `tests/sim/cases/clothing/` (`python3 tests/sim/gen_clothing.py` writes them); `show.py RUN [kind]` prints the rows of the newest run. Probes c1 to c18 are listed in
`spec/sim/clothing.md` (Harness); checker `python3 tests/oracle/sim/check_clothing.py`. Lessons: a script-made character gets a Lua error flood from the shipped event handlers every time it wears something, so a probe with tens of thousands of wears can stall (twice, after
about ten minutes): keep a session to one probe family and check the live output file `<scratch>/Lua/pzr_sim_out.txt` while it runs; a port in use makes the server fail silently in the runner (choose a port outside 27xxx); syntax-check a probe with `luac5.1 -p` on the joined text before
queueing (a compile error costs the whole wait for a slot).

## Lighting scenes `make_light_scenes.py` (2026-11-05, lighting oracle)

`python3 tools/oracle/screen_scenes/make_light_scenes.py` writes the lighting scenes `r_lt_*.json` of [`spec/render/lighting.md`](../../spec/render/lighting.md) (re-run it after
editing; the files are generated). `python3 tests/oracle/render/check_lighting.py` checks their goldens (`--list` names the run of each part, `--run NAME=RUN_ID` overrides it).
New runner and mod features, all optional scene keys:

- `clock: free` (or `sync`): the hour is set once and the game's own clock runs from there (the server does not hold it), so the climate and the light follow the hour as in play.
  The client's climate values lag the server's by up to about a game hour at `--sandbox DayLength=1`; settle at least 3,000 frames after setting the hour before reading
  (`hour_runs_forward_from_start` replaces `hour_matches`, and the time and climate numbers are left out of the `camera_still` comparison). `sync` also updates the server's climate every tick.
  Without the key both clocks are held every frame (the old way), which freezes the server's climate at the start-of-world values.
- `climate` (as before, client-side overrides of the float channels) now also takes `FLOAT_AMBIENT`, the channel the ground light follows (the night strength, the daylight strength and the
  global light intensity do not move the squares); `climate_colours` overrides a colour channel (`COLOR_GLOBAL_LIGHT`: `ext`, `int`, optional `alpha` pair); `"off"` gives a channel back to the
  game but leaves the colour reading broken until the next start (use no `climate_colours` key in a natural scene instead). Overrides stay in force from scene to scene of one run: name every
  channel the scene depends on, and run natural scenes in a run of their own.
- Phase keys `climate` (values set for that phase and the later ones), `lamps` (plain light sources of a radius and a colour, client-side), `acts` (`switch`, `door`, `curtain`, `window`,
  `fire`, `torch`, `generator`, `vehicle`, `power` with an `arg`; undone at the next phase) and `tiles` (as before). `phase_settle` (default 240 here) is the number of frames a phase settles
  before it is announced; the ground light follows a change of the climate after up to about 100 frames.
- `trace` (every N frames while the scene settles or is held, a `trace` line in `mod_output.jsonl`: the hour, the climate numbers and colours, and the light and flags of `trace_squares`
  and of the box `trace_box`), `weather` other than `clear` (a custom weather period on the server: `rain:0.6`, `snow:1.0`, or an admin value `fog:`, `cloud:`), `dark: true` (a night scene may be nearly
  black: the "not blank" floor is 0.0005 instead of 0.02).
- The sidecar camera now holds `ambient`, `desaturation`, `temperature` and `colours` (`globalColour` and `fogColour`, each with `ext` and `int` as red, green, blue, alpha); the server mod logs its own climate
  numbers (`[pzr_screens:server] clock hour ...`) every 150 ticks of a free-clock scene.
- Server probes (no client, no lock): `tests/oracle/sim/probes/l1_light_climate.lua` (a day per month), `l2_light_weather.lua` (forced rain, snow, fog, cloud), `l3_light_colours.lua` (the
  named colours), `l4_light_moon.lua`, `l5_colour_alpha.lua`, run with `python3 tools/oracle/sim.py --script ... --id ... --bot --fast-stop [--sandbox ClimateCycle=2]`.

Third pass (2026-11-06) additions: phase key `climate_colours` (a climate colour set for that phase and the later ones: mod line `pcolour|COLOR|er|eg|eb|ea|ir|ig|ib|ia`), scene key `black_ok` (a scene about the cone or an unlit field may be a black picture), phase act `light`
(a held light item: `Item;hand;charge;state`, for example `Base.Torch;primary;0.5;on`; one `lightitem` row at the start and the end of the phase holds the item's strength, distance, cone dot, emitting flag and charge), the generator act takes `on;fuel;condition`, and the sidecar camera
holds `moon` ([float, phase]), `day` and `month`. Held-light scenes need `zoom` 2 or 2.5 (squares outside the window read -1). Scene generators added: `cone_darkness_scenes`, `cone_darkness_scenes2`, `cone_colour_scene`, `cone_history_scene`,
`cone_trigger_scene`, `cone_adapt_scene`, `torch_law_scenes`, `torch_drain_scene`, `generator_range_scene(2)`, `level_scenes`, `night_darkness_scene`, `history_scenes` in `make_light_scenes.py`. Client-motion scripts: `tests/oracle/render/vehicle_lights.lua` (with `vlights_suite.lua`
and `--extra-lua tests/oracle/physics/plib.lua`) and `senses_light.lua` (with `senses_light_suite.lua`). Analysis: `tests/oracle/render/{cone_darkness,torch_lobe,torch_fit,flow_light,vehicle_lightmap,vehicle_fit,sight_by_light}.py`.

Runs (golden, `.local/golden/screens/`): `lt-c1` colours, `lt-e5` natural night and overrides, `lt-e6` places, alpha, windows, objects, weather floats, `lt-e8` lamps, sweep, rooms,
torch, sources, switches, `lt-e9` night cone, `lt-day4` whole day, `lt-e11` final pass and machines, `lt-e12` natural weather, `lt-e13` Eagle Eyed.

## Physics probes on the client (2026-11-05, spec writer and harness author)

`tests/oracle/physics/` drives vehicles on the stock client through `client_motion.py` (the same launcher, lock and silencing as the motion oracle): `plib.lua` spawns a car on the street found near the spawn (east-west, rows 9461 to 9465, x 10840 to 10942 of the stock map),
puts the player in the driver seat (`enter`), hot-wires and starts the engine and presses W, A, S, D and Space with the key presser; `drive1.lua` (acceleration, braking, coasting, turning), `crash1.lua` (impacts, zombies, flips, overlap spawn) and the runners `suite1.lua` and `suite2.lua`
run each test in its own thread so that a script error loses one test, not the run (the runner then flags the run invalid; use `golden.py NAME RUN_DIR --force` after reading the errors). Run:
`PZR_CLIENT_LOCK_POLL_S=0.05 python3 tools/oracle/resource_guard.py run --role physics -- python3 tools/oracle/client_motion.py --accept-tos --label NAME --script tests/oracle/physics/suite1.lua --seconds 3000`.
**New environment variable `PZR_CLIENT_LOCK_POLL_S`** (default 2, read by `screens.Lock`): the seconds between tries for `.local/client.lock`. With the default a run starved for 50 minutes behind other agents' back-to-back client runs (each new process took the lock inside the 2-second gap); 0.05 won it within minutes.
Things learned: a script's speed or angle setter changes nothing on the client; the debug spawn leaves a random yaw of up to 11.4 degrees (respawn until it is near zero, or aim obstacles along the measured heading after boarding); a car drifts across a 5-tile street within 60 tiles with a yaw of 4 degrees;
a zombie made `setUseless(true)` is driven through without a reaction (no collision), so hits need an ordinary zombie; `getCell():getVehicles()` looped from a script threw "tried to call nil" (own list of spawned vehicles instead); the engine start takes about 100 updates; a vehicle left in the world stays and blocks the next test (remove with `permanentlyRemove` after `exit`).
Analysis: `tests/oracle/physics/readers.py`, `golden.py`, `make_cases.py`; checker `python3 tests/oracle/sim/check_physics.py`; script numbers of the install `python3 tests/oracle/physics/script_params.py` (into `.local/golden/physics/`).

## World wave runner (2026-11-05)

`tests/oracle/world_wave/run.sh RUN PORT LIB.lua PROBE.lua ... -- [sim.py options]` joins a library file (raw) and probe files (each in a do-block, so the many locals stay under Lua's limit) into `.local/scratch/RUN.lua` and runs
them in one stock server session behind the guard (role `worldwave`, bot, fast stop). Use `--sandbox Zombies=3` when a probe makes zombies (`addZombiesInOutfit` returns an empty list at the runner's default 6), and `--data alib.lua=tests/oracle/animals/probes/alib.lua` for the
animal probes. A script cannot yield inside `pcall` in this driver ("Can not yield outside of a coroutine"): probes call `section(name, fn)` of `probes/wlib.lua`, which runs unprotected, so check every file with `luac5.1 -p` first. The `SpawnPoint` ini line does not move the bot
(four runs, four places). Notes, results per item and traps: `tests/oracle/world_wave/NOTES.md`.

## Multiplayer research harness (2026-11-08)

`tools/oracle/mp_run.py` (class `MpRun`) starts a scratch stock dedicated server with the command mod `tests/oracle/ownership/PzrOwn.lua`, a logging proxy (every run is also a capture in `.local/captures/net-<run id>`), protocol bots (`run.bot(user)`, `run.admin_bot()`),
server-console lines (`run.console(...)`) and server-side Lua blocks (`run.lua(...)`). It takes one of two slot locks (`.local/mp-slot-N.lock`) so at most two scratch servers of the multiplayer research run at once. Drivers built on it:
`mp_replication.py` (rates, relevance, zombies, join, leave), `mp_zombie_relay.py`, `mp_cells.py`, `mp_persist.py` and `mp_persist_restart.py`, `mp_small_packets.py` (replication and persistence, packets-misc), `mp_objects_run.py`, `mp_people_*.py`, `mp_access_run.py`, `mp_vehicles_run.py`, `mp_world_run.py` (the other areas).
Their checkers are in `tests/oracle/multiplayer/<area>/`; golden output in `.local/golden/multiplayer/<area>/`. `tools/protocol/gen_packet_capabilities.py` regenerates `spec/protocol/packet-capabilities.tsv` (spec writer only: it reads the decompiled game).

## Model and animation readers and scenes (2026-11-08, spec writer)

`tools/oracle/pzmodel_read.py FILE...` / `--survey`: reads DirectX text meshes and clips, binary and ASCII FBX, glTF binary and the game's own text models of the install (6,149 files, 41 s,
standard library only) and prints structure summaries; `tests/oracle/anim/check_formats.py` is its survey with the numbers the specs quote. `tools/oracle/screen_scenes/make_char_scenes.py` writes
the scenes `r_char_depth`, `r_char_zoom`, `r_char_face_*` and `r_char_lit_*` (the player against wall pieces, at nine zooms, in eight facings, at three hours); run 
`python3 tools/oracle/screens.py --accept-tos --run-id char-g1 --scene r_char_depth --scene r_char_zoom ...` (about 20 minutes, one client). Checkers and the animator trace are in
`tests/oracle/anim/` (README there). Finding to know: in run `char-g1` every client-side wall piece was drawn as a low cut-away stub, unlike the older `r_order` runs.

## User-interface oracle `ui_oracle.py` (2026-11-07, UI research)

`python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label NAME --script tests/oracle/ui/probes/X.lua [--script ...] [--census] [--size WxH] [--option KEY=VALUE]`
runs the stock **client** (GPU route on hidden gamescope, silenced, scratch profile, the launcher and `.local/client.lock` of `screens.py`) at its main menu and, for scripts that need it, in its own solo world, with the client mod
`tools/oracle_mod/client_mods/pzr_ui` (`PzrUi.lua`; the header of the Lua file documents the config lines and the helper table `P`). Each `--script` is a Lua file run as a coroutine; its first line `-- context: menu` or
`-- context: world` says where (the mod presses Play and Next on the creation screens for `world`; scripts run in the order given, menu scripts first). Helpers: `P.emit(tag, table)` (a JSON row), `P.wait(frames)`, `P.waitMs(ms)`,
`P.mouse(x, y)`, `P.click(b)`, `P.mousedown(b)`, `P.mouseup(b)`, `P.wheel(dir)`, `P.key(name)`, `P.keydown/keyup`, `P.type(text)` (real events through xdotool on the hidden display), `P.shot(name)` (a screenshot of the game window
into `shots/`), `P.phase(name)`, `P.trace(name, max)` / `P.traceStop()` (an ordered call trace, census runs only), `P.surface()` (the Lua-visible surface), `P.call`, `P.spawn`. The frame step in a game runs on the post-render event
(the render-tick event is off or on at the game's will); the pointer the game reads is the injected row minus one (finding of the input probes). `--census` wraps every engine function reachable from Lua (instance methods of all
exposed classes, class-table functions, global functions, library functions, the Lua callbacks the engine invokes on interface tables) with a counter and puts a counting listener on every event; `P.phase` writes the counts since
the last mark as `census` rows (ids differ between runs: the report keys by name). `--repl` waits for Lua snippets as the motion oracle does. `--lock-held` skips the lock for a series run under `flock`:
`tests/oracle/ui/run_series.sh LABEL` (census, all probes, the sized runs at 1920x1080 and 1024x768, the Chinese-interface run; environment `SKIP_CENSUS`, `SKIP_PROBES`, `SKIP_EXTRA`, `ONLY="name name"`).
Results `.local/ui/<label>-<run-id>/`: `mod_output.jsonl`, `shots/*.png`, `result.json`, `client.log`, `client_options.ini` (gitignored). A run is valid when no audio stream appeared, no Lua error of our own is in the client log and every script reached
its end. Reports: `tests/oracle/ui/census_report.py [--merge-runs] RUN...` then `census_status.py` (writes `spec/ui/call-census.md` from the runs and the server-context list), the checkers `check_A.py`, `check_B.py`, `check_C.py RUN`
(per rule id PASS / FAIL / NOT-OBSERVED), `static_lua_names.py` and `static_census.py` (names the shipped Lua can call). Specs: `spec/ui/`, ledger `spec/ledger/ui.tsv`.

## Tree fade traces and scenes (2026-11-08, spec `spec/render/tree-fade.md`)

- `tests/oracle/render/treefade/tf_trace.lua`, `tf_trace2.lua`, `tf_trace3.lua`: solo-client scripts that make real tree objects, move the player and write, at every
  rendered frame, the tree's own fade and crown numbers and flag (the Lua reflection helpers, so the client needs `--debug`), the frame multipliers and the player's
  place: `python3 tools/oracle/client_motion.py --accept-tos --debug --label tf --script tests/oracle/render/treefade/tf_trace3.lua`; read with
  `tests/oracle/render/treefade/tf_report.py FILE [--tag PREFIX]`. A script must not wait for update events while the game is paused (the pause stops them): drive that part from the render event.
- Screen scenes `r_tf_*` (made by `screen_scenes/make_render_scenes.py`): grids of one tree at known offsets, zoom and box scenes, the slow-motion scenes `r_tf_slow` and
  `r_tf_slownt` (game debug options `GameTime.Speed.Half`, `.Quarter`, `.Eighth`: 1/64 speed, so a fade is frozen part way for the grab; the twin without the tree is the background,
  because a tree blocks sight and the ground behind it is black in the frame with the tree), `r_tf_slowcut` and `r_tf_slowcutbg` (the end of a tall tree's cut). `pzr_screens` lists
  the fade and crown numbers of watched squares at every frame of a phase and of its hold. Checkers: `tests/oracle/render/check_tree_mask.py`, `fit_tree_mask_scale.py`, `check_tree_slow.py`.

## Character depth against objects (2026-11-08, implementer)

`make_char_scenes.py` also writes `r_char_ar_<class>` (one object moved over the 17 squares at 0 to 2 squares round the standing player on the open field (10652, 9311): ordinary, jumbo and XXL trees as `tree:` objects, a bush, a hedge, jumbo stumps as plain sprites), `r_char_arf_stump_roots` (the player at the corners and edge middles of its square next to the stump) and `r_char_rm_<place>` (the player at places of one square round real fences and house walls of the town). Every place is a frame with the player hidden and one visible; the scenes carry the scene key `character: "body"`, which the stock mod ignores and `vanilla_offscreen` uses to draw ours through the canvas path with the 3D body. Placed wall pieces, fences, doors and windows are not generated: the stock cuts each of them near the player to a low stub (a client tile as much as a map one). Runs: `chararound-2p`, `-3`, `-4`. Reading and gate: `tools/parity/render_char_depth/` (`body_profile.py`, `table.py`, `sheet.py`, `sweep.py` for fitting a constant, `compare.py`, `limits.tsv`); `python3 tools/parity.py run render_char_depth`. A phase tile `tree:<picture>:N:closed` needs a picture that exists in the packs: a missing one fails the run (`no_lua_errors_from_our_mods`) and draws nothing.


## Worn-change scenes: `dress`, `worn`, `wear`, `takeoff` (2026-11-15, harness author; task WEAR-STOCKPIC)

New scene keys of `screens.py` and the client mod `pzr_screens` for a stock picture of a character whose worn list changes
(`tools/oracle/screen_scenes/make_wear_scenes.py` writes `r_wear_*.json`; harness `tools/parity/wear_stockpic/`):

- `dress`: `{female, hair, haircolor, beard, skin, bodyhair}`, set once per scene before it settles through the Lua calls of the player and its HumanVisual (`opt|dress|NAME|value`), and `worn`: the starting worn list
  (`opt|worn|SPEC`, the list is cleared first, `clearWornItems`, then `setWornItem` at each item's body location). The mod writes a `description` row (what it read back) to `mod_output.jsonl`.
- per phase `wear` and `takeoff` (lists; `pact|wear|0|0|0|SPEC`, `pact|takeoff|0|0|0|ARG`): `wear` makes a new item (an item spec is `TYPE` or `TYPE#r:g:b`: its base texture and texture choice are set to the first, its tint to white or to the
  colour, because a new instance picks them at random: two wears of one jeans type measured three different tints), adds it to the inventory and wears it (`setWornItem` + `resetModel`); `takeoff` (item type, full type or body
  location) calls `removeWornItem`. They stay in force in the phases after. The shipped timed actions are NOT used on this side: on the scratch server the wear action runs on the server and the client's worn list never
  changes (measured: the action finished, the worn list stayed empty). The `ready` row and the sidecar's `phase.worn` list the worn items of the phase.
- an unknown scene key such as `state` (a label on a phase) or `ours_keys` (the keys that turn our character) is ignored by the runner; `tools/parity/wear_stockpic` reads them.
- the scene `facing` takes the stock's eight names; the player stands on one square and is turned by `setDir` every frame, the idle animation plays as in the game (the stock's own spread between two shots of one state is measured by the compare).

- 2026-11-21 (BUG-CLOTHING-OVERLAP-STOCK): per phase `acts` entries `zread` (the scene's zombie's item visuals, worn list, skin, hair and beard are written to the output as a `zombie_read` row), `zdress` (arg a comma list of item specs: the zombie's item visuals are emptied and one visual per pinned item put in, the model rebuilt), `attach` (arg `Slot=Type`: `setAttachedItem` on the player, for example `Holster Ankle=Base.Pistol`) and `detach` (the player's attached items cleared); the dress key `zombie_hold` set to `1` keeps the client's copy of the scene's zombie on its square; `wear` uses the body location of the item or, for a bag, the place `canBeEquipped()` names. Scenes: `make_wear_scenes.py` (`r_wear_layers_*`); harness `tools/parity/wear_stockpic` (README, "Overlapping clothes").

Run: `python3 tools/oracle/screens.py --accept-tos --run-id wear-g1 --scene r_wear_jacket --scene r_wear_trousers ...` (all scenes in one run, 8 scenes take about 12 minutes after the client lock).

## Tint alpha and fog over the black (2026-11-21, harness author; tasks OBJ-HIGHLIGHT-5, FOG-SHADOW-LOOK)

`tests/oracle/ui/probes/HL_tint_alpha.lua`, `HL_tint_nat.lua` (a highlighted container with the object's alpha held, the cut-away's own fade, the real selection) and `FOG_shadow.lua` (fog 0, 0.5, 1.0 at zoom 1 and 0.5) through `ui_oracle.py`; the stock's start place is random per run and cannot be set (a teleport beyond the loaded area does nothing, `FOG_spawn.lua`'s spawn setters were not read), so a scene is the one near the run's own start. Numbers and ours: `tools/parity/object_highlight_tint/README.md`; specs `spec/render/object-highlight.md` OH17, `spec/render/weather-draw.md` WD7d.
