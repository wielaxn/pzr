# Running the client

`pz-client` with no argument starts the game as the stock does: the logo, the terms screen and the main menu of the shipped interface Lua, with the
game states behind it (below, "The solo start from the menu"); the menu plays the interface's sounds. Our own commands stand behind the word `pzr`
(`pz-client pzr`, alone, lists them): `pzr view` is the scene viewer, `pzr play` a game of one's own, `pzr connect` a session on a server. The viewer
is the first slice of roadmap steps 8.1 (platform) and 8.4 (first playable slice), and the start of milestone M1 "Look". There is no player,
no simulation and no sound in the viewer: the picture is the offscreen render of a scene file, put on a window and moved by input.

## Run it

The game install is read as in the offscreen example: the working folder when it holds `projectzomboid.jar` and `media` (the stock's programs start in the install folder), else `[install] oracle` of `.local/config.toml`, or `pzr --install DIR`. Needs
the system SDL3 library (`libSDL3.so`; `pkg-config --modversion sdl3` finds it) and a Vulkan GPU that can present to the window.

Run the cargo commands in `crates/` (the engine's Cargo workspace; there is no manifest at the repository root).

```
cargo run --release -p pz-client                                 # the normal start: the main menu, 1280x720
cargo run --release -p pz-client -- pzr view r_zoom --shot r_zoom__z100_wall --window 1600x900
cargo run --release -p pz-client -- --help                       # the stock's table, then our commands
cargo run --release -p pz-client -- pzr                          # the commands of ours
```

**Two layers on the command line** ([cli](../plans/cli.md), spec `spec/ui/command-line.md`, D243). The words in front of the first bare word `pzr` are the stock's arguments, spelled as the stock spells them: `-cachedir=DIR` (the stock's cache folder), `-nosound` (start without a sound system), `-nosteam` (accepted, there is no Steam), `+connect IP:PORT` and `+password TEXT` (join a server; with no command they start a session), `-debug` and the other stock words of the table (recognised, and a line `not implemented: <word>` says so until they are built). An unknown word is one line `unknown option "<word>"` and the start goes on. A word that is the value of a value word is never the holder's (a server can be named `pzr`). The word `pzr` and everything after it is ours: a command, then its options (`pz-client -nosound pzr view r_zoom --frames 3`). `pzr` alone and `pzr --help` list the commands; `pzr COMMAND --help` lists the options of one command; a mistyped command or option names the nearest. `--help` in front of `pzr` prints the stock's table and then the holder's help.

| Command | What it starts |
|---|---|
| (none) | the stock's start: logo, terms, main menu (the options below that say "window" apply to it) |
| `pzr play [--scene S] [--shot N] ...` | a game of one's own in this process, the player placed where the scene's shot looks |
| `pzr view [SCENE] [--shot N]` | the scene viewer with the free camera |
| `pzr connect IP:PORT [--user N] [--password T]` | a session on a server (temporary, until the menu's join screen works) |
| `pzr script FILE [--then-exit] [--step-to N] ...` | a key script played in a single-player game, no window unless a capture or frame count is asked for |
| `pzr settings list` | print the settings and exit |
| `pzr credits` | print the credit lines and exit |

The options of the table below stand on the top level of the holder and are valid before or after the command (`pzr --window 800x600 view` and `pzr view --window 800x600` are the same). `--set`, `--profile`, `--install`, `--position-log`, `--frame-trace`, `--no-vsync`, `--fps-limit` and `--window` can also be given as the environment variables `PZR_SET` (one pair a line), `PZR_PROFILE`, `PZR_INSTALL`, `PZR_POSITION_LOG`, `PZR_FRAME_TRACE`, `PZR_NO_VSYNC`, `PZR_FPS_LIMIT` and `PZR_WINDOW`; the command line wins. There is no `[client]` table in `.local/config.toml` yet (the machine's config file holds `[install]` and `[paths]` only), so the options have no config-file key.

Build in release for the speed numbers below. A plain `cargo run` builds the dev profile, which now optimises the dependencies and the hot crates (`[profile.dev.package.*]` in `crates/Cargo.toml`), so it is playable too, but a first picture takes a few seconds longer; the client says so on start-up when it was built without optimisation.

| Option | Meaning |
|---|---|
| `view SCENE`, `play --scene NAME_OR_PATH` | scene file: a bare name is a file of `tools/oracle/screen_scenes/`, anything with `/` or `.json` is a path. Default `r_cam` |
| `--shot NAME` (`view`, `play`) | the shot of the scene to start from (the camera starts at the shot's player position and zoom). Default: the first shot |
| `--install DIR` | game install to read (default: the working folder when it holds the game's jar and `media`, else `[install] oracle`) |
| `--window WxH` | window size in pixels (default 1280x720). The window can be resized; the picture follows |
| `--software` / `--adapter-name TEXT` | draw on a software Vulkan driver only / on the GPU whose name contains the text |
| `--no-vsync` | do not wait for the display's refresh (nothing holds the frame rate but `--fps-limit`; see "Frame rate" below) |
| `--fps-limit N` | the most frames a second, 0 for none (default). With vertical sync the display's rate decides when it is lower; without it the loop runs as fast as the scene thread's pictures come |
| `--fixed-size` | the window cannot be resized |
| `--frames N` | exit after N presented frames (smoke test) |
| `--capture FILE.png` | write the picture of the last frame (the Nth, or the one before the window closes) |
| `--report FILE.json` | write a JSON report (adapter, frames, camera, zoom, hash of the captured picture, the audio mode and backend) when the run ends |
| `--settings FILE` | read this settings file (`pzr-settings.toml`); there is no default location yet |
| `--set KEY=VALUE` | a setting for this run, repeatable. Two layers, never the same name in both: the stock game's own options as `option.NAME=VALUE` (`option.toggleToRun=true`; the names of `options.ini`, and `option.server.NAME=...` for the server ini, `option.sandbox.NAME=...` for the sandbox variables; name case does not matter, a name or value the stock refuses stops the program), and the engine's own: a switch by its slug (`extra-3d-character=false`, `fix-zoom-filter=true`, `toggle-to-sneak=false`), a number (`number.extra-wall-clearance-tiles=0.2`), a key binding (`key.crouch=X`, `key.run=Left Shift,Right Shift`), `profile=NAME`, `include=A,B`, `exclude=A`, `audio.mode` (`off`, `nosound`, `fallback`, `live`, `auto`), `audio.fmod_dir`, `audio.master_volume` (0 to 1). Every switch of every plugin is accepted (one registry, `pz-engine-settings`); a name nobody declares stops the program before the window opens, with the list of the real names. A new game from the menu has the zombie count of its sandbox preset (4 by default) or the one the player picks; `--set option.sandbox.Zombies=N` gives the new games `N` in place of it (D1713; 6 is none, an empty field). The Lua host's random seed (world seed, start point, outfit) comes from the clock at each launch; `number.extra-random-seed=N` pins it (D357; `tools/parity/client_window/run_client.py` pins `1` for every window it starts) |
| `--profile NAME` | `faithful-cosmetic` (default), `faithful` or `clean`; shorthand for `--set profile=NAME`. A `--set SLUG=...` beside it still wins for that switch |
| `settings list` | print the settings in two sections and exit; needs no install. First the stock game's options, each file with where it is read from and every option with its value (`(not the default)` marks a change from a file or `option.` pair); then the engine's own: every switch (id, kind, scope, its value under each profile, what it does), every number (starting value, range) and every key action (default keys). It reads `-cachedir=`, `--options` and the `option.` pairs, so it shows what that run would have |
| `-cachedir=DIR` (stock word, in front of `pzr`) | the stock's cache folder (made when it is not there): `options.ini` and `Lua/keysB42.ini` (the key bindings) in it, and `Server/servertest.ini` and `Server/servertest_SandboxVars.lua` for a single-player game. A file that is missing is the stock's defaults. Default: `PZR_CACHE_DIR`, else `cache_dir` of the `[paths]` table of `.local/config.toml` (a relative path is from the repository root), else no folder and all defaults; the real `~/Zomboid` is never read by itself, name a scratch copy |
| `--options FILE` | the client options file to read instead of `options.ini` of `-cachedir=` |
| `--pan-speed PIXELS` | how fast a held key pans the viewer's free camera, in screen pixels a second (default 600; the harness sprints at 1200) |
| `--zoom-levels LIST` / `--no-zoom` / `--auto-zoom` / `--no-aim-pan` | the stock camera's options, see "Keys and mouse" |
| `--check-exact` | slow test mode: the scene thread compares every picture it answers with the exact picture of its camera, drawn afresh, and the report counts them (`frames_checked`, `frames_inexact`) |
| `--whole-canvases` | draw every canvas whole, never only the part of the held canvas that changed (slower; for measuring the part redraw) |
| `--canvas-memory MODE` | the sizes of the sprite atlas and of the canvases: `auto` (default: from the GPU's texture limit and the video memory free at start; 8192 squared atlas and half a window of margin when it fits, 4096 squared and a quarter window otherwise), `full` or `reduced`; the picture is the same in each (`moving_exact.py --canvas-memory`, `canvas_probe --canvas-memory`) |
| `--idle-rest` | let an idle window rest: when the camera, the canvas and the window size are unchanged the loop waits for events and presents nothing (default since 2026-11-07: the window presents on every pass, paced by the display's refresh, so it never looks frozen; D008) |
| `--frame-trace FILE.jsonl` | write the frame trace when the run ends: one line per pass of the loop with the time since the last pass, the updates owed, the camera when the picture was made and after the game had its say, the camera of the picture on the screen, whether a picture was composed and presented, and the game's note (the session's clock for `pzr connect`). `tools/parity/client_window/jitter.py` reads it |
| `--timing FILE.jsonl` | write the timing log when the run ends: start-up steps, one line per loop pass with its steps, the canvas builds and checks of the scene thread, and a summary (profiler format of [tool-formats](tool-formats.md) section 5; `--profile` is the render profile here) |
| `credits` | print the credit lines (FMOD) and exit |

The default scene is `r_cam`, its first shot `r_cam__base`: the camera scene of the default start (the golden seed's spawn area
at x 10690, y 9377, level 0, zoom 1.0, no player drawn, lighting off as in the stock screenshots of that scene).

## Keys and mouse

Two cameras, never together. With **no character played** (the plain viewer) the camera is this client's own free camera (D058); with
`pzr play` or `pzr connect` it is the stock camera of the game, which follows the character (spec `spec/render/camera.md`, crate
`pz-camera`).

| Input | Viewer (free camera) | Played game (stock camera) |
|---|---|---|
| W A S D, arrow keys | pan the picture (600 screen pixels per second at any zoom; two keys pan diagonally) | move the character in the eight directions (W north-west on the screen, W+D north in the world); the camera follows its drawn place (between the last two updates, D050) |
| Left shift | nothing | run while held (refused at endurance level 3); with the stock option `toggleToRun` on, one press keeps it on until the character stops |
| Left alt | nothing | sprint (refused at endurance level 2, with a heavy load, in trees or with a hurt leg; one press keeps it on until the character stops, the stock's `toggleToSprint`; with that option off it is a hold) |
| C | nothing | sneak: each press flips the sneaking flag, which stays through walking and running; the sneaking walk and run are slower (with `toggle-to-sneak` off the character sneaks while the key is held) |
| Left mouse button, drag | the world follows the mouse | nothing |
| Mouse wheel away from you, `=` | zoom in one step | zoom in one level: the target moves, the zoom walks to it at 1.44 levels a second at any frame rate |
| Mouse wheel toward you, `-` | zoom out one step | zoom out one level |
| Left control or the right mouse button (aim input) | nothing | pan toward the mouse once it is near the window's edge (dead zone: the inner two thirds of the shorter half-side); the pan slides back when the input stops (D057) |
| Left mouse button, while the aim input is held (2026-11-21, WPN-7) | nothing | the attack press: a swing with the weapon in the primary hand (the bat, hammer, knife, axe, spear), refused while an attack is under way or the melee delay runs, the queued timed actions are stopped; no target is hit yet (the hit list is task WPN-8) |
| R or Home | back to the shot's position and zoom | nothing |
| Escape, closing the window, SIGTERM | quit (exit status 0) | quit |

**Key semantics and key bindings (2026-11-08, D110; stock options 2026-11-08).** How the run and sprint keys act is the stock game's own client options, read
from `options.ini` (`pz-options`; `pzr settings list` shows their values): `toggleToRun` (off: the run is a hold), `toggleToSprint` (on: one press
keeps the sprint on until the character stops) and `dblTapJogToSprint` (off: with it on, a second press of the run key within 30 updates of the first
starts a sprint that lasts while the run key is held). Without a file they have those defaults; put them in an `options.ini` (`toggleToRun=true`) of the
folder you name with `-cachedir=` (or the file you name with `--options`), or override them for one run with `--set option.toggleToRun=true`. They are
not engine switches and not in the settings file (a name lives in one layer only). The sneak key is different: the stock has no option for it (a press
flips sneaking), so the hold variant is the engine's own switch `toggle-to-sneak` (on is the stock's; off is ours, D110: sneak while the key is held),
set with `--set toggle-to-sneak=false` or in the `[switches]` table of the settings file, the same in every profile. A press is counted between two
updates, so a tap shorter than an update still switches a toggle on (a hold sees only the key's state at the update, as in the stock). The camera's zoom
(`zoom`, `zoomLevels2x`, the first player's `autozoom`) and the aim pan (`panCameraWhileAiming`) are stock options too: they start from `options.ini`, and
`--zoom-levels`, `--no-zoom`, `--auto-zoom` and `--no-aim-pan` still win for the run. The keys have two owners (2026-11-08). The actions the stock binds (`Forward`, `Backward`, `Left`, `Right`,
`Run`, `Sprint`, `Crouch`, `Aim`, `Zoom in`, `Zoom out`, `PanCamera`) take their keys from the stock's own bindings file, `Lua/keysB42.ini` of the cache
folder (`VERSION=2`, one `Name=key:CODE[;altCode:CODE][;shift:true][;ctrl:true][;alt:true]` line per action, the codes are the stock's key numbers; the shipped Lua writes it, the engine
only reads it, once at start-up); without the file, or for an action it does not name, the stock's defaults stand (W A S D, left shift, left alt, C,
left control or the right mouse button for Aim, `=` and `-`). A binding that needs shift, control or alt held works as a chord of the modifier (either side) and the key, for both of its
codes (`engine-settings.md`, "modified key"). Not supported (D112): a key code this input has no key for (a `keys:` note at start-up), the old `keys.ini`, a change made in the Lua options screen while the client runs. For one run the stock's actions are
rebound with `--set key.ACTION=KEY[,KEY]` using the binding's name in lowercase words (`forward`, `backward`, `left`, `right`, `run`, `sprint`,
`crouch`, `aim`, `zoom-in`, `zoom-out`, `pan-camera`); they are refused in the `[keys]` table of the settings file (a binding lives in one place).
The actions the stock has no binding for are ours: the `[keys]` table of the settings file or `key.ACTION=KEY[,KEY]` pairs (`arrow-up`, `arrow-down`,
`arrow-left`, `arrow-right`: the arrow keys that also walk and pan; `reset-view`; `quit`; `pzr settings list` shows them). An action you name takes
exactly the keys you give (an empty list unbinds it), the others keep theirs, and one key may not drive two actions. Key names come from one table (`pz_input::KEY_TABLE`): the stock's own names
(`LCONTROL`, `NUMPAD7`, `PRIOR`, `LWIN`, the names of `spec/ui/input.md`'s key code table), the usual names (`Left Shift`, `Left Alt`, `Left Ctrl`, `C`, `Space`, `Up`, `F5`, `Keypad +`,
`Print Screen`, `Left Mouse Button`, ...) and aliases (`Ctrl`, `Esc`, `Enter`, `KP_7`); case, spaces, underscores and hyphens do not matter. A name that is no key is an error that
lists the usual names. A key the stock has and this client has no input for (`KANJI`, `FUNCTION`, ...) is refused with its reason; in a bindings file it loads as unbound.

```toml
[switches]
toggle-to-sneak = false
extra-3d-character = false

[keys]
reset-view = "X"                         # replaces R and Home (an action of ours; the stock's Run, Crouch ... are in Lua/keysB42.ini)
arrow-up = ["Up", "I"]
```

```ini
# options.ini of the folder given with -cachedir= (the stock's own file; version first, keys in any order on a read)
version=8
toggleToRun=true
```

The keys are physical keys (the key where W is on a US keyboard is "W" on every layout). The stock has no keypad zoom and no pan key bound
(a pan key exists as the action `PanCamera`, unbound). The viewer's zoom steps are the nine factors of the stock options (spec
`render.projection.zoom.001`, Z1): 0.25 to 2.5, instant. The stock camera's zoom list is the ten built-in levels (0.25, 0.5, 0.75, 1.0,
1.25, 1.5, 1.75, 2.0, 2.25, 2.5) unless `--zoom-levels` gives the options text of a profile (`50;75;125;150;175;200`, the list a fresh install
writes: 0.5 to 2.0); a larger factor shows more of the world. A resize of the window returns the zoom to 1.0, and a window made wider than
it was at the start shows the same world area as at the start, magnified (Q281, switch `quirk-camera-wide-window-zoom`). The pan toward
the mouse counts the wall clock in whole milliseconds as the original does (Q280, `quirk-camera-pan-clock`; both are on in `faithful` and
`faithful-cosmetic`, off in `clean`).

**Characters the font lacks (2026-11-12, Q333).** A character above the highest code of the font a text is drawn in (the English fonts stop at 8,527: Japanese, Chinese and Korean letters in an English game, such as the translators' names of the credits screen) is drawn by the stock as `?` and measures nothing. With `fix-fallback-glyph-font` (leaf `faithful.render.cosmetic.fallback-glyph-font`; on in the default profile `faithful-cosmetic` and in `clean`, off in `faithful`, which every parity harness forces) the menu draws it with the install's own Chinese, Japanese, Korean or Thai font at the same size level and on the same baseline; the text still measures as before, so no layout moves, and a character that no font of the install has (the two characters of the Simplified Chinese credits entry) stays `?`. The CJK font files are read the first time a text needs one. The window client's menu reads the switch from the settings; the offscreen example `menu_input_probe` takes `--fallback-glyph-font on`.

Camera options of the stock camera: `--zoom-levels LIST`, `--no-zoom` (the zoom stays 1.0), `--auto-zoom` (zoomed in indoors, out
outdoors, as in the original's option), `--no-aim-pan`. The numbers the camera publishes each frame (offsets, pan, zoom, level, viewport,
picture size, the audio parameter) are the resource `CameraFrame`; the Lua functions that will read them are listed in its module doc.

A played character does not start at its speed: the walk takes about 18 updates, the run about 50 (overshooting by a sixth) and the sprint about 35 to reach it (`pz-player`, spec client-rates G4), it is stopped by walls, closed doors, windows and solid objects about half a tile short and slides along them, and in a game it starts in black shoes (D092; the speeds of the stock are those of a shod player). A player that slides along a wall is kept 0.3 of a square from the wall's line (`extra-wall-clearance`, Q302: on in `faithful-cosmetic` and `clean`, off with `--profile faithful`; `--set extra-wall-clearance=false` turns it off, `number.extra-wall-clearance-tiles=0.2` changes the distance, 0 to 0.5); the stock lets the player come within a hundredth of a square. Connected to a server (2026-11-08) the player is the same one: the client simulates it in a world of its own (the install's map, the player plugin, the animation) and the session reports the simulated place to the server; see "Connected to a server" below (D093). The direction it faces reaches the cut-away walls and the field of view.

While the viewer camera moves, the cut-away walls and the field of view follow it, as if the unseen player stood where the camera looks.
In a played game they follow the character, not the view, while the aim pan is away from the centre (D060 closed 2026-11-08: the view description has the character's own place beside the camera's).

## How it fits together

| Piece | Where | Does |
|---|---|---|
| `pz-platform` | `crates/plugins/core/window` | the only crate that knows SDL3: `Platform` (start, event queue, gamepads kept open), `Window`, typed `InputEvent`s (every one has a `LocalPlayerId`, 0 today; keys are physical `Key`s with their scancode; gamepad events carry a `ControllerId`), `TickDriver` (60 updates per second, fixed, whatever the display rate). (The silent audio stand-in moved to `pz-audio` as the `Silent` backend, 2026-11-05.) `WindowSurface` is the window handles a graphics API makes a surface from; it holds the window alive |

The client (`crates/apps/client`, package `pz-client` 0.1.0, binary `pz-client`, stock words read by `pz-cli`, our commands behind the word `pzr` read with `clap`; `--help` prints both) is a wrapper: the loop below is `pz-render-window` (`crates/plugins/runtime/renderer/window`), the camera and its keys are `pz-camera` (`crates/plugins/runtime/camera`), the sound start-up is `pz-audio`'s, and the app keeps the command line and the game beside the window (ecs.md section 45). It runs the same loop on the window and input plugins (`crates/plugins/core/{window,input}`, ecs.md section 30): `python3 tools/parity.py run client_window` builds and runs it. The lock file holds another package named `pz-client`, so cargo commands name it `-p pz-client@0.1.0`. The scene thread (an app of its own, `SceneStage { Check, Redraw, Larger, Window, Answer }`, that asks the renderer's app, `crates/plugins/runtime/renderer`, the questions of its Check stage), the swapchain (`Display`, a resource), the presentation of pictures (nine systems of the frame app's Last stage: ask the scene thread, take its messages, compose, present), the GPU opening and the sound start-up (the audio plugin's `AudioDevice`) are in the client itself since the second and third runs of step PR (ecs.md section 36). The vanilla view's passes are systems of the renderer's app (`VanillaScenePlugin`, `VanillaComposePlugin`). `moving_exact.py`, `cadence.py` and `profiles_agree.py` drive it.

**Smoothness while walking (fixed 2026-11-07).** In a played game the walk keys also panned the free camera (600 pixels a second, in whole updates, 0 to 2 a pass), on top of the camera being set to the player after the picture was made, so the picture sat 0 to 20 pixels off the player by a different amount every pass: the owner saw a very jittery camera after the login. The camera now ignores the pan keys and the drag once a player has given it a place (`Camera::follow`), and the connected game walks the player by the real length of each pass instead of whole milliseconds (`UdpClient::step_walking`). Measured with `tools/parity/client_window/jitter.py` (release, hidden display, `d` held for 8 s; the camera as a 60 Hz display shows it): before, the picture moved 4.4 pixels a refresh with a spread of 3.4 (`pzr connect`) and 7.3 with 4.0 (`pzr play`) for a walk of 2.4; after, `pzr connect` shows 2.41 with a spread of 1.0 and a speed of 1.60 squares a second (spread 0.06). `pzr play` still moves in whole updates of 60 a second and is not smoothed between them. Where a moving picture is zoomed out it is scaled with the stock filter, not by nearest neighbour (Q113, below).

**Frame rate and smooth motion above 60 Hz (2026-11-08).** The simulation steps at a fixed 60 updates a second (`TickDriver`, at most 5 a frame); that is the game's rule and did not change. What the player watches move is drawn between its last two updates, so a display above 60 Hz shows motion on every refresh: `pz-render-window` `logic/interpolation.rs` holds the two places of a thing (`LastTwoUpdates`) and the blend (`blend_place`), the single-player game gives them with the runner's blend fraction (`PlayedPlace`), the system `follow_played_character` points the camera at the blended place, and the picture is one update behind the game (nothing is extrapolated; D050). The bones of the body are blended between the last two updates' poses by the same fraction (`logic/last_two_poses.rs`, D236), so the limbs move on every refresh too; `--frame-trace` then notes `pose_step=` (how far the drawn bones moved since the pass before) for `tools/parity/player_motion/frames_report.py`. The connected game walks by the real time of each frame and needs no blend; the free camera pans by the real time of each frame (`Camera::pan_held_for`), not in whole updates. The places that held the client to 60 were: `UNPACED_FRAME` (the 60 a second hold of `--no-vsync` and of every pass that presented nothing; gone), `PASS_FLOOR` (a 2 ms floor, now under passes with nothing new only), `TickDriver` (the update rate, kept: logic), the whole-update pan of the free camera (gone) and the whole-update walk of the single-player game (now interpolated). Measured with `jitter.py` (release, hidden display, `d` held 7 s, picture per presented pass, `pzr play`; the hidden display's present takes 10 ms at 1280 by 720, so about 89 passes a second is its limit and 144 is made with a 640 by 360 window and `--fps-limit 144`): at 60 (`--no-vsync --fps-limit 60`) pictures unchanged 1 of 299 before, 2 of 299 after, step 2.42 px with sd 0.24 before, 2.43 with 0.36 after; at the natural 89 (vertical sync, 1280 by 720) 137 of 435 unchanged before (31 %), 4 of 407 after, step sd 1.15 before, 0.38 after; at 144 415 of 714 unchanged before (58 %), 1 of 715 after, sd 1.20 before, 0.05 after (ideal step 1.01 px). `pzr connect`: 0 of 299 unchanged at 60, 22 of 403 at 89 (the scene thread's answer for a camera that needs a canvas took longer than a pass), 6 of 715 at 144.

**Zoom out.** `shimmer.py` renders a camera that walks in steps of 2.4 pixels and measures how much the picture changes from step to step: a picture read by nearest neighbour from a larger one changes more, because each window pixel takes whichever source pixel the camera puts under it. At zoom 2.0 the change was 15.8 (nearest, `faithful-cosmetic`) against 11.0 (the stock filter, `faithful`); at 1.0 both give 17.1; a standing camera gives 0 in both. The client presented 15.9 before and 13.1 after the fix of 2026-11-07 (above zoom 1 the stock filter is used in every profile). `zoom_spikes.py` times a still and a moving camera at every zoom level; numbers in the roadmap log of 2026-11-07.

**Playing.** `pzr view` is the viewer described above. Two more commands put a game beside the window (ecs.md section 45); the movement is the player plugin's `PlayerPlugin` (single-player), the login is the net plugin's `UdpClient`:

| Command or option | Meaning |
|---|---|
| `play` | a world of its own in this process: the dedicated server's assembly of plugins (`pz_server::simulation`) in the single-player mode (60 ticks a second), the player's character where the scene's shot looks, W A S D walk it, the camera follows it. The world ticks from the window's frames; the report has `play` (`mode`, `ticks`, `player`) |
| `play --save DIR` | single-player: a world save folder to read, and to save back to when the client quits |
| `play --lua` | single-player: boot the shipped Lua of the install |
| (none) | the normal start (the stock's own): the window shows the main menu the shipped interface Lua builds, painted by `pz-render-ui`, with the game states behind it (below, "The solo start from the menu"). The client role of the Lua host boots to the main menu (as `ui_boot_main_menu` does) and runs one frame per window frame; the picture behind the interface is the title video (`media/videos/title_screen_background.bik`, played by the install's own `natives/libBink2x64.so` loaded at run time, see "Video" below) and the still title picture when the option `doVideoEffects` is off or the runtime is missing, and since step U4 the mouse and the keys reach the interface: the button under the pointer lights up, a click on OPTIONS opens the options screen (the Lua's own, with the values of the stock options: the file `options.ini` of `-cachedir=` or `--options FILE` and the `option.` pairs of `--set`; the seven tabs draw as the stock's do, the controls show their values and change them, ACCEPT and APPLY write the options file in the stock's format, the key bindings tab reads and writes `Lua/keysB42.ini` of the cache folder, and nothing is written when the client ends) and hides the menu, Escape closes it, a text box takes focus from a click and the typed characters, and a click on a button the Lua wires to an engine call that is not built yet tells the Lua error once on the terminal and does nothing else. The pointer is drawn by the window unless the option `lockCursorToWindow` is on, which draws the engine's own pointer picture (D203). The menu makes the stock's sounds (2026-11-11, `spec/audio/ui.md`): the audio starts as every start of the client does (`audio.mode`, default `auto`: the install's FMOD on the sound device; `-nosound` or `PZR_AUDIO=nosound` runs the same calls with no device, and `PZR_AUDIO=nosound-realtime` keeps real-time pace; `PZR_AUDIO_TRACE_FILE=FILE` writes every FMOD call as a `pzr-audio-trace/1` file), the four volume handles are set from the options, the one music instance starts with the first frame, and the interface Lua's `playUISound` plays a hover, a click or a tab sound as the stock's widgets do, the options screen moves the volume handles as it sets its sliders, and the music's marker callback is kept for the title screen's lightning. `cargo run -p pz-client --example menu_input_probe -- --script FILE.jsonl` runs the menu headless with an input script, `tools/parity/ui_input/window_menu.py` drives the window on a private display (README of `ui_input`). The texts and the fonts are those of the stock option `language` (default English; `--set option.language=FR` or a line of the options file), with `fontSize` and `enableDyslexicFont` (step U3). At the start the options file is read and written back at once in the stock's format (and a first run writes the fresh file); with no cache folder or options file nothing is read or written. A window that is resized gives the interface its new size: the picture is made at the new size and the Lua is told through `OnResolutionChange` (step U5; `tools/parity/ui_options/window_resize.py` resizes a window on a private display). `--window`, `--capture FILE.png`, `--frames N`, `--install DIR` and `-nosound` work as for the viewer. The same picture without a window: `cargo run -p pz-client --release --example ui_draw_probe -- --menu-frames 360 --scripts none --out DIR [--language CN]` writes `DIR/shots/main_menu.png`, and the test `crates/apps/client/tests/menu_picture.rs` (`PZR_MENU_OUT=DIR`) writes the menu at two sizes |
| `play --makeup NAME[,NAME...]` | a test switch (D170): the make-up items of the shipped table `MakeUpDefinitions.makeup` (`LipsRed`, `FullFaceClown1`, `EyesCrow`, `EyeShadowBlue`, ...) put on after the outfit, each at its item's body location, the last of two at one location staying; an unknown name stops the start and lists the names. The picture is drawn into the body texture over the skin and under the meshes (spec MM19 to MM30) |
| `play --hair NAME` / `--female` | test switches (D170): a hair style of the install's list for the body's sex (`Bald` for none), and the woman's body, skin, hair list and outfit entry. `--no-outfit --female --hair Bald --makeup LipsRed --zoom-levels 25` with a key script whose first line has `"facing":[0.7071,0.7071]` shows the face at the stock make-up frames' framing |
| `--position-log FILE.jsonl` | in `play`, `script` or `connect`: write a log of the player's positions as the run goes (below); `--position-log-every N` notes only the first update and then every Nth |
| `--bone-log DIR` | in `play`, `script`, `connect` or a game started from the menu: write the player's bones to `DIR/bones.jsonl` as the run goes, one line for each update (below); `--bone-every N` notes only the first update and then every Nth. Off by default |
| `--flag-log DIR` | in `script`: write the flags of the played character's view (can-see, could-see, seen, over a box of squares) and its look vector for each update after the settle to `DIR/<scenario>.jsonl`, in the shape of the stock's vision probe (`tools/parity/vision_smooth/analyse.py DIR` and `gates.py DIR` read it; below). Off by default |
| `script FILE.jsonl --bone-dump DIR` | write the player's bones at the updates the script's first line names in `shots`, one stock-shaped file `<name>_<update>.json` each (below) |
| `script FILE.jsonl` | a single-player game, no window: play a key script (the player-motion harness's JSON lines: start place, settle, keys held from each update on) one update at a time from its start place, write the `--position-log` and exit. With `--capture` or `--frames` it plays in the window instead: one update a frame whatever the real keys are. It takes the options of `play` |
| `script --then-exit` | leave when the script ends (what a script run does; the flag makes a command line say so) |
| `script --step-to N` | with a window: hold the world after script update N (the first update after the settle is 0); `--capture FILE.png` then writes the picture of that update |
| `connect IP:PORT` (the stock word `+connect IP:PORT` in front of `pzr`, with no command, does the same; temporary, until the menu's join screen works) | play on a server (`pz-server`, [running the server](running-the-server.md)): log in with the net plugin's client session, walk the player in a world of the client's own and report its place to the server (below), the camera follows it; the report's `play` has the login phase and the chunks received |
| `connect --user NAME`, `--password TEXT` | the account (defaults `pzr-player` and `pzr`; `+password TEXT` in front of `pzr` gives the password too) |

**Connected to a server (2026-11-08, D093).** `pzr connect IP:PORT` plays the local player the way `pzr play` does. After the login the client puts a player at the place the server gave it into a world it builds from the install (the map, the items and actors the character is made of, the climate and time plugins the body's stats read; no zombies), and the same systems as a single-player game move it: the gaits with their start-up curves, the keys of the stock options (run, sprint and sneak toggles, `--set key.*`), the squares of the map that stop it (walls, closed doors, windows, furniture, about half a tile short, the wall clearance), the animation (`animation_bundle`, the clips move the player, the pose goes to the 3D body; `--no-animation` takes it away, the player then moves by the fitted lines, D097), the camera follow and pan, the drawing between updates (D050), and `--position-log` (the same log, the same summary tool). The client owns its player's place in a multiplayer game (spec simulation-ownership P1), so the session does not walk the player any more: each frame it is told where the simulated player stands (`ClientSession::report_player`) and sends that. A movement that starts or ends is announced with the state packets (run and sprint flags set from the gait) and the player update goes out every 0.2 s while moving and every 0.4 s standing, with the place, facing, speed and the walk speed and injury variables of the body; the server measures its own speed (anti-cheat S1, 20 squares a second; a sprint is 5.3). The tests: `crates/apps/client/tests/connected.rs` (a house wall of the real map stops the player 0.42 to 0.5 short, the session and the server hold the simulated place, the pose, `--no-animation`, the run) and the stock client harnesses `net_server_app` and `net_stub_client`. What is left (D093): the player collides with the install's map and not with the squares the server sent, the other action states are not announced, and the other players, the zombies and the items of the server are not shown. With `pz-server` the player has no character in the simulation yet ([running the server](running-the-server.md)).

**Key scripts (`pzr script`, 2026-11-08).** `pz-client -nosound pzr --position-log out.jsonl script reversal.jsonl --then-exit` plays a file of JSON lines without a window: the first line names the scenario, the start place (`start`: east, south, level), the number of `settle` updates the player stands still for and the number of `updates` of the script; each later line `{"u":70,"keys":"RA"}` holds the keys `W A S D` (forward, left, backward, right), `R` run, `P` sprint, `C` sneak from update `u` on (update 0 is the first update after the settle). Every update runs with exactly the keys of the script, so a key pattern is reproducible to the bit (two runs write the same places: `tests/input_script.rs`); 460 updates take about a second. The position log gets the usual lines, and `anim` now also lists every layer of the animator with its live nodes (weight, speed, leaving) and their tracks (clip, time, share of the node), the root motion of the update (side, forward, turn) and the animation variables the harness compares. A line with an `event` is refused with the events this client can run (none yet). With `--capture FILE.png` or `--frames N` the script plays in the window instead (one update a frame, the real keys ignored) and `--step-to N` holds the world after script update N, so the capture is the picture of that update; `tools/parity/player_motion/frames.py` uses it. The stock side of the same script is `tools/oracle/player_motion_stock.py` ([oracle](../parity/oracle.md), "Player motion"). Tests: `cargo test -p pz-client --test input_script`.

**The position log (`--position-log`, 2026-11-08).** `pz-client -nosound pzr --position-log run.jsonl play` (or `connect`) writes one JSON line for each game update (60 a second; `--position-log-every 6` thins it to ten a second) while you play, so that collision and draw order can be checked afterwards. The file is replaced at the start of a run. Each frame's lines are handed to the operating system in one write, with no buffer of ours, so closing the window, SIGTERM, a panic or `kill -9` all leave everything up to the last frame on disk; only a run that ends in order has the closing `end` line. A run without the flag has neither the logging system nor the file: nothing is allocated per update. The first line is the header (`format` `pzr-position-log/1`, the pinned game build from `research-lock.json`, the install, the `--set` / `--profile` settings in order and the settings file, the renderer, animation and Lua switches, the window size, the start place, the zoom of the first frame). Then one `update` line each, for example:

```
{"kind":"update","n":399,"ms":6660,"frame":1105,"keys":"D","gait":"walk","sneak":false,"aim":false,"pos":[10687.7234,9380.9804,0],"drawn":[10687.7045,9380.9993,0.0],"drawn_facing":-0.785,"facing":-0.785,"body":-0.785,"speed":2.1815,"want":2.1815,"sq":[10687,9380],"hit":null,"edges":{},"corners":{},"room":null,"anim":{"state":"movement","node":"defaultWalk","node_speed":1.04,"speed_source":"clips"},"cam":{"centre":[10687.695,9381.0087],"pan":[0,0],"zoom":1.0}}
```

`n` is the update number (the count of updates run, this one included; the first is 1), `ms` and `frame` the wall clock since the log opened and the number of the window's frame that ran the update (a slow frame runs several updates, a fast one none). `keys` lists the held keys as letters: W A S D (forward, left, backward, right), R (run), P (sprint); `sneak` is the sneak flag, `aim` the aim input (left control or the right mouse button); `gait` is `walk`, `run`, `sprint` or `null` standing. `pos` is the simulated place (east, south, level, full precision); `drawn` is the place the picture of that frame draws the player at (the interpolated place the renderer uses) with `drawn_facing`, given on the last update a frame ran and `null` on the others, because a frame draws only its end. `facing` is the forward direction, `body` the body angle (radians, east 0, south a quarter turn). `speed` is squares a second over this update, `want` the speed the step asked for. `sq` is the player's square; `hit` is `null` or the sides this update's step was blocked on (letters N S W E) and the first blocker (`wall`, `window`, `door`, `square` for an unloaded or filled square); `edges` lists the blocked sides of the player's square as `[blocker, distance from the player's centre to that edge]`, and `corners` the blocked diagonal moves (N is towards smaller y); `room` is the name of the room the square is in, `null` outside; `anim` is the action state, the first live node of the base layer, its speed and the source of the step's speed (`clips` or `fitted`), `null` with `--no-animation`; `cam` is the camera centre, the pan in pixels and the zoom.

**The attack in the position log (2026-11-23, BUG-SWING-FIX).** Each update line also has `attack` (the left mouse button is down at this update: the attack button is read as a state), and the `anim` part has `children` (the child states of the action machine, in the order of its list: `melee` while a swing plays), `melee_delay` (the delay left after an attack, 12 falling 0.5 an update) and, in `vars`, the attack variables when they are set: `initiateAttack` (a press the machine has not taken yet: the pending press), `AttackAnim`, `bDoShove`, `bShoveAiming`, `AttackType`, `CriticalHit` and `CombatSpeed`. The Lua offers the same through `isInitiateAttack`, `isAttackStarted`, `isPerformingAttackAnimation`, `isDoShove`, `isDoStomp`, `getMeleeDelay` and `getVariableBoolean("initiateAttack")` and the like.

`python3 tools/position_log_summary.py run.jsonl` prints the duration, the distance walked, the least distance to a blocked edge, the longest time within half a tile of a blocked edge with the keys pushing into it, every crossing (two consecutive places in different squares with a blocked edge between them, by the log's own facts), and a table of the places where the step was blocked. `--json` prints the same as JSON; `--check [--report REPORT.json]` only checks the format and that the last place is the report's final place (for tests). Tests: `cargo test -p pz-client@0.1.0 --test smoke position_log`.

**The flag log (`--flag-log`, 2026-11-15, D610; for measuring the cone's lag and steps).** `pz-client -nosound pzr --profile faithful --flag-log DIR script FILE --then-exit` writes `DIR/<scenario>.jsonl` (the scenario's `name`): a header row `vsh` (the box `[x0, y0, x1, y1, level]`, the settle, the start place), one row `vs` for each update after the settle (`su` the script update, the place `x y z`, the look vector `lx ly` (the body angle plus the twist, which the vision rules take as the viewer's look), the aim flag, the camera that follows the place exactly, and `box`: five characters for each square of the box, row by row from the north-west corner, a hex digit of the flags 1 can-see, 2 could-see, 4 seen, the dark multiplier and its target each as a letter from `a` in twentieths, and the light's red byte as two hex digits) and a last row `vse`. The box is the script head's `"box":[x0,y0,x1,y1]` (the key scripts of `tools/parity/vision_smooth/scenarios.py` carry it) or 27 by 21 squares round the start place. The flags are those of the played character's viewer, renewed by the timer of D600 (a change only every 4th update at 60 a second); the multiplier, its target and the light are the vision rules' own facts (1 and 255 for a seen square, 0 for an unseen one): the renderer's light and the border fractions are not in the simulation. `python3 tools/parity/vision_smooth/ours.py flags --scenarios turn,walk,pan --out DIR` runs the scenarios, `analyse.py DIR` reads them as it reads the stock's, `gates.py DIR` checks them against the gates G1 to G6 and G8 of `spec/render/vision-smooth.md`, and `compare.py --stock S --ours-flags DIR` sets the look's and the flags' turn beside the stock's. It costs about 3 KB an update.

**The bone log (`--bone-log`, `--bone-dump`, 2026-11-12, D358; for showing a pose bug from live play).** The owner's one line, to play normally and keep the position and the bones of the run:

```
pz-client -nosound pzr --position-log ~/pzr-logs/arm.jsonl --bone-log ~/pzr-logs/arm-bones play
```

(the menu game takes the same two options: `pz-client -nosound pzr --position-log ~/pzr-logs/arm.jsonl --bone-log ~/pzr-logs/arm-bones`, then start the game from the menu.) Play, reproduce the bug, note the second it happens, close the window and send both: the position log `arm.jsonl` and the folder `arm-bones` (it holds `bones.jsonl`). Nothing is lost when the window is closed or the client killed: each frame's lines are handed to the operating system in one write. A run without `--bone-log` has neither the system nor the file. It costs about 0.1 ms an update and writes about 9 KB a line, 32 MB a minute at 60 updates a second (`--bone-every 2` halves it); write to a folder with room.

`bones.jsonl` is a header line (`format` `pzr-bone-log/1`, the bones with their parents, the thinning step, the update rate) and then, for each noted update, `{"kind":"bones","n":1234,"ms":20533,"frame":1500,"player":{...},"local":[[16 numbers] ...],"model":[[16 numbers] ...],"tracks":[{"name":"Bob_Strafe_Right","layer":0,"weight":0.97,"time":0.42,"bw":[...]} ...]}`. `n` is the update number of the position log: row `n` of `arm.jsonl` and line `n` of `bones.jsonl` are the same update, and `ms` and `frame` are the position log's clock. `local` and `model` are the final local and model matrix of every bone of the skeleton (46 bones: the stock's dumps hold 35, without the `...Nub` tips and `Body`), 16 numbers each in rows, the translation in the numbers 3, 7 and 11 (a bone's model matrix is its parent's times its own local matrix); `tracks` lists the clips the pose was mixed from, in mixing order, with the layer (0 the root layer, 1 and up the arms' layers), the blend weight, the clip's time and the weight the track has on each bone (`bw`; the weights of a bone that do not add up to 1 leave the rest to the previous update's pose); `player` has the angle variables of the body and the twist (`angle`, `targetAngle`, `twistAngle`, `shoulderTwistAngle`, `targetTwistAngle`, `shoulderTwistWeight`, `characterAllowsTwist`, `aiming`, `forwardX`, `forwardY`, radians, east 0, south a quarter turn).

With the switch `fix-aim-arms-through-taps` on (the player default, `--profile faithful-cosmetic` or `clean`; Q339) the bones of the log are the drawn ones, which keep the aim pose of the arms and spine through taps of a movement key, and `tracks` also lists the tracks that hold it (layer 15); `--profile faithful` logs the stock's mix (`tools/parity/player_motion/tap_hold_check.py` compares the two on a recording).

`pzr script FILE --bone-dump DIR` writes, instead, one file for each update of the head's `"shots":[...]` (script updates, counted from the first update after the settle, as the stock's are): `DIR/<name>_<update>.json` in the shape of the stock agent's dumps (`docs/parity/oracle.md`, "Bone dumps": `player`, `bones` with `i`, `name`, `parent`, `model`, `local`, and `tracks` with `name`, `layer`, `weight`, `time`, `bw` and the clip's own matrices `loc`), with one more key `update`. `python3 tools/parity/player_motion/twist_check.py DIR` rebuilds them from their tracks (42 of 42 of the 14 `armleft_pose_*` scenarios, 72 of 72 of `pose_aim_*`, 11 of 11 owner moments, all within 0.002), `python3 tools/parity/player_motion/bone_dump_ours.py --scenarios armleft_pose --out DIR` plays scenarios of `scripts.py` into dumps, and

```
python3 tools/parity/player_motion/bone_compare.py OURS STOCK [--updates 487-497] [--group arms|spine|all] [--svg OUT.svg --png]
```

compares two folders (ours against a stock dump folder such as `.local/oracle-hooks/out/owner-flip`, `armleft-a`, or a bone log, `--settle S` pairing a log's update with a script update): per update the bones with the largest matrix differences, the clip weights of both sides, the twist angles, and with `--svg` the spine and both arm chains of both laid over each other in three views (ours blue, the stock's orange). With one folder (`bone_compare.py arm-bones --updates 4000-4010 --svg arms.svg`) it shows ours alone, for looking at the arms of a moment of a live run.

The picture is still the world of the install drawn from its files: the player, the other players, the zombies and the chunks a server sent are not drawn yet, and the player walks through walls at a stand-in speed (deviation D048). The sound of a single-player world is not routed to the client's sound device.

The loop: read the events, run the updates that are due
(`TickDriver`; 60 per second), tell the scene thread the camera when it changed, take the canvases it has drawn, put the window's part of the
newest canvas through the final pass into the picture texture when the camera, the canvas or the window size changed, blit the picture texture to
the swapchain and present it. **Every pass presents**, drawn or not (since 2026-11-07), so the window never freezes and the pass is paced by the
display: with vertical sync (Fifo, the default) the present call waits for the refresh; there is no cap of 60 a second (since 2026-11-08, D051). A
pass that put a new picture on the window is held only to the interval of `--fps-limit` (none by default); a pass with nothing new to show (the
scene thread has not answered yet, nothing changed, the world is still loading) is held to at least 2 ms, so a display whose present does not wait
(a covered window, `--no-vsync` with a standing camera) cannot make the loop spin. Measured on the hidden display at 320 by 180 with `--no-vsync`
and a standing camera: no floor 1,250 identical pictures presented a second and a whole core, a 2 ms floor about 490 a second and half a core;
a walking camera at 640 by 360 with `--no-vsync` and no limit ran 320 passes a second with 7 pictures unchanged of 1,298. Only with `--idle-rest` does an idle window
sleep in the event wait, one update long, and present only when something changed or the window was uncovered. The scene thread builds, for the newest camera it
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
| idle window, `--idle-rest` | no thread above 1 %, a pass costs 0.03 ms (95th percentile 0.011 ms), nothing drawn or presented | one thread at 100 %, a picture presented every pass |
| idle window, default (2026-11-07) | a picture presented every pass, paced by the display (hidden display: about 86 passes a second at 960 by 540, 40 at 1920 by 1080, the X server's copy); the harness asks for at least 30 a second and at most 500 | (the same, before 2026-11-05, without pacing) |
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
rectangle, a few dozen to a few hundred sprites instead of 5,600. On the hidden display (measured before the 60 a second hold went, 2026-11-08) the intervals between pictures were bound by that 60 Hz hold (16.6 ms) and, at 1080p, by the X server's copy at each present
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

**The placeholder character (2026-11-08, D094, Q296).** In a played game (`pzr play` or `pzr connect`) the character is drawn as a plain
blue-green capsule, 42 pixels wide and 109 rows tall at zoom 1 (the stock body's bounding box in the idle pose), standing on the feet pixel of the
camera, with a dark dot on the side it faces and a ring instead of a dot when it faces away from the viewer. It is one sprite of the world
picture, ordered with the body's measured depth (a key and a tenth behind the feet plane against walls, fences and trees, so they cover it where they
are nearer; its lowest 25 rows follow the floor so the feet are never hidden by it), so it scrolls and scales with the picture at every zoom. It
turns with the facing the player slice publishes (eight directions). The switch is `extra-placeholder-character` (leaf
`faithful.render.cosmetic.placeholder-character`): on in the default profile `faithful-cosmetic` and in `clean`, off in `faithful`, which the
parity harnesses use, so their pictures are unchanged; `--set extra-placeholder-character=false` turns it off for a run. A viewer with nobody
played never draws it. Not drawn yet (the real character needs them): the shadow, the stock's fade when the character is hidden behind a wall, the
light on the body, animation, clothes. Screenshots for the first slice: `.local/renders/placeholder_character/` (not committed).

**The 3D body (2026-11-08, D100, Q301).** With `extra-3d-character` (leaf `faithful.render.cosmetic.3d-character`; on in the default profile `faithful-cosmetic` and in `clean`, off in `faithful`) the played character is the stock's unclothed male body in its bind pose (arms out), drawn through the 3D pass over the world picture with the stock body's depth, instead of the capsule; the capsule is drawn when the model files cannot be read or the setting is off (`--set extra-3d-character=false`). The body takes the player's animation (walk, run, idle: the pose of the animation plugin each update; `--no-animation` shows the T-pose of the bind pose), turns with the body angle, stands in front of walls, boxes, pipes and furniture it is in front of (depth: the body at its feet plane, runs `charwall-1` and `charobj-1` of the stock). No shadow, alpha fade, light, clothes or hair yet. Screenshots: `.local/renders/body3d/` (not committed).
**Light and darkness (2026-11-11, D150 to D155, Q290, Q295, Q320).** The window lights the world in every profile, whatever the scene file's debug option says: the squares the player has not seen are black, the ones he has seen carry the sky light (and the light flowed into buildings from it, 16 bytes a step), the squares at the edge of what he has seen take a fraction of it, floors are lit by the four vertex colours of their square (a gradient), walls as quads, everything else by the colour of its square (`spec/render/lighting-*.md`, `vision-darkening.md`). What he has seen is kept for the run (not saved yet, D151). The grids are renewed at the stock's client option `lightFPS` (file only, 5 to 60, default 15; `--set option.lightFPS=60`), and a picture made between two renewals reads the last grids, so a frame costs no light work: a recompute of a 1280 by 720 picture takes about 1 ms with the chunk facts kept (3.4 ms cold), `cargo run --release -p pz-render-shared --example light_bench` prints the numbers. A game started from the menu is lit by its climate manager (the ambient, night strength, daylight strength, global light colour, desaturation and the moon of the date; D320 closed 2026-11-16), so the world gets dark at night, greyer in fog and rain; its weather is drawn too: rain, snow, cloud shadows, the row fog and the snow on the ground over the window's part of the canvas, from the manager's channels each frame (`crates/apps/client/src/play/game_weather.rs`, `renderer/window` `scene_state.rs`; the options `renderPrecipitation`, `precipitationSpeedMultiplier`, `fogQuality` and the sandbox's `MaxRainFxIntensity`, `MaxFogIntensity`, `EnableSnowOnGround` shape it; `python3 tools/parity/client_window/weather_live.py` plays a game on a private display and takes the pictures of clear, rain, fog and snow and the CPU cost of each), every other window (the scene viewer, `pzr play`, `pzr script`, `pzr connect`) has no climate and is lit as a clear noon unless you fix the hour, which wins in every window: `--set number.extra-fixed-hour-of-day=0` gives the night (every open square 47 of 255, the stock's own night), 5.5 a dawn, 23 a dusk, -1 (the default) no fixed hour. Under `--profile faithful` the red and blue channels of the sky colour are exchanged and two corners of every wall are nudged by 4.5 percent, as the stock does (`quirk-light-sky-red-blue-swap`, `quirk-wall-corner-nudge`; off in `clean`). `--set extra-honour-scene-lighting-option=true` makes the window follow the scene file's switch for the lighting off again, which the `client_window` harness uses to equal the offscreen pictures it compares with. Updated 2026-11-11 (lighting round 4): the lamps and lit rooms are sources, the vision polygon is laid over the picture the window shows, cast for the camera and the character of every pass (0.14 ms at 1280 by 720 and 0.37 ms at 1920 by 1080 for the mask; the canvases hold no polygon, so they stay valid while the player moves, D223; the stock option `viewConeOpacity`, default 3, sets its strength; D190 is closed by it, the texel grid is anchored to the world, D214), corner wall pieces are two halves, door frames and posts are lit as walls, and a square with no floor above a seen square counts as seen (D215: street lamp heads and power poles are lit). Not built yet: fires and televisions as sources, the black-out of far buildings, the light of characters, the polygon's full-screen shadow of a tree on the player's square and the lighting off switch for players.

## Open choices

Recommendations only; nothing here is built.

- **Window scale (recommendation of the assistant, 2026-11-05; the owner can reverse it).** `--window-scale` takes whole numbers by default, because nearest-neighbour scaling at a fractional factor gives uneven pixel widths. A fractional value gets a clear message that says so and names the opt-in, a `--window-scale-fractional`-style flag, which allows it. Not implemented.
- **Atlas memory (recommendation of the assistant, 2026-11-05).** The persistent atlas is 8192 by 8192 (335 MB of video memory with its depth pictures; [client frame](../performance/client-frame.md)). Choose the atlas size from the adapter's limits and the free video memory, with a smaller canvas margin as the fallback. Queued as a small render task in [agent queue](../plans/agent-queue.md), "Decisions made by the assistant under the owner's delegation (2026-11-05)". Not implemented.

## Silence and scratch

**The client makes no sound unless the settings say so.** The built-in `audio.mode` is `off`: the silent backend, no FMOD library opened, nothing
sent to any device. `nosound` starts the user's installed FMOD with no output device (banks loaded, nothing audible); The default is `auto`
(the install's FMOD if it loads, else the fallback mixer, else none), so the sound device is opened unless a run says `-nosound` (the stock's word, in front of `pzr`; shorthand for `--set audio.mode=nosound`) or sets `PZR_AUDIO`. The environment variable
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

## The solo start from the menu (the normal start)

`pz-client` with no command runs the client's state machine over the shipped interface Lua (interface step U6): SOLO, a game mode, NEXT through the new-game screens, the loading screen (the intro texts for 33 s, then a left click),
and the game screen: the loading screen's world is taken into a game session (`pz-session`: terrain, clock, climate, the character, the chunk window that follows it) and the window shows the lit world with the interface the Lua builds over it, in the same window (slice S0.4, 2026-11-12; spec/sim/live-start.md LS21 to LS25). The keys move the character as in `pzr play` (walk, run, sprint, sneak, aim, the stock camera), the clock runs, the Lua's update events fire from the stages with `OnTick` last, and the speed control (`UIManager.getSpeedControls():ButtonClicked(...)` or `SetCurrentGameSpeed`) sets the clock factor 1, 5, 20 or 40 and pauses (a paused frame fires only `OnTickEvenPaused(0)`; the camera still moves). The pause menu's exit returns to a new main menu with the game's world gone. There are no zombies, no saves and no character from the creation screens yet (slices S0.6, S0.7 and S0.3); `--position-log FILE` records the walk. `tools/parity/client_window/live_game.py` plays this on a private display with real keys (the driver `tests/oracle/ui/live_game_driver.lua`, named by the variable `PZR_MENU_DRIVER`, plays the creation screens): the menu, a game, a walk, the exit and a second game in one window, and the picture of the world. The window draws the game's own world, the one the simulation holds (one world per game, [world](../design/world.md) section 0a): a harness can drop the file named by `PZR_GAME_DOOR_FILE` to have the simulation open the doors near the player (D293), and `live_game.py` checks that the next picture shows them (`door_drawn_open`), that the world follows the time of day (`sky`: the game is run at the fastest speed to 12, 18, 22, 03 and 07 o'clock and the picture at 03:00 is at most 0.6 of noon's light; pictures `sky_HH.png`), samples the client's memory (`memory_mb`) and, with its `--timing` file, the scene thread's answer times. The title screen plays its video (below), or shows the still picture with the lightning flash when the video is off. `tools/parity/ui_flow/window_flow.py` drives this on a hidden display with real clicks; see its README.

## Video

The title video and the new game screen's previews (the Lua's `getVideo`) play through the install's own Bink runtime `natives/libBink2x64.so` (spec `spec/ui/video.md`, crate `pz-video`): opened at run time by path when the first video is asked for, never linked, copied or shipped; pictures only (no sound system is registered and no audio device is opened). With the option `doVideoEffects` off the runtime is never loaded. When the file is missing, will not load or lacks a function, one line says `video is off: ...`, the title shows the still picture and `getVideo` answers nil. `PZR_VIDEO_LIBRARY=PATH` names another library file (a test hook: a missing path shows the fallback). The probes `menu_input_probe` take `--option doVideoEffects=false` (needs `--cache`) and settle the video between the frame and the picture so a simulated clock gives the same frame every run. Checks: `tests/oracle/ui/video_check.py` (decode against ffmpeg, fallback, silence, cost), `tests/oracle/ui/video_flow_check.py` (geometry, pacing, fallback and silence of the client's pictures), `tests/oracle/ui/video_blackbox.py` (the black-box matrix of the library) and `tools/parity/ui_flow/window_video.py` (a real-time run on a hidden display).

## Options while the client runs (2026-11-15, options pass)

In the normal start (no command) the options screens of the shipped Lua change the running client; `docs/parity/options-audit.md` lists every option and what ours does with it. What follows the screens at once:

- **The window.** `getCore():setResolution`, `setResolutionAndFullScreen` and `setWindowed` (the Display Mode and Resolution lists and the Apply of the screens) ask the window for a size and a mode: a window of the size, a window without a frame (`borderless`), or a full screen (taking the display over at the size when the display lists it, else at the desktop size). The Resolution list is the primary display's video modes (each size once, the smallest picture first) with the current size first, as the stock's; the modes are read before the interface boots (`pz_platform::primary_display_modes`). With no `--window` an options file that names another size (`width`, `height`) or `fullScreen` opens that window.
- **The loop.** `vsync` switches the swapchain's wait for the display's refresh (stock default: off), and the frame rate lock (`frameRate`, 24 to 244, default 60; uncapped when the screens set it) holds the passes of the loop; `--no-vsync` and `--fps-limit` stand over the options. `focusloss` (default on) stops the game while the window has no keyboard focus. `lockCursorToWindow` confines the system pointer to the window and draws the engine's own pointer.
- **The game.** The zoom list, the zoom switch, the automatic zoom and the pans of the camera, the aim marker (reticle pictures, the pointer hidden while aiming) and the player's run, sprint and double-tap toggles follow a change on the screens without a restart, and so do the key bindings (a rebinding of the key bindings tab rebinds the client's actions; a table that gives two actions one key is refused, D942). A game starts with the options as the screens left them, not as the file was at the start. The light's renewal rate and the vision cone's opacity are read when a game opens.
- **At the next start**, as the stock's own "Restart Project Zomboid to apply changes" says: the language, the font size and the dyslexic font.

`tools/parity/ui_options/window_options.py` runs the window half on a private hidden display; the owner's screen is never touched by a size or a mode the options ask for.

## Testing a new game without the 33-second wait (2026-11-17, Q348, D1556)

A new game's loading screen holds its click prompt until the three intro texts have run 33 seconds; with the switch `skip-new-game-intro-wait` (on in `faithful-cosmetic`, the default profile of a plain `pz-client`, and in `clean`; off in `faithful`) the prompt shows as soon as the world is built, so a test that goes through Play clicks a few seconds after the build. A run under `--profile faithful` keeps the wait; add `--set skip-new-game-intro-wait=true` to skip it there too (`pz-client -nosound pzr --profile faithful --set skip-new-game-intro-wait=true`), or `=false` to see the stock's wait in another profile. A game started with `-debug` shows the prompt at once as well.

## Zombie targets in a debug game (2026-11-17)

A game started from the menu with `-debug` (`pz-client -nosound -debug`) is the normal game with the debug tools on: it has the population the sandbox option `Zombies` asks for, like any game (a tester who wants an empty field sets the option to none: `--set option.sandbox.Zombies=6`), and it takes a tester's file of commands to put an inert zombie in the world and hit it (deviations D1511 to D1514). The tester drops a file named by the environment variable `PZR_GAME_ZOMBIE_FILE`; the game reads it each frame, takes it away and carries out its lines in the next update: `place DX DY [facing=DEGREES] [outfit=NAME] [female] [health=H] [skin=0..3] [rot=1..3]` (squares east and south of the player; the default facing is toward the player), `hit WHICH [damage=D] [down]` (`WHICH` is the number of the zombie in the order placed, `all` or `last`; `down` knocks it down) and `clear`. The window draws each placed zombie in its simulated pose over the world, at every zoom. Harness: `tools/parity/client_window/zombie_live.py`; live test: `crates/apps/client/tests/zombie_live.rs`. Without `-debug` none of it exists.

`place DX DY ... crawler` (2026-11-21, WPN-8, D1570) makes the zombie a crawler, which a melee swing meets with the floor swing. A placed zombie is inert by default. `place DX DY ... active [speed=sprinter|fast|shambler]` (2026-11-17, ZOMBIE-MOVE, D1520 to D1523) makes it live: it wanders when alone (a wait of 20 to 50 s, then a free square within a few squares), notices the player by sight (the measured cone and distances), hears the player's footsteps (a walking player is heard from 7 squares, a sprinting one from 14, a sneaking one from 4), turns toward a sound and walks to it, chases at its walk type's speed along the path finder's routes (thumping or climbing what is on the way), plays its gait and, in range, attacks (2026-11-17, ZOMBIE-ATTACK, D1531 to D1535): the attack starts at the measured range (0.683 squares for a shambler, 0.631 for a sprinter, 1.001 for a crawler), the bite lands 33 updates later as a fight event, a wall or a closed door between stops the attack, and a player on the floor is not attacked. The played character has no damage path yet (TR-5), so the bite is an event only: no wound, no infection, no death, and the player is unhurt. The word `noattack` after `active` makes the zombie close in and stand in contact with no attack (D1522, the opt-out). `speed=` picks the kind (the default is the Speed option's draw). `zombie_live.py --walk` places an active fast shambler three squares west of the player and takes a picture every 0.3 s (`walk_*.png`); its checks are `walk_seen` and `walk_closes_in`. `zombie_live.py --attack` places an active fast shambler that attacks and takes a picture every 0.25 s (`attack_*.png`); its checks are `attack_seen` and `attack_moves`.

`place ... worn=TYPE[#R:G:B],...` (2026-11-21, BUG-CLOTHING-OVERLAP-FIX, D1560) dresses the zombie from a list of item types, put on in the order written (first texture, untinted unless `#R:G:B` gives a tint), instead of from the outfit's draws: `place -1 1 worn=Base.Jumper_VNeck#0.9:0.25:0.25,Base.Jacket_WhiteTINT#0.25:0.35:0.7`. `python3 tools/parity/client_window/zombie_live.py --layers` takes the pictures of four such zombies (a jumper and a hoodie under a jacket, the jacket and the jumper alone).

## Recording a session and playing it again (`pzr record`, `pzr replay`)

For a bug that shows only in a played game (the loot page that lists the wrong containers), the client can record the session and play it again without a window. Both commands are ours, behind the word `pzr`
(D1558, D1559).

**Record** (the normal start, the same menu and game; nothing else changes):

```
cd crates
cargo run --release -p pz-client -- -cachedir=$HOME/pzr-record pzr record
```

`-cachedir=DIR` is required (the recording is kept in it; the client touches no other folder of the machine's own Zomboid). Play as always and leave the game the usual way (or close the window); a crash loses at most
two seconds. The recording is `DIR/Recordings/<seconds since 1970>/` (`events.jsonl` and `start/`, the cache folder as it was at the start without saves, logs and other recordings); `--out FOLDER` names another.
It writes a line for each frame when something changed (about 100 bytes a frame): the frame's time, the window size, the camera numbers, every key, pointer move, click, wheel turn and typed character, what the game was
stepped with (keys held, gait, time), and an observation: the player's place, current square and facing, the loot page's last square, last facing, whether it is open, the list it shows, the list the rule gives for the
player's square whether the page exists or not, and the container shown. A session that continues a save is not replayable (the saves are not copied); a new game is.

**Replay** (no window, no display, no sound; sound is never started):

```
cd crates
cargo run --release -p pz-client -- pzr replay DIR/Recordings/<id> [--frame-times recorded|fixed] [--realtime] [--work FOLDER]
```

`recorded` (default) gives every frame the time it had, so the page's 100 ms ticks fall where they did, and checks that the replay observes what the session did at every frame (the first difference is told);
`fixed` gives every frame 1/60 s with the events at the same frame numbers; `--realtime` waits so that the replay takes as long as the session. It writes `replay-report.txt` in the work folder and prints it: the stale
lists (the page differs from the rule on one square for 400 ms), the selections the rule no longer gives, each with the 60 frames before the first. Exit status 1: a stale list or a divergence. A hidden-display run of the
recorder with real X input: `python3 tools/parity/client_window/record_window.py`. The tests: `crates/apps/client/tests/record_replay.rs`.

