# Time and determinism

## What the original does

- Parts of the original scale random rolls and movement by a frame-time multiplier (for example a helper that
  rolls "per thirtieth of a second" using the current multiplier). Behaviour therefore depends on frame rate,
  and on the server's tick rate.
- Its random generator is shared and global, and update order across threads is not fixed.
- Two runs of the original from the same save do not produce identical traces. See the oracle notes in
  [oracle](../parity/oracle.md).

## What we do

- **Fixed timestep.** The simulation advances in fixed ticks. The tick rate is a spec value, measured from the
  oracle at its pinned rate (to measure; not yet recorded). Rendering interpolates between ticks and has its
  own rate.
- **Per-second semantics.** Where the original scales by frame time, specs state the behaviour in per-second
  terms and the effect at the oracle's pinned tick rate. Our fixed tick reproduces that effect without a
  multiplier. Changing the tick rate must not change gameplay outcomes beyond statistical noise; a harness
  checks this.
- **Own RNG types.** The simulation uses seedable generators defined in `pz-core`. They are not required to match
  the original's generator or draw order. Parity for random behaviour is statistical
  ([workflow](../parity/workflow.md)).
- **Reproducible runs.** Every engine-side harness run records its seed so a failure can be replayed exactly on
  our side. This is a property of our engine, independent of the oracle.

## Rules for simulation code

1. All random numbers come from the world's RNG, passed in. No thread-local or global generators.
2. Parallel phases give each worker its own generator, derived from the world seed and a stable index (entity
   or chunk id), so results do not depend on thread scheduling.
3. Parallel phases pay off only with roughly 50 ns or more of work per entity, and on about 8 worker threads, not
   every logical core (spike 2.4 measured a slowdown at 32 threads, cause unknown).
4. Parallel phases may change the order in which entities are processed. A rule that needs a specific order says
   so in its spec and runs in a sequential phase.
5. Time in the simulation is ticks and in-game time. Wall-clock time is used only for diagnostics and the
   render loop.
6. Anything saved to disk records the world seed, tick count and in-game time needed to continue.

## Tick phases

`pz-sim` runs phases in a fixed order each tick. The phase list is written down when the first domain crates
exist and is changed only with a note in the ledger, because ordering affects behaviour. Lua callbacks run at
defined points between phases ([architecture](architecture.md)).

## Open questions

- The oracle's actual tick rate and how it varies under load.
- Which behaviours the original ties to wall-clock time versus game time.
- Whether any behaviour depends on frame rate in a way a player would notice at our tick rate.
- Measured 2026-11-03 (harness author, run `20261103T074850Z-e18249`, ledger-free observation): the stock dedicated
  server (42.22.0) with no player connected and `PauseEmpty=false` runs 10.00 updates per wall second. Method:
  the probe mod counts `OnTick` and `OnTickEvenPaused` and stamps each sample with the wall clock in ms; 600
  updates between the first and last sample took 60.003 s (every 200-update interval took 20.000 s), and the
  server log's frame counter reached 801 over the 800-update run. Confidence: high for an idle server on this
  machine; the exactness suggests a fixed 10 Hz loop, but behaviour under load, with clients, or with
  `PauseEmpty=true` (normal tick event stops firing when empty) is not measured. In-game time advanced
  0.00444 game hours per wall second (one game hour per ~225 s) at the default sandbox settings.

