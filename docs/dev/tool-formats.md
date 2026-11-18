# Tool formats

File and text formats for the dev tools that need our engine and are built with their milestones
([tools](tools.md), "Interactive and visual tools"). The stock game and our engine write and read the same formats, so
one comparison tool works on both sides. This page is the contract; the tools follow it, and a change here is made
here first, with a note in the roadmap log.

| Section | Format | Built with | Stock side |
|---|---|---|---|
| [1](#1-scene-file-and-render-sidecar) | Scene file and render sidecar (offscreen render mode, image diff) | M1 | exists: `tools/oracle/screens.py` |
| [2](#2-scripted-input-file) | Scripted input file | M2 | driver to build (X display, `xdotool`) |
| [3](#3-world-snapshot) | World snapshot (state snapshot diff) | M2 | static part exists: scenario `world_region` |
| [4](#4-debug-console) | Debug console and admin commands | M2 | none (our engine only) |
| [5](#5-profiler-output) | Profiler output | all | a thin subset can be derived from the oracle probe |
| [6](#6-audio-call-trace) | Audio call trace `pzr-audio-trace/1` (FMOD calls per scenario) | A4 (stock), U6+U7-A (ours) | exists: `tools/audio/trace_shim/`, `tools/audio/trace_stock.py` (stock), the trace writer of `pz-audio` and `tools/parity/audio_trace/run_ours.py` (ours) |

Nothing in this page is game material. Examples use made-up values or coordinates already in the committed scene
files. Output that holds game-derived content (screenshots, snapshots, sidecars of real scenes) goes under `.local/`.

## 0. Rules for every format

- **JSON lines** (`.jsonl`) are UTF-8, one compact object per line (`,` and `:` without spaces), `\n` line ends, keys in
  the order the section lists them. **JSON files** (`.json`) are any valid JSON; the committed ones use two-space
  indentation.
- **Versioned.** The first line of a `.jsonl` file, or a top-level key of a `.json` file, is `format`:
  `pzr-<name>/<integer>`. A reader refuses a format number it does not know. A file without `format` is a stock-side
  file written before this page and is read as version 1 of its kind (said where it applies).
- **Producer.** Files say who wrote them: `"producer":"stock"` (the real game, through the oracle mods) or `"pzr"`.
  Comparators ignore it except to label output.
- **Unknown keys** are ignored by readers and never written by writers; new keys need a format bump or an entry in the
  section's "extension" note.
- **Numbers.** Integers are plain. Fractions are **fixed notation with the stated number of decimals, trailing zeros
  and a lone `.` removed, never an exponent, and `-0` written `0`**. The digits are what C `printf("%.Nf")` and Rust
  `format!("{:.N}")` give for the same `f64` (ties follow the exact binary value). Values the game holds as 32-bit floats
  are widened to `f64` first, on both sides. Tile coordinates have 3 decimals unless a section says otherwise; fractions
  of 0 to 1 (condition, health) have 3.
- **Ordering.** Lists the game keeps in a meaningful order (objects in a square, draw order) keep it. Everything else is
  sorted as the section says, so two files can be compared line by line or by hash.
- **Tolerance classes** used in the comparison tables: *exact* (equal text after canonical formatting), *tol(v)*
  (absolute difference at most v), *ignore*, *stat* (not compared per file; compared over many runs, see
  [workflow](../parity/workflow.md)). The tolerances written here are the starting values; the harness that owns a
  comparison records the final ones with evidence, and nobody loosens a tolerance to make a change pass.
- **Per-update traces are capture channels (owner, 2026-11-11).** A file that records something per update or per frame (the position log, the frame trace, the audio call trace, the state hash, the animation node dump, the Lua call trace, the profiler spans) is a channel of the future time travel capture ([extensions](../plans/extensions.md)). Its section lists four facts so the capture can store and replay it without edits: the **name**, the **format id** with its version, the **record shape** (one record per update or per frame, and the keys), and the **switch** that turns it on. A channel that only observes and cannot be replayed says so.
- **Where the clock comes from.** Wall-clock time in these files is Unix milliseconds (`ms`) or monotonic nanoseconds
  from the start of the run (`ns`). Game time is hours (0 to 24, float) plus the calendar; tick counts are simulation
  ticks ([time and determinism](../design/time-and-determinism.md)).

## 1. Scene file and render sidecar

One format drives both clients. The stock client renders a scene through the screenshot oracle
([oracle README](../../tools/oracle/README.md), "Screenshot oracle"); our client renders the same file in the
**offscreen render mode**: no window, a PNG and a sidecar. The scene files already in `tools/oracle/screen_scenes/`
are version 1 and stay valid. `imgdiff` compares the two outputs.

### 1.1 Scene file

`tools/oracle/screen_scenes/<name>.json` (committed; coordinates and sprite names only). Our renderer must accept every
field below with the same defaults. A field it cannot honour yet is reported in the sidecar `unsupported` list
(section 1.3) and never silently skipped.

| Field | Type, default | Meaning |
|---|---|---|
| `name` | string, the file stem | Scene name; output file stem |
| `description` | string, none | Free text, ignored |
| `x`, `y`, `z` | int, int, int (z default 0) | Player square; the camera centres on the player |
| `ox`, `oy` | float, 0.5 | Player position inside the square (0 to 1) |
| `facing` | `N NE E SE S SW W NW`, `S` | Player direction; decides the vision cone |
| `zoom` | float, 1.0 | The game's zoom factor (1.0 default, 2.0 zoomed out, 0.5 in) |
| `hour` | float 0 to 24, 12.0 | Game hour, held for the whole scene |
| `weather` | `clear`, `clear` | Weather held; other values are future |
| `ui` | bool, false | `false` hides every UI element |
| `player` | `hidden` or `visible`, `hidden` | Draws the player or not |
| `settle_frames` | int, 300 | Frames drawn before the grab (stock) or before the first output (ours) |
| `objects` | list, empty | Things placed (below) |
| `probes` | list, empty | `{label, x, y, z?}` extra squares for the projection dump |
| `vis` | `{radius, zmin?, zmax?}`, absent | List every square within `radius` of the player (levels default to the scene's `z`) in the sidecar |
| `phases` | list, empty | Variants of the scene, one output each (below) |
| `debug_options` | `{name: bool}`, empty | Game debug options. Our renderer understands two: the lighting-off option and the vision-polygon-drawn option (their keys are in the scene files under `tools/oracle/screen_scenes`, for example `r_furn_pairs.json`); any other name is listed in `unsupported` |
| `character`, `zombies` | `body` (also `capsule` for `character`), absent | Our renderer only; the stock ignores them. `character` draws the played character through the canvas path; `zombies: "body"` draws each `zombie` object as a body over the held canvas (registry D1506): a man in the look file `look_zombie_<outfit>.txt` and `.rgba` of the folder `PZR_LOOK_DIR` (default `.local/renders/looks`; the client test `zombie_look` writes them with `PZR_LOOK_DUMP`), facing the viewer, in the first instant of the idle clip, with the ground shadow. Both keys are needed for a scene with the player hidden, as the offscreen tool draws character scenes through the canvas path |

`z` of an object, probe or tile defaults to the scene `z`.

**Objects** (`kind`, `x`, `y`, `z?`, `arg`):

| Kind | `arg` | Placement |
|---|---|---|
| `zombie` | `Outfit` or `Outfit@dx,dy` | One standing zombie of that outfit; `dx,dy` (0 to 1) is the place inside the square, default 0.5,0.5. Its look is random on the stock side |
| `item` | `Module.Type`, `Module.Type@dx,dy,dz` or `Module.Type@dx,dy,dz,turn` | A floor item; `dz` is the height above the floor (a table top), default 0; `turn` (degrees about the vertical axis) is the item's own turn, which the stock draws at random when it is not given (the offscreen renderer uses 0). The sidecar's objinfo lists each item with `rot=` (since 2026-11-15) |
| `tile` | sprite name | A sprite drawn on the square as an extra object; client side only, never part of the world |

**Phases.** A scene with `phases` gives one output per phase, named `<scene>__<phase name>`; a scene without gives
`<scene>`. A phase is `{name, zoom?, ox?, oy?, player?, tiles?}`: the four optional fields replace the scene's own for
that phase; `tiles` is `[{x, y, z?, sprite}]`, drawn on top of the scene's tiles during that phase only.

```json
{
  "x": 10690, "y": 9377, "z": 0,
  "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": false, "player": "hidden",
  "objects": [
    {"kind": "item", "x": 10690, "y": 9377, "arg": "Base.Axe@0.25,0.5,0"},
    {"kind": "zombie", "x": 10692, "y": 9377, "arg": "Generic_Male@0.5,0.5"}
  ],
  "probes": [{"label": "door", "x": 10700, "y": 9383}],
  "phases": [
    {"name": "plain"},
    {"name": "wall", "tiles": [{"x": 10690, "y": 9378, "sprite": "walls_exterior_house_01_1"}]}
  ],
  "debug_options": {"<key of the lighting-off option>": true}
}
```

### 1.2 Offscreen render mode (our client)

```
pz-client pzr offscreen --scene NAME_OR_PATH ... [--window 1280x720] [--out DIR] [--seed TEXT]
```

Reads the scene, loads the world from the local cache like a normal client, applies the scene, draws `settle_frames`
frames, writes the PNG and the sidecar, and exits. Rules:

1. No window and no GPU display needed beyond what `wgpu` offers headless; exit status 0 only when every scene wrote
   both files and its own checks passed.
2. The window size is the render size: `--size` is the resolution, as the stock window is.
3. `--seed TEXT` is the seed text of the world (default `pzr`, the golden runs' seed; the sidecar records it as `seed`). It decides
   which basements and access stamps the world places, so a picture of another seed than its stock picture's is no comparison.
   The world is the map as the map files place it, with a fixed seed, exactly as for the stock oracle (no zombie population,
   no loot, no vehicles). Zombie look is a fixed outfit appearance; a harness that compares zombie scenes sets an `imgdiff` region around each zombie square (from the
   sidecar points) so the look does not count, or accepts the larger local difference.
4. Time and weather are held at the scene values: no clock advance, no weather change.
5. Output to `--out` (default `.local/renders/<run-id>/`): `<stem>.png` and `<stem>.json` for every scene or phase, and
   `meta.json` (run id, build, `producer`, command line, timings). The stock layout under `.local/golden/screens/<run-id>/`
   is the same file set plus its logs.

#### 1.2a What exists today (2026-11-03, M1 first slice)

- The offscreen mode is the example `vanilla_offscreen` of `pz-render-vanilla`, not `pz-client` yet:
  `cargo run -p pz-render-vanilla --release --example vanilla_offscreen -- --scene NAME ... [--scene-list FILE] [--out DIR]
  [--size WxH] [--install DIR] [--software] [--run-id ID] [--only TEXT] [--draw-table FILE] [--start-date [YEAR-]MONTH-DAY]
  [--erosion-clock N]`. The world's erosion (spec `spec/data/erosion.md`) starts on 9 July 1993 at clock 0 with the draw table of
  `.local/cache/erosion/draw-table.bin`; without that file no erosion objects are drawn, stderr says `WARNING: erosion is off` and the sidecar's
  `unsupported` names it. It draws on the GPU through Vulkan with no window; with
  no hardware adapter it falls back to a software one (named in `meta.json`, `adapter`) and fails when there is none.
- Naming follows the stock runner (`tools/oracle/screens.py`, `shot_name`): a scene with **several** phases gives
  `<scene>__<phase>`, a scene with one phase or none gives `<scene>`. The resolved `scene` replaces `zoom` and `player` by the
  phase's values but keeps the scene's own `ox` and `oy` (the phase's place inside the square is in `camera.px`, `py`).
- Weather (2026-11-15, `spec/render/weather-draw.md`; scenes `make_weather_scenes.py`): a phase's `climate` floats
  (`FLOAT_PRECIPITATION_INTENSITY`, `FLOAT_WIND_INTENSITY`, `FLOAT_WIND_ANGLE_INTENSITY`, `FLOAT_FOG_INTENSITY`, `FLOAT_CLOUD_INTENSITY`) and `bool`
  (`BOOL_IS_SNOW`) drive the weather layers of our picture (rain, snow, cloud, row fog; steady weather, settled before the picture); a phase's
  `snow` (1 to 100) lays snow tiles on the ground at that target; `px` and `py` move the player and the camera in a phase only in a scene with the
  key `"phase_square_moves_player": true` (the older scenes were made with the player at the scene's square in every phase). The gates:
  `python3 tests/oracle/weather/check_weather_draw.py precip|slant|cloud|zoom|fog|mask` against the stock's runs `wx-1` and `wx-2`.
- Extension (pzr only, not compared with a stock file): for a scene with `vis`, `<stem>.squares.json` lists the squares of the
  request that exist, `{"format": "pzr-squares/1", "scene", "fields": ["x","y","z","objects"], "squares": [[x, y, z, "a|b+c"]]}`:
  the sprites of the square's objects in list order, `|` between objects and `+` between an object's shown sprite and the
  sprites attached to it. It lets a harness check the world the renderer built without the stock's light and flags.
  `meta.json` (`format: "pzr-render-run/1"`) holds the run id, build, adapter, the shots with their counts and `unsupported`
  lists, `known_limits` and `load_problems`.
- `visibility` is `null` and `vis` is named in `unsupported` until the flags and light of section 1.4 are written.

### 1.3 Sidecar

`<stem>.json` next to `<stem>.png`. The schema is the one `screens.py` writes now, with two optional additions on top
(`format`, `producer`, `unsupported`). Key order inside the JSON objects is not significant. Files from before
2026-11-03 lack `phase`, `visibility` and `debug_options_active`; a reader treats a missing key as null:

| Key | Type | Compared | Notes |
|---|---|---|---|
| `format` | `"pzr-scene-sidecar/1"` | n/a | Missing means a stock-side file of this version |
| `producer` | `"stock"` or `"pzr"` | n/a | Missing means stock |
| `scene` | object | exact | The scene as resolved (defaults filled in, `name`, `z`, `resolution`) |
| `phase` | `{phase, phase_name, phase_count, phase_tiles}` or null | exact | `phase` is 1-based |
| `visibility` | object or null | see 1.4 | Present when the scene has `vis` |
| `resolution` | `"WxH"` | exact | |
| `screenshot` | file name | ignore | |
| `debug_options_active` | bool | ignore | Stock: client started with `-debug` |
| `screenshot_sha256` | hex | ignore | Our own PNG's hash |
| `game_time` | `{hour, start_month, start_day}` | tol(0.001) on `hour` | |
| `zoom` | float | tol(0.001) | |
| `zombies_in_world` | int | exact | Equals the number of `zombie` objects |
| `strays_removed` | int or null | ignore | Stock: zombies the game made by itself |
| `grab_ms` | `[start, end]` | ignore | |
| `projection` | object or null | see below | |
| `server_report` | object or null | ignore | Stock only; ours writes null |
| `checks` | list of `{check, ok, detail}` | each side must pass | Names below |
| `run_id`, `jar_sha256` | string | ignore | Ours writes its own run id and the build id from `research-lock.json` |
| `unsupported` | list of strings | must be empty to pass | Ours only: scene features it did not honour |

**`projection`** keys: `frames_in_window` (int), `stable` (bool; every logged frame had the same numbers), `camera`,
`points`, `fit`, `point_fields`, `pixel_note`.

`camera` keys (floats) and their tolerance when comparing a stock and a pzr sidecar:

| Keys | Tolerance |
|---|---|
| `offX offY` | tol(0.05) |
| `zoom` | tol(0.001) |
| `screenW screenH left top width height` | exact |
| `hour` | tol(0.001) |
| `px py pz` | tol(0.001) |
| `playerAlpha` | tol(0.01) |
| `daylight night globalLight fog cloud precipitation wind` | tol(0.01); until our climate exists the pzr side writes the values the scene implies (clear weather, fog 0, cloud 0, precipitation 0, wind 0, the light for `hour`) and says so in `meta.json` |

`points` is a list of `[label, x, y, z, iso_x, iso_y, exact_x, exact_y, pixel_x, pixel_y]`, one for every probed square
in the order the stock side writes them: a 9 by 9 grid around the player labelled `grid:<dx>,<dy>` (`dx` and `dy` from
-4 to 4, `dx` outer), then every object (`obj<n>:<kind>`, `n` the 1-based index into `objects`, for example `obj1:tile`),
then the scene `probes` by label. Match rows by `(label, x, y, z)`. `exact_x, exact_y` are the world-to-screen position of the square's north corner in zoomed pixel
units: **target difference 0; the harness fails above tol(0.05)** (float precision at the size of these numbers is
about 0.01). `pixel_x = exact_x / zoom`, `pixel_y = exact_y / zoom`, rounded to 2 decimals: tol(0.05). `iso_x, iso_y`
are integers: exact. `fit` is `{x: {per_square_x, per_square_y, offset}, y: {...}, max_residual_px}`; on level 0 it is
`exact_x = 64*(x - y) + c`, `exact_y = 32*(x + y) + c`; `max_residual_px` must be below 0.5 on both sides and the
per-square steps are exact.

**`checks`** names every sidecar must carry, all `ok`: `png_size`, `png_not_blank`, `projection_is_linear`,
`frames_logged_during_grab`, `camera_still`, `player_at_scene`, `player_hidden` (only when the scene hides the player),
`hour_matches`, `zoom_matches`, `resolution_matches`, `objects_placed`, `objects_seen_by_client`, `no_other_zombies`.
Ours computes the same checks from its own state (`objects_placed` and `objects_seen_by_client` are both "every object of
the scene is in the draw list").

### 1.4 Visibility rows

When the scene has `vis`, `visibility` is `{kind:"vis", scene, phase, squares, characters, fields}`:

- `fields` is `["x","y","z","flags","r","g","b","objects"]` and `squares` is a list of rows in that order, for every
  square within `radius` of the player, levels `zmin..zmax`, `z` outer then `dx` (from `-radius`) then `dy`.
- `flags` bits: 1 exists, 2 can see, 4 could see, 8 seen, 16 outside, 32 has a room. A missing square is
  `[x, y, z, 0, 0, 0, 0, ""]`. Compared exact.
- `r, g, b` are the square's light colour for player 0: tol(0.01), and for a missing square 0.
- `objects` is the square's objects joined by `|`, each `sprite-or-kind:alpha:target_alpha` with alpha to 3 decimals.
  Compared exact on sprite and tol(0.01) on the alphas.
- `characters` is `[kind, x, y, z, alpha, exact_x, exact_y]` for every zombie and then the player; tol(0.01) on
  positions and alpha, tol(0.05) on the screen numbers. The stock row also holds `kind`, `ms`, `phase`, `scene` and an
  `f` counter, which are ignored.

### 1.5 What `imgdiff` takes

`tools/imgdiff.py A.png B.png` (A the stock golden, B ours) reads the sidecar `<stem>.json` beside each PNG and compares
`projection.points` by `(label, x, y, z)` and `projection.camera` and the scene keys, as sections 1.3 and 1.4 list them.
Nothing else is needed to compare a stock and a pzr render: our offscreen mode writes `<stem>.png` and `<stem>.json`
side by side, and a pair is *invalid* (reported before any score) when the PNG sizes differ or a `checks` entry on either
side is not `ok`. `imgdiff` has no zombie mask of its own; scenes that hold zombies are compared with regions (above).
Limits for a scene live in the scenario toml of the harness that owns it.

## 2. Scripted input file

One script drives a stock client and our client through the same inputs, so a path through the game (menu clicks, a
walk, an inventory open) can be compared. The stock side gets real X events through the display
(`xdotool`, as `tools/protocol/capture.py` and `tools/oracle/screens.py` do); our side gets the same events pushed
into the input layer directly, with no display.

### 2.1 File

`tools/input_scripts/<name>.json` (committed; inputs only).

```json
{
  "format": "pzr-input/1",
  "name": "walk_north",
  "description": "Start the world, walk north for two seconds, check the position.",
  "scene": "grass",
  "window": {"width": 1280, "height": 720},
  "timeout_s": 300,
  "steps": [
    {"op": "wait_for", "cond": {"world_loaded": true}, "timeout_s": 120},
    {"op": "click", "x": 0.5, "y": 0.5},
    {"op": "wait", "seconds": 2},
    {"op": "key", "key": "w", "hold_s": 2.0},
    {"op": "checkpoint", "name": "after_walk", "screenshot": true,
     "snapshot": {"x": [10688, 10703], "y": [9370, 9385], "z": [0, 0]}}
  ]
}
```

Top-level keys: `format`; `name` (the file stem); `description`; `scene` (optional scene file name from section 1: the
start place, hour and weather, set before step 1 by the harness, not by input); `window` (default 1280 by 720; the render
size on both sides); `timeout_s` (whole script; the driver stops and fails when it is passed); `steps`.

### 2.2 Steps

Steps run in order; a step starts when the one before it has finished. Each has `op` and optionally `timeout_s`
(waits only) and `note` (ignored).

| `op` | Keys | Meaning |
|---|---|---|
| `wait` | `seconds` | Wall-clock pause |
| `wait_for` | `cond`, `timeout_s` (required) | Block until the condition holds; timeout fails the script |
| `key` | `key`, `hold_s` (default 0.1) | Press, hold, release |
| `key_down`, `key_up` | `key` | Press and keep held; release |
| `mouse_move` | `x`, `y` | Move the pointer |
| `mouse_down`, `mouse_up` | `button` (`left` default, `right`, `middle`) | Press and release a button where the pointer is |
| `click` | `x`, `y`, `button`, `hold_s` (default 0.3), `hover_s` (default 0.3) | Move, wait `hover_s`, press, hold, release |
| `scroll` | `amount` (positive up, in wheel notches) | Wheel |
| `text` | `text`, `per_key_s` (default 0.05) | Type printable characters, one `key` each |
| `checkpoint` | `name`, `screenshot?`, `snapshot?` | Save outputs (2.5) |
| `log` | `message` | Writes a line to the run log |
| `mark` | `name` | Writes a scenario step into the audio call trace of the run (section 6), in order with the calls; the stock side writes it from its probe script (a `mark` row); ours writes it through the engine's Lua probe runner (`tests/oracle/ui/engine_runner.lua`, `PZR_MARK`) when `PZR_AUDIO_TRACE_FILE` is set; the `pzr-input/1` driver for ours is still to build (M2). No other effect |

Pointer coordinates are **fractions of the game window** (0 to 1, origin top left): `"x": 0.5, "y": 0.5` is the centre
at any size. `x_px` and `y_px` give pixels instead (a script that uses them runs at its `window` size only).

**Keys** are lower-case names: `a`-`z`, `0`-`9`, `space`, `return`, `escape`, `tab`, `backspace`, `up`, `down`, `left`,
`right`, `shift`, `ctrl`, `alt`, `f1`-`f12`, and punctuation by its character. The stock driver maps them to X key names;
ours maps them to its own key codes. A key the stock game has bound to an action does what that binding does on both
sides; the script never says what a key means.

**Held state.** The driver tracks every key and button held by `key_down` or `mouse_down` and releases them all when the
script ends, fails or times out.

### 2.3 Conditions

`cond` has exactly one key. All are read from the status line (2.6), so both sides answer the same way:

| Key | Value | True when |
|---|---|---|
| `world_loaded` | `true` | The player exists and the loading screen is gone |
| `player_near` | `{x, y, z, radius}` | The player is within `radius` squares (flat distance) of the centre and on level `z` |
| `hour_at_least` | float | The game hour is at least this, within the same day |
| `seconds_in_world_at_least` | float | Wall seconds since `world_loaded` first held |

### 2.4 Timing rules (stock quirks the format respects)

Measured on the stock client (see `tools/protocol/capture.py`, `tools/oracle/screens.py`):

- A click whose press and release arrive together is ignored. **`hold_s` of a `click`, `mouse_down`..`mouse_up` pair and
  of a `key` that must be seen as a press is at least 0.3 s on the stock side**, and the pointer must have rested on the
  target for `hover_s` (default 0.3 s). The linter rejects `hold_s < 0.3` on a `click` so a script that runs on ours
  also runs on stock; `key` may be shorter, but a held movement key needs the walk time it is meant to give.
- The loading screen waits for one click; scripts click once after `world_loaded`-adjacent waits, as above.
- Real time is the clock on the stock side. Results that depend on duration (distance walked) are compared with the
  tolerance a stock-versus-stock repeat gives; the harness records it.
- Our driver runs in real time by default and may run faster with `--fast` (event times scaled, not the simulation); a
  script that is only valid in real time says `"realtime": true` at the top level.

### 2.5 Checkpoints and outputs

`checkpoint` writes to the run directory (`.local/input-runs/<run-id>/<side>/`):

| Output | When | Format |
|---|---|---|
| `<name>.png` | `screenshot` true | The game frame |
| `<name>.json` | `screenshot` true | A section 1.3 sidecar (the scene is the script's `scene` or a default grass scene; `phase` null) |
| `<name>.snapshot.jsonl` | `snapshot` given | A section 3 snapshot of the region; `snapshot` is `{x:[lo,hi], y:[lo,hi], z:[lo,hi]}` or `true` for 16 by 16 squares around the player on the player's level |
| `input_log.jsonl` | always | One line per step: `{"step": 3, "op": "key", "t_ms": 1234, "dur_ms": 2003, "status": "ok", "detail": ""}`; `status` is `ok`, `timeout` or `error`; `t_ms` is from the script start |
| `result.json` | always | `{"format":"pzr-input-result/1","producer","name","ok","steps","failed_step","wall_s"}` |

On the stock side the screenshot is the grab `screens.py` does and the snapshot comes from the server half of the
oracle mod (3.5); a checkpoint therefore also writes `Lua/pzr_input_checkpoint.txt` (one line, the checkpoint name) that the
mods answer. On our side both come from the process directly.

### 2.6 Status line

How conditions are read. Both clients write `Lua/pzr_input_status.txt` (stock: a client mod, to be written with the
driver; ours: the same path under its scratch user directory) as JSON lines, appended about once per second:

```json
{"kind":"status","ms":1730646000123,"world_loaded":true,"player":[10690.5,9377.5,0],"hour":12.0004,"ui":[]}
```

`ui` is the list of top-level UI panel names open (stock: from Lua; ours: from the Lua UI), for scripts that wait on a
window; no condition above uses it yet.

### 2.7 Drivers

```
python3 tools/input/drive.py --target stock script.json [--size 1280x720] [--out DIR]
pz-client input-script script.json [--out DIR] [--fast]
```

Both exit 0 only when every step finished `ok` and, on stock, the run checks of the oracle (build equals the lock, no
audio stream, no leftover process, one client at a time under `.local/client.lock`) passed. The stock driver is the
screenshot oracle's launcher with an input loop in place of the scene loop, so it inherits silenced audio and the scratch
profile rules.

A third driver needs no screen: the protocol bot (`python3 tools/protocol/bot.py --script script.json`, API in
`tools/protocol/BOT.md`) runs the steps that make sense without one (`wait`, `wait_for`, `key`, `key_down`, `key_up` for
`w a s d` and the arrows as movement, `log`, `checkpoint` without screenshot or snapshot) against a dedicated server and
skips the mouse, scroll and text steps with a warning. Its extra ops `walk_to`, `stand`, `client_command` and
`wait_chunks` are bot-only and not part of this format; a script that uses them does not run on the other drivers.

## 3. World snapshot

A dump of a region of the world as JSON lines, written by the stock oracle (a scenario mod) and by our engine, then
diffed. It is a **state** comparison for deterministic content: static map content, placed objects and containers. Moving
characters are compared statistically elsewhere.

### 3.1 Region

`{"x":[x0,x1],"y":[y0,y1],"z":[z0,z1]}`, inclusive world square coordinates, `x0 <= x1` etc. The scenario setting is the
text `x0,x1,y0,y1,z0,z1`. A region covers at most 100 chunks (8 by 8 squares per chunk per level); a larger one is
several snapshots.

### 3.2 Lines

A snapshot file is: one `header`, the `square` lines, the `vehicle` lines, the `character` lines, one `footer`. In an
oracle run each line additionally carries `scenario` (first key), `sample`, and the run wraps the file in the runner's
`start` and `end` lines; comparators read only lines of the five kinds below and ignore the wrapper keys.

**header**

```json
{"format":"pzr-world-snapshot/1","kind":"header","producer":"pzr","region":{"x":[10688,10689],"y":[9376,9377],"z":[0,0]},"parts":["squares","containers","floor","characters"],"chunks":1}
```

`parts` says what the producer dumped; a comparator compares the parts both sides list. Optional header keys (not
compared): `build` (game build string), `seed`, `tick`, `game_time` (`{year,month,day,hour}`).

**square**: only squares that exist and hold at least one object or floor item; their number is the sum with the footer's
`empty_squares`.

```json
{"kind":"square","x":10688,"y":9376,"z":0,"room":"-1","flags":["exterior","solidfloor"],"objects":[{"s":"floors_exterior_natural_01_8","t":"IsoObject","f":["solidfloor"]},{"s":"furniture_storage_02_3","t":"IsoObject","c":[{"type":"counter","cap":50,"items":[{"full":"Base.Fork"},{"full":"Base.Plate","cond":0.75}]}]}],"floor":[{"item":{"full":"Base.Axe"},"dx":0.25,"dy":0.5,"dz":0}]}
```

| Key | Meaning |
|---|---|
| `x y z` | Square |
| `room` | Room id text (as in the map data) or `"-1"` |
| `flags` | The square's merged property flag names, sorted by name |
| `objects` | The square's objects in the game's order (draw order), excluding floor items |
| `floor` | Floor items sorted by `(full, dx, dy, dz)` as text |

An **object** has, in order: `s` sprite name or null; `t` object kind name; `tile` the tile name when it differs from the
sprite name; `a` attached sprite names in order; `f` the object's property flag names, sorted (omitted when none); `c`
containers in the object's order; `sp` true when the object is in the square's special list. Absent keys are omitted, not
null (except `s`).

A **container** is `{type, cap, items}` where `cap` is the capacity as an integer and `items` is sorted by
`(full, cond)` as text. An **item** is `{full}` plus `cond` when it has condition: current over maximum, 3 decimals. A
**floor item** is `{item, dx, dy, dz}`: offsets inside the square, 3 decimals.

**vehicle** (not dumped by the first producers; `parts` lacks `"vehicles"` until they do): `{kind:"vehicle", script, x, y,
z, angle, skin?, parts?}`: position 3 decimals, `angle` in degrees (0 to 360) 1 decimal, `parts` the sorted list of part
ids. Sorted by `(z, y, x, script)`.

**character**: `{kind:"character", type, x, y, z, dir?, state?, health?, outfit?, dead?, on_floor?}`, `type` is `zombie` or
`player`; `x y z` are world positions, 3 decimals; `dir` is `N NE E SE S SW W NW`; `health` is 0 to 1, 3 decimals. A key
the producer cannot read is omitted, and the comparator compares only keys present on both sides, counting the omissions.
Sorted by `(type, z, y, x, outfit)` as text, then by order of appearance.

**footer**

```json
{"kind":"footer","squares":1,"empty_squares":63,"characters":0,"chunk_errors":0}
```

`squares` and `characters` count the lines; `empty_squares` counts existing squares with no object; `chunk_errors` is the
number of chunks that failed to load (must be 0).

### 3.3 Canonical form

1. Square lines sorted by `(z, y, x)`, all ascending, numerically. Vehicles and characters as above.
2. Formatting by the section 0 rules; strings are JSON-escaped minimally (`"` `\` and control characters).
3. Sets are sorted by byte order of their text: `flags`, `f`, container items, floor items, `parts`, vehicle part ids.
   Lists with a game order are not: `objects`, `a`, `c`.
4. A snapshot written canonically twice from the same world is byte-identical; a producer checks that in its own tests.

### 3.4 Comparison

`snapshot_diff A B` reads two snapshots of the same region, compares the parts both list, and writes diff lines:

```json
{"kind":"diff","key":"square 10688,9376,0","path":"objects[1].c[0].items[1].cond","a":0.75,"b":0.5,"class":"tol","tolerance":0.001}
{"kind":"summary","a_lines":65,"b_lines":65,"diffs":1,"exact":0,"tol":1,"missing_a":0,"missing_b":0,"omitted":0}
```

`a` is the first file. `class` is `exact`, `tol` (with `tolerance`) or `missing`. `omitted` counts keys present on one side
only. Exit status 0 only when there are no diffs.

| Content | Class |
|---|---|
| Square existence, `room`, `flags`, object order, `s t tile a f sp` | exact |
| Container `type cap`, item `full`, number of items | exact |
| Item `cond` | tol(0.001) |
| Floor item `full` | exact; `dx dy dz` tol(0.001) for placed items, tol(0.05) otherwise |
| Vehicle script, part ids | exact; position tol(0.05), angle tol(1.0) |
| Character count per type | exact; matched pairs (nearest first, same type) `x y z` tol(0.05); `dir` exact; `state` exact; `health` tol(0.01); `outfit dead on_floor` exact |
| Random content (loot in containers, zombie look and stock-side placement offsets) | *stat*: the harness compares several runs' distributions; snapshots of such regions are only compared after the producers agree on a seeded or placed content |

### 3.5 What the stock oracle emits

**Scenario `world_region` (exists, 2026-11-03).** Mod file `tools/oracle_mod/media/lua/server/PzrRegionDump.lua`, started by
`tools/oracle/run.py`:

```
python3 tools/oracle/run.py --scenario world_region --region 10688,10703,9376,9391,0,1 --timeout 300
```

It starts the dedicated server with the `map_dump` setup (`-no-worldgen -no-foraging -no-attachment -seed=pzr`, no zombie
noise, Java pathfinder, no basement stamps), loads each chunk of the region from the map files with a fresh chunk
object (no player is needed, like `map_dump`), and writes the `header`, `square` and `footer` lines, then the runner's
`end` line. Floor items, containers and characters are read where they exist; a fresh chunk has what the map files place
and nothing the server adds later (no loot, no zombies, no vehicles). Validity: the usual oracle checks, plus
the header region equals the request, square lines sorted and unique and inside the region, the footer counts equal the
lines, `chunk_errors` 0, no Lua error line, and (same region and jar) lines identical to the previous valid run.
Output: `.local/golden/world_region/<run-id>/{snapshots.jsonl,meta.json,server.log}`; `meta.json` holds the region.

First golden (2026-11-03, region `10688,10703,9376,9391,0,1`, 4 chunks, build 42.22): two valid runs with identical
lines, 18 s to the end line, 17 KB: 322 squares with objects, 46 existing empty squares, 579 objects, 60 squares in
rooms, 17 containers (all empty: the loot is added by the game's Lua when a chunk joins the world, which a fresh chunk
does not do), no floor items, no characters. The mod calls the square's property recalculation before reading its flags,
because a fresh chunk's squares have not merged their objects' flags yet (first try: every `flags` list empty). Location
`.local/golden/world_region/20261103T201717Z-8e6b1e/`.
`tools/oracle/world_snapshot.py` (to write with the diff tool) strips the wrapper to give the plain snapshot file.

**Planned scenario `world_region_live`.** Static content is not enough once the world has a player: loot, doors that
open, items on tables, zombies placed on squares. The live scenario reuses the screenshot oracle's rig (stock server
plus client, admin player, scene objects placed by the server half of `pzr_screens`): the checkpoint of an input script
(2.5) or the end of a scene makes the server half write the same snapshot for a region of the **loaded cell** (squares
from the cell, floor items from the squares' world objects, zombies and the player from the cell lists), with the clock
and weather held. Same format; `producer` stays `stock`. It runs under the client lock and the silencing rules of the
screenshot oracle, and waits for the input driver (section 2) and our M2 world before it is worth building.

**Our side** writes the same file from the world with `pz-client pzr --dump-region x0,x1,y0,y1,z0,z1 --out FILE` (headless, no
window) and from the debug console (`snapshot`, section 4).

## 4. Debug console

Text commands for a running server or an in-process game (single player, tests), the same set everywhere. Our engine
only: the stock server's own admin console is not part of this.

### 4.1 Transports

The command language does not depend on how it arrives. Each transport carries one request per line in and JSON lines
out:

| Transport | Use |
|---|---|
| stdin and stdout | The headless server started in a terminal or by a harness |
| Local socket (Unix domain socket `<data dir>/pzr-console.sock`, or loopback TCP on a port given in the settings) | Tools and scripts talking to a running server or client; local only, no network listener unless asked |
| In-game console | The client's console window; a line starting with `/pzr ` is the command, the replies are printed as text |

Trust follows the transport: stdin and the local socket are trusted (the machine's owner); the in-game console needs an
admin account. A command that changes the world while the game is paused only takes effect at the next step.

### 4.2 Grammar

```
request   = [ "@" id SP ] command *( SP argument ) [ SP "#" comment ]
id        = 1*( ALPHA / DIGIT / "-" / "_" )
command   = word *( SP word )               ; "port toggle", "time set": the longest registered match wins
argument  = value / key "=" value
value     = bare / quoted
bare      = 1*( any character except SP and quote )
quoted    = DQUOTE *( any character except DQUOTE and "\" / "\" ( DQUOTE / "\" / "n" ) ) DQUOTE
key       = word
number    = [ "-" ] 1*DIGIT [ "." 1*DIGIT ]
```

An empty line and a line starting with `#` are ignored. `id` is echoed in the reply; without one the reply `id` is null.
Positional arguments come first, `key=value` arguments after, in any order. Commands, keys and enumerated values are
lower-case.

### 4.3 Replies

Every request gets **exactly one** terminal reply line, preceded by zero or more progress lines; asynchronous event lines
may appear at any time.

```json
{"id":"7","ok":true,"cmd":"tp","tick":1234,"result":{"who":"admin","x":10690.5,"y":9377.5,"z":0}}
{"id":"8","ok":false,"cmd":"spawn zombie","tick":1234,"error":{"code":"bad_args","message":"x is not a number"}}
{"id":"9","progress":{"done":3,"of":10},"cmd":"step"}
{"event":"snapshot_written","tick":1300,"path":"/tmp/a.snapshot.jsonl"}
```

Terminal lines have `id`, `ok`, `cmd`, `tick` (the simulation tick the command ran at) and `result` or `error`. Error
`code` is one of `unknown_command`, `bad_args`, `not_paused`, `denied`, `not_found`, `busy`, `failed`. Numbers follow
section 0. Command output that is a file (snapshot, profile) is written to the `path` and the reply names it.

### 4.4 Commands

Commands run at a tick boundary, before the first phase of the next tick, in the order received.

| Command | Arguments | Result |
|---|---|---|
| `help` | `[command]` | `{"commands":[{"name","usage","summary"}]}` |
| `status` | | `{tick, paused, game_time:{year,month,day,hour}, players, zombies, chunks, ports:{on,off,fallback}, profiling}` |
| `tp` | `x y [z] [who=NAME]` | Teleport a player (default: the only or first player) to the square position (x, y may be fractional) |
| `spawn zombie` | `x y [z] [n=1] [outfit=NAME] [still]` | Create zombies; `still` stops them acting; result lists their ids |
| `spawn item` | `full_type x y [z] [dx= dy= dz=] [n=1]` | Put floor items on the square at the offsets inside it |
| `spawn vehicle` | `script x y [z] [skin=N] [angle=DEG]` | Create a vehicle |
| `spawn tile` | `sprite x y [z]` | Add a sprite object to the world square (an edit, not a client-only tile) |
| `time set` | `hour=H` or `year= month= day= hour=` | Set game time (month 0 to 11, day 0 to 30) |
| `time freeze` | `on` or `off` | Hold the game clock |
| `weather set` | `clear`, `rain`, `storm`, `fog` or `snow`, `[intensity=0..1]` | Set the weather |
| `weather freeze` | `on` or `off` | Hold the weather |
| `pause` | | Stop the tick loop (rendering and the console go on) |
| `resume` | | Run the tick loop again |
| `step` | `[n=1]` | Advance exactly `n` ticks and pause again; `not_paused` unless paused; progress lines for large `n` |
| `snapshot` | `x0 x1 y0 y1 z0 z1 [path=FILE]` | Write a section 3 snapshot of the region; default path `.local/snapshots/<tick>.snapshot.jsonl` |
| `port list` | | `{"ports":[{"id","file","state":"on\|off\|fallback","reason"}]}` all ports ([lua](../design/lua.md), Rust ports) |
| `port bypassed` | | The same rows, only those not running as Rust (`off` and `fallback`), with the reason (`switch`, or the fallback trigger and mod) |
| `port toggle` | `id on\|off` or `all on\|off` | Switch a port, a shipped Lua file's ports, or all ports; takes effect before the next tick; result is the new state |
| `profile on` | `[level=phase\|system] [path=FILE]` | Start the profiler (section 5); default path `.local/profiles/<run>.profile.jsonl` |
| `profile off` | | Stop it, write the files, reply with their paths and the summary |
| `profile dump` | | Write the data so far without stopping |
| `quit` | | Save and exit (server) or close the console only (client) |

Port ids are the `pz-lua-ports` registration names; the id of a whole file is its path under the shipped Lua root.

### 4.5 Rules

1. A command never changes anything but what it names, and never changes game rules; it is a developer tool.
2. A command the current build does not have is `unknown_command`, not an error exit.
3. `step` and `snapshot` work with the same tick counter and game clock on a server and in process, so a scripted session
   (`pause`, `time set`, `spawn`, `step`, `snapshot`) is reproducible with a fixed seed.
4. The harness may drive the console from a file: `pz-server --console-script FILE` runs the lines in order and writes the
   replies to the output; the session ends at the end of the file unless it contains no `quit` and `--keep` is given.

## 5. Profiler output

One schema for the server tick, the client frame and benchmark runs. Switched on by the `profile` console commands, a
command-line flag (`--profile PATH`) or a benchmark scenario. Off costs one branch per phase.

### 5.1 Files

| File | Content |
|---|---|
| `<run>.profile.jsonl` | The timeline: header, tick and frame lines, summary |
| `<run>.trace.json` | The same spans in the Chrome trace event format (5.4); opens in `chrome://tracing` and Perfetto |

### 5.2 Timeline lines

Times are integer nanoseconds from the profile start on a monotonic clock (`start_ns`) or durations (`dur_ns`).

**header**

```json
{"format":"pzr-profile/1","kind":"header","producer":"pzr","build":"0.1.0","scenario":"idle_walk","load":"quiet","level":"phase","tick_hz":10,"phases":["input","world","climate","zombies","vehicles","lua","replicate"],"threads":8,"machine":"cpu=16c os=linux","started_ms":1730646000000,"span_overhead_ns":42}
```

`phases` is the tick's phase list in running order, as `pz-sim` registers it (this page does not fix the names).
`load` is `quiet` or `loaded` and benchmark reports keep the two apart; `level` is `phase` (default) or `system`.
`span_overhead_ns` is the measured cost of one span, so a reader can discount it.

**tick** (one per simulation tick)

```json
{"kind":"tick","n":1234,"start_ns":123400000000,"dur_ns":2400000,"phases":[{"name":"zombies","start_ns":123400500000,"dur_ns":900000,"workers":4}],"lua":{"events":7,"dur_ns":300000,"ports_ns":120000},"counts":{"zombies":120,"chunks":36,"players":1},"late_ns":0}
```

`phases` lists the phases that ran, in order, each with its span. `workers` is the number of worker threads the phase used
(1 for a sequential phase). `lua.dur_ns` is the time inside Lua callbacks during the tick (inside the phases that call
them, so not additive with `phases`); `ports_ns` is the part spent in Rust ports. `counts` are the sizes that matter for
reading the cost: zombies, loaded chunks, players, and any other count a phase adds. `late_ns` is how far past its
scheduled start the tick began (0 when on time); a tick longer than the tick period shows as lateness of the next.

With `level` `system`, each phase also has `systems`: `[{name, start_ns, dur_ns, calls}]` where `name` is
`domain.rule` (for example `zombies.hearing`), and a parallel system has `spans`: `[{worker, start_ns, dur_ns}]`.

**frame** (client only; one per rendered frame)

```json
{"kind":"frame","n":5678,"start_ns":123401000000,"dur_ns":6900000,"cpu_ns":3100000,"gpu_ns":5200000,"passes":[{"name":"floor","dur_ns":900000}],"draws":1800,"ui_ns":600000,"tick_n":1234}
```

`gpu_ns` is null when the timestamps are not available; `passes` are the render graph's passes in order; `tick_n` is the
tick whose state the frame drew.

**summary** (last line)

```json
{"kind":"summary","ticks":600,"frames":0,"wall_s":60.0,"tick_ns":{"mean":2100000,"p50":2000000,"p95":3100000,"p99":4800000,"max":9000000},"late_ticks":0,"systems":[{"name":"zombies","kind":"phase","total_ns":540000000,"calls":600,"mean_ns":900000,"p95_ns":1400000,"share":0.43}],"lua_share":0.12}
```

`systems` has one row per phase (and per system at `level` `system`), sorted by `total_ns` descending; `share` is of the
total tick time. Percentiles are over ticks (or calls). The benchmark runner reads this line and the header.

### 5.3 Stock-side subset

The oracle cannot time the real game's phases. What it has is the probe mod's samples: the wall clock `ms` at tick
events (`tools/oracle/run.py` measures 10.00 updates a second on an idle server). A converter writes a profile with a
header (`producer:"stock"`, `level:"phase"`, `phases:[]`), one `tick` line per sample interval with `n`, `start_ns` and
`dur_ns` set from `ms`, no `phases`, and a summary; enough to put the stock tick rate and our tick rate in one report.
Per-phase cost of the original is a separate measurement, not part of this format.

### 5.4 Chrome trace export

`<run>.trace.json` is `{"traceEvents": [...], "displayTimeUnit": "ms"}`:

```json
{"traceEvents":[
  {"ph":"M","name":"process_name","pid":1,"args":{"name":"pzr server"}},
  {"ph":"M","name":"thread_name","pid":1,"tid":1,"args":{"name":"tick"}},
  {"ph":"X","name":"tick 1234","cat":"tick","pid":1,"tid":1,"ts":123400000.0,"dur":2400.0,"args":{"n":1234,"zombies":120}},
  {"ph":"X","name":"zombies","cat":"phase","pid":1,"tid":1,"ts":123400500.0,"dur":900.0,"args":{"workers":4}},
  {"ph":"X","name":"zombies.hearing","cat":"system","pid":1,"tid":3,"ts":123400600.0,"dur":300.0,"args":{"worker":2}}
],"displayTimeUnit":"ms"}
```

Rules: `ts` and `dur` are **microseconds** (nanoseconds divided by 1000, 3 decimals); one `X` event per tick (`cat` `tick`),
per phase (`phase`), per system (`system`) and per frame (`frame`) and render pass (`pass`); thread `1` is the tick
thread, `2` the render thread, `3` and up the workers (the `worker` index plus 3), each named by an `M` event; Lua time is
a `lua` category `X` event inside the phase that ran it; `args` carry the counts of the line they come from. Events are
sorted by `ts`. A trace of a long run keeps all phase events and samples system events (every nth tick) to stay under
about 50 MB; the `.profile.jsonl` keeps everything the level asked for.

### 5.5 Use

`pz-server --profile PATH`, `pz-client pzr --timing FILE.jsonl` (`--profile` is the render profile of the client) and the console (`profile on`) write these files. The client's file has the start-up steps in the header (`startup`, `scene_loading`), one `frame` line per loop pass (`drew`: whether a new picture was put together; `passes`: its steps), and a summary with `first_picture_ms`, the idle passes (`idle_ms`), the steps of the drawn ones (`systems`) and the scene thread's canvases (`canvas_builds`, `canvas_checks_ms`). The benchmark
runner starts a scenario with profiling on, reads the summary and appends a row to its report; quiet and loaded runs are
reported separately ([performance](../performance/approach.md), benchmark gate). A regression check compares `tick_ns`
and the per-phase `mean_ns` of two summaries of the same scenario and machine.

## 6. Audio call trace

`pzr-audio-trace/1`: every call a client makes to FMOD (docs/design/audio.md, sections 6 and 9). Parity is the sequence of these commands per
scenario, not the sound. The stock side is written by a shim preloaded into the stock client's JVM (`tools/audio/trace_shim/`, taken with
`python3 tools/audio/trace_stock.py --scenario NAME`); our side is written by the trace writer at the FMOD call layer of `pz-audio` (section 6.4) in
the same lines. The scenario, its marks and the comparison are in `tools/parity/audio_trace/`. Output of stock runs goes to
`.local/golden/audio/<scenario>-<run id>/trace.jsonl`.

### 6.1 Lines

One JSON object per line, field `k` first. Times: `t` is microseconds since the start of the shim, `ms` is Unix milliseconds. Fractions follow the rule of
section 0 (fixed notation, six decimals, trailing zeros removed). Handles are never addresses: each is a label `kind#n` where `n` counts the handles of
that kind in order of appearance (a label is never reused for a later object at the same address); kinds are `studio`, `sys`, `bank`, `desc` (event
description), `inst` (event instance), `bus`, `vca`, `snd`, `ch`, `grp`, `rev`.

| `k` | Fields (in order) | Meaning |
|---|---|---|
| `header` | `format` (`pzr-audio-trace/1`), `producer` (`stock` or `pzr`), `tool`, `tool_version`, `pid`, `start_unix_ms`, `functions_intercepted` | first line |
| `thread` | `th`, `tid`, `name` | first call of a thread; `th` is a counter in order of first call |
| `call` | `n`, `t`, `ms`, `fr`, `th`, `fn`, then `a`, `o`, `name`, `param` or `raw`, then `r`, `us`, `nested` | one call, see below |
| `info` | `t`, `ms`, `what` and fields | facts the shim learned: `output_forced` (`output`, `result`, `fmod_version`, `fmod_build`), `output_override` (`requested`, `used`, written when the client asked for another output type), `output_type` (the type read back after initialisation) |
| `mark` | `name`, `ms`, `gf` | a scenario step, written by the scenario's Lua script, merged in by time (`trace_stock.py`) |
| `end` | `t`, `calls`, `updates`, `errors` | last line; missing when the process was killed |

A `call` line:

- `n` completion order (calls of different threads can finish out of order; the form to compare orders by `fr`, function and arguments, not by `n`);
  `t` and `ms` are the time the call started; `us` its duration; `th` the thread counter.
- `fr` the **audio frame**: the number of Studio updates finished before the call started (the audio tick). `gf` (added by `trace_stock.py` to each
  call after the first sample of the Lua mod) is the game's frame number, interpolated between the mod's `ms`/frame samples (an error of a frame or two).
- `fn` the public C name of the function (`FMOD_Studio_EventInstance_Start`, `FMOD_System_SetOutput`); the C++ Studio methods the client's bridge
  calls are named by the C name of the same function. The vocabulary is `spec/audio/fmod-api-subset.tsv` plus every other name the bridge imports.
- `a` the argument values in order, outputs left out; `o` the values the call wrote (out parameters, out handles, out strings) in order, after the
  call, `null` where the call failed. Value kinds: integers, `true`/`false`, fractions, strings, `[x,y,z]` for a vector, `{"pos":..,"vel":..,"fwd":..,"up":..}` for
  3D attributes, `[data1,data2]` for a parameter id, a handle label, an enum as its name where known (`NOSOUND`, `IMMEDIATE`, `STARTING`; else the
  number), `"ptr"` for an opaque pointer that is not null, `null`. A call with no typed argument list (about 300 of the bridge's 430 imports, none of
  them used by the first scenarios) has `raw`, the first six integer registers, and no `a` or `o`.
- `name` the event path, bus or VCA path, bank file or other string the call is about: the string argument, else the name of the first handle argument. An
  event description learns its path from the client's own path query or, when it creates an instance, from one read-only path query by the shim. `param`
  the parameter name when the call gives a parameter id (ids are learnt from the parameter descriptions the client reads).
- `r` the FMOD result (0 success). `nested` is `true` when the call was made by FMOD library code inside another traced call.

### 6.2 What is left out and what is forced

The shim logs public calls only: calls inside the libraries, callbacks FMOD makes into the client (only their registration is seen) and the client's
other audio paths (anything that does not go through FMOD) are not in the trace. It **forces the no-sound output type** on every start of the core
system and records the type the client asked for (`output_override`), so a stock client under the shim cannot reach a sound device even if the launcher
rules failed; the launcher rules stay.

### 6.3 Canonical form and comparison

`tools/audio/audio_trace.py` is the only reader. The commands of a scenario are the calls that are not queries (`Get`, `Is`, `Has`, `Lookup`), not
catalogue calls (the start-up listing of every bank, event, parameter and VCA), not the update pump, and an idempotent setter (the listener count, the
listener pose) only when its value changes. Within one audio frame the commands are ordered by function, name and arguments, and handle labels are renamed
by first use. Times, thread numbers, durations and results are not compared. Per phase of the scenario (`<name>_start` and `<name>_end` marks) the lists
of (function, name) must be equal; the delay in audio frames from the start of a phase to an event's start must lie within the range of the stock runs,
widened on each side by their spread (at least one frame). Both are checked by `tools/parity/audio_trace/compare.py`.

Validity of a stock run (the run is discarded when one fails): the output type read back is no-sound and no audio stream belongs to the process tree; the
library version is 2.03.09 and every bank load returned success; every mark the scenario names is present; the update rate over the scenario is within 20
percent of 60 per second; no FMOD result other than 74 (event not found), and result 31 on `Set3DAttributes` of `UI/ClickToStart` (the loading click's first 3D
call, spec/audio/ui.md UA9); the game's own Lua raised no error in the run (a broken sound call leaves a silent run).

### 6.4 Our side and the scenarios

Our trace is written by `pz-audio` at the one place its FMOD calls pass through (`FunctionTable::invoke`, `backend/fmod/sys/trace/`): every call of
the table, over the real library with a no-sound output and over the test fake, with the arguments and answers typed as the stock's shim writes them.
It is on only when `PZR_AUDIO_TRACE_FILE` names a file (never by default). The lines are the shapes of 6.1 with these differences: `producer` is
`pzr`; one thread (`th` 1); a Boolean argument is written as 0 or 1 (the stock writes `true`/`false`); the handle labels count from the first
appearance in our own run; the `info` lines `output_forced` and `output_type` carry the output type the run really has (`NOSOUND` real-time, as
`PZR_AUDIO=nosound-realtime` opens, or `NOSOUND_NRT`); `Studio_System_SetParameterByID` carries `param` (the name is learnt from the description
lookup); the calls the stock sends with raw registers are traced only where our code makes them (the start-up commands whose arguments the stock's
trace does not show are left out: `spec/QUESTIONS.md` `audio.ui.boot.001`). A scenario's step is written by the host as a `mark` line in order with the
calls: the engine runner `tests/oracle/ui/engine_runner.lua` calls `PZR_MARK(name, frame)` for every `mark` row of a script, and the scripted input
file has the step `mark` (section 2.2).

The scenarios of the harness (`tools/parity/audio_trace/scenario.toml`; the Lua scripts are `tests/oracle/audio/scenarios/*.lua`):

| Scenario | Context | What it drives | Ours |
|---|---|---|---|
| `ui_menu_click` | menu | idle, a hover over two buttons and off, a click on OPTIONS, an options tab, BACK, ESC | `run_ours.py` |
| `ui_menu_screens` | menu | the credits with its buttons, every options tab, a tick box, a combo list, the sliders, APPLY, ACCEPT, BACK with and without changes, a text box, Play | `run_ours.py` |
| `ui_world_hud` | world | the loading screen and its click, the HUD buttons, inventory, context menu, windows, dialog, the speed buttons, ESC pause and resume, the map | blocked until a world starts |
| `title_lightning` | menu | the title screen for the length of the first lightning marker | `run_ours.py` |

Ours runs a menu scenario by `python3 tools/parity/audio_trace/run_ours.py --scenario NAME`: the example `ui_input_probe --audio --realtime` of
`pz-lua-api` runs the same script on the client role of the Lua host at 60 frames a second by the wall clock, the interface Lua plays on the real
FMOD (output no-sound, real-time, no route to a sound server), and the trace goes to the scenario's `engine_output`.
`python3 tools/parity/audio_trace/compare.py --scenario NAME` then compares it with the stock runs, phase by phase (the commands before the first
mark are the phase `boot`).

