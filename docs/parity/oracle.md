# The oracle

The oracle is the real game, run headless, driven by scenarios, with its state recorded. It is the ground truth
for every parity check. It replaces reading the original's code wherever a question can be answered by
observation.

## What the oracle runs

- The game's dedicated server: `start-server.sh` runs `zombie/network/GameServer` with
  `-Djava.awt.headless=true` and `-Dzomboid.steam=0`. It loads the same native libraries as the client, so
  population, pathfinding and lighting behave as in play.
- `GameServer.main` accepts `-cachedir=<dir>`. Every oracle run uses a fresh scratch directory for saves and
  settings so it never touches the real `~/Zomboid`.
- A scenario mod, written in Lua, runs inside the server. It sets up the situation, advances time, and writes
  state snapshots as JSON lines. It uses only the public Lua API.

## Use a stock install

The real install (the path in `pz.txt`) has PZ_Optimization applied: it adds loose `.class` files that shadow
the jar (the launcher classpath starts with `.`), plus Lua and other files, all listed in `pzopt-installed.txt`.
The jar itself is untouched. Oracle runs use the stock copy at `.local/oracle-install/`, made by copying the
install and removing everything in that manifest ([roadmap](../plans/roadmap.md) step 1.3, with the checks that
were run). Paths are in `.local/config.toml`. Never run the oracle against the real install, and do not run
PZ_Optimization's uninstall script unasked.

## Audio must be silenced

Virtualising the display does not virtualise sound. Xvfb (or any other trick that replaces the window system, and
the compatibility layer the game uses for windows) only moves the picture; the game's audio library still talks
to the owner's real sound server and plays on their speakers. So any run that starts the game client, and any
other game process that might initialise audio, must be silenced by default. Autonomous agents must never make
noise on the owner's machine.

1. Set every volume option to 0 in the scratch cache directory's `options.ini` and turn voice chat off.
2. Give the process no route to the real sound server (measured: `PULSE_SINK` alone does not work, because the
   audio library asks the sound server for its default sink by name). `tools/protocol/capture.py` gives the
   client a private `XDG_RUNTIME_DIR` with no PulseAudio or PipeWire socket, an unreachable `PULSE_SERVER`, no
   PulseAudio autospawn, and an ALSA configuration whose default devices are the null plugin. The game then
   logs an audio-device initialisation error and carries on silently.
3. Check while it runs: the launcher watches `pactl list sink-inputs` and kills the client if any stream owned by
   its processes appears. A 110 s run showed no stream. If silence cannot be guaranteed, do not run the client.
4. Never mute, move or otherwise touch other applications' audio streams.
5. This lives in the launcher code (`tools/oracle`, `tools/protocol`) as the default for every game start, not as
   something each agent remembers.
6. **Our own client** (`pz-client`) plays sound by default (`audio.mode = auto`, owner decision 2026-11-10), so a run that is not the owner's play must turn it off: `--no-sound` or the environment variable `PZR_AUDIO=nosound` (which overrides every setting). Every
   launcher that starts it exports `PZR_AUDIO=nosound` (FMOD with no output device) or `off`: `tools/audio/silence.py` (`silent_client_env`,
   `require_silent_audio`) refuses a start without it, and `cargo xtask check-silence` fails when a file under `tools/` starts `pz-client` without naming
   `PZR_AUDIO`, starts the stock game without `silent_audio_env`, or drops the `pactl` stream watch from `tools/protocol/capture.py`. The owner's speakers
   must stay silent.
7. **The stock client's FMOD call trace** (`tools/audio/trace_shim/`, `python3 tools/audio/trace_stock.py`): a shim preloaded into the stock JVM logs every
   FMOD call (format [tool-formats](../dev/tool-formats.md), section 6) and **forces FMOD's no-sound output type**, a second guard on top of rules 1 to 5. The
   trace run keeps the game's default volumes (zero volumes would let the game skip the calls the trace is for), so the second guard is what makes that safe:
   the private runtime folder, the null ALSA and the `pactl` watch stay on, and a run with an audio stream of the process tree is discarded. Note: without the
   shim the stock game's FMOD cannot initialise under rules 2 (no sound device), so it makes no sound calls at all; the trace is taken with the shim.

## Scenarios

A scenario is a plain file: world seed or fixture save, map location, time of day, weather, population settings,
the entities to place, and a list of timed steps. The same file drives the oracle and our engine, so both run
the same situation.

Scenario categories:

1. **Data**: parse and report tables (items, recipes, fluids, tile properties). Exact comparison.
2. **Rules**: one rule at a time with fixed inputs (damage given a weapon and a target state, a crafting result,
   a weight limit). Exact where the rule is deterministic.
3. **Systems**: a population, hearing, pathfinding or lighting setup run for N ticks. Statistical or
   snapshot comparison depending on the tier.
4. **Protocol**: record a real client talking to the real server (packet captures), replay the client side
   against our server, and run our client against the stock server. Compare packet sequences and replicated
   state.
5. **Whole**: longer play-like sessions to catch interaction bugs. Rare, slow.

## Tick rate and randomness

- Parts of the original scale random rolls by the frame-time multiplier (the per-thirtieth-of-a-second random roll uses
  `GameTime.getThirtyFPSMultiplier()`), so behaviour depends on frame rate. Pin the server tick rate in every
  scenario and record it with the output. Measured 2026-11-04: the dedicated server's loop is 10 updates per second (a ceiling that
  only falls when a pass costs more than 100 ms); the client's update rate is its frame rate, 60 by default
  ([time-and-determinism](../design/time-and-determinism.md)).
- The original's random generator cannot be reliably reseeded for exact replay. Do not expect two oracle runs
  to match exactly. Run each randomised scenario N times and compare distributions.

## Validity checks

Every oracle run is checked before its output is trusted. A failed check discards the run and records why.

- The scenario started and reached its last step.
- The world loaded without errors in the server log.
- The recorded tick rate equals the scenario's.
- Required counters in the output are present and in range.
- The game was the stock build recorded in `research-lock.json`.
- A client run (screenshot oracle) has no Lua error from our own mods in its client or server log, and no screenshot shows the
  game's red `ERROR <count>` box in the bottom-right corner. The game logs and counts every Lua error, also one that a script
  catches with `pcall`, so wrapping a call in `pcall` does not hide it: the mod must guard the call (a nil check, a method that
  exists in this build) instead. Checks `no_lua_errors_from_our_mods` and `no_error_box` of `tools/oracle/screens.py`
  (`tools/oracle/lua_errors.py`, self-test `tests/oracle/test_lua_errors.py`). Found 2026-11-04: the cut-away, interior, fade and
  texture goldens carried the box and the client log held 7,000 to 48,000 mod errors per run.

## Resource rules

Added 2026-11-05 after a runner held 19.5 GB while 58 of 60 GB were in use. A stock server takes about 3.2 GB resident (2 GB heap); a client run with its
server about 8 GB. The tools enforce these rules (`tools/oracle/resource_guard.py`; details and numbers in `tools/oracle/README.md`):

- **At most 3 stock servers at once, machine wide**, and no start while less than 8 GB of memory is available: a run waits (and says what it waits for), up to an
  hour, then exits with status 75 and starts nothing. Settings: `PZR_ORACLE_MAX_SERVERS`, `PZR_ORACLE_MIN_FREE_GB`, `PZR_ORACLE_SLOT_WAIT_S` or `[limits]` in
  `.local/config.toml`. A new launcher that starts a server must take a slot (`resource_guard.ServerSlot`, or run it as
  `python3 tools/oracle/resource_guard.py run -- COMMAND`). `python3 tools/oracle/status.py` shows what is using the machine.
- **A runner never loads an unbounded file.** Snapshot files and server logs are read as streams with caps; a cut file fails the run's validity and the cut is
  recorded in the meta. A probe that can flood the log is a normal case (stack overflow logs a trace each time): the runner ends the server at 256 MB of log.
- **Every exit path ends the server it started**, by its exact process group id (never a name pattern): normal stop, `--timeout`, `--hard-timeout`,
  SIGTERM from a wrapping `timeout`, the runner's own memory limit (`--max-runner-mb`).
- **Do not run more than you need.** Put cases of one kind in one server session (as `sim.py` does) rather than one server per case; a server start costs about
  12 s and 3 GB for a scenario body of seconds. `--fast-stop` saves the idle 5 s at shutdown; `--jvm-profile lite` cuts the server to 2.1 GB for dump scenarios.
- Never kill another agent's process to make room; wait for the slot, or ask the owner.

## Storage

- Golden outputs go under `.local/golden/<scenario>/<run-id>/`. Gitignored; never committed.
- Each run records the build id, jar checksum, scenario file hash, tick rate and seed.
- The oracle runner caches results by those keys so unchanged scenarios are not rerun.

## Player motion (2026-11-08)

The player's movement and animation of the stock against ours, update by update, from a key script, with no recording. The harness is
`tools/parity/player_motion/` (README there; plan [motion-oracle](../plans/motion-oracle.md)). Nothing here is game material; the stock's
logs are under `.local/golden/player_motion/`.

**How the stock is driven (Lua, no Java).** A script of the client mod `pzr_motion` (`tests/oracle/player_motion/replay.lua`, started by
`tools/oracle/player_motion_stock.py`, which runs `tools/oracle/client_motion.py` behind the resource guard and the client lock) places the
player, stands it still for 120 updates, plays a key script and logs one line for each update. The input is applied at update granularity:
before update `u` the script sets the movement vector the held keys would make (the rule of the keyboard: forward over backward, left over
right, length 1.95, or 2.0 running) through the player's auto-walk, and the run and sprint flags through the player's force flags. No key
event is sent, so no window system and no polling delay sits between the script and the update. The run flag needs the toggle-to-run option
on (the game clears the flag every frame otherwise; measured with `tests/oracle/player_motion/probe_input.lua`). A script may also ask for
real key events (`"input":"keys"` in its first line, scenarios `keysmode_*`) to measure what that path costs.
The state per update (what Lua can read): position (full precision), forward direction, body angle (the animation angle, the lagging
one), action and animator state names, every animation layer's live nodes, every track of every layer (clip, time, blend weight),
the deferred movement and rotation of the update (root motion), the animation variables (the animator's own listing of about 150 names is
parsed), the movement flags. Screenshots: the world is paused after update N (game speed 0; the world and the player stand still, the
paused tick event still runs) and the runner grabs the window; with the player hidden through the API the same frame is grabbed again, which
gives an exact mask of the player on any scenery (`frames.py`).

**What Lua cannot do (gap list, with evidence).**

| Gap | Evidence | What it costs |
|---|---|---|
| Real key events at an update | the key path is the window system's: the runner polls every 20 ms and types the key with a tool; the scenarios `keysmode_*` measure the delay (`keys_latency.py`) | measured (six runs, `keysmode_*`): the movement starts 1 to 3 updates after the update the script names and the delay differs by 1 to 2 updates between two runs of the same script; the stop likewise: too coarse for a reversal that takes 29 updates, hence the auto-walk input |
| The key path itself is not exercised | the animation variables `pressedMovement` and `pressedRunButton` read the keys only and stay false under auto-walk; no player animation condition of the install reads them | none for locomotion; a state that waits for a key press (getting up, interrupting an action) needs real keys |
| A turbo clock | no Lua call advances updates faster than the frame loop without changing the speed multiplier | a scenario runs in real time (60 updates a second; a session of dozens of scenarios is minutes); the start of the client (minutes, 4 GB) dominates, so all scenarios of a call share one session |
| Bone transforms | the animation player and its bone transforms are not among the Lua-visible classes (`.local/lua-api/surface.txt`) | **built 2026-11-09 as a java agent that only reads** (reflection, no patch, the install untouched), see "Bone dumps" below; without the agent the pose is compared by silhouette (`frames.py`) |
| Aim with the mouse | the aim input is read from the keyboard and mouse state; no Lua setter | aim and strafe scenarios are not in the catalog |
| Machine events (`EventSitOnGround`, `wasBumped`, `washit`, the climb events) | the action context's `reportEvent` is not callable from Lua in this build ("attempted index: reportEvent of non-table", run `pstates3-20261111T034142Z-40acb9`); variables alone start few states | the sit, bump, hit-reaction, knock-down-proper, climb and bed states cannot be driven by their real route; **an event injector in the java agent** (a trigger file read by the agent, which calls the report by reflection on the local player) would close it: not built |
| Track speed and per-track clip time scale | the debug readers give name, time and weight only | the node speed is not logged on the stock side |

Java was not needed for the movement case. It was for the pose: see "Bone dumps".

**Bone dumps (2026-11-09; the stock draws the aiming strafe front on and ours in profile, [animation-clips](../../spec/render/animation-clips.md) AC19b to AC20b).** A screen measurement of the drawn yaw could
not say which bone turns by how much, so the cheaper decisive tool was a java agent that reads the stock client's own animation data and writes it when the replay pauses the world for a picture.
It is `JAVA_TOOL_OPTIONS="-javaagent:<jar>=<output dir>"` in the shell that starts `tools/oracle/player_motion_stock.py`: no bytecode is patched, no file of the install changes, nothing is sent; the hook table
(which fields and methods it reads) is `.local/oracle-hooks/hooks.md`, the source in `.local/oracle-hooks/src/` (both gitignored). At every `shot` request (the pause of `frames.py`, or the `shots` list of a
scenario) it writes `<dir>/<shot name>.json`: for the 35 bones the final local and model matrices, for every live track its own local matrices, blend weight and bone weights, and the animation player's angle
variables (body angle, twist, shoulder twist and weight, maximum twist, step and twist deltas, the twist switch). The scenarios `pose_*` of `tools/parity/player_motion/scripts.py` (the aim grid, 8 pointer directions by the 8 move keys
and standing, the no-aim walks, the same with the spine twist switched off through the debug option `Character.Debug.Animate.NoBoneTwists` (`notwist` in the script's first line; the client runs with -debug), walking turns, and armed aims) take
a picture (with and without the player) and a dump at update 90 (a turn: the updates 62 to 90). `tools/parity/player_motion/twist_check.py` rebuilds the final pose of a dump from its tracks and compares: that is the check of
animation-clips AC19b and AC20b (largest matrix element difference 0.0006 over the rebuilt dumps). The dumps and pictures are kept in `.local/golden/player_motion/pose-a/` (`bones/`, `shots/`). What the agent cannot give: a pose at an
update the world is not paused at (each dump costs a pause), and the previous update's pose (a dump with weight left to it cannot be rebuilt alone). The agent works for the local player only (the player of split-screen slot 0).

**A paused picture makes the next update a double step (2026-11-10):** see `tools/parity/player_motion/README.md` ("A paused shot costs the next update double steps"); steps and speeds are read from scenarios without shots.

**Run-to-run noise of the stock (measured 2026-11-08, machine under load from other agents).** Two findings, both set the tolerances.
(1) The stock's time step follows the real frame time: the step multiplier is 0.5 at a steady 60 frames a second and the movement of an update
scales with it. On a loaded machine 21 of the 38 core scenario runs of a session had at least one update with a multiplier further than 0.03 from 0.5
(up to 2.5: a 20 square a second burst at run), and those runs differ from each other by tiles. So a run is **clean** only when every update
had the 60-a-second step; the replay checks it per update, repeats an unclean scenario up to four times, and the log's end line says
`hitches`; `compare.py` and `aim_table.py` use clean runs only. (2) Clean runs of one scenario in one session agree to: base node sequence
identical, every node switch at the same update, body angle within 0.0001 rad, position (as the displacement from the place at update 0)
within 0.044 tiles (mostly 0.000 to 0.004), speed rms within 0.11 squares a second (0 to 0.02 except the first updates of a run start), the
animation tracks' weights within 0.0001 except one update of a blend that can fall one update earlier (largest difference 0.31 in a track's
weight), and the place the player stands at update 0 differs by 0.02 to 0.055 tiles (the placement), hence the `start_offset` metric. The
update-exact input itself does not add noise: the first session's three gait reversals, two runs each, were within 0.006 (walk), 0.012 (sprint)
tiles. The stock goldens are in `.local/golden/player_motion/` (`noise-a`: first session, `core-b`: the core scenarios, `aim-a`, `aim-b`).

**Events for later kinds (stubs, not implemented).** A script line `{"u":N,"event":"<name>",...}` is refused by both sides today, naming the
event; `tools/parity/player_motion/scripts.py` `EVENTS` is the list. What each would need on the stock side (Lua-visible API names, from the
surface list; the handler goes in `replay.lua`, ours in `crates/apps/client/src/play/script_run.rs`):

| Event | Stock Lua API it would use | Ours needs |
|---|---|---|
| `spawn` zombie | `addZombiesInOutfit` (as `tests/oracle/motion/lib.lua` does), `setForwardDirection`, `setWalkType` | the zombie plugin's spawn and its log line (`"actor":"zombie:<index>"`) |
| `spawn` animal | the animal-spawning global functions of the surface list, the animal definitions table | the animal plugin (M10) |
| `spawn` / `vehicle` | `addVehicle`, `addVehicleDebug`, the vehicle's `setCurrentSteering`, `getEngineSpeed`, wheel readers; the drive keys through the same force/auto-walk idea do not exist for vehicles, so a drive needs a Java input hook | the vehicle plugin (M11) |
| `use_item` | `ISTimedActionQueue.add` with the shipped timed actions (`ISEatFoodAction`, `ISEquipWeaponAction`...), the player's inventory | the player's timed actions and the Lua client role |
| `attack` | `setIsAiming`, `playerAttack`-style calls are not Lua-visible; the swing needs the attack key path | combat plugin; probably a Java input hook on the stock side |
| `door` | `IsoDoor:ToggleDoor` on a square's door | doors plugin |
| `set_variable` | `setVariable` | animation variables resource (exists) |
| `set_time` | `getGameTime():setTimeOfDay` (exists in `Pz.time`) | the calendar plugin |

The API names in the middle column are pointers (from the shipped Lua and the surface list), none has been called yet; check each against
`.local/lua-api/surface.txt` before relying on it. Frame isolation and the plain background need nothing more for these: the camera follows the actor the script names and the runner hides
that actor through the API for the mask.
