# Scheduler benchmarks: `pz-entities` against itself and against `bevy_ecs`

Role: implementer, Track C (no game material involved: every row is a synthetic schedule). Written and measured 2026-11-12 on the development machine
(AMD Ryzen 9 9950X3D, 16 cores, 32 threads, Linux 7.2.8, `cargo 1.101.0-nightly (2026-09-29)`, edition 2024), release profile of the workspace
(thin LTO, one codegen unit), other agents and desktop applications running (load average 4 to 11, recorded per group; see "Method").
Rule of this page, as for [parity-cost](parity-cost.md): only measured rows and their source.

## Scope (owner, 2026-11-12)

Only **the scheduler** of `pz-entities` is benchmarked: plugins, stages, systems with declared access, the planner (the federated graph), the
executors (serial fast path, pool, auto), fused chains, the commands applied at stage boundaries. The owner's wish of 2026-11-06/07
([ecs.md](../design/ecs.md) 20.9 and 20.10) listed the whole store as well (entities, component storage kinds, queries and filters,
spawn and despawn, lookups, change detection, hierarchy, memory per entity). None of that was ported: the store is `hecs`'s, so it is not measured
here, and the `bevy_ecs` comparison covers the scheduler only. The rows of 11.2 that are about the store (a to k) stay unrun on purpose; what the
crate has and has not is in "What the crate does not have".

## What existed before this change

| Benchmark | Where | Covers | State |
|---|---|---|---|
| `tick` | `crates/core/benches/tick.rs`, results `benches/results-2026-11-07*.txt` | The scheduler on the spike's synthetic ticks: federated planning time, tick with empty systems (real 13/25/500 and stress 50/100/2,000), waves on one thread, pool forced and auto at 2 and 8 threads, chains of 11 empty systems, 8 chains of 4 systems of 20 us, 500 function systems with parameters. One median per row, microseconds, no quantiles, no load recorded, no gates | Kept; its run line, a quick mode and one mislabelled row fixed (see below) |
| `spikes/entity-store` | standalone project, numbers in [spikes/entity-store](../plans/spikes/entity-store.md) | `hecs` as a store: iteration, parallel batches, tag churn, spawn and despawn, lookups, change reporting | Store only; out of scope now, not rerun |
| `entities_bench`, `shard_bench` | the old tree, gone with it (git history only) | The old facade at 100k and 1M entities; movement and perception at 1 to 32 threads | Store and old facade; out of scope |
| `spikes/ecs-core` | removed (git history) | The scheduler spike whose numbers `tick.rs` quotes | Replaced by `tick.rs` |

Correction to the old rows: the row "500 function systems with parameters" of `tick.rs` has 325 systems, not 500 (25 plugins x 13 stages x 1 system per pair: the integer division of 500 by 325 is 1); its 16 us is 49 ns per system, which agrees with the 51 ns per system of the 500-system row below. The row is now labelled with 325. The other `tick` rows of 2026-11-07 agree with today's (real shape 1.02 us then, 1.13 now; stress 4.0 us then, 4.4 now).

What 11.3 still lacked before this change: the grid (stages per tick 1 to 100, systems per stage 0 to 16, work per system, threads), p99 and p99.9, the
hot and cold pool, the break-even of the pool, the printed PASS or FAIL of the gates, a comparison with another scheduler, and a record of the load.

## What exists now

Three bench targets in `crates/core/benches/` (custom harness, `harness = false`; no `criterion`: the quantiles and the warm-up are about 150 lines in
`benches/support/stats.rs`, and a new third-party crate for the harness was not justified):

| Target | Files | What it runs |
|---|---|---|
| `tick` | `tick.rs` | The old row set, unchanged |
| `scheduler` | `scheduler/main.rs` and one module per workload: `idle.rs`, `real_schedule.rs`, `work_grid.rs`, `break_even.rs`, `cold.rs`, `planning.rs`, `commands.rs`, `fusion.rs` (shared: `uniform.rs`, `setups.rs`) | The grid and the gates of 11.3 |
| `vs_bevy` | `vs_bevy/main.rs`, `groups.rs`, `generated_schedule.rs`, `uniform_schedule.rs`, `param_systems.rs`, `param_kinds.rs`, `commands.rs`, `chains.rs`, `inactive.rs`, `component_ids.rs`, `schedule_set.rs`, `compare.rs` | The same workloads, built for pz-entities and for bevy's `Schedule`, side by side |

Support: `benches/support/stats.rs` (harness: warm-up, samples, quantiles, tables, gates), `tests/support/synthetic.rs` (the generated schedules, as before;
one new body, `Body::Spin`, a busy loop of known length), `benches/summarize.py` (median and spread of repeated runs).

**Run.** From the repository root:

```
cargo bench -p pz-entities --manifest-path crates/Cargo.toml                    # all three targets, about 4 minutes
cargo bench -p pz-entities --manifest-path crates/Cargo.toml -- --quick         # the same with small budgets, under a minute
cargo bench -p pz-entities --manifest-path crates/Cargo.toml --bench scheduler  # one target (about 95 s; the gates are at its end)
cargo bench -p pz-entities --manifest-path crates/Cargo.toml --bench scheduler -- --only plan_shape   # one group of the target
python3 crates/core/benches/summarize.py run1.txt run2.txt run3.txt             # median and spread of repeated runs
```

**Harness.** A case is warmed up (100 ms), then sampled until 3,000 samples or 400 ms have passed (at least 5 samples; quick mode 200 samples or 40 ms). A sample
is one tick, or the mean of a batch of ticks when a tick is shorter than 10 us (the batch size is in the last column: `samples x ticks`). Rows give p50,
the quartiles, p99 and p99.9 of the samples; a quantile is printed only when there are enough samples for it to mean anything (`-` otherwise, in particular
p99.9 below 1,000 samples). For a batched case the tail is the tail of batch means. The cold pool is sampled after a 16 ms sleep before every sample
(a 60 Hz loop), 120 samples. Every group prints the load average at its start.

## What the crate does not have (so these rows do not exist)

- **Change detection**: none (no change ticks, no cursors). `hecs` has none. The "change cursors for three consumers at 5% churn" group of 11.2 (i) has nothing to measure.
- **Events**: none in the crate (the typed handoffs are the channel between systems, measured in the chain rows). The "events per stage" parameter of 11.3 has no
  counterpart; `bevy_ecs` has messages and observers, unmeasured for that reason.
- **Hierarchy and relationships**: none (`hecs` has none).
- **A single planner next to the federated graph**: only the federated graph exists (the planner of the cutover). The go or no-go of 11.3 compares it with a *single
  planner built from the same public pieces*: all nodes of a stage compiled as one local graph and planned alone (`planning.rs`). That is what the gate "plans equal" uses.
- **The hand-ordered phase list and "waves on a spin-then-park pool"**: not in the crate (the old executors are gone); the serial fast path, the wave order on one thread
  and the rayon pool are.
- **Work of 1 ms per system** is in the independent-systems grid and not in the real-shaped schedule (500 ms per tick serial); **commands 1,000 per stage** is the
  largest count (no 10,000).

## Method and fairness

- **Machine and time.** One machine, one day (2026-11-12), the same binary for both schedulers (`vs_bevy` runs both in one process, or in a child process per worker count).
  The machine was not quiet: desktop applications and other agents' builds ran throughout (load average 4 to 11). The load average at the start of every group is
  printed in the raw files; the batch script waited up to 5 minutes before each run for the one-minute load to fall below 6.5 and went on if it did not. Three
  runs of each target; the tables give the **median of the three p50s and, in brackets, the spread (smallest to largest)**. A row whose spread is
  more than 20% of its median is marked `~`.
- **Release profile** of the workspace (`lto = "thin"`, `codegen-units = 1`), `rayon` 1.12.0 and `hecs` 0.11.2 as in the crate, `bevy_ecs` 0.20.1 with
  `default-features = false, features = ["std", "async_executor", "multi_threaded"]` and `bevy_tasks` 0.20.1 (only to set the pool size). Neither side is tuned: pz-entities with
  its defaults (`Serial`, `Pool`, `Auto` as chosen per row), bevy with `Schedule::new`, default build settings (auto sync points on, ambiguity checks off) and one of
  its two executors.
- **The same workloads.** One generator (`tests/support/synthetic.rs`) makes the schedules: stages, plugins, systems with random declared reads and writes of components
  and channels, ordering sets (`before`, `after`, `in set`) and handoffs (a producer and a consumer that runs after it). The pz side builds plugins that add `ClosureSystem`s
  with that access; the bevy side builds one `Schedule` per stage whose systems are queries over component ids that read and write exactly the same numbers
  (one component id per generated component or channel, 512 types made at compile time because making one at run time needs `unsafe`), put in the same ordering
  sets, with a handoff as an ordering after the producer. The bevy side asserts that it has as many systems as the generated schedule. Work is a spin loop of dependent
  multiplications, calibrated per process (about 1,370 iterations per microsecond), the same loop on both sides, so "1 us" means one microsecond of work on both.
  The world has a few hundred entities at most (one for the parameter rows, 500 for the commands), so the store does not decide any row.
- **Parameter rows.** The generated systems of the other rows take no real parameters on the pz side (a closure with hand-written access) and one
  query parameter on the bevy side (it carries the access). To compare real parameter fetching there are the rows "500 function systems" and "One kind of parameter": the
  same six functions for both, `Res`, `ResMut`, `Query<&C>`, `Query<&mut C>`.
- **Threads.** Bevy's multi-threaded executor takes its worker count from a pool made once per process, so the multi-threaded rows run in a child process per
  count (1, 2, 8). pz-entities uses `rayon`'s pool with the same count (`set_threads`). As far as the two crates' code reads, bevy's calling thread also runs tasks (its scope takes an external executor) while the calling thread of pz-entities waits for rayon's workers
  (`in_place_scope` from a thread outside the pool); not measured. So "8 threads" is 8 workers on both sides, possibly 9 busy threads for bevy and 8 for pz-entities. Rows labelled `pz pool` send every stage to the pool; `pz auto`
  is the executor the plan recommends (a stage stays on the calling thread until its measured serial time passes 40 us). Bevy has no such choice: its multi-threaded executor
  is always the pool.
- **Where the comparison is not like with like**, stated per row where it matters, and here once: (1) the pz plan is computed once at startup and conflicts are oriented
  there; bevy decides conflicts at run time, in the executor, so two conflicting systems that are not ordered run in an order the graph does not fix (pz: always
  the order of the reference run); (2) bevy tracks change ticks per system run and checks them per schedule run, pz has no change detection; (3) bevy inserts sync points
  (`ApplyDeferred`) automatically between a system with commands and what follows it, pz applies commands at the end of the stage; (4) bevy checks for ambiguities only if
  asked (off here), pz has none to check because conflicts are ordered; (5) pz-entities has plugins (a type with dependencies that registers systems), `bevy_ecs` has none, so
  its systems are added to schedules directly and "25 plugins" is only the order in which they were added; (6) a bevy schedule per stage is the idiomatic layout
  (`bevy_app`'s `Main` runs schedules in sequence); one big schedule with the stages as chained sets was not measured; (7) bevy systems return a `Result`
  and pass through its error handling; (8) pz systems run behind one uncontended mutex under the pool (and none on the serial path).
- **What the numbers are not.** Not a verdict on `bevy_ecs`, which does much that pz-entities does not (observers, change detection, relationships, required components, a
  store with sparse and table storage). They say what the ported scheduler layer costs in the shapes of the plan, and what a mature scheduler costs on the same ones.

## Results

Medians of the p50 of three runs, spread in brackets (smallest to largest p50 of the three), `~` where the spread is over a fifth of the median. The raw runs, the load
average at the start of each, and the summaries are in `crates/core/benches/results-2026-11-12-*`: runs 1 and 2 of both targets started at a one-minute load of 5.5 to 7.4,
run 3 of the `scheduler` target at 10.6 (other agents' builds and probes), run 3 of `vs_bevy` at 6.4 (its first minute; the five-minute load was 9 to 10). No run was on a quiet machine
(the best load was 5.5, desktop applications and an agent); `Parsec` and the like were not checked. Tails (p99, p99.9) are in the raw runs. A loaded machine
hurts the pool rows most (they depend on waking threads); the one-thread rows hardly move (their spread is a few percent).

### The gates of ecs.md 11.3

| gate | run 1 | run 2 | run 3 | limit | verdict (all three runs) |
|---|---:|---:|---:|---|---|
| boundary with nothing to apply, serial (100 stages x 1 empty system, per stage; includes the system's own dispatch) | 5 ns | 5 ns | 5 ns | at most 200 ns | PASS |
| tick overhead, empty systems, 13 stages x 4 systems, 1 thread (serial) | 137 ns | 144 ns | 137 ns | at most 100.00 us | PASS |
| tick overhead, empty systems, 13 stages x 4 systems, 8 threads (auto) | 148 ns | 154 ns | 154 ns | at most 200.00 us | PASS |
| tick overhead, empty systems, 13 stages x 4 systems, 8 threads (every stage forced to the pool) | 43.78 us | 50.37 us | 38.36 us | at most 200.00 us | PASS |
| tick overhead, empty systems, real: 13 stages, 25 plugins, 500 systems, 1 thread (serial) | 1.10 us | 1.11 us | 1.13 us | at most 100.00 us | PASS |
| tick overhead, empty systems, real: 13 stages, 25 plugins, 500 systems, 8 threads (auto) | 1.14 us | 1.14 us | 1.14 us | at most 200.00 us | PASS |
| tick overhead, empty systems, real: 13 stages, 25 plugins, 500 systems, 8 threads (every stage forced to the pool) | 313.74 us | 296.70 us | 309.77 us | at most 200.00 us | FAIL |
| break-even of the pool (pool 2 threads): smallest serial work per stage from which it beats the serial path at every larger size | 10 us | 5 us | 10 us | at most 100 us (the plan expects 50 to 100) | PASS |
| break-even of the pool (pool 8 threads): smallest serial work per stage from which it beats the serial path at every larger size | 10 us | 5 us | 10 us | at most 100 us (the plan expects 50 to 100) | PASS |
| break-even of the pool (auto 8 threads): smallest serial work per stage from which it beats the serial path at every larger size | 80 us | 40 us | 40 us | at most 100 us (the plan expects 50 to 100) | PASS |
| federated startup at the real count: compile and stitch every stage | 270.14 us | 280.73 us | 271.08 us | at most 50.00 ms | PASS |
| federated startup at the real count: whole App::finish | 661.13 us | 672.43 us | 664.00 us | at most 50.00 ms | PASS |
| one plugin's recompile at the real count (its graphs and the restitch of every stage) | 231.96 us | 241.12 us | 234.19 us | at most 5.00 ms | PASS |
| federated plan equal to the single planner's (order R, edges, waves, tasks), real: the tick overhead is then the single planner's, inside 20% or 15 us | 13 of 13 stages equal | 13 of 13 stages equal | 13 of 13 stages equal | all stages equal, so the tick cost and the state are the single planner's | PASS |
| federated plan equal to the single planner's (order R, edges, waves, tasks), stress: the tick overhead is then the single planner's, inside 20% or 15 us | 50 of 50 stages equal | 50 of 50 stages equal | 50 of 50 stages equal | all stages equal, so the tick cost and the state are the single planner's | PASS |
| state hash equal at 1, 2 and 8 threads (real schedule, mixing bodies, 50 ticks) | equal | equal | equal | all equal | PASS |
| 20 inactive plugin schedules together (tick with them minus tick without, p50) | 107 ns | 117 ns | 117 ns | at most 5.00 us | PASS |
| a system of a fused chain over the same step in one merged function (64 empty systems; the larger of the serial path and the 1-thread pool) | 2 ns | 2 ns | 2 ns | at most 50 ns | PASS |
| a dead chain of 11 systems | 35 ns | 36 ns | 33 ns | at most 500 ns | PASS |

Reading, with the runs agreeing on every verdict:

- **Go for the federated graph, confirmed at the real and the stress count.** Startup, stitch and compile of the real schedule take 0.27 ms against a limit of 50 ms (the whole
  `App::finish`, plugin construction included, 0.66 ms); one plugin's recompile 0.23 ms against 5 ms; twenty inactive plugin schedules cost 0.11 us together against 5 us; the
  plan of the federated graph equals the single planner's in every stage of both schedules (order R, edges, waves, fused tasks), so the tick cost is the single planner's; the state hash of
  the mixing schedule is equal on the serial path and at 2 and 8 threads (pool and auto); the tick overhead with empty systems is 1.1 us at the real count and 4.4 us at the stress
  count on one thread, and the same under `Auto` at 8 threads. Compile plus stitch costs 0.27 ms federated against 0.29 ms for the single planner at the real count, and 1.6 ms against 1.2 ms
  at the stress count (a note, not a gate). One plugin's recompile is almost all restitch (0.22 of 0.23 ms): the stitch of every stage is redone, also the stages the plugin has no
  system in; restitching only the stages it touches would save the rest (a generated plugin has systems in most stages, so the saving here would be small; not needed: the recompile is already 20 times under its limit).
- **The only FAIL** is the 8-thread gate when *every stage is forced onto the pool*: 297 to 314 us for the real schedule against a limit of 200 us (the 13-stage by 4-system list passes
  at 38 to 50 us). That configuration is the cost of 132 pool barriers (see "Plan shape"), about 2.3 us each; the executor the plan recommends, `Auto`, and the default, `Serial`, pass
  with a wide margin (1.1 us). The gate text says "at 8 threads" without saying which executor; see "Needs owner review" in the queue.
- **The break-even** of the pool for a stage of four independent systems is 5 to 10 us of serial work for two and eight workers (the smallest size from which the pool wins at every larger size),
  below the 50 to 100 us the plan expected; `Auto` switches at about 40 us (its threshold is 40 us), so it leaves stages of 10 to 40 us on one thread that the pool would run
  1.2 to 2.2 times faster. A stage of one system never profits (it never goes to the pool).

### Headline: pz-entities against bevy_ecs

| workload | pz-entities | bevy_ecs | bevy / pz | notes |
|---|---:|---:|---:|---|
| Idle tick, real shape (13 stages, 25 plugins, 500 empty systems), 1 thread | 1.13 us | 5.59 us | 4.95 | serial fast path against single-threaded executor; no parameters |
| Idle tick, stress shape (50 stages, 100 plugins, 2,000 empty systems), 1 thread | 4.42 us | 25.30 us | 5.72 | same |
| 500 function systems with `Res`, `ResMut`, `Query` parameters, 1 thread | 25.43 us | 10.71 us | 0.42 | every system has a query parameter; see "One kind of parameter" |
| 520 systems with one `Query<&C>` each, 1 thread | 18.01 us | 6.84 us | 0.38 | bare `hecs` gives 17.7 us fresh, 5.0 us prepared |
| Commands: 1,000 overwrites recorded in each of 13 stages and applied at each boundary, 1 thread | 667.95 us | 211.71 us | 0.32 | 13,000 commands per tick |
| Startup of the real schedule (build every plugin or system, plan every stage) | 639.37 us | 1.65 ms | 2.58 | bevy: add systems and `initialize` 13 schedules |
| Add one plugin (about 20 systems) to a built real schedule | 232.71 us | 751.51 us | 3.23 | pz: local recompile and restitch of every stage |
| Real-shaped schedule, 20 us per system, 1 thread (serial work 10 ms) | 10.03 ms | 10.05 ms | 1.00 | equal: the executors add nothing visible on top of 10 ms |
| Real-shaped schedule, 20 us per system, 8 workers, pz pool against bevy | 3.89 ms | 2.76 ms | 0.71 | bevy faster; plan has 132 waves (see "Plan shape") |
| 13 stages x 4 independent systems of 1 us, 8 workers, pz pool against bevy | 64.12 us | 138.40 us | 2.16 | every stage on the pool on both sides |
| 13 stages x 4 empty systems, 8 workers, pz pool against bevy | 53.51 us | 76.64 us | 1.43 | the wake-up cost of a pool, both sides; pz `Auto` stays serial: 149 ns |

The workloads are the same on both sides and are described under "Method and fairness". Ratio above 1: `bevy_ecs` takes longer.

### The scheduler suite on pz-entities alone

Empty, independent systems; time of one whole tick, so the cost of a stage boundary is a row's value divided by its stage count (a stage with no systems is not entered: 1 ns).

**serial** (p50 of one tick; rows: stages per tick, columns: systems per stage)

| stages \ systems | 0 | 1 | 4 | 16 |
|---|---:|---:|---:|---:|
| 1 | 10 ns | 12 ns | 18 ns | 39 ns |
| 13 | 21 ns | 74 ns | 147 ns | 494 ns |
| 24 | 31 ns | 129 ns | 264 ns | 947 ns |
| 50 | 58 ns | 255 ns | 618 ns | 1.98 us |
| 100 | 108 ns | 541 ns | 1.23 us | 4.17 us |

**pool 8 threads** (p50 of one tick; rows: stages per tick, columns: systems per stage)

| stages \ systems | 0 | 1 | 4 | 16 |
|---|---:|---:|---:|---:|
| 1 | 10 ns | 13 ns | 3.06 us | 8.48 us |
| 13 | 21 ns | 94 ns | 38.85 us | 113.52 us |
| 24 | 31 ns | 164 ns | 75.90 us | 214.90 us |
| 50 | 60 ns | 370 ns | 147.97 us | 597.24 us |
| 100 | 107 ns | 791 ns | 295.09 us | 841.42 us |

A system costs about 2.5 ns on the serial path (a call through a pointer, no parameters); a boundary with nothing to apply costs about 1 ns plus one flag check (gate: 5 ns including one system).
Sent to the pool, a stage with two or more systems costs about 3 us with 4 systems on 8 workers and 8.5 us with 16 systems (100 stages by 16 systems: 0.84 ms).

Speed-up over the serial fast path (serial p50 divided by the setup's p50; 13 stages, independent systems; above 1 the pool pays; the first column is the serial time of a tick):

| systems per stage | work per system | serial p50 | pool 1 thread | pool 2 threads | pool 8 threads | auto 8 threads |
|---:|---|---:|---:|---:|---:|---:|
| 1 | empty | 74 ns | 0.79 | 0.79 | 0.79 | 0.88 |
| 1 | 1 us | 12.94 us | 1.00 | 1.00 | 1.00 | 1.00 |
| 1 | 20 us | 257.83 us | 1.00 | 0.99 | 0.99 | 1.00 |
| 1 | 100 us | 1.30 ms | 1.01 | 1.01 | 1.00 | 0.98 |
| 1 | 1 ms | 13.21 ms | 1.00 | 1.00 | 1.00 | 1.01 |
| 4 | empty | 147 ns | 0.004 | 0.004 | 0.004 | 0.93 |
| 4 | 1 us | 51.51 us | 0.78 | 0.88 | 0.82 | 1.00 |
| 4 | 20 us | 1.04 ms | 1.26 | 1.70 | 2.89 | 2.42 |
| 4 | 100 us | 5.26 ms | 1.31 | 1.93 | 3.21 | 3.31 |
| 4 | 1 ms | 52.03 ms | 1.33 | 2.00 | 3.83 | 3.80 |
| 16 | empty | 529 ns | 0.008 | 0.007 | 0.003 | 1.01 |
| 16 | 1 us | 208.65 us | 0.86 | 1.34 | 2.77 | 1.02 |
| 16 | 20 us | 4.14 ms | 1.03 | 1.88 | 5.67 | 5.59 |
| 16 | 100 us | 20.66 ms | 1.07 | 1.93 | 6.86 | 7.05 |
| 16 | 1 ms | 209.41 ms | 1.06 | 2.01 | 7.70 | 7.65 |

A stage of one system never goes wide (rows with 1 system: 1.00, and 0.79 for the empty one, which is the cost of the pool's bookkeeping without any wake-up). On 8 workers the speed-up of 16
systems of 20 us or more is 5.7 to 7.7 (of 8); 4 systems reach 2.9 to 3.8 (of 4). `Auto` stays serial while a stage has less than about 40 us of work (16 systems of 1 us: 1.02) and reaches the pool's speed-up above (16 x 20 us: 5.59 against 5.67; 4 x 20 us: 2.42 against 2.89).

The break-even sweep (one stage of four independent systems, total serial work in the first column; p50 of a tick of one stage):

| serial work in the stage | serial | pool 2 threads | pool 8 threads | auto 8 threads |
|---:|---:|---:|---:|---:|
| 2 us | 1.98 us (1.98 us to 2.00 us) | 2.80 us (2.67 us to 3.46 us) ~ | 3.75 us (3.19 us to 4.24 us) ~ | 2.00 us (1.98 us to 2.04 us) |
| 5 us | 5.03 us (5.02 us to 5.03 us) | 5.29 us (4.09 us to 10.05 us) ~ | 5.45 us (4.67 us to 6.09 us) ~ | 5.02 us (4.94 us to 5.14 us) |
| 10 us | 10.01 us (9.99 us to 10.03 us) | 7.96 us (7.96 us to 8.05 us) | 8.23 us (6.66 us to 8.30 us) | 9.96 us (9.89 us to 10.29 us) |
| 20 us | 19.83 us (19.80 us to 19.98 us) | 13.52 us (13.20 us to 16.29 us) ~ | 13.55 us (9.99 us to 15.25 us) ~ | 19.98 us (19.76 us to 20.33 us) |
| 40 us | 40.35 us (39.55 us to 40.46 us) | 23.82 us (22.97 us to 27.64 us) | 18.70 us (18.39 us to 25.19 us) ~ | 23.25 us (20.31 us to 38.76 us) ~ |
| 80 us | 79.23 us (79.15 us to 80.53 us) | 44.14 us (43.69 us to 45.28 us) | 27.81 us (27.71 us to 38.72 us) ~ | 32.43 us (28.64 us to 37.37 us) ~ |
| 160 us | 160.50 us (158.26 us to 161.94 us) | 85.90 us (83.96 us to 88.35 us) | 52.94 us (48.94 us to 54.25 us) | 50.11 us (49.33 us to 53.86 us) |
| 320 us | 317.64 us (316.73 us to 323.35 us) | 166.53 us (164.42 us to 170.02 us) | 96.06 us (94.93 us to 102.32 us) | 98.48 us (95.48 us to 104.05 us) |

Hot and cold pool (13 stages x 4 independent systems; cold: a 16 ms sleep before each sample, as a 60 Hz loop leaves the workers idle):

| case | p50 |
|---|---:|
| empty per system, serial, hot | 147 ns (146 ns to 148 ns) |
| empty per system, serial, cold | 1.26 us (1.23 us to 4.15 us) ~ |
| empty per system, pool 2 threads, hot | 36.21 us (30.75 us to 37.59 us) |
| empty per system, pool 2 threads, cold | 53.09 us (49.95 us to 56.23 us) |
| empty per system, pool 8 threads, hot | 41.69 us (40.79 us to 44.56 us) |
| empty per system, pool 8 threads, cold | 162.99 us (110.02 us to 257.87 us) ~ |
| 20 us per system, serial, hot | 1.04 ms (1.03 ms to 1.04 ms) |
| 20 us per system, serial, cold | 1.07 ms (1.05 ms to 1.26 ms) |
| 20 us per system, pool 2 threads, hot | 589.44 us (584.80 us to 594.31 us) |
| 20 us per system, pool 2 threads, cold | 665.88 us (627.17 us to 724.59 us) |
| 20 us per system, pool 8 threads, hot | 368.62 us (352.34 us to 466.98 us) ~ |
| 20 us per system, pool 8 threads, cold | 737.23 us (649.56 us to 752.36 us) |
| 100 us per system, serial, hot | 5.20 ms (5.11 ms to 5.21 ms) |
| 100 us per system, serial, cold | 5.27 ms (5.19 ms to 6.09 ms) |
| 100 us per system, pool 2 threads, hot | 2.70 ms (2.67 ms to 2.73 ms) |
| 100 us per system, pool 2 threads, cold | 2.76 ms (2.69 ms to 2.79 ms) |
| 100 us per system, pool 8 threads, hot | 1.49 ms (1.49 ms to 1.53 ms) |
| 100 us per system, pool 8 threads, cold | 1.91 ms (1.88 ms to 2.23 ms) |

A cold pool at 8 workers costs 120 to 420 us more per tick than a hot one (empty: 163 us against 42 us; 20 us per system: 737 us against 369 us; 100 us: 1.91 ms against 1.49 ms), more as the work grows, because the workers
wake up late and the tick ends later. Cold, eight workers (737 us) are slower than hot two workers (589 us) and still faster than serial (1.04 ms). At two workers the penalty is 17 to 77 us. Serial is unaffected.

Planning (single thread):

| case | p50 |
|---|---:|
| real: App::finish (build plugins, compile, stitch, fuse) | 664.00 us (661.13 us to 672.43 us) |
| real: compile every local graph | 54.22 us (54.13 us to 55.95 us) |
| real: stitch every stage (federated master) | 216.86 us (216.01 us to 224.77 us) |
| real: single planner, compile and plan every stage as one graph | 290.84 us (289.61 us to 301.37 us) |
| real: one plugin's recompile (its graphs in every stage) and restitch of every stage | 234.19 us (231.96 us to 241.12 us) |
| stress: App::finish (build plugins, compile, stitch, fuse) | 3.53 ms (3.41 ms to 3.53 ms) |
| stress: compile every local graph | 283.33 us (274.24 us to 291.03 us) |
| stress: stitch every stage (federated master) | 1.31 ms (1.28 ms to 1.32 ms) |
| stress: single planner, compile and plan every stage as one graph | 1.21 ms (1.18 ms to 1.22 ms) |
| stress: one plugin's recompile (its graphs in every stage) and restitch of every stage | 1.37 ms (1.37 ms to 1.38 ms) |
| 13 stages x 4 systems, no inactive plugin | 145 ns (136 ns to 145 ns) |
| same and 20 inactive plugins of 4 systems (run condition false) in stage 0 | 253 ns (252 ns to 262 ns) |

Plan shape (counts only; the bounds are in units of one system's work, see `benches/scheduler/plan_shape.rs`):


| schedule | systems | waves (all stages) | widest wave | longest paths (sum over stages) | threads | wave bound | path bound | wave bound / path bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| real | 500 | 132 | 15 | 132 | 2 | 281 | 253 | 1.11 |
| real | 500 | 132 | 15 | 132 | 8 | 146 | 132 | 1.11 |
| real | 500 | 132 | 15 | 132 | 32 | 145 | 132 | 1.10 |
| stress | 2000 | 379 | 25 | 379 | 2 | 1091 | 1012 | 1.08 |
| stress | 2000 | 379 | 25 | 379 | 8 | 480 | 380 | 1.26 |
| stress | 2000 | 379 | 25 | 379 | 32 | 445 | 379 | 1.17 |


The generated real schedule has 500 systems in 132 waves (about 4 per wave, at most 15), and the longest path through the plan's edges (explicit, handoff and conflict edges) is also 132 systems:
the plan is deep, not wide, so even a perfect scheduler could not run it more than 3.8 times faster than serial. The barriers between waves cost little in lost overlap (wave bound against path
bound: 1.11 at 2 and 8 threads, 1.08 to 1.26 for the stress shape); what they cost is a pool dispatch each.

Commands at stage boundaries (500 entities, serial fast path):

| case | p50 |
|---|---:|
| 13 stages, 0 overwrites recorded in each, applied at each boundary | 237 ns (233 ns to 238 ns) |
| 13 stages, 10 overwrites recorded in each, applied at each boundary | 6.87 us (6.67 us to 6.89 us) |
| 13 stages, 1000 overwrites recorded in each, applied at each boundary | 659.54 us (649.49 us to 667.43 us) |
| 0 spawns in stage 0, 0 despawns in stage 1 | 39 ns (37 ns to 40 ns) |
| 10 spawns in stage 0, 10 despawns in stage 1 | 876 ns (874 ns to 881 ns) |
| 1000 spawns in stage 0, 1000 despawns in stage 1 | 85.76 us (85.12 us to 86.12 us) |

Chains of single-purpose systems with handoffs (selected rows; all rows are in the raw files). A system of a fused chain costs 1.9 to 2.5 ns over the same step inside one merged function on the serial
path and on the one-worker pool (gate: 50 ns); a chain of 64 empty systems takes 160 to 180 ns whether fused or not on one worker; unfused on the pool each system is its own task (243 ns). A dead chain of 11 systems
(the first produces nothing, the other ten are skipped because their input is empty) takes 35 ns.

| case | p50 |
|---|---:|
| 16 systems x empty per system: merged into one system, serial | 14 ns (14 ns to 14 ns) |
| 16 systems x empty per system: chain, serial fast path | 39 ns (39 ns to 39 ns) |
| 16 systems x empty per system: merged into one system, pool 1 thread | 16 ns (16 ns to 16 ns) |
| 16 systems x empty per system: chain, pool 1 thread, fused into one task | 43 ns (42 ns to 43 ns) |
| 16 systems x empty per system: chain, pool 1 thread, every system its own task | 66 ns (65 ns to 67 ns) |
| 16 systems x empty per system: chain, pool 8 threads, fused | 43 ns (43 ns to 43 ns) |
| 64 systems x empty per system: merged into one system, serial | 23 ns (23 ns to 23 ns) |
| 64 systems x empty per system: chain, serial fast path | 176 ns (171 ns to 177 ns) |
| 64 systems x empty per system: merged into one system, pool 1 thread | 24 ns (24 ns to 24 ns) |
| 64 systems x empty per system: chain, pool 1 thread, fused into one task | 162 ns (159 ns to 166 ns) |
| 64 systems x empty per system: chain, pool 1 thread, every system its own task | 243 ns (239 ns to 246 ns) |
| 64 systems x empty per system: chain, pool 8 threads, fused | 160 ns (160 ns to 162 ns) |
| dead chain of 11 systems (first produces nothing, the rest skip), serial | 35 ns (33 ns to 36 ns) |

### Against bevy_ecs, one thread

pz-entities serial fast path against bevy's single-threaded executor. Both build the same systems with the same access; where the other tables use closures without parameters on the pz side, the
next two tables use real function systems on both.

**Idle tick, empty systems:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems [serial] | 137 ns (136 ns to 137 ns) | 723 ns (714 ns to 725 ns) | 5.28 |
| real: 13 stages, 25 plugins, 500 systems [serial] | 1.13 us (1.13 us to 1.14 us) | 5.59 us (5.54 us to 5.68 us) | 4.95 |
| stress: 50 stages, 100 plugins, 2,000 systems [serial] | 4.42 us (4.40 us to 4.55 us) | 25.30 us (25.27 us to 28.07 us) | 5.72 |

**500 function systems with parameters** (`Res`, `ResMut`, `Query<&C>`, `Query<&mut C>`; one registration per (plugin, stage) pair plus 175 second systems, 25 plugins x 13 stages; the same six functions for both):

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 500 function systems [serial] | 25.43 us (24.73 us to 25.88 us) | 10.71 us (10.67 us to 10.90 us) | 0.42 |

**One kind of parameter** (520 identical systems, 13 stages of 40) and the same query as bare `hecs` code, to tell where the cost sits:

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| no parameter | 735 ns (727 ns to 762 ns) | 4.73 us (4.67 us to 4.93 us) | 6.44 |
| Res<T> | 4.41 us (4.40 us to 4.45 us) | 5.69 us (5.69 us to 5.85 us) | 1.29 |
| ResMut<T> | 4.45 us (4.39 us to 4.57 us) | 5.99 us (5.94 us to 6.19 us) | 1.35 |
| Query<&C> and a count | 18.01 us (17.58 us to 18.32 us) | 6.84 us (6.82 us to 6.91 us) | 0.38 |
| Query<&mut C> and a count | 18.03 us (17.89 us to 18.21 us) | 7.00 us (6.82 us to 7.06 us) | 0.39 |

| case | p50 |
|---|---:|
| fresh query borrow each time (`world.query::<&C>()`) | 17.73 us (17.15 us to 18.15 us) |
| prepared query (`PreparedQuery`, matches cached) | 5.02 us (5.00 us to 5.05 us) |

Reading: with no parameter a pz system costs 1.4 ns and a bevy system 9 ns; a `Res` or `ResMut` adds 7 ns in pz and 2 ns in bevy, so with one resource the two are within 30%; a query parameter adds 33 ns in pz and
4 ns in bevy. The pz query parameter costs exactly what a fresh query of the store costs outside any scheduler (17.7 us for 520), and a prepared query of the store costs 5.0 us:
the port rebuilds its query's match against every table on every run, bevy keeps a query state per system.

**Independent systems with work** (13 stages):

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 4 systems x empty per stage [serial] | 148 ns (146 ns to 148 ns) | 690 ns (688 ns to 711 ns) | 4.66 |
| 4 systems x 1 us per stage [serial] | 51.77 us (51.72 us to 52.35 us) | 52.62 us (51.65 us to 52.78 us) | 1.02 |
| 4 systems x 20 us per stage [serial] | 1.04 ms (1.03 ms to 1.04 ms) | 1.03 ms (1.03 ms to 1.04 ms) | 0.99 |
| 4 systems x 100 us per stage [serial] | 5.22 ms (5.05 ms to 5.23 ms) | 5.20 ms (5.14 ms to 5.23 ms) | 1.00 |
| 16 systems x empty per stage [serial] | 503 ns (497 ns to 512 ns) | 2.41 us (2.41 us to 2.43 us) | 4.79 |
| 16 systems x 1 us per stage [serial] | 205.59 us (200.52 us to 211.53 us) | 206.89 us (204.28 us to 210.15 us) | 1.01 |
| 16 systems x 20 us per stage [serial] | 4.12 ms (4.06 ms to 4.28 ms) | 4.14 ms (4.08 ms to 4.23 ms) | 1.00 |
| 16 systems x 100 us per stage [serial] | 20.33 ms (20.21 ms to 21.49 ms) | 20.67 ms (20.33 ms to 21.02 ms) | 1.02 |

**The real-shaped schedule with work** (conflicts, ordering sets, handoffs):

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 us per system [serial] | 501.19 us (500.18 us to 503.78 us) | 502.03 us (501.88 us to 506.63 us) | 1.00 |
| 20 us per system [serial] | 10.03 ms (9.89 ms to 10.13 ms) | 10.05 ms (10.00 ms to 10.11 ms) | 1.00 |

**Chains:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 chains of 11 systems, empty per system [serial] | 28 ns (27 ns to 28 ns) | 107 ns (107 ns to 111 ns) | 3.82 |
| 1 chains of 64 systems, empty per system [serial] | 147 ns (146 ns to 152 ns) | 581 ns (577 ns to 593 ns) | 3.95 |
| 8 chains of 4 systems, 20 us per system [serial] | 640.42 us (621.57 us to 646.44 us) | 641.13 us (621.99 us to 652.30 us) | 1.00 |

**Commands** (13 stages, one system each recording overwrites of an existing component of 500 entities, applied at each boundary; spawns in stage 0 and despawns of them in stage 1):

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages, 0 overwrites recorded in each [serial] | 235 ns (235 ns to 239 ns) | 348 ns (338 ns to 350 ns) | 1.48 |
| 13 stages, 10 overwrites recorded in each [serial] | 6.99 us (6.74 us to 7.09 us) | 2.56 us (2.55 us to 2.62 us) | 0.37 |
| 13 stages, 1000 overwrites recorded in each [serial] | 667.95 us (645.46 us to 683.99 us) | 211.71 us (210.44 us to 227.48 us) | 0.32 |
| 0 spawns in stage 0, 0 despawns in stage 1 [serial] | 37 ns (36 ns to 42 ns) | 47 ns (47 ns to 49 ns) | 1.27 |
| 10 spawns in stage 0, 10 despawns in stage 1 [serial] | 904 ns (903 ns to 912 ns) | 485 ns (477 ns to 512 ns) | 0.54 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [serial] | 87.45 us (86.38 us to 89.31 us) | 40.65 us (39.98 us to 43.17 us) | 0.46 |

**Building the schedule:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| real: startup (build every plugin or system, plan every stage) | 639.37 us (625.07 us to 667.22 us) | 1.65 ms (1.61 ms to 1.71 ms) | 2.58 |
| real: add one plugin (about 20 systems) after the first build: pz recompiles its graphs and restitches; bevy rebuilds every schedule | 232.71 us (228.99 us to 339.36 us) ~ | 751.51 us (746.63 us to 1.11 ms) ~ | 3.23 |
| real: add one plugin after the first build: pz builds everything again (App::finish; the app has no other way) | 639.37 us (625.07 us to 667.22 us) | 751.51 us (746.63 us to 1.11 ms) ~ | 1.18 |
| stress: startup (build every plugin or system, plan every stage) | 3.47 ms (3.41 ms to 3.74 ms) | 6.95 ms (6.60 ms to 7.45 ms) | 2.00 |

**Systems that never run** (a false run condition):

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems, without them | 137 ns (136 ns to 141 ns) | 734 ns (721 ns to 751 ns) | 5.36 |
| 13 stages x 4 systems, with them | 258 ns (255 ns to 267 ns) | 1.35 us (1.33 us to 1.38 us) | 5.23 |
| cost of the 80 inactive systems (p50 with minus p50 without) | 119 ns (116 ns to 131 ns) | 620 ns (610 ns to 629 ns) | 5.21 |

### Against bevy_ecs, worker pool

pz-entities `Pool` (every stage on the pool) and `Auto` against bevy's multi-threaded executor, 8 workers each (a child process; the tables for 1 and 2 workers are in the summary file with
the same rows). Ratio above 1: bevy takes longer. The `Auto` rows only show that a stage stays serial while it is light; bevy has no such choice.

**Tick overhead with empty systems, 8 workers:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages x 4 systems [pz pool 8 threads] | 53.51 us (48.58 us to 55.22 us) | 76.64 us (72.67 us to 79.49 us) | 1.43 |
| 13 stages x 4 systems [pz auto 8 threads] | 149 ns (149 ns to 151 ns) | 76.64 us (72.67 us to 79.49 us) | 514.36 |
| real: 13 stages, 25 plugins, 500 systems [pz pool 8 threads] | 379.65 us (313.11 us to 719.09 us) ~ | 259.58 us (254.84 us to 280.03 us) | 0.68 |
| real: 13 stages, 25 plugins, 500 systems [pz auto 8 threads] | 1.18 us (1.15 us to 1.19 us) | 259.58 us (254.84 us to 280.03 us) | 219.98 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz pool 8 threads] | 1.31 ms (1.18 ms to 1.97 ms) ~ | 1.02 ms (992.71 us to 1.05 ms) | 0.78 |
| stress: 50 stages, 100 plugins, 2,000 systems [pz auto 8 threads] | 4.49 us (4.44 us to 4.74 us) | 1.02 ms (992.71 us to 1.05 ms) | 227.17 |

**500 function systems, 8 workers:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 500 function systems [pz pool 8 threads] | 76.61 us (61.26 us to 127.64 us) ~ | 465.38 us (442.10 us to 469.66 us) | 6.07 |
| 500 function systems [pz auto 8 threads] | 25.09 us (24.90 us to 25.98 us) | 465.38 us (442.10 us to 469.66 us) | 18.55 |

**Independent systems with work, 8 workers:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 4 systems x empty per stage [pz pool 8 threads] | 42.63 us (37.93 us to 68.32 us) ~ | 70.30 us (64.83 us to 73.88 us) | 1.65 |
| 4 systems x empty per stage [pz auto 8 threads] | 157 ns (156 ns to 161 ns) | 70.30 us (64.83 us to 73.88 us) | 447.77 |
| 4 systems x 1 us per stage [pz pool 8 threads] | 64.12 us (54.78 us to 71.34 us) ~ | 138.40 us (126.10 us to 139.81 us) | 2.16 |
| 4 systems x 1 us per stage [pz auto 8 threads] | 51.66 us (50.63 us to 51.79 us) | 138.40 us (126.10 us to 139.81 us) | 2.68 |
| 4 systems x 20 us per stage [pz pool 8 threads] | 398.64 us (360.87 us to 539.86 us) ~ | 542.06 us (434.89 us to 549.86 us) ~ | 1.36 |
| 4 systems x 20 us per stage [pz auto 8 threads] | 376.83 us (364.31 us to 470.93 us) ~ | 542.06 us (434.89 us to 549.86 us) ~ | 1.44 |
| 4 systems x 100 us per stage [pz pool 8 threads] | 1.62 ms (1.46 ms to 1.65 ms) | 1.60 ms (1.59 ms to 1.67 ms) | 0.99 |
| 4 systems x 100 us per stage [pz auto 8 threads] | 1.66 ms (1.60 ms to 1.67 ms) | 1.60 ms (1.59 ms to 1.67 ms) | 0.96 |
| 16 systems x empty per stage [pz pool 8 threads] | 114.61 us (110.04 us to 258.34 us) ~ | 120.26 us (119.45 us to 121.29 us) | 1.05 |
| 16 systems x empty per stage [pz auto 8 threads] | 507 ns (495 ns to 520 ns) | 120.26 us (119.45 us to 121.29 us) | 237.20 |
| 16 systems x 1 us per stage [pz pool 8 threads] | 79.16 us (74.84 us to 81.32 us) | 208.46 us (206.26 us to 298.91 us) ~ | 2.63 |
| 16 systems x 1 us per stage [pz auto 8 threads] | 205.72 us (204.93 us to 209.61 us) | 208.46 us (206.26 us to 298.91 us) ~ | 1.01 |
| 16 systems x 20 us per stage [pz pool 8 threads] | 800.37 us (701.52 us to 834.44 us) | 1.01 ms (977.71 us to 1.01 ms) | 1.26 |
| 16 systems x 20 us per stage [pz auto 8 threads] | 722.25 us (705.54 us to 823.05 us) | 1.01 ms (977.71 us to 1.01 ms) | 1.40 |
| 16 systems x 100 us per stage [pz pool 8 threads] | 2.95 ms (2.85 ms to 3.02 ms) | 3.27 ms (3.27 ms to 3.35 ms) | 1.11 |
| 16 systems x 100 us per stage [pz auto 8 threads] | 3.03 ms (2.92 ms to 3.03 ms) | 3.27 ms (3.27 ms to 3.35 ms) | 1.08 |

**The real-shaped schedule with work, 8 workers:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 us per system [pz pool 8 threads] | 733.80 us (463.22 us to 752.48 us) ~ | 548.22 us (547.84 us to 633.65 us) | 0.75 |
| 1 us per system [pz auto 8 threads] | 524.65 us (503.07 us to 571.85 us) | 548.22 us (547.84 us to 633.65 us) | 1.04 |
| 20 us per system [pz pool 8 threads] | 3.89 ms (3.83 ms to 4.90 ms) ~ | 2.76 ms (2.69 ms to 2.92 ms) | 0.71 |
| 20 us per system [pz auto 8 threads] | 4.25 ms (4.09 ms to 4.56 ms) | 2.76 ms (2.69 ms to 2.92 ms) | 0.65 |

**Chains, 8 workers:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 1 chains of 11 systems, empty per system [pz pool 8 threads] | 32 ns (31 ns to 33 ns) | 15.17 us (14.52 us to 21.19 us) ~ | 474.06 |
| 1 chains of 11 systems, empty per system [pz auto 8 threads] | 29 ns (29 ns to 30 ns) | 15.17 us (14.52 us to 21.19 us) ~ | 523.10 |
| 1 chains of 64 systems, empty per system [pz pool 8 threads] | 163 ns (161 ns to 164 ns) | 66.14 us (64.92 us to 71.69 us) | 405.77 |
| 1 chains of 64 systems, empty per system [pz auto 8 threads] | 149 ns (148 ns to 158 ns) | 66.14 us (64.92 us to 71.69 us) | 443.89 |
| 8 chains of 4 systems, 20 us per system [pz pool 8 threads] | 102.40 us (100.89 us to 103.39 us) | 126.25 us (112.65 us to 133.86 us) | 1.23 |
| 8 chains of 4 systems, 20 us per system [pz auto 8 threads] | 104.47 us (93.60 us to 105.82 us) | 126.25 us (112.65 us to 133.86 us) | 1.21 |

**Commands, 8 workers:**

| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |
|---|---:|---:|---:|
| 13 stages, 0 overwrites recorded in each [pz pool 8 threads] | 252 ns (250 ns to 257 ns) | 75.79 us (75.00 us to 75.95 us) | 300.75 |
| 13 stages, 0 overwrites recorded in each [pz auto 8 threads] | 256 ns (253 ns to 260 ns) | 75.79 us (75.00 us to 75.95 us) | 296.05 |
| 13 stages, 10 overwrites recorded in each [pz pool 8 threads] | 6.94 us (6.82 us to 7.17 us) | 79.98 us (78.63 us to 81.78 us) | 11.52 |
| 13 stages, 10 overwrites recorded in each [pz auto 8 threads] | 6.92 us (6.82 us to 7.15 us) | 79.98 us (78.63 us to 81.78 us) | 11.56 |
| 13 stages, 1000 overwrites recorded in each [pz pool 8 threads] | 667.13 us (661.33 us to 693.40 us) | 314.36 us (313.82 us to 461.44 us) ~ | 0.47 |
| 13 stages, 1000 overwrites recorded in each [pz auto 8 threads] | 663.95 us (648.60 us to 692.14 us) | 314.36 us (313.82 us to 461.44 us) ~ | 0.47 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz pool 8 threads] | 38 ns (38 ns to 39 ns) | 12.64 us (11.51 us to 31.32 us) ~ | 332.63 |
| 0 spawns in stage 0, 0 despawns in stage 1 [pz auto 8 threads] | 39 ns (38 ns to 40 ns) | 12.64 us (11.51 us to 31.32 us) ~ | 324.10 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz pool 8 threads] | 897 ns (894 ns to 902 ns) | 13.23 us (12.46 us to 14.82 us) | 14.75 |
| 10 spawns in stage 0, 10 despawns in stage 1 [pz auto 8 threads] | 903 ns (892 ns to 920 ns) | 13.23 us (12.46 us to 14.82 us) | 14.65 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz pool 8 threads] | 86.86 us (86.34 us to 87.61 us) | 67.50 us (61.42 us to 90.03 us) ~ | 0.78 |
| 1000 spawns in stage 0, 1000 despawns in stage 1 [pz auto 8 threads] | 87.33 us (85.75 us to 90.12 us) | 67.50 us (61.42 us to 90.03 us) ~ | 0.77 |

With one worker bevy's multi-threaded executor still takes 59 us per tick for 13 stages of 4 empty systems and 9 us for a chain of 11 (pz pool, one worker: 36 us and 32 ns); with two workers 73 us and
11 us. A chain, that cannot run side by side, is where the dependency-counter executor pays its whole price.

## What each scheduler does that the other does not

| | pz-entities | bevy_ecs |
|---|---|---|
| Plan | One static plan per stage made at startup: order R, conflicts oriented by R, waves, fused chains; the serial path is a flat loop over it | A dependency graph per schedule built at the first run (and again when systems are added); the single-threaded executor walks it with counters, the multi-threaded one starts a system as soon as its dependencies are done and it conflicts with nothing running |
| Conflicts | Decided at startup, oriented by the reference order: the same state at any thread count (gate: hash equal at 1, 2, 8) | Decided at run time by the executor; two conflicting systems with no ordering run in an order the graph does not fix |
| Plugins | A type with dependencies, built after its dependencies, systems named by plugin and function | None in `bevy_ecs` (`bevy_app` has them); systems are added to schedules |
| Stages | A value of a small type, run in order every tick; a stage with no systems is skipped; stage conditions | One `Schedule` per stage here (or sets inside one schedule); schedules are run by hand in order |
| Per-run bookkeeping | None on the serial path (one flag for commands; the system's own parameters) | A change tick per system run, a world change-tick check per schedule run, `Result` handling of every system, tick-check after schedule runs |
| Commands | Recorded in the system, applied at the stage boundary in the order of the reference run | Recorded per system, applied at sync points that bevy inserts automatically (`ApplyDeferred`) after a system with commands that something follows, and at the end of the schedule |
| Parameters | `Res`, `ResMut`, `Query` (hecs query borrow, not cached), `Local`, `Commands`, handoffs `In`, `Out`, `Filled`; access from the parameter types | The same kinds plus `Query` filters with state, observers, messages, change detection; access from the parameter types |
| Skipping | Run conditions, `skip_if_empty` on handoffs (a dead chain of 11 costs 35 ns) | Run conditions |
| Pool | rayon, every stage a scope, chains fused into one task, `Auto` keeps light stages on the calling thread, pool built at `set_threads` | `ComputeTaskPool` (one per process, size fixed at first use), an executor task and a task per system, the calling thread joins in |
| Ambiguity checks | Not needed (conflicts are ordered) | Off by default, on request |
| Build | Plugins built, `LocalGraph` per plugin and stage compiled, master stitched | Systems added, graph built and flattened at the first run, auto sync points inserted |

## Where pz-entities is slower, and the likely cause

1. **A system with a query parameter: 2.6 times slower than bevy** (18.0 against 6.8 us per 520 systems; the 500-function-system tick 25.4 against 10.7 us). *Cause, measured*: the same query as bare `hecs`
   code costs 17.7 us fresh and 5.0 us prepared, so the whole difference is the query being rebuilt (its archetype match) on every run instead of kept in the system's state. Bevy keeps a `QueryState` per system.
2. **Commands: 3 times slower per command** (13,000 overwrites: 668 against 212 us, about 51 and 16 ns each; 1,000 spawns and despawns 87 against 41 us). The empty boundary is not slower (0.24 against 0.35 us). *Cause, not profiled*: the commands go
   through `hecs`'s command buffer and its general insert, which finds the entity's table again for each command; bevy applies them through function pointers with the table known.
3. **The pool dispatch of a deep plan** (real shape, 20 us per system, 8 workers: 3.9 ms against 2.8 ms; at 1 us per system 0.73 against 0.55 ms; empty systems with every stage forced onto the pool: 0.38 against 0.26 ms for the real shape, 1.31 against 1.02 ms for the stress shape, while the 13-stage by 4-system list is 1.4 times faster in pz). The plan has 132 waves; the wave bound is 146 units of 20 us (2.9 ms) and the path bound
   132 units (2.6 ms), bevy takes 2.8 ms, pz 3.9 ms: the missing 1.0 ms is about 7.5 us per wave of dispatch, a wake-up and a barrier per wave, not lost overlap.
4. **A resource parameter** costs 7 ns against bevy's 2 ns (about 3.5 us of the 25 us tick of the 500 function systems; the run-time lock, *not profiled*).
5. **The cold pool** adds 120 to 420 us per tick at 8 workers (and `Auto` does not predict it).
6. **`Auto`'s 40 us threshold** is above the measured break-even (5 to 10 us for a stage of four independent systems): stages of 10 to 40 us run serially where the pool would be 1.2 to 2.2 times faster.

Where pz-entities is ahead: the idle tick (5 times, on the serial path), startup (2.6 times; 3.2 times for adding one plugin), light stages on the pool (1.4 to 2.7 times at 8 workers), chains (bevy's
multi-threaded executor takes 9 to 66 us for chains that cannot run side by side, pz 30 to 160 ns because a fused chain is one task or the serial loop) and anything that stays on the calling thread.
Equal: systems that take real time (1.00 at 20 us and more on one thread, 1.0 to 1.4 on the pool).

### What to optimise, ranked by effect

Findings only; nothing was changed in the crate in this task. The effect is the saving measured or computed from these tables, for the shapes named.

| # | Item | Effect | Cost and risk |
|---|---|---|---|
| 1 | Keep each `Query` parameter's match in the system's state (hecs `PreparedQuery`, refreshed when the archetype count changes) instead of rebuilding it per run | A function-system tick of 500 systems from 25 us to about 13 us (a prepared query costs 9.6 ns, a fresh one 34 ns); 0.24 ms per 10,000 query systems per tick | Small: one field in the parameter's state; the access declared is unchanged. The borrow rules at run time stay hecs's |
| 2 | Cut the per-wave dispatch of the pool (spin-then-park workers, or run a wave's single-chain stages inline, or dependency counters so waves need no barrier) | Up to 1.0 ms of 3.9 ms on a deep 500-system plan with 20 us systems at 8 workers (to bevy's 2.8 ms); 2.3 us per boundary on idle forced-pool ticks | Medium: the executor, `tests/scheduler.rs` determinism and the chaos runs must stay green; waves are what make the state equal at any thread count |
| 3 | A faster command path: record into one arena and apply by function pointer, or special-case "overwrite a component the entity already has" without a table move | 450 us per 13,000 commands (3 times); 45 us per 1,000 spawn-despawn pairs | Medium: the store is hecs's; may need the application side (`Commands` apply) to bypass `CommandBuffer`; the order of application must stay that of the reference run |
| 4 | Make `Res`/`ResMut` access a debug-only check when the plan already orders conflicts (release builds wait today) | about 3.5 us of a 25 us tick of 500 systems (7 ns per system) | Small, but it removes the release-mode guard that catches a lock held outside the plan (`API.md`, "Access checks") |
| 5 | Lower `Auto`'s threshold from 40 us toward 10 to 15 us, or make it per-stage from the measured width of the waves | Stages of 10 to 40 us: up to 2 times | Small; the threshold is a constant; needs the per-machine measurement of 11.3 and the cold-pool cost (item 6) in the choice |
| 6 | Wake the pool early (a hint at the start of the tick) or keep one worker spinning for a short time after a tick | 120 to 420 us per cold tick at 8 workers | Medium: a spinning thread costs power in the idle frames of a 60 Hz loop |
| 7 | Restitch only the stages a plugin touches when it is recompiled | Small on these shapes (a plugin touches most stages); more for plugins with few stages, and only for hot reload of mods | Small; nothing needs it now (20 times under its gate) |

Not worth doing from these numbers: the serial fast path, the plan, fusion, `skip_if_empty` and the planner are as fast or faster than bevy's in every row, and far inside the gates.

## Open items

- **Quiet-machine run**: no run was taken at a load below 5.5, and the plan's "quiet and loaded" pair was not made (the machine was never quiet). Rerun on a quiet machine before any number here becomes a regression baseline.
- **Not measured**: the plan's executors that no longer exist (hand-ordered phase list, spin-then-park pool, the federated graph against a *separate* single planner as an executor), the el-style layout where each step of a chain is its own stage with a flush
  (the price of the growth of 6.6), 1 ms systems on the real-shaped schedule, 10,000 commands per stage, the real kernels of 11.4 (`step_zombie`, 100 path requests a tick, the noise storm) and the 4-pass zombie split of 11.5 (they need the simulation's code, which this crate does not have),
  bevy with one big schedule instead of one per stage, bevy's observers and messages (nothing to compare with).
- **Store groups of 11.1 and 11.2** (a to k) and the store rows of 20.10: dropped from this task by the owner (the store is `hecs`'s); the numbers of `docs/plans/spikes/entity-store.md` stand as the `hecs` baseline and were not rerun.
- The comparison builds `bevy_ecs` for every `cargo test -p pz-entities` too (a dev-dependency); see the owner note in the queue.
