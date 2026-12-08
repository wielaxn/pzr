# Harness client_window

Exact-tier smoke test of the window client (roadmap steps 8.1 and 8.4, milestone M1 "Look"). It proves that what the
window shows is what the renderer made, and that the input layer reaches the camera.

```
engine:  python3 tools/parity/client_window/run_client.py [--out DIR] [--adapter-name TEXT] [--install DIR] [--cases a,b]
compare: python3 tools/parity/client_window/compare.py [--manifest FILE] [--allow-software]
check:   python3 tools/parity/client_window/compare.py --self-test
runner:  python3 tools/parity.py run client_window
```

## What it does

`run_client.py` builds `pz-client` and the offscreen example (release), starts a **private Xvfb** (nothing appears on any
desktop), and runs `pz-client` on it with the real GPU. Input is real X input sent with `xdotool` (XTEST), so the whole
path from the window library to the camera runs. The client writes the picture it presented (`--capture`, read back from
the swapchain after the blit) and a report. The script then renders the same view with `vanilla_offscreen`.

| Case | What happens | What compare.py requires |
|---|---|---|
| `start` | the default scene (`r_cam`, first shot: the golden seed's spawn area), zoom 1.0, five frames, no input | the presented picture equals the offscreen picture of the shot, pixel for pixel; camera and zoom are the shot's |
| `keys` | `d` held 0.8 s, `w` 0.4 s, Down 0.3 s, wheel in, in, out, then Escape | camera moved by more than a tile, zoom is 0.75, exit status 0, and the presented picture equals the offscreen picture of the camera and zoom the client reports |
| `drag` | left button held while the mouse moves by (+100, +60) pixels, then Escape | the camera moved by exactly the inverse-projected drag (world follows the mouse), and the picture equals the offscreen one |
| `resize` | the window is made 960 by 540 | the swapchain is 960 by 540 and the picture equals the offscreen picture at that size |
| `term` | SIGTERM | exit status 0 (the library turns the signal into a quit event; clean shutdown) |
| `idle` | nothing touched for 3 s | the window keeps presenting (the default since 2026-11-07): at least 30 and at most 500 pictures a second |
| `zoom_filter` | walking pictures at zoom 0.75 and 1.5 with the player's default profile and with the stock zoom filter | the default changes at most 2 percent more per step than the stock filter (nearest neighbour at a ratio that is not whole crawls; `shimmer.py --all-levels` prints every level) |
| `idle_rest` | the same with `--idle-rest` | at most 10 pictures presented and an idle pass at most 0.5 ms (95th percentile): the limit that bound every case before now binds this one |

Escape is held for 0.15 s: by default a pass of the loop takes 25 ms or more on the hidden display and a tap shorter than a pass can fall between two passes and be lost.

Every case also requires: a hardware adapter (a software one fails unless `--allow-software`), a plain 8-bit surface format
(`Rgba8Unorm` or `Bgra8Unorm`, so the swapchain applies no colour conversion), and video driver `x11`.

"Pixel for pixel" is the rule of the final pass: the window copies the renderer's picture with no filtering. At zoom 1.0
and at the other zooms the picture is the same bytes the offscreen path writes; a difference is a bug of the presentation
path (format, swizzle, row padding, size), not a rendering tolerance.

## Speed limits

Every case also keeps the client's timing log (`--timing`, `timing.jsonl` next to `report.json`), and `compare.py` holds the run to
limits set on 2026-11-05 from three measurements at a load average of 11 to 22, with margin; they only get tighter:

| Limit | Value | Measured |
|---|---|---|
| time from the start of the process to the first picture (case `start`) | 4000 ms | 1100 to 1450 ms |
| a pass with nothing to draw, 95th percentile (case `idle_rest` only; the other cases present on every pass) | 0.5 ms | 0.011 ms |
| putting a new picture of a moving camera together (step `compose`, cases `keys` and `drag`), 95th percentile | 3 ms | 0.2 ms |

`cadence.py` (not in the runner) holds `d` then `s` and prints, per window size and pan speed, the interval between new exact pictures, the time the scene thread took to answer a camera (median, 90th and 95th percentile), and how many cameras needed a canvas; `--render-profile faithful-cosmetic` measures the player's default look, `--client-args=--whole-canvases` the client without the part redraw. `moving_exact.py` (not in the runner) pans a built-up scene at walking and sprinting speed at two window sizes with `--check-exact` and fails when any picture the scene thread answered differs in one pixel from the exact picture of its camera. `profiles_agree.py` (not in the runner) checks that the debug and the release build present the same picture, and
`cargo run --release -p pz-render-vanilla --example canvas_probe` that a picture shown from a scrolled canvas equals the exact one (and, with `--zoom-exact 1`, how far a held canvas shown at the zooms of a step is from the exact pictures of those zooms: report only).

`jitter.py` (not in the runner) holds `d` in `pzr play` and `pzr connect` (a `pz-server` of its own on a free port) and reads the client's `--frame-trace`: the pass intervals, the camera's step per pass and per 60 Hz refresh, and the speed the camera shows; `--check` gates `connect` on a speed within a tenth of 2.168 squares a second (the walking speed of the shod player) and a spread of at most a tenth. Options: `--modes`, `--seconds`, `--size`, `--keys` (X key names held together, e.g. `a,Shift_L`), `--steady-speed` (the speed the held keys make after the start-up curve, for `--check`), `--profile` (the render profile, `faithful` by default; `faithful-cosmetic` is the player's default and draws the 3D body), `--client-args` (more client options, e.g. `--idle-rest`), `--binary` (a client binary to compare two builds), `--grid-hz` (read the screen as a display of that refresh rate, 60 by default), `--keep DIR` (copy the traces and logs), `--from-trace FILE` (analyse a trace, no run) and `--json FILE`. The frame trace also has `picture_source` (moved or answered), `picture_age_passes` (0: the camera of the pass), `canvas_age_passes`, `acquire` (the swapchain's answer) and `acquire_ms`, `blit_ms`, `present_ms`; the timing log's summary has `answer_parts_ms` (the scene answer's laps); `jitter.py --paced --check` gates them. `shimmer.py` measures the change from step to step of a walking camera at a zoom (offscreen renderer, or the client's own pictures with `--client BINARY`). `zoom_spikes.py` prints the pass intervals of a still and a moving camera, and the scene thread's answer and canvas times, at every zoom level.

## Silence and scratch

The client's sound backend is chosen by `PZR_AUDIO` (silent here). The script also gives it the
dummy audio driver, an empty private runtime folder and an unreachable `PULSE_SERVER`, so no stream can reach a sound
server, and a scratch `HOME`; it never touches `~/Zomboid`. Everything lives in a temporary folder that is removed.

## Adapter

By default the client takes the best hardware adapter that can present to the window (`--adapter-name` pins one by part of
its name, from `PZR_CLIENT_ADAPTER` here). A machine with no GPU that can present to Xvfb fails the hardware check; a
64-bit software Vulkan driver (lavapipe) is used with `run_client.py --software` and `compare.py --allow-software` (the switch
goes to the client and to the offscreen reference, so both draw on the same kind of adapter). None is installed on the development
machine, so this path is untested.

## Output

`.local/engine/new/client_window/manifest.json`, and per case a folder with `presented.png`, `report.json`, `client.log`,
`offscreen/` and `offscreen.log`. The manifest says `blocked` when Xvfb, xdotool or `.local/config.toml` is missing
(compare.py then exits 3, BLOCKED in the runner).

Measured 2026-11-04 on the development machine (RTX 5080, Xvfb 1280x720, proprietary driver, Vulkan, `Bgra8Unorm`,
`Fifo`): 5 of 5 cases pass; a whole run takes about 30 s with the release build ready.

## The tree fade in the live client (2026-11-08)

`tree_fade.py [--scene r_roof_z1] [--check] [--set KEY=VALUE ...]` (`--set extra-tree-dither-fade=true` shows the dissolving ramp against the same settled picture) starts the client on the hidden display at a scene with trees near the player, with `--frames N` for N from 3 to 120,
and prints the share of pixels that differ from the settled offscreen picture. The scene thread gives the renderer the frame number and the 30-frame multiplier of
each drawn frame (`FrameMaker::set_tree_clock`; `m` is 30 times the seconds since the previous drawn frame, at most 0.1 s) and draws the same camera again every 16
ms while a tree is still fading. Measured on `r_roof_z1` (a tree object drawn for the first time has crown value 0 and fades in): 3.9, 11.9, 17.0, 16.7, 9.8 and 0.0
percent at 3, 10, 20, 30, 45 and 60 frames, 0.0 at 120; with `--check-exact` 11 frames are checked and 0 inexact. Cost of a fading frame on the scene thread
(timing log of that run): 29 canvas answers, p50 7.6 ms, p90 9.7 ms, 95th 14.2 ms, of which "redraw and submit" 2.6 ms p50; nothing is drawn while nothing fades.
`--check` fails unless the picture changes while the trees fade in (over 1 percent), the share only falls after its peak and the last frame count is the settled picture.

## open_ground.py and wiggle.py

Two live-client checks of the simulated place of the player (`pzr play` on the private hidden display, silent, scratch home; a client of the owner is never touched). Neither is part of the harness run.

`open_ground.py [--seconds 20] [--every 150] [--keys a,d] [--gait Shift_L] [--profile faithful-cosmetic] [--json FILE] [--dump FILE]` runs about on open ground, holding the gait key (`Shift_L` run, `Alt_L` sprint, `none`) and alternating the two keys every `--every` milliseconds (one key given is held), then reads the client's position log (`--position-log`, one line per update) and frame trace (one line per pass). It reports the stretches of updates with keys held in which the place did not move (with the blocker the collision named and the square's state) and the stretches in which the picture's place did not change although the simulated one did. A stall in the first is a hold of the player (collision or loading); a stall in the second only is the renderer's. `--dump` copies the position log.

`wiggle.py [--check] [--profile faithful-cosmetic] [--json FILE]` taps and holds key pairs against the wall 4.5 squares north of the scene's start (walking, running and sprinting, and a slide along it with nudges in), reads the frame trace and reports the least distance of the followed place from the wall's line and whether it was ever beyond it. `--check` exits 1 when the player was ever beyond the line. `--profile` picks the settings profile: `faithful` has no wall clearance (Q302), the default and `clean` have a wall clearance of 0.3.

## aim_pan.py

The aim pan of the live client against the stock's model: right button held at pointers inside and outside the dead zone at zoom 0.5, 1 and 2 and 60 and 144 passes a second, with and without a held walk key; prints the live pan against the model (worst, mean), the approach and return rates over their models, the offsets asked of the picture against the published ones, and how far the picture on the screen is behind the camera. Options: `--zooms` (default `0.5,1,2`), `--rates` (passes a second, default `60,144`), `--walk` (also hold the walk key `d` together with the right button), `--stock`, `--check` (exit 1 when a bound is exceeded: worst pan difference 5 percent, mean 0.2 percent, rate error 5 percent, offsets within 1 unit, picture behind the camera by at most 80 ms), `--json FILE` and `--keep DIR` (copy each run's frame trace and logs). `--stock` prints the same numbers for the stock runs of `camsuite3`. Not part of the harness run (about 10 minutes); run it after a change to the camera. See the roadmap entry of 2026-11-08 for the numbers.


## crouch_frames.py (2026-11-11)

`crouch_frames.py --hz 165 [--cases crouch_down,...,zoom_walk,walk_start,zoom_keys_stand,zoom_wheel_probe] --out DIR [--binary PATH] [--timing]` plays a timed schedule of real key and wheel events (xdotool) against `pz-client -nosound pzr play` on a paced display and keeps `trace.jsonl`, `position.jsonl` and `events.json` per case (every action is preceded by a pointer move to a place of its own, so the trace's clock and the script's align). With `--variant NAME=PATH` (repeatable) it runs every case with several builds under one hold of the lock, and `--lock-wait N` sets how long it waits for the lock. With `--timing` it also keeps `timing.jsonl` (the scene thread's laps of every answer). The trace has, per pass, the zoom asked, the request asked, the request the picture on the screen answers and the number of its canvas. It never builds; it takes the client lock. `tools/parity/player_motion/frames_report.py` reads the folder next to the stock's per-frame rows and, for the zoom cases, prints per zoom step the pattern of new and repeated pictures (`X` and `.`), the share of new pictures in the first 8 passes and in the rest, and the ages of the new pictures. Used for the crouch, walk-start and zoom report of 2026-11-11 (`docs/parity/oracle.md`, "Per-frame capture").

## `wear_drawn.py` (2026-11-15, task WEAR-LIVE)

The live game behind the menu's Play on a private display: the played character puts a jacket on and takes its trousers off through the shipped wear and take-off actions (driver `tests/oracle/ui/wear_game_driver.lua`, commands `wear TYPE` and `takeoff LOCATION`), and the window's own pictures must show it. Checks: `still` (two pictures of the still body differ in at most 200 pixels of the body box by more than 20 grey levels), `jacket` and `trousers` (the box changes in at least 400 pixels and the worn list says so), `outside` (the world outside the box is the same). Last run: still 47, jacket 934, trousers 808, outside 75 and 40 pixels. `python3 tools/parity/client_window/wear_drawn.py [--out DIR]` (client lock, `-nosound`, private Xvfb).

## sandbox_screen.py (2026-11-15)

`python3 tools/parity/client_window/sandbox_screen.py [--out DIR] [--profile release|dev]`: the client on a private Xvfb is taken to the sandbox screen of the Custom Sandbox choice (driver `tests/oracle/ui/sandbox_screen_driver.lua`, the new-game screens' own calls) and the pictures of pages 1 and 2 are taken (`sandbox_page1.png`, `sandbox_page2.png`). The stock's pictures of the same names come from `python3 tools/oracle/ui_oracle.py --accept-tos --script tests/oracle/ui/probes/SB_sandbox_screen.lua` (shots in `.local/ui/<label>-<run id>/shots/`); on 2026-11-15 page 1 has no pixel off by more than 32 and page 2 has 130 (one row of the version line). Checked by eye and by a pixel difference; not in the runner.


## right_click_menus.py (regression gate of 2026-11-16)

`python3 tools/parity/client_window/right_click_menus.py [--debug] [--no-lock] [--out DIR]`: the real window, real X right clicks on the door, the first inventory row and open ground, fresh, with the health panel open (each tab, its body), and after it closed; checks the driver's entries, the picture difference (the menu is drawn) and the client log's Lua errors. Driver `tests/oracle/ui/right_click_driver.lua`. `--debug` runs the client with `-debug` (red until the health panel's Lua errors are gone). The headless twin is `crates/apps/client/tests/world_menu.rs`.

## The pointer at every zoom and the wheel over the interface (2026-11-17)

`pick_zoom_window.py` (not in the runner) walks the zoom of the played game over every level of the list with the real wheel (`--keys`: the zoom keys), computes from the game's zoom and the character's place alone where a container, a door, a window and a floor item are drawn (camera.md F1, projection W1) and checks that the real click picks that object (the door by the door picker, the floor item by the `Grab` entry of a right click and its radius of 48 pixels over the zoom). `wheel_over_panes.py` turns the wheel over the character window, the HUD sidebar, the inventory and container panes, a context menu, the Escape menu and the bare view and checks that only the bare view changes the zoom (`--stock`: the switch `extra-no-wheel-zoom-over-interface` off, the stock's own results). Both use the driver `tests/oracle/ui/pick_zoom_driver.lua`; results in `.local/engine/new/pick_zoom_window/` and `wheel_over_panes/`.


## zombie_live.py (2026-11-17, task ZOMBIE-TESTBED-LIVE)

`python3 tools/parity/client_window/zombie_live.py [--out DIR] [--levels 100,75,50] [--cost none|one] [--no-debug]`: the live game of the menu's Play started with `-nosound -debug` on a private Xvfb (client lock), the zombie command file `PZR_GAME_ZOMBIE_FILE` (`place DX DY ...`, `hit WHICH [damage=D] [down]`, `clear`; `crates/apps/client/src/play/zombie_commands.rs`). Per zoom level it takes the window's pictures of the empty scene, the idle zombie, the staggering zombie (a quarter second after a hit) and the lying one (after a killing hit), then clears the zombies; checks that each picture differs from the one it should differ from round the zombie and that the cleared scene equals the empty one outside the player's box. `--cost none|one` takes no pictures and prints the mean compose time over the pictures composed while the player walks back and forth (the cost of a zombie in a frame). `--no-debug` checks that the file changes nothing without `-debug`. Pictures in `.local/renders/zombie_live/`. The headless twin is `crates/apps/client/tests/zombie_live.rs`.

## window_checks.py (2026-11-17, harness author; the window checks the implementers could not run)

`python3 tools/parity/client_window/window_checks.py MODE [--out DIR] [--window WxH] [--scene TX,TY,AX,AY] [--stand X,Y] [--counts 5,20,50] [--no-lock]`, MODE `fog`, `pane`, `key`, `ui`, `ui2`, `equip` or `crowd` (module docstring: what each does). One client on a private Xvfb with `-nosound` (`-debug` for `crowd`, `ui`, `ui2`), a scratch cache folder, the driver `tests/oracle/ui/window_checks_driver.lua` (a command file; `exec LUA` runs one line of Lua and notes the result) and real X input; pictures `shots/*.png`, `result.json`, the driver's log `window_checks.log` in `.local/ui/ours_today/MODE`. It waits for `.local/client.lock` (up to an hour) unless `--no-lock`; hold the lock once for a batch with `flock .local/client.lock sh -c '...'` and `--no-lock` inside. `loot_highlight_window.py --window 2560x1440` and `measure.py --world-box L,T,R,B` do the large window.

- `crowd`: the frame time is the wall-clock gap of the Lua host's `OnPostUIDraw` (one per frame drawn) and of `OnTickEvenPaused` (one per update) over each phase (`frames_reset`, `frames_report` of the driver); the menu game has no `--frame-trace` and its `--timing` file holds the totals only. Zombie places come from `zombies` of the driver (the cell's list), so the separation and the player's push are read from the simulation, not from the picture. The player's start is a block of 17 by 17 squares of grass (`ground`), found by the floor sprite because `isOutside` and `getRoom` answer the same everywhere in our engine.
- `population` (2026-11-23, DROP-D350; `--debug` for the second run): a new game with the default zombie count (the only window mode that does not set `option.sandbox.Zombies=6`; `run_client.client_env(display, scratch, population=True)`, every other tool gets the empty field from `client_env` and passes nothing). It lists the cell's zombies (count, states, nearest, stacking), puts the character 8 squares from the nearest one on a free outdoor square (`stand_at`), takes a picture a second of it until it is 3.5 squares away (`pop_NN_DIST_STATE`), then holds the aim input with a bat in both hands and presses the attack with the pointer on the zombie (`pop_swing_NN_mid` 0.25 s after the press, `pop_swing_NN` 0.8 s after), with `OnWeaponSwing`, `OnWeaponSwingHitPoint`, `OnWeaponHitXp` counted; `kill_it` calls the Lua `Kill` (a stub in ours: nothing happens). `result.json` has `start`, `watch`, `swings`, `attack_events`, `hit_damages`, `frames_start` and `frames_end`; `report.json`'s `draw_seconds` over `pictures_composed` is the mean compose time. The normal game has no god mode (`setGodMod` answers false): the character dies of a lone zombie in about ten seconds, which is what the pictures after that show.
- The driver's `pixel` command takes half the difference of `ISCoordConversion.ToScreen` (our engine answers twice the picture's offsets at zoom 1).
- `equip`: `inventory:clear()` also takes the worn clothes off the character; the pictures after it show the body undressed.

## Options changed in the game keep the zoom (2026-11-22)

`options_zoom_window.py` (not in the runner) plays to the running world, brings the zoom to a level off the default with the real X wheel, opens the Escape menu and its Options screen, changes the control of one option with real X clicks (the frame rate at three rows, the vertical sync, a window dragged smaller first, the zoom list, the zoom switch off and on, the display mode, the resolution, the automatic zoom), presses Apply or Accept, closes the screens, and reads the zoom the game reports, then a wheel notch and the zoom keys. Gated: the frame rate and vertical sync cases keep the zoom and the wheel and the keys still move it; the rest are reported (a changed list or the zoom switch off return the zoom to 1.0 on purpose, the automatic zoom owns the zoom). `--options-ini TEXT` gives the profile's `options.ini` (`\n` for a line end), `--only LABELS` picks cases. Driver commands: `buttons`, `option_at NAME`, `combo_row_at NAME ROW`, `core_state` in `tests/oracle/ui/pick_zoom_driver.lua`. Under the client lock, `-nosound`, private Xvfb.

## The moodle panel (task DANGER-6, 2026-11-23)

- `moodle_live.py [--out DIR] [--window WxH] [--size N] [--no-lock]`: our window client (private Xvfb, `-nosound`, the client lock) in a game with no zombie; the Lua sets the
  character's statistics and part health so that Sick, Panic, Pain and Injured show (and Bleeding when the Lua can), pictures `moodle_*.png`, the levels read back with
  `getMoodles():getMoodleLevel`, the pointer over a slot (the tooltip), then `Kill`: pictures of the Dead moodle and the Lua errors of the client's log (the death event's
  error of the search manager among them). Not run when the lock stayed held: see the queue's "DANGER-6 status".
- The offscreen side needs no window and no lock: `cargo run -p pz-client --release --example moodle_panel_picture -- --out DIR --case NAME=KIND:LEVEL,...` paints the panel for
  given levels, and `python3 tools/parity/moodle_panel_compare.py STOCK.png OURS.png --slots N --pictures STEM,...` compares it with a stock shot slot by slot (the stock
  shots are in `.local/golden/danger_probes/d6b_*`).
