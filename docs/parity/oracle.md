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
6. **Our own client** (`pz-client`) is silent by default (`audio.mode = off`), and the environment variable `PZR_AUDIO` overrides every setting. Every
   launcher that starts it exports `PZR_AUDIO=nosound` (FMOD with no output device) or `off`: `tools/audio/silence.py` (`silent_client_env`,
   `require_silent_audio`) refuses a start without it, and `cargo xtask check-silence` fails when a file under `tools/` starts `pz-client` without naming
   `PZR_AUDIO`, starts the stock game without `silent_audio_env`, or drops the `pactl` stream watch from `tools/protocol/capture.py`. The owner's speakers
   must stay silent.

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
