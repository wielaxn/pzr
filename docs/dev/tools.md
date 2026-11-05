# Tools

Dev tools. Many are planned; the ones that exist are marked. Models are in
`docs/references/horizon/tools/`. Check licences before copying code; Horizon is MIT.

| Tool | Location | Purpose | Model |
|---|---|---|---|
| Public-tree check | `xtask` / `tools/check_public_tree` | Rejects game material, decompiled text, golden outputs and `.local/` content in commits; also audits history | Horizon `tools/check_public_tree.py` |
| Similarity gate | `tools/similarity_check` | Fingerprints the local shipped-Lua and decompiled corpora and fails on near matches in `crates/` or `spec/`. Stores hashes only | none; new |
| Dependency check | `xtask` | Fails when a workspace crate depends on one not allowed by the architecture table | none; new |
| Oracle runner | `tools/oracle/` | Starts the stock dedicated server with a scratch `-cachedir`, loads the scenario mod, collects snapshots, applies validity checks, caches by build + scenario + tick rate | Horizon `parity_shim.py` for caching; PZ_Optimization `harness/run.sh` for run validity |
| Benchmark runner | `tools/bench/` | Runs fixed scenarios on the stock dedicated server (pinned cpus, quiet or loaded), records tick timeline, process cpu and memory and machine load as JSON in `.local/bench/`; `compare.py` applies the benchmark gate rule to a baseline and a candidate. Built 2026-11-03; schema and rules in `tools/bench/README.md` | none; new (uses the oracle runner's launcher helpers) |
| Rate probes | `tools/bench/rates.py`, `tools/oracle/client_rates.py` | Measure the stock server's update rate (empty, bots, zombies, cpu load, artificial work and stalls, sleep) and the stock client's update and frame rate (frame caps, vertical sync, zombies in view, solo mode), with the game clock, stat decay and zombie walking at each rate; probe mods `PzrRate.lua` and `client_mods/pzr_rates`. Built 2026-11-04; results in [time-and-determinism](../design/time-and-determinism.md) | none; new (uses `screens.py` for the client launch, the audio silencing and the client lock) |
| Parity runner | `tools/parity.py` (package `tools/parity_runner/`) | Runs harnesses, tracks dependencies, caches passes, selects by changed files. Built (step 3.3); see [runner](../parity/runner.md) | Horizon `tools/parity.py` |
| Scenario mod | `tools/oracle_mod/` | Lua mod loaded only by the oracle server: sets up scenarios and writes JSON state lines | PZ_Optimization `pzopt-harness` mod (idea only, nothing copied) |
| Lua API generator | `tools/gen_lua_api` | Reads `spec/lua-api/*.toml`, writes glue under `crates/pz-lua-api/src/generated/` | Horizon `horizon-mod-api-gen` |
| API surface collector | `tools/api_surface` | Builds the Lua API list from Lua call sites in the shipped Lua and from the exposed-class list; names and signatures only | none; new |
| Prepare | `pz-prepare` binary in `pz-data` | Converts the user's install data into the local cache under `.local/` | Horizon `horizon-prepare` |
| Build times | `tools/build_times.py` | Cold and incremental build timings per crate, to justify crate boundaries | Horizon `tools/build_times.py` |
| Ledger check | `tools/ledger_check` | Validates `spec/ledger/*.tsv` (ids, statuses, harness names, spec paths exist); prints counts per area | Horizon `tools/port_ledger.py` (the check mode only) |
| Mod compat runner | `tools/mod_compat` | Loads the Workshop mod list in `tests/mods.toml` and reports API errors | PZ_Optimization `harness/compat/` (idea only, nothing copied) |
| Erosion prepare | `tools/erosion_prepare.py` | Makes `.local/cache/erosion/draw-table.bin` (8,100 bytes, SHA-256 checked) from the user's own install: runs the stock dedicated server once in debug mode through the oracle runner with `tests/oracle/erosion/probes/erosion_tables.lua`, scratch folders, a time limit, waits up to 10 minutes for other game processes, stops what it started by exact process id; `--check`, `--force`, `--from-golden` (no server, development). Built 2026-11-04, first run 20 s; contract in `spec/data/erosion.md` | none; new (calls `tools/oracle/run.py`, uses the runner's process and lock helpers) |
| Erosion harness | `tools/parity/data_erosion/` | Checks 0, A to F of `spec/data/erosion.md` against the research dumps under `.local/golden/erosion/`; `compare.py --write-inputs` makes the engine probe's input, `--self-test`, `reference_engine.py` runs the spec writer's model as an engine (dry run, all checks pass). `named_only` until the engine probe `erosion` exists. Built 2026-11-04; formats in its README | Horizon `tools/parity.py` (harness shape); data_scripts (probe and compare split) |

## Interactive and visual tools (proposed 2026-11-03, for the client and server work)

Harnesses compare outputs; these let a developer see and poke at the game. Priority by milestone in the
roadmap's "Proposed changes". Built tools are Python, standard library plus Pillow and numpy where noted, and need no
game client or server.

The file and text formats of the five that need our engine (scene file and sidecar, scripted input, world snapshot,
console commands, profiler output) are fixed in [tool-formats](tool-formats.md), so the stock side and ours write the
same thing.

| Tool | Status | Purpose | Needed for |
|---|---|---|---|
| Offscreen render mode | built as an example of `pz-render-vanilla` (`vanilla_offscreen`, 2026-11-03; `pz-client offscreen` later) | Our client renders a scene file (same format as `tools/oracle/screen_scenes/`) to a PNG and a sidecar of screen positions, with no window | M1 |
| Image diff `tools/imgdiff.py` | built (2026-11-03) | Two screenshots (and their sidecar JSONs) to an overlay, a heatmap, RMSE, SSIM and changed-pixel scores overall, per grid cell and per named region, and exact sidecar position differences; a self-contained HTML report and a `verdict.json` under `.local/reports/imgdiff/<id>/`; pass or fail against limits from the command line or a scenario toml (exit status 1 on fail). Pillow and numpy. `python3 tools/imgdiff.py A.png B.png --max-rmse 6 --max-position-delta 0`; `--self-test` | M1 |
| Sharpness `tools/sharpness.py` | built (2026-11-04) | Laplacian energy, gradient, edge rise width and spectral bands of the same rectangle of two pictures and their ratio; a vegetation mask from the stock's object listing so only same-content pixels are compared. Used by the `render_scene` harness (`extra_checks.py`). Pillow and numpy. `python3 tools/sharpness.py STOCK.png OURS.png --region name=x,y,w,h`; `--self-test` | M1 |
| State snapshot diff | planned | Dump a region of our world and the oracle's equivalent as JSON and list the differences, on demand | M2 |
| Scripted input driver | planned | One input script that runs on the stock client and on ours | M2 |
| Packet inspector `tools/protocol/pktinspect.py` | built (2026-11-03) | A capture directory (`datagrams.jsonl`) as a timeline of decoded packets: time, direction, reliability and channel, type id and label from `spec/protocol/packet-ids.tsv`, decoded fields from the Python reference codecs, hex for types without a codec. Filters `--type`, `--dir`, `--from/--to`, `--client`, `--search` (text in decoded strings or raw body), `--game-only`, `--limit`; `--level packets\|datagrams\|both`; `--summary` (counts, bytes, per-type table, phases per client, traffic windows); `--json`. `--live` starts `proxy.py` and prints packets as the client and server talk (point the client at `--listen`); `--follow DIR` tails a capture another tool writes. Named `pktinspect` because a module called `inspect` in that folder would shadow the standard library. Uses the Python codecs (`wire.py`, `packets.py`), not `pz-protocol`; the Rust codec is the object under test of harness `protocol_codec`, so the tools stay independent of it. Standard library. `python3 tools/protocol/pktinspect.py .local/captures/cap12 --summary` | M3 |
| Session diff `tools/protocol/sessiondiff.py` | built (2026-11-03) | Two captures compared per session and direction by the (direction, type) sequence: first divergence, missing and extra packets, field differences, reliability and channel differences; connection-details and other downloads compared as byte streams, region by region, named by the text before the change. Fields that vary by themselves (clock, server identity, ports, random seeds) are listed with a reason in `tools/protocol/volatile_fields.toml` and reported separately; timer-driven packets (clock, climate) are compared by value, not by count. `--by-type`, `--count-tolerance`, `--exclude`, `--no-volatile`, `--json`; exit status 0 same, 1 divergent, 2 error. Standard library. `python3 tools/protocol/sessiondiff.py REF CAND` | M3 |
| Session replay `tools/protocol/replay.py` | built (2026-11-03) | Sends the client side of a capture (every game packet, byte for byte, with its reliability, channel and timing, new connection per recorded client, connections overlapping as recorded) to `host:port` and records every datagram both ways as a new capture, so the stock server and a future `pz-net` server can be run against the same script and compared with `sessiondiff.py`. ACKs, ping answers, resend after 1 s, split messages. `--speed`, `--max-gap`, `--sessions`, `--skip-type`, `--close-at-end`, `--dry-run`. Standard library. `python3 tools/protocol/replay.py CAP --target 127.0.0.1:PORT --out DIR`. A script, not a client: it does not react to the server, so a different spawn point or world after login shows as divergence | M3 |
| Bot player `tools/protocol/bot.py` | built (2026-11-03) | A client-less reactive player for the stock dedicated server (later ours): RakNet transport with acknowledgements, resends, split and ordered messages and pings; login with the bcrypt password field; saved-character, queue, checksum (optional) and data-set steps; character creation with configurable name, profession, traits and look (`charcreate.py`, written from three stock requests, byte exact on all three); reads the **server-chosen spawn point** from the create answer; requests the 13 x 13 chunks around itself the way the stock client does (and the new ones when it walks into another chunk); sends player updates and state packets, so the server loads the world and simulates around it. Python API (`Bot.connect`, `wait_for_world`, `walk_to`, `send_command`, `send_packet`, `run_script`, `status`, `LogTail` for server logs and oracle-mod output), command line, and a `pzr-input/1` script subset (keys w a s d, waits, checkpoints, plus `walk_to`, `client_command`). Used by the benchmark scenarios `idle_chunks`, `zombies_walking`, `players_bots` (`tools/bench/botfleet.py`, one process per bot). Not a client: it does not simulate zombies, vehicles or inventory. Standard library. `python3 tools/protocol/bot.py --port 27412 --user bot1 --duration 60`; `--self-test`; guide: [BOT.md](../../tools/protocol/BOT.md) | M3 |
| Debug console and admin commands | planned | Teleport, spawn, dump state, step the tick on a running server or in-process game | M2 |
| Profiler and benchmark runner | partly built (2026-11-03) | **Benchmark runner built** (`tools/bench/`, see its README): fixed scenarios (`scenarios/*.toml`, three run on the stock headless server, the rest are stubs with a spec), quiet and loaded runs kept apart, per-tick timeline, cpu and memory of the server process, machine load, JSON results under `.local/bench/`, `compare.py` with the gate rule, `from_profile.py` to read our engine's `pzr-profile/1` file. Not built: the engine-side profiler (tool-formats section 5) and the client frame-time scenarios | all |
| Parity dashboard `tools/dashboard.py` | built (2026-11-03) | One generated page, `.local/reports/dashboard.html`: ledger counts and a filterable row table, harness results and pass-cache state from the parity runner, roadmap milestones and step statuses, recent image diffs, crate line counts, project processes (orphan or old game, gamescope, Xvfb) and lock files with a warning when `.local/client.lock` names a dead pid. `--serve` serves it on 127.0.0.1 only. Standard library. `python3 tools/dashboard.py`; `--self-test` | all |

The three packet tools share `tools/protocol/session.py` (capture rows to datagram records and message events); their self-tests are
`python3 -m unittest tests/test_protocol_tools.py` (31 tests, no game or server needed: synthetic captures and a fake UDP server).
The bot's self-test is `python3 -m unittest tests/test_bot.py` (18 tests against a fake world server on a loopback port).

The helpers `tools/imgdiff_html.py`, `tools/imgdiff_selftest.py`, `tools/dashboard_page.py` and
`tools/dashboard_selftest.py` belong to these two tools. The image diff's limits are tolerances, not thresholds
for "looks right": RMSE says how far apart the pixels are on average, SSIM how different the structure is, and the
sidecar position check is exact (0 px), because projection is arithmetic and must not drift. The metrics are defined in
the tool's docstring. Measured on the stored goldens: GPU against software grass 1280x720, RMSE 4.12 percent, SSIM
0.986, positions identical on 82 points; a golden against itself, RMSE 0, SSIM 1.

## Conventions for tools

- Tools are Python or Rust; player-facing code is Rust only. Python is for dev tools and harness drivers.
- Every tool that starts the game or the oracle uses scratch directories and never touches `~/Zomboid`.
- Every tool that reads game files takes the install location from `.local/config.toml` (to create), never from
  a hard-coded path.
- Output that includes game-derived content goes under `.local/`, not into the repository.
- A tool that discards a result says why (validity checks), and tools never silently retry a failed oracle run
  more than once.
