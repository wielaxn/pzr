# Running the client

`pz-client` opens a window and shows the world the vanilla renderer draws, with a free camera. It is the first slice of
roadmap steps 8.1 (platform) and 8.4 (first playable slice), and the start of milestone M1 "Look". There is no player,
no simulation and no sound yet: the picture is the offscreen render of a scene file, put on a window and moved by input.

## Run it

The game install is read as in the offscreen example: `[install] oracle` of `.local/config.toml`, or `--install DIR`. Needs
the system SDL3 library (`libSDL3.so`; `pkg-config --modversion sdl3` finds it) and a Vulkan GPU that can present to the window.

Run the cargo commands in `crates/` (the engine's Cargo workspace; there is no manifest at the repository root).

```
cargo run --release -p pz-client                                 # the default start scene, 1280x720
cargo run --release -p pz-client -- --scene r_zoom --shot r_zoom__z100_wall --size 1600x900
cargo run --release -p pz-client -- --help
```

Build in release for the speed numbers below. A plain `cargo run` builds the dev profile, which now optimises the dependencies and the hot crates (`[profile.dev.package.*]` in `crates/Cargo.toml`), so it is playable too, but a first picture takes a few seconds longer; the client says so on start-up when it was built without optimisation.

| Option | Meaning |
|---|---|
| `--scene NAME_OR_PATH` | scene file: a bare name is a file of `tools/oracle/screen_scenes/`, anything with `/` or `.json` is a path. Default `r_cam` |
| `--shot NAME` | the shot of the scene to start from (the camera starts at the shot's player position and zoom). Default: the first shot |
| `--install DIR` | game install to read |
| `--size WxH` | window size in pixels (default 1280x720). The window can be resized; the picture follows |
| `--software` / `--adapter-name TEXT` | draw on a software Vulkan driver only / on the GPU whose name contains the text |
| `--no-vsync` | do not wait for the display's refresh (the frame rate is held near 60 by sleeping) |
| `--fixed-size` | the window cannot be resized |
| `--frames N` | exit after N presented frames (smoke test) |
| `--capture FILE.png` | write the picture of the last frame (the Nth, or the one before the window closes) |
| `--report FILE.json` | write a JSON report (adapter, frames, camera, zoom, hash of the captured picture, the audio mode and backend) when the run ends |
| `--settings FILE` | read this settings file (`pzr-settings.toml`); there is no default location yet |
| `--set KEY=VALUE` | a setting for this run, repeatable: `audio.mode` (`off`, `nosound`, `fallback`, `live`, `auto`), `audio.fmod_dir`, `audio.master_volume` (0 to 1) |
| `--pan-speed PIXELS` | how fast a held key pans, in screen pixels a second (default 600; the harness sprints at 1200) |
| `--check-exact` | slow test mode: the scene thread compares every picture it answers with the exact picture of its camera, drawn afresh, and the report counts them (`frames_checked`, `frames_inexact`) |
| `--whole-canvases` | draw every canvas whole, never only the part of the held canvas that changed (slower; for measuring the part redraw) |
| `--canvas-memory MODE` | the sizes of the sprite atlas and of the canvases: `auto` (default: from the GPU's texture limit and the video memory free at start; 8192 squared atlas and half a window of margin when it fits, 4096 squared and a quarter window otherwise), `full` or `reduced`; the picture is the same in each (`moving_exact.py --canvas-memory`, `canvas_probe --canvas-memory`) |
| `--timing FILE.jsonl` | write the timing log when the run ends: start-up steps, one line per loop pass with its steps, the canvas builds and checks of the scene thread, and a summary (profiler format of [tool-formats](tool-formats.md) section 5; `--profile` is the render profile here) |
| `--credits` | print the credit lines (FMOD) and exit |

The default scene is `r_cam`, its first shot `r_cam__base`: the camera scene of the default start (the golden seed's spawn area
at x 10690, y 9377, level 0, zoom 1.0, no player drawn, lighting off as in the stock screenshots of that scene).

## Keys and mouse

| Input | Action |
|---|---|
| W A S D, arrow keys | pan the picture up, left, down, right (600 screen pixels per second at any zoom; two keys pan diagonally at the same speed) |
| Left mouse button, drag | the world follows the mouse |
| Mouse wheel away from you, `+` (also keypad) | zoom in one step |
| Mouse wheel toward you, `-` (also keypad) | zoom out one step |
| R or Home | back to the shot's position and zoom |
| Escape, closing the window, SIGTERM | quit (exit status 0) |

The keys are physical keys (the key where W is on a US keyboard is "W" on every layout). The zoom steps are the nine factors of the
stock options (spec `render.projection.zoom.001`, Z1): 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5; a larger factor shows more of
the world. The pan speed is a plain constant of this free camera, not a value of the original (which follows the player).

While the camera moves, the cut-away walls and the field of view follow it, as if the unseen player stood where the camera looks.

## How it fits together

| Piece | Where | Does |
|---|---|---|
| `pz-platform` | `crates/plugins/core/window` | the only crate that knows SDL3: `Platform` (start, event queue, gamepads kept open), `Window`, typed `InputEvent`s (every one has a `LocalPlayerId`, 0 today; keys are physical `Key`s with their scancode; gamepad events carry a `ControllerId`), `TickDriver` (60 updates per second, fixed, whatever the display rate). (The silent audio stand-in moved to `pz-audio` as the `Silent` backend, 2026-11-05.) `WindowSurface` is the window handles a graphics API makes a surface from; it holds the window alive |

The client (`crates/apps/client`, package `pz-client` 0.1.0, binary `pz-client`, options read with `clap`: `--help` is clap's) is a wrapper: the loop below is `pz-render-window` (`crates/plugins/runtime/renderer/window`), the camera and its keys are `pz-camera` (`crates/plugins/runtime/camera`), the sound start-up is `pz-audio`'s, and the app keeps the command line and the game beside the window (ecs.md section 45). It runs the same loop on the window and input plugins (`crates/plugins/core/{window,input}`, ecs.md section 30): `python3 tools/parity.py run client_window` builds and runs it. The lock file holds another package named `pz-client`, so cargo commands name it `-p pz-client@0.1.0`. The scene thread (an app of its own, `SceneStage { Check, Redraw, Larger, Window, Answer }`, that asks the renderer's app, `crates/plugins/runtime/renderer`, the questions of its Check stage), the swapchain (`Display`, a resource), the presentation of pictures (nine systems of the frame app's Last stage: ask the scene thread, take its messages, compose, present), the GPU opening and the sound start-up (the audio plugin's `AudioDevice`) are in the client itself since the second and third runs of step PR (ecs.md section 36). The vanilla view's passes are systems of the renderer's app (`VanillaScenePlugin`, `VanillaComposePlugin`). `moving_exact.py`, `cadence.py` and `profiles_agree.py` drive it.

**Playing.** Without more options the client is the viewer described above. Two more modes put a game beside the window (ecs.md section 45); the walking rule is the actors plugin's `WalkPlugin`, the login is the net plugin's `UdpClient`:

| Option | Meaning |
|---|---|
| `--single-player` | a world of its own in this process: the dedicated server's assembly of plugins (`pz_server::simulation`) in the single-player mode (60 ticks a second), the player's character where the scene's shot looks, W A S D walk it, the camera follows it. The world ticks from the window's frames; the report has `play` (`mode`, `ticks`, `player`) |
| `--save DIR` | single-player: a world save folder to read, and to save back to when the client quits |
| `--lua` | single-player: boot the shipped Lua of the install |
| `--connect IP:PORT` | play on a server (`pz-server`, [running the server](running-the-server.md)): log in with the net plugin's client session, walk the player the server holds, the camera follows it; the report's `play` has the login phase and the chunks received |
| `--user NAME`, `--password TEXT` | the account for `--connect` (defaults `pzr-player` and `pzr`) |

The picture is still the world of the install drawn from its files: the player, the other players, the zombies and the chunks a server sent are not drawn yet, and the player walks through walls at a stand-in speed (deviation D048). The sound of a single-player world is not routed to the client's sound device.

The loop: read the events (an idle window sleeps in the event wait, one update long, and does nothing else), run the updates that are due
(`TickDriver`; 60 per second), tell the scene thread the camera when it changed, take the canvases it has drawn, put the window's part of the
newest canvas through the final pass into the picture texture when the camera, the canvas or the window size changed, blit the picture texture to
the swapchain and present it (only when something changed or the window was uncovered). The scene thread builds, for the newest camera it
was given, the list of sprites an exact picture would hold and compares it with the list of its canvas (a world picture of a rectangle
half a window larger on every side); when they are the same the canvas is still exact and the main thread keeps scrolling it, when not it
draws a new canvas centred on the camera. The picture on the screen is therefore never older than one build of the scene thread, and
it is exact (the offscreen picture of the same camera, pixel for pixel) as soon as the camera stops; a run that writes `--capture` or
`--report`, and the smoke test, wait for that. Design and numbers: [client-frame](../performance/client-frame.md).
`--renderer vanilla` is the default; `--renderer enhanced` needs a build with `--features enhanced` and says that the view is not built yet.
The client names no renderer outside the one place that chooses it (`docs/plans/agent-queue.md`, "Client must not name a renderer").

Measured 2026-11-05, after the scene thread and the scrolled canvas (release, RTX 5080, private Xvfb at 1920x1080, scene `r_ero_c` (a
built-up area with cut-away walls), a script of 1.5 s of `d`, 1 s of `w`, wheel steps and 5 s idle; load average 11 to 13 on 32 cores,
three runs; before in brackets, same scene and size, load average 14 to 22):

| What | After | Before |
|---|---|---|
| window on the screen | 0.1 s | after the world and packs (1.5 s) |
| first picture, from the start of the process | 1.10 to 1.13 s (world 0.65 s and sprite packs 0.16 s load side by side on the scene thread, the first canvas follows 0.45 s later) | 2.4 s (start-up 1.5 s, first picture 0.86 s) |
| idle window | no thread above 1 %, a pass costs 0.03 ms (95th percentile 0.011 ms), nothing drawn or presented | one thread at 100 %, a picture presented every pass |
| a new picture of a moving camera (copy of the canvas, final pass) | CPU 0.14 to 0.26 ms (95th percentile 0.21 ms; worst 1.4 to 3.9 ms), GPU 0.38 ms | 49 ms of CPU (cut-away 9, squares 6, sprites 24 on average and 70 at the 95th percentile, atlas 6, record 3) and 0.75 ms of GPU |
| a canvas, on the scene thread (not on the main thread) | 67 to 71 ms on average (95th percentile 89 to 97 ms): plan 15, squares 10, atlas 10, record 14; the check of an unchanged canvas 16 ms | (the same work was done for every picture) |
| present | 25 ms on the hidden display (the X server copies the picture; a real display does not pay it) | 27 ms |

Debug build (`cargo run -p pz-client`, same scene and size, load average 16 to 19): the first picture 1.9 s and a picture of a
moving camera 1.4 ms on average, with the canvases taking 350 ms on the scene thread (before, with no optimisation at all: window
after 5 s, first picture about 15 s, 0.25 to 0.8 s per picture, that is 2 frames a second, which is what the owner saw). The dev profile
optimises the dependencies (level 3) and the crates the picture needs (level 1; `pz-core`, `pz-items`, `pz-climate` and `pz-light`
halve the world load, 2.0 s without them against 0.96 s with them). Rebuilding the workspace crates from clean costs 12.4 s
instead of 5.4 s (39 s of CPU against 11.5 s), and the dependencies at level 3 are paid once. The debug and the release
client present the same picture (`tools/parity/client_window/profiles_agree.py`, scenes `r_cam` and `r_ero_c`, hashes equal).

What a moving camera shows (changed 2026-11-05, later): only pictures that are exact. The window shows the picture of a camera once the scene thread has
answered for that camera (the canvas still holds exactly the sprites an exact picture would, or a new canvas was drawn), so no presented frame has a
stale cut-away; what a moving camera pays for it is the cadence, not exactness. 1920x1080, `r_ero_c`, 600 px/s: a picture every 27 to 30 ms
(median; 90 to 110 ms at the 90th percentile, when the cut of the walls near the camera changed and a whole canvas, 70 ms, had to be drawn). The
final pass takes 0.01 ms of GPU time (timestamp queries; `--timing` step `gpu final pass`) and the copy, final pass and blit together 0.3 to 0.6 ms
until the GPU is idle again. The test `tools/parity/client_window/moving_exact.py` (`--check-exact`, walking at 600 and sprinting at 1200 pixels a second, at 1280x720 and
1920x1080 in `r_ero_c`): 221 pictures compared with the exact picture of their camera, 0 with any differing pixel. The probe
`cargo run --release -p pz-client --example canvas_probe -- --scene r_ero_c` does the same along a camera path: 0 differing pixels in 40 steps.
The window is titled "pzr: loading the world" and shows a plain dark picture until the first picture is ready.

Measured 2026-11-05, fifth pass (partition, atlas and part redraw; release, private Xvfb, `r_ero_c`, load average 15 to 17, `cadence.py`): the scene thread answers a new camera in a median of 1.7 ms at
1280x720 and 2.4 ms at 1920x1080 (before: 8 to 12 ms, and 13 to 18 ms for the check alone); the check of the held canvas against the exact picture is 1.0 ms (95th percentile 1.4 ms) at
1920x1080 and 0.8 ms (1.2) at 1280x720 in the CPU-only bench (`check_bench --warm`), where it was 15.4 and 10.2 ms. Cameras that need a canvas changed (one in four) redraw only the changed
rectangle, a few dozen to a few hundred sprites instead of 5,600. On the hidden display the intervals between pictures are bound by the 60 Hz hold (16.6 ms) and, at 1080p, by the X server's copy at each present
(26 ms), and the answers of the cameras that need a canvas wait for that present (27 ms at the 90th percentile); see [client-frame](../performance/client-frame.md), "The partition, built". The default
profile (`faithful-cosmetic`) needs a canvas for half of the cameras (a window-dependent late pass of furniture, same page) and answers in 7.8 to 9.7 ms (720p) and 30 ms (1080p) on Xvfb.

The stock client for comparison (recorded run `.local/rates/client-20261104T033757Z-3c7bbf`, load average 19, 1280x720, solo world at the default start, frame cap
and vertical sync off through the options object): 1,859 and 1,921 frames a second, 0.52 to 0.54 ms a frame with 95th percentile 1 ms, idle at the spawn, lighting on; the same run
capped by the game's own frame limit shows 60. A moving camera and lighting off were not run (the stock client oracle takes the client lock and a JVM of several GB, which
this session could not spare). Our copy-and-final-pass step is at that level (0.14 to 0.26 ms of CPU, 0.3 to 0.6 ms until idle); our cadence for new exact pictures is not.

Measured 2026-11-05 before the change (same machine, release): a pan frame about 23 ms (77 ms before the render seam work of the same
day: 55 ms of cut-away map, 5 ms squares, new sprites, atlas); the first picture of a run, with the sprite packs loading, about 0.7 s.
Measured 2026-11-04 (release, RTX 5080): building and drawing one new picture took about 0.13 to 0.23 s on average.

## Test it

```
python3 tools/parity.py run client_window      # window smoke test on a private hidden display (needs Xvfb, xdotool, a GPU)
cargo test --manifest-path crates/Cargo.toml -p pz-client   # the client: options, walking, and the smoke tests on a private Xvfb (viewer, single-player, a login to a server)
python3 tools/parity/client_window/moving_exact.py      # every picture of a panning camera equals the exact one (--check-exact)
python3 tools/parity/client_window/cadence.py           # how fast new exact pictures come while a key is held (--render-profile faithful-cosmetic for the default look)
cargo run --release -p pz-client --example check_bench -- --size 1920x1080 --warm --phases   # CPU only: the check and the canvas steps per camera step
cargo run --release -p pz-client --example partition_probe -- --paths 30 --steps 40          # kept squares, lists and sight against made from scratch, random camera paths
cargo run --release -p pz-client --example canvas_probe -- --scene r_ero_c --steps 120       # scrolled and part-redrawn canvases against the exact picture, pixel for pixel
cargo run --release -p pz-client --example canvas_probe -- --pairs 2500 --profile faithful-cosmetic   # the window's part of a canvas of any size and place equals the exact picture (--canvas-memory full|reduced)
cargo run --release -p pz-client --example partition_probe          # kept parts and sprite lists of any window equal the picture made from scratch, window pairs included
```

`tools/parity/client_window/` ([README](../../tools/parity/client_window/README.md)) starts `pz-client` on a private Xvfb with the
real GPU, sends real X input, and requires the presented picture to equal the offscreen picture of the same view pixel for pixel,
at zoom 1.0 and after panning, dragging, zooming and resizing, and a clean exit on Escape and on SIGTERM.

## Open choices

Recommendations only; nothing here is built.

- **Window scale (recommendation of the assistant, 2026-11-05; the owner can reverse it).** `--window-scale` takes whole numbers by default, because nearest-neighbour scaling at a fractional factor gives uneven pixel widths. A fractional value gets a clear message that says so and names the opt-in, a `--window-scale-fractional`-style flag, which allows it. Not implemented.
- **Atlas memory (recommendation of the assistant, 2026-11-05).** The persistent atlas is 8192 by 8192 (335 MB of video memory with its depth pictures; [client frame](../performance/client-frame.md)). Choose the atlas size from the adapter's limits and the free video memory, with a smaller canvas margin as the fallback. Queued as a small render task in [agent queue](../plans/agent-queue.md), "Decisions made by the assistant under the owner's delegation (2026-11-05)". Not implemented.

## Silence and scratch

**The client makes no sound unless the settings say so.** The built-in `audio.mode` is `off`: the silent backend, no FMOD library opened, nothing
sent to any device. `nosound` starts the user's installed FMOD with no output device (banks loaded, nothing audible); `live` and `auto` open the
sound device and are reached only by writing them in the settings file (`[audio] mode = "live"`) or with `--set audio.mode=live`. The environment variable
`PZR_AUDIO` overrides both, and **every tool, harness and agent run exports `PZR_AUDIO=nosound`** (or `off`): `tools/audio/silence.py` refuses a client
start without it and `cargo xtask check-silence` fails when a launcher under `tools/` starts the client without naming it. `SDL_AUDIODRIVER=dummy` and a
private runtime folder with no sound socket are kept as a second layer (docs/parity/oracle.md, "Audio must be silenced"). The owner's speakers must stay
silent. While the window has no focus the sound is paused; on exit the audio side is stopped on a helper thread and given 5 seconds, so a stuck FMOD call
cannot keep the client from quitting. The client writes nothing outside the files named with `--capture` and `--report`; it does not touch `~/Zomboid`.

## Portability

Baseline crates know no platform: only `pz-platform` names SDL3 (and the raw window handle traits), the rest of the client sees
plain events, a window size, and a tick plan. A port to another platform replaces `pz-platform` (docs/plans/platforms.md). The
window's size and the mouse positions are in the window library's pixels and points; on a high-density display they differ, and
the picture is built at the pixel size, so dragging is a little off there until the points-to-pixels scale is added.
