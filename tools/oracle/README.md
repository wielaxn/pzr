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
sandbox file, an empty basement placement file into the new save and `Pathfind.UseNativeCode=false` into
`debug-options.ini` (the native pathfinder keeps a growing buffer per created chunk while no player is connected and
runs out of its 2 GB after about 120 chunks); the exception the quit handler then logs about the unstarted native
pathfinder is ignored for map scenarios. Validity: the usual checks, counts equal to the meta and end lines, numbered
lines, no failed chunk load, no repeated square or building id, and identical body lines to the previous valid run
of the same jar. About 66 s. `map_dump_basements` is the same with the stock basements placed (experiment only).
`--map NAME` sets the server's `Map` setting; `--map-setup` gives another scenario (explore) the map_dump settings.
Harness: `tools/parity/map_files/`; reference reader `tools/oracle/pzmap.py` (cell files; `dump` predicts the whole
golden), `pzmap_chunkdata.py`, `pzmap_zones.py`, `pzmap_pzby.py`, `pzmap_worldmap.py` (the other map folder files).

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
error or fatal log line; **no audio stream** (the launcher of `tools/protocol/capture.py` is reused: private runtime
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
`ox`, `oy` (the player's place inside the square, 0 to 0.99), `vis` (`{radius, zmin, zmax}`: after each phase the sidecar
`visibility` lists every square in range with flags (1 exists, 2 can see, 4 could see, 8 seen, 16 outside, 32 room), light
colour and every object's alpha and target alpha, and the characters' screen positions), `debug_options` (a map of the
game's debug option names to booleans, for example `FBORenderChunk.NoLighting`; any scene with it starts the client with the
debug flag), `climate` (a map of `ClimateManager.FLOAT_*` names to values, overridden on the client). The runs of the first
rendering spec are `.local/golden/screens/rend-g1` (r_cam, r_zoom, r_sprites), `rend-g2` (r_order, r_order_zombie,
r_order_stack), `rend-g3` (light, indoor, doorway, roof, tree), `rend-g4` (trees at the right place), `rend-g5` (climate
night and dusk; the light does not follow the override). Checkers under `tests/oracle/render/`: `check_projection.py RUN...`,
`check_sprites.py RUN`, `check_order.py RUN r_order`, `check_depth.py RUN`, `check_stack.py RUN` (the numbers they print are
quoted in `spec/render/`). Limits: lighting off still leaves never-seen squares black; item heights fall; a standing zombie's pose
changes from frame to frame.

## Known limits

- The server runs one fixed update loop; the rate cannot be pinned, only measured. With no player connected and
  `PauseEmpty=false` it measured 10.00 updates/s (see the roadmap log). Load behaviour is unmeasured.
- `PauseEmpty=false` is required: with the default the normal tick event never fires on an empty server.
- No player or zombie population yet, so `zombies` is 0. Scenario steps beyond "sample every N updates" are not
  implemented; the scenario file only carries id, spacing and count.
- Stock `ERROR` lines (missing icons, thump sounds) are normal and only counted (`stock_error_lines`).
- The retry is manual (`--retry-once`); nothing is retried silently.
- Mod files are not checked for the Build 42 `common/` + `42/` layout beyond what the game accepts.
