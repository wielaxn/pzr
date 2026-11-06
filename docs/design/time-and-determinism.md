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
  oracle at its pinned rate: 10 per second for the dedicated server's world, one per rendered frame (60 by default)
  for what the client simulates ([measured rates](#measured-rates); the choice for the client and solo is open).
  Rendering interpolates between ticks and has its own rate.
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

## Decision: a tick rate per mode (2026-11-03, from the measured rates; owner delegated the choice)

The original runs two loops: the dedicated server's world steps at 10 per second (a ceiling that holds up to about 90 ms
of work per update; lost updates are not caught up), and the client, in a server game and in solo, does one update per
rendered frame (60 by default) with a frame-time multiplier. So one constant does not fit. Our engine:

- **The tick rate is a parameter of the world, not a global constant.** `Server`: 10 per second. `Client` and `Solo`:
  60 per second, fixed (not tied to the render frame rate; rendering interpolates between ticks), with per-second
  semantics so outcomes match the original at its usual frame caps (30, 60, 144), where the measured outcomes were
  constant to within a few percent.
- **Rules are written per second.** A rule that the original scales by the frame-time multiplier is specified as a
  per-second rule and implemented from that; changing a mode's tick rate must not change outcomes beyond statistical
  noise (a harness checks this, step 5.5).
- **Solo is one process with both loops:** the in-process server steps at 60 in solo mode, because solo uses the
  client's loop in the original (measured). Multiplayer: the server world at 10, the client's player and local
  simulation at 60.
- **Stalls:** the original loses game time on a single stall (a smoothed multiplier) and does not catch up on the
  server. Matching that exactly is a spec item (`time.rates.001`); until then we do not catch up either.
- **Built (2026-11-03):** `pz-core` has `TickRate` (non-zero ticks per second; `SERVER_TICK_RATE` = 10, `CLIENT_TICK_RATE` = 60) and
  `Tick::{as_seconds, from_seconds}` take the rate. `pz-sim` has `SimMode` (`Server`, `Client`, `Solo`) with `tick_rate()`;
  `WorldConfig` carries the mode and `World::tick_rate()` and `PhaseContext::tick_rate` expose it. The game clock moves
  16 game seconds per wall second at the default day length in every mode, so a tick's share is smaller at 60 than at 10
  (`GameTime::after_tick`); the climate domain will own the speed setting later. Worker random streams still derive from
  seed, tick, phase and index. `World::run_seconds` runs a length of wall time at the world's rate.
- **Open:** the exact smoothing of the multiplier, the hosted (listen) server's rate, and which behaviours run on the
  client versus the server in multiplayer (zombie movement is left to clients by the server: measure before `pz-zombies`).

## Tick phases

`pz-sim` runs phases in a fixed order each tick. The phase list is written down when the first domain crates
exist and is changed only with a note in the ledger, because ordering affects behaviour. Lua callbacks run at
defined points between phases ([architecture](architecture.md)).

Skeleton built 2026-11-03 (`pz-sim`, `World::step`). The order is provisional and has no behaviour behind it yet:
climate, world, light, nav, items, actors, zombies, animals, vehicles. After every phase the deferred commands are
applied (the phase boundary), then the hooks for that point run. Hook points are `TickStart`, `AfterPhase(phase)`
and `TickEnd`; each is a sync point where Lua callbacks will run. Random streams: a sequential phase draws from the
world's own generator; a parallel phase calls `PhaseContext::worker_rng(stable_index)`, derived from the world
seed, the tick, the phase or hook point and the index, so the draws differ every tick and never depend on thread
scheduling.

Changed 2026-11-04 (implementer, steps 5.1, 5.2, 5.5): the phase list is now **clock, climate, world, light, nav, items, characters, zombies, animals,
vehicles** (ten). `Clock` is new and first: the game clock moves by the update's share (`m / (2 * minutes per day)` game minutes, spec body-skills
B0) before anything reads it. `Characters` is the old `Actors` phase and now does work: each character's maximum carried weight, moodles and body
statistics in the order of spec body-skills B7, in entity order, marking changed characters for replication. The tick's multiplier comes from
`UpdatePacing` ([frame-time multiplier](../../spec/time/frame-time-multiplier.md)): a server smooths it (M1, 3.0 at a steady 10 per second), a
client or solo world uses the update time as it is (M3, 0.5 at 60 per second); the raw multiplier the rules use is 1.6 times that. A normal run feeds
the nominal interval, so the clock still moves 16 game seconds per wall second at the default day length in every mode, and a shorter or longer day
moves it faster or slower (`World::step_after_interval` feeds a longer interval to reproduce a stall; the tick still runs once and is not caught up).
Open: M4 (the client clamp) and M6 (the sleeping multiplier) are not built.

Changed 2026-11-05 (implementer, step 5.2): a **movement** phase follows `characters` (eleven phases: clock, climate, world, light, nav, items,
characters, movement, zombies, animals, vehicles). It sets each character's walk, run, walk-injury and idle variables from the moodle levels the
characters phase has just refreshed, then lets the added pain fall (spec movement-combat V1 to V12), in entity order, no random numbers.
`World::update_character` runs the same two steps for one character.

## Measured rates

### 2026-11-03: empty server (first measurement, kept as written)

- Measured 2026-11-03 (harness author, run `20261103T074850Z-e18249`, ledger-free observation): the stock dedicated
  server (42.22.0) with no player connected and `PauseEmpty=false` runs 10.00 updates per wall second. Method:
  the probe mod counts `OnTick` and `OnTickEvenPaused` and stamps each sample with the wall clock in ms; 600
  updates between the first and last sample took 60.003 s (every 200-update interval took 20.000 s), and the
  server log's frame counter reached 801 over the 800-update run. Confidence: high for an idle server on this
  machine; the exactness suggests a fixed 10 Hz loop, but behaviour under load, with clients, or with
  `PauseEmpty=true` (normal tick event stops firing when empty) is not measured. In-game time advanced
  0.00444 game hours per wall second (one game hour per ~225 s) at the default sandbox settings.

### 2026-11-04: update rate and frame rate, with load, clients and solo (harness author)

Tools: `tools/bench/rates.py` (server; `PzrRate.lua` probe), `tools/oracle/client_rates.py` (client and solo;
`tools/oracle_mod/client_mods/pzr_rates`). All numbers are from the stock build 42.22 (jar hash as in `research-lock.json`),
stamps from the game's own wall clock (1 ms resolution; the rate figures use whole spans, so they are exact to about 0.01%),
results in `.local/rates/` (gitignored). The machine was shared with other agents' servers and clients the whole time (load
average 10 to 27, 45 to 91% of all cpus idle). The server was pinned to its own cpus (4-7,20-23; the burn cases 24-27), so
the neighbours cost it nothing visible; the client was not pinned.

**Three different update rates exist.** They answer the question "what is the rate of the original":

1. *The dedicated server's main loop: 10 per second, a ceiling, not a catch-up schedule.*
2. *The client's world update: one per rendered frame, so it is the frame rate* (default cap 60, any cap from 24 up to
   unlimited, about 1,400 to 3,100 per second on this machine). The player, the zombies the client owns and the rest of the
   client-side world run inside it. Nothing in the client runs at 10 Hz.
3. *Solo* (the client's own world, no server) behaves like the client in a server game: one update per frame.

**Dedicated server** (run ids are `HHMMSS-suffix`, all `20261104T...Z`; every run: 45 s warm-up, 180 s measured, 3 runs
unless the column says fewer). "Updates/s" is calls of the always-firing tick event over the window, "interval" is the time between
consecutive calls, "game s/s" is game seconds of world age per wall second, "frame mult" is the game's own frame-time multiplier
(30 x the update's duration in seconds) per update.

| Case | Runs | Updates/s | Interval ms median / p99 / max | Game s per wall s | Frame mult (median) |
|---|---|---|---|---|---|
| empty, PauseEmpty=false | 3 | 9.9999 to 10.0001 | 101 / 102 / 103 to 105 | 15.99 | 2.999 |
| empty, PauseEmpty=true | 3 | 10.0001 (normal tick event: 0) | 101 / 102 / 103 | 0 (clock stopped) | 2.999 |
| 1 bot, 13 x 13 chunks loaded | 3 | 9.9998 to 9.9999 | 99 / 103 / 103 to 104 | 15.99 | 2.998 |
| 4 bots (150 tiles apart) | 3 | 9.9998 to 10.0001 | 99 / 103 / 103 to 107 | 15.99 | 2.998 |
| 10 bots (24 tiles apart) | 2 | 9.9999 to 10.0001 | 99 / 103 / 104 | 15.99 | 2.998 |
| 1 bot, 60 zombies by the mod plus the server's own population | 3 | 10.0001 to 10.0002 | 99 / 103 / 104 | 15.99 to 16.00 | 2.999 |
| 1 bot, 8 busy loops at nice 19 on the server's 8 cpus | 2 | 9.9999 to 10.0000 | 100 / 104 / 104 to 105 | 15.99 | 2.999 |
| 1 bot, server on 1 cpu shared with a nice 0 busy loop | 3 | 9.9998 to 9.9999 | 100 / 107 / 109 | 15.98 | 2.996 |
| 1 bot, player objects told to sleep on every update | 3 | 9.9999 to 10.0000 | 99 to 100 / 103 / 104 | 1,918 to 1,919 | 359.7 |
| 60 ms of artificial work in every update | 2 | 9.9999 to 10.0001 | 100 / 102 to 104 / 102 to 105 | 15.99 to 16.00 | 3.000 |
| 90 ms of work in every update | 2 | 10.0001 to 10.0002 | 99 / 102 / 103 | 16.00 | 2.999 |
| **150 ms** of work in every update | 2 | **6.666** | 150 / 150 / 151 | 16.00 | 4.500 |
| **300 ms** of work in every update | 2 | **3.333** | 300 / 301 / 301 to 302 | 15.99 | 9.000 |
| a 1,000 ms stall once every 300 updates | 2 | 9.699 | 101 / 102 / 1001 | 15.46 to 15.56 | 2.997 |

Run ids: empty PauseEmpty=false `013046-833a70, 022300-eeaf65, 031156-77f6d1`; empty PauseEmpty=true `013457-c4158c, 022712-68b930,
031607-3d3bcf`; 1 bot `013909-713da5, 023123-cbb008, 032019-626420`; 4 bots `014323-39cf05, 023538-04c728, 032434-33aee3`;
10 bots `024101-3b7520, 032956-fcda27`; zombies `020455-037fb6, 024545-90cd22, 033439-47622c`; nice 19 load `020910-92bb15,
033854-2b0b9f`; one shared cpu `021333-1a9854, 030228-3ae2c5, 034319-eb550d`; sleep `021845-89889a, 030741-fcc3b2, 034834-f7d11b`; 60 ms
`030614-4bbd0d, 032346-83b640`; 90 ms `030943-e6aeae, 032717-25bd2d`; 150 ms `031314-452860, 033047-75a007`; 300 ms `031645-b2d5c5,
033416-dd1fe9`; stall `032014-da9f41, 033746-b54c17`. (The nice 19 and 10-bot cases and the artificial-work cases have two runs, not three: one run of each of
the first two was discarded, because ten bots 150 tiles apart ran the stock 3 GB heap out and a bot did not settle; the artificial-work
cases were only asked for two.) The server also ran at
10.0 updates per second for 10 minutes with a real client in the world (see below) and the client's own readout of the server's
frame rate said 10.0 in all of those runs.

What this says, with the confidence of each point:

- **The server runs 10 updates per second, at every load tried that leaves each update under about 100 ms.** Every
  per-wall-second count was exactly 10 (one run with 9 and 11 where an update crossed the second boundary), intervals sit within
  1 to 7 ms of 100 ms (p99 at most 107, worst 109) and the mean over 3 minutes is 10.000 +/- 0.0002 in all 29 runs of the cases above that stay under budget. Not changed by
  `PauseEmpty`, bots (one to ten, with 13 x 13 chunks each), 60 zombies, other processes, or sharing one cpu with a busy loop.
  Confidence: high for this machine and these loads. Limit: the bots do not simulate zombies, and the server leaves zombie
  movement to the client that owns them, so the zombie runs show the cost of having zombies in the cell, not of zombies chasing a
  player.
- **It is a ceiling, not a clock.** Each pass takes at least 100 ms and no more waiting is added when work takes longer: 150 ms of
  work per pass gives 6.67 passes per second, 300 ms gives 3.33, with the log's frame counter, the Lua tick events and the
  game-time events falling together. Work up to 90 ms per pass kept 10.00. Passes lost to a stall are not caught up (a
  1,001 ms stall costs about 9 passes: 9.70 per second on average, no burst of short intervals afterwards). Stock-server headroom
  on this machine: one update with one bot and 169 chunks costs well under 10 ms of the 100 ms (cpu use of the pinned cpus was
  0.6 to 1.5 cpus for the whole JVM including its compiler and collector threads).
- **PauseEmpty=true:** the always-firing tick event keeps 10.00 per second, the normal tick event, the game clock and the
  server log's frame counter all stop (log counter 0 per second); with `false` all of them run at 10.00. (The earlier text
  above says the same for the normal tick event.)
- **The world clock advances on every pass.** The world age moved on 2,331 of 2,331 consecutive passes (1.6 game seconds each,
  which is 16 game seconds per wall second: 90 real minutes per game day at the default setting), not in groups of ten.
  Run `024545-90cd22` (the per-pass world age is logged by the probe from that run on). In-game time per wall second is 15.99 in every case above except where noted.
- **The game scales its time step by frame time, but the frame time it uses is smoothed.** The per-update multiplier equals 30 x
  the pass duration for a lasting change (4.5 at 150 ms, 9.0 at 300 ms) and the game clock then stays 16.0 game seconds per
  wall second (15.99 to 16.00 at 6.67 and 3.33 passes per second), but a single 1 s stall moves it only from 3.0 to 3.14 and the
  clock loses the stall: 15.5 game seconds per wall second with one stall every 30 s (a 3% loss). So game time per wall second
  is constant under lasting slowdowns and drifts under spikes. Confidence: medium (two runs each; the filter was seen only
  through its output).
- **Sleeping:** while the server's player objects were told on every update to sleep the multiplier was 359.7 (120 x 3.0) and the
  world clock ran 120 times faster: 1,918 game seconds per wall second, still 10 passes per second. A single request gives two
  updates of this. Limit: the objects are the server's copies of a bot; a real client's sleep control was not exercised.

**Client in a server game** (GPU route 1280x720, silenced, scratch profile; runs `025346-f6dd7b` and `031551-74fa34`,
8 phases of 75 s per run, first 12 s of each phase left out; table shows the two runs together). The cap was set through the
game's options object at the start of each phase; the number is the position in the game's own frame-rate list.

| Frame cap (list position) | Updates per s | Renders per s | Frame mult | Game s per wall s | Thirst per game hour | Zombie walk, tiles per wall s (median) |
|---|---|---|---|---|---|---|
| 30 (13) | 30.000 | 30.000 | 1.0 | 15.99 to 16.00 | 0.0290 | 0.45 |
| 60 (10, the default) | 59.999 to 60.002 | 60.000 to 60.002 | 0.5 | 15.99 to 16.00 | 0.0287 | 0.42 to 0.46 |
| 144 (5) | 143.98 | 143.98 | 0.208 | 15.99 | 0.0288 | 0.42 to 0.56 |
| unlimited (1) | 1,655 to 2,085 | the same | 0.013 to 0.017 | 15.98 to 16.00 | 0.0288 | 0.41 to 0.48 |

Other list positions measured the same way (probe runs `020854-f227d7`, `021338-fc2b24`): 24 (14 and up), 45 (12), 55 (11), 60 (10),
75 (9), 90 (8), 95 (7), 120 (6), 144 (5), 165 (4), 240 (3), 244 (2), unlimited (1); updates per second equalled the cap to 0.1%
in every case and the multiplier was 30 / cap. The values 0, -1, 30, 90 and 240 given as a number are not caps (they keep the last
one). With vertical sync on at "unlimited" the rate was 60.06 (the virtual display refreshes at 60 Hz) and 1,859 to 1,921 with it off.
`options.ini` lines `frameRate=30`, `frameRate=13` and `uncappedFPS=true` written before the start did **not** change the rate
(60); the game writes `frameRate=60`, `uncappedFPS=false` and `vsync=false` back on exit. Runs `033757-3c7bbf`, `034103-85d386`,
`034420-c67066`.

- **Is the client's world simulation tied to frames? Yes.** The count of the normal tick event, the always-firing tick event, the
  render tick, `OnPlayerUpdate` and the pre-UI draw event were equal at every cap (in a single run: 424 each in 424 frames), and
  the zombie update event fired once per frame per zombie (one zombie in the cell: once per frame). The multiplier the game hands to the update is 30 / frame rate, so the unit of
  an update is a frame. Idle in the world and with 40 zombies on a ring of 15 tiles in view the rates were the cap (60, 30, 144) to
  four digits; unlimited fell from 1,893 to 2,085 (idle) to 1,655 to 2,012 (40 zombies).
- **The client's game clock does not follow its frame rate:** in a server game it is 15.98 to 16.01 game seconds per wall second at
  every cap (the server owns the clock). The server stayed at 10.00 updates per second for the whole run, 8 phases, 10 minutes
  (`025346-f6dd7b`: worst interval 104 ms).
- **Rule-level behaviour does not depend on frame time beyond about 2%** (observable: thirst per game hour, zombie walking
  distance per wall second; 2 runs per row, so the spread between runs of 5 to 10% on zombie speed hides anything smaller). Zombie
  speed setting "shamblers" for all zombies. No trend with the cap from 30 to 2,000 frames per second.
- Limits: the cap in these runs is a cap; the real frame rate of a loaded scene on a real display can be lower. Only one scene
  size (1280x720), one GPU. Hunger read 0 in every sample for the admin account in a server game (reason not found), so thirst is the stat used there.

**Solo** (`--mode solo`: the client mod presses Play on the Solo screen and Next on the creation screens, no server; it worked at the
first try; runs `030445-c001d0`, `032650-5f8918`):

| Frame cap | Updates per s | Frame mult | Game s per wall s | Thirst per game hour | Hunger per game hour | Zombie walk (median) |
|---|---|---|---|---|---|---|
| 30 | 30.000 | 1.0 | 15.96 to 15.97 | 0.02886 | 0.03398 | 0.45 (40 near zombies) |
| 60 (default) | 60.000 to 60.002 | 0.5 | 16.07 | 0.02868 | 0.03416 | 0.44 |
| 144 | 143.7 to 144.0 | 0.208 | 15.82 | 0.02911 | 0.03389 | 0.42 to 0.44 |
| unlimited | 1,438 to 1,920 | 0.015 to 0.017 | 15.76 to 15.90 | 0.02913 to 0.02923 | 0.03351 to 0.03363 | 0.43 to 0.47 |

- **Solo has its own clock and it depends slightly on frame rate.** The game clock moves 16.07 game seconds per wall second at 60
  frames per second, 15.96 at 30, 15.82 at 144 and 15.76 to 15.90 unlimited: a systematic spread of about 1.5%, probably the
  frame time being quantised to 1 ms. Per game hour, thirst moves +2% (0.02868 to 0.02923) and hunger -2% (0.03416 to 0.03351) from
  60 to unlimited frames per second. Everything else is constant to the noise: zombie walking speed has no trend (0.42 to 0.47,
  the shamblers setting).
- The two solo runs were almost identical to the digit (same world, same start), so they are not independent samples.
- Limits: zombies near the player eventually reach it and the player's stats stopped changing in some of the busy phases (the
  character took damage or was held), so only the idle phases and the zombie walking figures are used for the comparisons.

**Server run from a client machine (listen server, client hosting) was not measured.**

### What it means for our code (for a decision; `crates/` was not edited)

- `pz-core` `TICKS_PER_SECOND = 10` is right for the dedicated server's world and its game clock: it matches the original's
  pacing at every normal load. It is not the update rate of anything the client simulates.
- `pz-sim`'s 10 Hz assumption is right for server-owned state (clock, weather, server-side objects, timed events: their events fire
  10 times per wall second) and wrong for client-owned state (the local player, the zombies the client owns, animation, solo
  play): the original steps those once per frame with a frame-time multiplier, at 60 per second by default and at whatever
  rate the machine reaches without a cap. A client or a solo game that steps its world at a fixed 10 Hz would move zombies
  and the player in steps six times coarser than the original's 60 Hz default, so a movement or collision rule that matters at 100 ms
  steps would differ. Suggestion for the owner: keep 10 Hz for the server; give the client simulation its own step (60 Hz
  by default, set by a frame cap) with the per-second semantics already stated above; and make "ticks per second" a property of the
  mode (server, client, solo) instead of one constant.
- The original does not catch up lost server updates and its game clock only partly compensates for stalls; if we want to reproduce
  a stalled server exactly we would not catch up either (a design choice, not a parity need).

## Open questions

- Which behaviours the original ties to wall-clock time versus game time (only the clock, thirst, hunger, zombie walking, and the
  server timers above were looked at).
- Whether any rule other than those measured changes with the client frame rate (combat, vehicles, ragdoll, animation events,
  random rolls scaled by "per thirtieth of a second"): needs a parity test per rule; only a few percent at most were seen on the
  ones measured.
- How the server behaves when its update takes longer than 100 ms because of real work (many zombies owned by the server, large
  worlds), as opposed to the artificial work used above. The stall behaviour (no catch-up, smoothed multiplier) was measured
  only with busy waits.
- The server's behaviour with a real client's sleep control, and a hosted (listen) server.

- **Answered 2026-11-04** ([frame-time multiplier](../../spec/time/frame-time-multiplier.md), [simulation ownership](../../spec/protocol/simulation-ownership.md)): the server's multiplier is smoothed (5 percent per update, rise cap 1), the client's is the frame time; zombies near a player are simulated by that player's client and never by the server, and the client's position is accepted unchecked. Still open: the hosted (listen) server rate (needs the stock client), the client clamp, vehicles and combat ownership.

## Delta time and configurable tick rates (owner, 2026-11-06; built during the ECS rewrite)

Goal: the simulation, the client and the server can run at a higher tick rate when players want it, game-minute timers and
every other time-related rule use delta time instead of counting frames, and two pzr peers can use a higher network rate. A
vanilla peer keeps the original's rates; nothing here is promised to vanilla.

**Three clocks, kept apart.**

| Clock | What it is | Used for |
|---|---|---|
| Wall clock | real time since the start | the render loop, profiling, network timeouts; never simulation rules |
| Simulation time | tick index and `dt` of the fixed tick; the tick rate is a setting | movement, timers, rules, the scheduler's fixed stage |
| Game time | the calendar (world age, day length option, season) driven by simulation time | game-minute timers, day and night, climate, decay, growth |

**Rule categories.** Each spec rule that depends on updates gets one of these tags (the specs state the rule at the oracle's rate:
10 updates a second for the dedicated server's world, one per frame, 60 by default, for what the client simulates). The first job of
the time work is a census that tags every rule; the models already simulate per update, so the tag is a reading task.

| Tag | Example | At another tick rate |
|---|---|---|
| Rate | a statistic that changes by an amount per game second (temperature, hunger, regeneration) | scale by `dt`; at the oracle's rate the result is identical |
| Hazard | a chance rolled once per update (wound infection, Q164) | convert: `p_dt = 1 - (1 - p)^(dt / dt_ref)`; statistically equal, not bit equal |
| Count | a delay counted in updates (the path answer after 3 updates, a sound's 16-update life, update-count windows) | convert to time with `dt_ref`: `n * dt_ref`; rounded up to a whole tick |
| First-update special | a rule that behaves differently on the first update (temperature and indoor/wind chill start on the second update) | keep as a rule on the character's first simulated step, independent of rate |
| Fixed-rate | work that must stay at the original's rate (vehicle physics at 60, anything pinned in the spec) | run at its own rate with an accumulator; interpolate for the rest |

**Modes.**

- **Faithful** (default): the rules run at the oracle's reference rate through accumulators, so a higher render or network rate
  never changes outcomes. At 1x, the output is byte-identical to the frozen state traces (docs/plans/l0-freeze.md).
- **Smooth** (an `Extra` switch, off in faithful): rules run every simulation tick with delta time and the conversions above, so a
  higher tick rate gives finer movement, quicker reactions and timers, and smoother time. Hazard and Count rules change
  statistically only (never mean); quirks that depend on the update rate (Q164, Q089 and similar) are the visible cases and are
  listed in the registry as rate-dependent.

**Timers.** Game-minute timers are scheduled by game time, not by counting frames: a timer plugin fires at calendar boundaries
(the ten-minute clock event, hourly steps, day steps; Q124 says the original fires the ten-minute event only at ten-minute
boundaries and not on whole-hour jumps). A timer survives a changed tick rate and a changed day length. A fast-forward (the oracle's
1 minute per day clocks, tests) is a change of the game-time scale, not of the tick.

**The fixed-step driver.** An accumulator of wall time yields whole ticks of `dt`, with a cap on catch-up ticks per frame, and the
render loop interpolates the last two states by the leftover fraction. The tick rate is a setting; the server and the client choose
theirs; the loop control resource of the scheduler owns it.

**Networking.** In vanilla-compatible mode the rates are the original's and a higher local tick only changes local simulation (movement
and prediction at the higher rate, messages at the vanilla rate). Between two pzr peers (native mode) the state send rate is
negotiated up to the lower of the two limits, with the same conversions applied to anything the wire counts in updates. A mixed
session uses the vanilla rate. The server never accepts a client rate that would make a rule run faster than its own tick.

**Verification.** (1) The state traces of the frozen sim at 1x are byte-identical in faithful mode. (2) A harness runs the
statistical sections of zombie_senses, zombie_population, nav_paths timing and the temperature and injury models at 1x, 2x and 4x
and requires agreement with the oracle at 5 sigma for Hazard and Count rules. (3) A property test: game-minute timers fire at the
same game times at every tick rate and every day length. (4) The determinism harness (1, 2 and 8 threads) runs at each rate.

**Where it lands in the rewrite.** The `Time` resource (`dt`, tick index, game time), the fixed-step driver, the timer plugin and the
rate-scaling helpers belong to the core steps K1 to K3 and the core plugin set; each ported plugin tags its rules and uses the helpers
from its first version. Not part of the old tree.
