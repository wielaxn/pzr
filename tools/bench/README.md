# Benchmark runner

Runs fixed scenarios on the stock dedicated server (the oracle), records the tick timeline, the server process's cpu
and memory and the machine's state, and compares a candidate (our engine, later) with that baseline under the benchmark
gate rule of [approach](../../docs/performance/approach.md). Python 3.11+, standard library only; `psutil` is used for
process figures when installed (`BENCH_NO_PSUTIL=1` forces the `/proc` path). Linux only. Paths come from
`.local/config.toml`; results go to `.local/bench/<scenario>/<run-id>.json` (gitignored, never committed).

```
python3 tools/bench/bench.py list                                   # scenarios, runnable or stub
python3 tools/bench/bench.py run idle_empty --runs 5 --condition quiet
python3 tools/bench/bench.py run idle_empty --runs 5 --condition loaded
python3 tools/bench/bench.py report                                 # medians, min, max, p95 over runs, per condition
python3 tools/bench/compare.py --baseline .local/bench/items_containers --candidate <our results> [--condition loaded]
```

Files: `bench.py` (runner and report), `compare.py` (baseline against candidate), `benchlib.py` (statistics, `/proc`
readers, aggregation), `scenarios/*.toml` (scenario definitions), and the scenario mod
`tools/oracle_mod/media/lua/server/PzrBench.lua` (a new file; the existing dump mods are untouched).

## Scenarios

A scenario is a toml file: `id`, `title`, `status` (`runnable` or `stub`), `needs`, `description`, `[run]`
(`warmup_s`, `measure_s`, `nominal_tick_hz`), `[server]` (extra server arguments, `ini` and `sandbox` settings,
`pathfind = "java"`), `[setup]` (key=value lines handed to the mod as `Lua/pzr_bench_scenario.txt`) and `[validity]`
(`units_per_tick`: the workload must have run exactly that many units every tick). The file's SHA-256 is stored in each
result, and `compare.py` warns when the two sides ran different versions. A stub has a `[spec]` table that says what it
needs (a bot, a client) and how it will be checked.

| Scenario | Status | What it is |
|---|---|---|
| `idle_empty` | runnable | idle server, nobody connected, no workload: the floor |
| `items_containers` | runnable | 500 standalone containers x 100 items; each tick walks 50 of them (5,000 item reads) |
| `lua_compute` | runnable | each tick runs 20,000 steps of table arithmetic and a string build in Lua, no engine calls |
| `idle_chunks` | runnable, one bot | the 13 x 13 chunks around one standing bot loaded (the census counts at least the 9 x 9 around it), zombie multipliers 0 |
| `zombies_walking` | runnable, one bot | the same bot with the server's own zombie population on (multipliers 2); records zombies in the cell and the zombie packets the bot gets. The zombies stand where the server put them (the bot does not simulate them) |
| `items_world` | stub, needs a bot and a bots-before-setup start | 50,000 world items and 500 containers on loaded squares |
| `players_bots` | runnable, 20 bots | 20 bot processes standing 150 tiles apart on a 5 x 4 grid, zombie multipliers 0 |
| `dense_horde_city_walk`, `storm_weather`, `vehicle_drive` | stub, need the client | the approach document's frame-time scenarios |

## Scenarios with bots

A `[bots]` table (`count`, `spacing`, `min_chunks`, `settle_timeout_s`, optional `center`, `user_prefix`) makes the runner start `count` processes of `tools/protocol/bot.py` (via `botfleet.py`) once the mod reports `ready`, pinned to `--bot-cpus` (default 16-19, away from the server's and the stress cpus), at the server's port. The server ini of such a scenario sets `SpawnPoint = "10640,9400,0"` (the server places new players there), so one bot stands at the centre; with more than one bot each walks to its place on a grid `spacing` tiles apart. The runner waits until every bot has its chunks and stands still (`settle_timeout_s`), then warm-up and measurement as usual. `[server.sandbox]` entries are written raw into the SandboxVars file (`ZombieConfig` takes a Lua table text). `[setup] workload = "observe"` with `census_every = 100` makes the mod write a `census` line every 100 ticks (online players, zombies in the cell, chunks loaded around the players), and `[validity]` can ask `min_loaded_chunks` (per bot, of the 81 the census looks at) and `zombies` (`"none"` or a minimum).

The result gains a `bots` block: count, cpus, per-bot final phase, position, chunks, bytes, packets, zombie lists, link counters and the cpu seconds the bot process used in the window, the total, and the census series. Bot cpu is never part of the server's figures and is excluded from the background-load listing. Checks added: `bots_connected_to_the_end`, `server_loaded_chunks_around_bots`, `zombie_count_as_scenario_says`. Bots are stopped by exact pid. Guide to the bot: [BOT.md](../protocol/BOT.md).

**Why the Lua-only scenarios are Lua-driven.** The stock server loads no chunk until a player is connected. Measured on
2026-11-03 with nobody connected: `getGridSquare` stays nil after any attempt (moving the chunk map of slot 0,
`getOrCreateGridSquare`, a player object made in Lua), `addZombiesInOutfit` places nothing, and 20,000
`addVirtualZombie` calls cost nothing visible. So zombies, loaded chunks and world items need a connected player (a
stock client is too heavy and is not allowed here; a protocol bot arrives with milestone M3). Meanwhile the runnable
scenarios use only the public Lua API, so the same `PzrBench.lua` can run unchanged on our engine.

## What a run does

1. Waits (default at most 600 s, once per command) for other game processes to end; if some are still running it
   stops, unless `--allow-busy`, which records them and goes on.
2. Makes a scratch cache directory under `.local/scratch/` (never `~/Zomboid`) with the server settings, the
   one-file mod and the scenario config, picks a random free UDP port pair, and starts `start-server.sh` pinned to
   `--cpus` at `--nice` (default 0). Loaded condition: first starts one busy-loop process per cpu of `--stress-cpus` at
   `--stress-nice` 19. Nothing is played, so audio is not initialised; no client is started.
3. Waits for the mod's `ready` line (setup done), then `warmup_s`, then measures `measure_s`: every second it samples
   the server tree's cpu and resident memory, the load average, the idle share of all cpus and of the pinned cpus, and
   looks for other game processes. Before and after it snapshots per-thread cpu and every process's cpu (to name the
   background load).
4. Waits 4 s so the mod flushes its last batch, stops the server through its console (SIGTERM then SIGKILL of its own
   process group as fallbacks; stress processes are killed by their exact PIDs), builds the result and its checks.

The mod records the wall time of every tick (`getTimestampMs`, 1 ms resolution) in batches of 20.

## Conditions and cleanliness

`--condition quiet` adds nothing; `--condition loaded` adds the stress (default: a busy loop at nice 19 on each of
cpus 8-15,24-31, half of this machine's 32 logical cpus, overlapping the server's pinned cpus). Quiet and loaded runs
are stored with their condition and are never mixed: `report` and `compare` group by (scenario, condition).

Two separate judgements are stored on every result:

- `valid`: the measurement can be trusted. Checks: server started with no fatal log line; the mod reached `ready`
  with no error; the server process lived to the end of the window; it ran on exactly the requested cpus; at least half
  the nominal tick count was recorded and the tick numbering has no gap; the workload ran its exact units on every
  tick (`units_per_tick`); jar SHA-256 and logged version match `research-lock.json`. An invalid run goes to
  `.local/bench/<scenario>/discarded/` with the failed checks inside; it is never used.
- `clean`: the run is what its label says. False (`unclean_reasons` lists why) when another game process (server or
  client, ours or the owner's) ran during the window; when a quiet run's pinned cpus were busy with other processes by more
  than `--quiet-max-background` cpus (default 0.5); or when a loaded run's stress died or used under half its cpus.
  `report` and `compare` use only clean runs unless `--include-unclean`, which says so.

The environment block records the host, kernel, cpu model, pinned cpus, nice, load average at start and end and the
highest one-minute value in the window, idle share of all and of the pinned cpus, the cpus the pinned set was busy by
and how much of that was other processes, the top background processes by cpu (name, count, nice values, cpus used),
other game processes seen, and the stress details.

## Result schema `pzr-bench-result/1`

One JSON object per run, one line. Our engine writes the same schema; fields marked (opt) may be null.

```
schema            "pzr-bench-result/1"
scenario          scenario id;  scenario_sha256  hash of the scenario toml;  scenario_title
run_id, label, started_utc
implementation    { name: "stock-oracle" | "pzr", game_version, build_id, jar_sha256 | git revision, launcher, java_cmd (opt) }
condition         "quiet" | "loaded"
valid, clean      booleans;  unclean_reasons [text];  checks [{check, ok, detail}]
window            { warmup_s, measure_s, seconds, wall_start_ms, wall_end_ms, nominal_tick_hz }
setup             the mod's ready line (what the scenario built)
ticks             {
  count, per_second,
  interval_ms     [time between consecutive tick starts, one per tick; required]
  work_ms         [time the engine spent on each tick, one per tick; (opt): null for the stock server]
  window_cost_ms  [mean cost per tick over each window of about 1 s: game-thread cpu / ticks; the stock server's stand-in
                   for work_ms; an engine with work_ms can derive it by averaging per second]
  workload_units_per_tick, workload_checksum
}
process           { cpu_s, cpu_ms_per_tick, game_thread_ms_per_tick (opt), game_thread_tid, rss_kb_start, rss_kb_end,
                    rss_kb_peak, threads_end, top_threads [{tid,name,cpu_s}], samples [{t_s, cpu_s, rss_kb, threads,
                    load1, idle_pct_all, idle_pct_pinned}] }
environment       host, kernel, python, psutil, logical_cpus, cpu_model, pinned_cpus, server_nice, load_avg_start,
                  load_avg_end, load1_max_in_window, cpu_idle_pct_all, cpu_idle_pct_pinned, pinned_cpus_busy,
                  other_cpus_busy_on_pinned, background_top, game_processes_before_start, waited_for_idle_s,
                  game_processes_seen_during_window, stress (loaded only)
```

The comparison needs only: `scenario`, `scenario_sha256`, `condition`, `valid`, `clean`, `implementation.name`,
`ticks.interval_ms`, `ticks.per_second`, at least one of `ticks.work_ms` / `ticks.window_cost_ms` /
`process.cpu_ms_per_tick`, `process.rss_kb_peak`, and `environment.{host, cpu_model, logical_cpus, pinned_cpus}`.
`cpu_ms_per_tick` is the process's cpu time in the window divided by the ticks in it (all threads: game thread,
compiler and garbage-collector threads). `game_thread_ms_per_tick` is the busiest thread named `java`, which is the
game's main thread on the stock server.

**Statistics.** Percentiles interpolate linearly between ranks. Per run: n, mean, stdev, min, median, p95, p99, p99.9, max.
Across runs (what `report` prints for a metric): run count, median, min, max, p95 of the per-run values. Tail
percentiles of tick series (p99.9, max) are also given from the series pooled over all runs, because one run of 600
ticks holds a single tick beyond p99.9.

## The gate rule (`compare.py`)

Implements the benchmark gate of the approach document; the thresholds are the harness author's proposal and are
constants at the top of `compare.py`. For each (scenario, condition) that both sides have clean runs for: the ratio
candidate / baseline of each metric (lower is better), using the median over runs and, for the far tail, the pooled
ticks. Metrics: tick cost p50, p95, p99, p99.9 when both sides have exact per-tick cost, else the 1 s window cost p50,
p95, max; game-thread cpu per tick; process cpu per tick; peak resident memory; tick interval p99 and p99.9. A ratio within
1 +/- 10% is "within noise" (the approach document: differences under about 10% are lost in noise); below is
"faster", above is "slower". The gate fails if any metric is slower, passes otherwise, and says so with warnings when
a side has fewer than 5 runs, the scenario file differs, the machine or pinned cpus differ, or the tick rates differ.
The loaded condition is the realistic gate; the quiet one is for comparing designs and catching regressions. Exit status
0 pass, 1 fail, 2 nothing comparable.

## Limits (measured, not hidden)

- Tick cost per tick is not available from the stock server: the Lua clock has 1 ms resolution and the tick events
  fire within a millisecond of each other, so the interval series only shows the server's pacing (10 ticks per second,
  98 to 103 ms), not its work. The stock baseline's cost figures are therefore averages: cpu per tick, game-thread cpu
  per tick, and the 1 s window cost (scheduler nanosecond run time of the game thread divided by ticks in the window).
- The machine is shared. Other agents run game servers and cpu jobs at nice 5 and 19 all the time; pinning keeps our
  server on its cpus but cannot keep others off them, so most runs here are valid but not clean. The unclean reasons and the
  background load are in each result; rerun when the machine is quiet for a clean baseline.
- The JVM compiles and collects garbage in its own threads; `cpu_ms_per_tick` includes them. Warm-up (default 20 s)
  covers most compilation; runs differ in when the compiler and the garbage collector happen to run.
- Server start-up is not benchmarked (about 20 s to ready).


## Update-rate measurement `rates.py` (2026-11-04)

`python3 tools/bench/rates.py run --label NAME [options]` measures how many world updates the stock dedicated server runs per
wall second and how steady they are, with the probe mod `tools/oracle_mod/media/lua/server/PzrRate.lua` (inert unless
`Lua/pzr_rate_scenario.txt` exists). It stamps every call of `OnTickEvenPaused` (always fires), `OnTick` (does not fire on an
empty server with `PauseEmpty=true`), `EveryOneMinute`, `EveryTenMinutes`, `EveryHours` with the wall clock (1 ms resolution),
logs the game's own frame-time multiplier and the world age in game hours at every update, samples the game clock once a wall
second, and prints a counter line into the server log every 100 updates so the log's frame counter (`f:`) can be compared.
Options: `--pause-empty true|false`, `--bots N` (with `--spacing`, `--no-spread`), `--zombies N` (placed by the mod on a ring
of 8 tiles around each player), `--population` (the server's own zombies), `--sleep 1|hold` (asks the server's player objects
to sleep once or on every update), `--stress-cpus LIST --stress-nice N` (busy loops), `--cpus LIST` (server affinity, default
`4-7,20-23`), `--bot-cpus`, `--burn-ms N` (busy wait in every update), `--stall-ms N --stall-every K`, `--warmup-s`, `--measure-s`,
`--repeat`. `matrix CASE...` runs the named cases of `CASES` (`--repeat`, `--prefix`, `--extra ...`); `table [LABEL...]` prints a
markdown row per label with one value per run; `report` prints one line per result file. Results: `.local/rates/<run-id>/`
(`result.json`, `rate_out.jsonl`, `server.log`), gitignored. Bots settle by their own rule (`Fleet` in `rates.py`: at their
place with at least `--min-chunks` chunks; a few chunks beyond the map edge stay pending). Ten bots 150 tiles apart ran the
stock 3 GB server out of heap in 2.5 minutes (`OutOfMemoryError` in the chunk loader thread), so the `bots10` case puts them
24 tiles apart. The client counterpart is `tools/oracle/client_rates.py` ([oracle README](../oracle/README.md)).

## Start-up time to the main menu (`startup_menu.py`, 2026-11-11)

The stock client against `pz-client pzr` (the normal start, the menu), cold boot (the boot that shows the terms screen: a fresh scratch home whose `options.ini` has no
`termsOfServiceVersion`; the script accepts the terms) and hot boot (a later boot from the state the cold boot left, terms accepted). Five rounds of
stock cold, ours cold, stock hot, ours hot, interleaved. Per boot: window exists, first non-black frame, terms dialog, main menu drawn, hover
highlight after a pointer move onto OPTIONS, options screen after a click on it (frames grabbed by `ffmpeg x11grab`, 60 a second, 320x180 grey, picture
rules in the script), resident memory and cpu time of the process, the load average and any `rustc` or `cargo` running. Never builds: it copies the
release binary of `--binary` into the run folder first. Takes `.local/client.lock`, so start it behind the guard:

```
python3 tools/oracle/resource_guard.py run --role startup -- python3 tools/bench/startup_menu.py run --rounds 5 --control
python3 tools/bench/startup_menu.py report .local/bench/startup/<run-id>      # the tables again
python3 tools/bench/startup_menu.py self-test                                  # the picture rules on synthetic frames
```

`--control` adds one hot boot per side per round with no capture (stock: the mod's own stamp of the first menu draw; ours: `--frames 1`, start to exit),
which shows what the capture costs. `--ours-fresh` leaves ours without any options file in the cold boot. Results, key frames and logs:
`.local/bench/startup/<run-id>/` (gitignored). The stock side uses the client mod `tools/oracle_mod/client_mods/pzr_boot` (one console line with
the clock at each boot event). Finding, definitions and what the two sides include: [startup](../../docs/performance/startup.md).
