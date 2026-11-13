# Performance approach

The only intentional difference from the original is speed. Behaviour comes first ([parity workflow](../parity/workflow.md)):
a speed-up that fails its parity harness is not a speed-up.

## Where the original is slow

Measured by PZ_Optimization (its `docs/findings-*.md` and `harness/` are measurement records; spec writers
read them, implementers use only what is written up here or in specs):

- The game thread is the bottleneck. On a dense-zombie scene (Louisville preset, about 2,000 zombies) stock ran
  23.7 fps with the game thread 98% busy.
- Large costs: zombie animation and bone math, per-character update, lighting reads, chunk texture baking,
  world sound propagation, UI Lua draw.

## Directions

1. Data layout: zombies and other crowds in packed component storage so updates are cache-friendly.
2. Parallelism: crowd updates, animation math and lighting reads on worker threads, joined before any Lua
   callback ([architecture](../design/architecture.md)).
3. Native subsystems in Rust: population, pathfinding, lighting ([native subsystems](../design/native-subsystems.md)).
4. Rendering: batching and chunk caching on wgpu; client-side only.

## Learning from PZ_Optimization (owner decision, 2026-11-03; revised the same day)

PZ_Optimization (pzopt) and PZO-Launcher are **reference only**. We read what they changed and why, then build the
same improvements ourselves, clean room, like everything else. Nothing is copied from either: no code, no
configuration, no scripts, no helper utilities. This keeps licensing questions off the project (their licence terms,
and the original game's code inside pzopt's `src/overrides/`, never enter our tree).

The optimisations are still built into the baseline during development, not only in an enhanced build. They are
vanilla: same behaviour, less cost. Anything that changes how the game looks (its visual enhancements) belongs to the
enhanced rendering layer instead ([plan](../plans/enhanced-rendering.md)).

- **Process.** A spec writer reads pzopt's notes and measurements (class F) and, where needed, the original's
  behaviour, and writes an optimisation spec in behaviour terms: which work is wasted, what result must stay the
  same, what the measured cost is. An implementer builds it from the spec and the benchmark, and never opens pzopt
  or its overrides. pzopt's `src/overrides/` is the original's decompiled code with edits, so it is class E and is
  read only by spec writers (Track P authors for ported work).
- **Split by pzopt's own groups.** Its "Optimizations" group (performance, behaviour-preserving) goes into the
  baseline. Its "Enhancements" group (visuals: ambient occlusion, reflections, per-pixel and voxel lighting, HDR,
  upscaling, mirrors, relief and similar) goes to `pz-render-enhanced`. Its "Profiler" group (overlay, sampling)
  is dev tooling, optional.
- **Parity gate.** An optimisation must pass the same parity harness as everything else. Some pzopt changes alter
  behaviour in corner cases (caches, culling, batching); where the harness shows a difference, the optimisation is
  fixed or dropped, not waved through.
- **Credit in docs, not in code.** Because nothing is copied, code carries no pzopt comments. Credit the idea in
  `docs/performance/upstreamed.md` (to create): the pzopt setting that inspired it, what it does, where it lives in
  our code, how it is verified, and the benchmark before and after.
- **Measure ourselves.** pzopt's numbers say where the cost is on the original's Java. Our costs differ (Rust,
  different data layout), so every optimisation needs its own before and after in our benchmark, and some will turn
  out unnecessary.
- **Order of work.** Do it after the baseline subsystem it touches exists and has a harness, so each
  optimisation has a before and after. The biggest items in its notes: zombie animation and bone math on worker
  threads, per-character update costs, lighting reads, chunk texture baking, world sound propagation, UI Lua draw.

## Benchmark gate

Before a subsystem is called done, a benchmark records frame or tick time on fixed scenarios, on the same
machine, against the stock oracle install where applicable. Scenarios to define: dense-horde city walk,
storm weather, long idle with many loaded chunks, and a vehicle drive.

Report tail latency (p99, p99.9), not only means, and CPU and GPU utilisation next to frame time.

Run each benchmark in two conditions and report both. A **quiet** run (nothing else heavy running, checked and
logged) is for comparing designs and catching regressions; differences under about 10% are lost in noise
otherwise. A **loaded** run (a normal desktop with other applications open, and in single player the in-process
server and client sharing the machine) is the realistic gate: the result players would see. Record the load
average and what was running. Do not mix the two when comparing. A run with
visual artefacts or failed validity checks is discarded and the report says so.

## Measured baselines (stock dedicated server, 2026-11-03)

Tool: `tools/bench/` ([README](../../tools/bench/README.md): scenarios, validity, result schema, gate rule). Machine: one
host (AMD Ryzen 9 9950X3D, 16 cores / 32 threads), server pinned to physical cores 12 to 15 (cpus 12-15,28-31), priority 0,
2 GB heap, ZGC, stock install copy. Each run: 20 s warm-up after setup, then 60 s (600 ticks) measured. Figures are medians
over the clean runs of each batch; the range is min to max over runs. The stock server holds 10 ticks per second
(interval p50 100 to 101 ms, p99 102 to 104 ms, max 105 ms in every run), so the cost figures below are what separates
designs; the server cannot report per-tick work, so cost is the game thread's cpu time per tick (scheduler run time
divided by ticks) and the whole process's cpu time per tick (adds the JIT compiler, garbage collector and network threads).

| Scenario | Condition (clean runs) | Game thread ms/tick | 1 s window p95 ms | Process cpu ms/tick | Peak RSS MB |
|---|---|---|---|---|---|
| `idle_empty` | quiet (6) | 0.42 (0.41 to 0.43) | 0.51 | 1.06 (1.00 to 2.72) | 2900 |
| `idle_empty` | loaded (5) | 0.14 (0.14 to 0.17) | 0.21 | 0.87 (0.60 to 0.95) | 2892 |
| `items_containers` | quiet (6) | 1.90 (1.67 to 2.35) | 2.06 | 3.96 (2.25 to 4.54) | 2955 |
| `items_containers` | loaded (5) | 1.99 (1.89 to 2.07) | 2.09 | 2.50 (2.37 to 3.27) | 2945 |
| `lua_compute` | quiet (4 of 8 valid) | 3.05 (2.86 to 3.08) | 3.44 | 3.68 (3.53 to 3.75) | 2980 |

Conditions as run. **Quiet**: nothing added by us; a run is clean when no other game process ran and other processes used
at most 0.5 cpus of the pinned set. The host load average at the start of the clean quiet runs was 6.6 to 12.5 (desktop
apps, other agents' builds); the pinned cpus were 94 to 96% idle. Earlier quiet runs of the same batches, made while
other agents ran 3 to 9 game servers and a cpu benchmark at nice 5 and 19, are valid but unclean (7 of the 13 `idle_empty`,
6 of the 12 `items_containers`, 4 of the 8 `lua_compute` quiet runs) and are left out of these numbers; their results are
kept under `.local/bench/`. **Loaded**: a busy-loop process at nice 19 on each of cpus 8-15,24-31 (half the 32 logical
cpus, covering the server's cpus), started before the server and killed by PID afterwards; load average 17 to 24,
the pinned cpus 0% idle. The stress is at nice 19 and the server at 0, so the server still gets nearly all of its
cpu; what loading changes is cache, memory and frequency state, not the share of cpu time. Observed: the idle server's game thread
costs 0.14 ms per tick loaded against 0.42 ms quiet (cores that never idle stay at full clock and keep warm caches, so the
same wake-up work takes less cpu time), while the heavier `items_containers` shows no difference. Read loaded
figures as "what a player's machine with background load sees", not as slower.

Facts for later comparisons: the stock server loads no chunk and simulates no zombie until a player connects, so the world
scenarios (`idle_chunks`, `zombies_walking`, `items_world`, `players_bots`) are stubs that need a bot; the
three runnable scenarios exercise the fixed update loop, the item and container API and the Lua runtime. Our engine
reports its per-tick work directly, so its numbers are compared with these on cpu per tick and the 1 s window cost until the
stock side can be measured per tick.

Rerun: `python3 tools/bench/bench.py run <scenario> --runs 5 --condition quiet --cpus 12-15,28-31` (and `--condition loaded`),
`python3 tools/bench/bench.py report`; compare an engine with `python3 tools/bench/compare.py --baseline .local/bench/<scenario>
--candidate <results>`. Rerun the baseline when the machine, the oracle install or a scenario file changes.

## Prototype first

The first performance experiment is a headless crowd prototype: population, movement and perception for several
thousand zombies, compared with the oracle for behaviour, then timed. Its result decides how much of the
original's structure can be kept without losing speed.

## Start-up

Time from the start of the process to the main menu, the stock client against `pz-client` with no command, cold and hot boot: [startup](startup.md)
(tool `tools/bench/startup_menu.py`). First measured 2026-11-11; the two sides do different amounts of work, so the page gives no ratio.
