# What the oracle can observe and control for simulation parity

Ledger ids: sim.oracle.rolls.001, sim.oracle.player.001, sim.oracle.time.001, sim.oracle.limits.001          Tier: exact (the facts are measured)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/oracle-capabilities.md". Format of the scenarios the driver runs:
[scenario-format](scenario-format.md).

This is the answer to the question left open in `docs/parity/sim-coverage.md` ("can a scenario pin the seed or force a roll")
and the manual for every later sim spec: what a scenario script can set, what it can read, how time moves, and what no
script can do. Every rule was measured on the stock dedicated server with the probes in `tests/oracle/sim/probes/` (C1 to
C7); run ids are in the provenance entry. Rules marked "source only" were read in the decompiled game and not measured.

## Behaviour

The dedicated server runs Lua mods. A scenario mod can build items and containers, create a player object, set its
statistics, skills and traits, set the world clock and the sandbox options, and then call the game's own update for that
player as often as it likes in one go, reading every value the Lua API exposes. All of it is synchronous inside one
server update, so a scenario of ten thousand steps takes milliseconds and nothing else (zombies, weather, other players)
moves while it runs. The only thing it cannot control is the Java random generator.

## Rules

### Rolls

- **O1 The Lua random functions can be forced.** `ZombRand` (one and two arguments), `ZombRandBetween` and `ZombRandFloat` are
  ordinary Lua globals. A script that assigns its own function to the name is obeyed by every Lua caller that looks the
  name up at call time: a chunk compiled with `loadstring`, and the shipped shared Lua (measured: a shipped function that draws
  two random coordinates returned 46, 58 untouched and 1, 1 after the override, twice). No shipped Lua file keeps a local copy of
  the function (searched the install's `media/lua`). Source: probes C1 and C6.
- **O2 The Java random generators cannot be pinned.** The generators behind the engine's own rolls (hit chances, spoilage
  side effects, loot, anything that is not a Lua call) are seeded from the operating system's secure random source when the
  server starts, and nothing in the Lua API, the server settings or the command line sets that seed or forces a draw
  (source only: the generator classes and their start-up; no setting is read; measured as a negative: two survivors created in
  one script got different random names). Consequence: a rule whose roll happens in Java is checked as a distribution, with
  many draws per scenario (a script draws 20,000 items in 0.4 s, probe C6). A rule whose roll happens in shipped Lua can be
  checked exactly by forcing the roll (O1), and that exactness is the reason to prefer it.
- **O3 Rolls of the dice are cheap.** N draws of one rule are N synchronous steps in one script: 5 sigma tests with N of
  100,000 cost seconds, not runs. The runner repeats a scenario at the scenario's `repeat` count and returns the list of reads.
- **O4 What this means for tiers.** Exact: every formula whose inputs are the state and whose roll, if any, is drawn through
  the Lua functions; plus every Java rule with its random input fixed by the state (thresholds, bounds, tables). Statistical: every
  Java-side roll (proportion of successes, spread of outcomes).

### Players and the world around them

- **O5 A player needs a loaded square.** With nobody connected the stock server loads no map chunk (measured earlier by the
  benchmark runner, and again: a player object made in a script with nobody connected had stats unchanged after 20 calls of its update, probe C2:
  hunger, thirst and boredom stayed 0 while the same calls on a loaded square moved them, probe C3). The oracle therefore connects one protocol bot
  (`tools/protocol/BOT.md`); the server loads the 13 by 13 chunks around it (about 10 seconds) and the driver starts the
  scenario when the bot's square exists. The bot is only a way to get a loaded world: the scenarios use a second player.
- **O6 The scenario player is a player object made in the script**, on a loaded square next to the bot, not added to the world's
  update list. It is created fresh for each case (empty inventory, nothing worn or held, no traits, stats at their start values, no
  profession boosts, no experience). The world never updates it by itself (measured, probe C3: 50 server updates moved its hunger by 7.8e-6, one call's worth, where 50 calls of its own update moved it by
  3.84e-4); the script calls its update itself, once for each update the case wants. One call is one update of the
  character's statistics, body damage and moodles with the clock's current multiplier (O8). Probe C3: 50 calls moved hunger by
  50 times the per-update step.
- **O7 The bot's own player is also simulated by the server** (its hunger rises by about 1.5e-5 per server update, 1.5e-3 in
  100 updates, matching O8). Use it for long natural runs that need real time; use the scenario player for everything else.
- **O8 The multiplier of an update is set by the script.** Every per-update rate in the character code is a rate per game minute
  times the raw multiplier `getGameTime():getMultiplier()` times the day-length factor `getDeltaMinutesPerDay()`
  (= 30 / minutes per day; 1/3 at the default 90 minutes). The server's multiplier changes with the update interval
  ([frame-time-multiplier](../time/frame-time-multiplier.md), 4.4 to 5.1 raw in the probes), but the script can set the factor
  `setMultiplier(f)` and the raw value scales linearly with `f` (probe C4: 4.4808 became 8.9616 for f from 1 to 2; the hunger
  step doubled with it). The driver reads the raw multiplier, then sets the factor to `m / raw * factor` so a case can ask for an
  exact raw `m` (field `setup.multiplier`). The same holds for `setMinutesPerDay` (probe C7: 60 minutes gave 1.5 times the
  hunger step of 90 minutes).
- **O9 The world clock is writable.** `setTimeOfDay(hour)` and `setNightsSurvived(n)` set the clock; the world age in hours is
  `24 n + (hour - 7)` for `hour >= 7`, `24 n + hour + 17` before 07:00 (probe C4: nights 3, hour 13.5 gave 78.5). Food ages by
  differences of this value. Calling the clock's own update advanced the time of day by `1/(minutes per day)/60 * m / 2` hours
  for one call (0.000414848 with m = 4.4808, 90 minutes per day; formula of frame-time-multiplier M5) and runs hooks (random
  ambient sounds; source only: the ten-minute climate and erosion step and the hourly events); scenarios set the clock instead and do not call it.
- **O10 Sandbox options are writable at run time.** `getSandboxOptions():getOptionByName(name):setValue(v)` changes the
  value the Java rules read (probe C7: `StatsDecrease` 3 to 5 scaled the hunger step by 0.65; the 269 option names are
  listed by `getOptionByIndex`). Assigning to the Lua table `SandboxVars` does not reach the rules
  (settled 2026-11-05, [tunable-constants](tunable-constants.md) T7: with the option at 3, assigning 1 to the table left the hunger step at the
  value for 3, and `setValue(1)` on the option doubled it; always use the option object).
- **O11 Items and containers need no world.** `instanceItem(fullType)` makes an item, `ItemContainer.new()` a free container,
  and both work without a player, a square or a bot (probe C1). Items inside a player's inventory need the scenario player.

### Reading

- **O12 Everything the Lua API shows can be read in the same script**: stats through `getStats():get(CharacterStat.X)`
  (the build moved the statistics into a stat object; there is no `getHunger()` on it), moodle levels
  `getMoodles():getMoodleLevel(MoodleType.X)` (updated by the player update: level 3 hunger at hunger 0.7, probe C4), weights,
  capacities, item ages, fluid amounts, perk levels and experience. The names are the interface (class D); the scenario format
  uses them as they are, so the same script can run on an engine that provides the same Lua API.
- **O13 Numbers come back as 64-bit doubles that hold 32-bit floats**. A value the game keeps as a 32-bit float (weights, stats)
  reads as the widened double (0.9000000357627869 for 0.9); the result files write 17 significant digits and comparators
  compare in 32 bits unless a case says otherwise.

### Limits

- **L1 The Lua clock has a resolution of 1 millisecond** (`getTimestampMs`; five reads in a row gave one value). Durations
  shorter than a millisecond are not measurable, and wall time is never an input of a sim case: game time is.
- **L2 Server updates are 10 per second at most** (frame-time-multiplier, measured 2026-11-04). A case that needs updates to pass
  in the world (a bot walking, a fire spreading, zombies moving) costs wall time; a case that calls the player update itself
  costs none.
- **L3 The scenario player is not part of the world.** Cases that need the world's own update of an actor (zombie
  perception, vehicles, fire, weather on a character outdoors, timed actions running through the action queue) need a
  connected player or a world object and are not covered here. They are the combat, zombie and world specs' job, with the
  limits of the bot ([BOT](../../tools/protocol/BOT.md): no zombie simulation on the server, zombies stand still).
- **L4 Timed actions are shipped Lua.** The queue, the duration formulas and most of the actions' effects are in the game's
  client Lua, which the dedicated server does not load (it loads shared and server Lua). Their durations therefore are not an
  engine rule: our Lua runtime runs the same files. What the engine owes them is the numbers they read (weights, skill levels,
  trait and moodle tests); those are the sim specs' reads. Whether the client Lua can be loaded into the server for an end-to-end
  check is open (spec/QUESTIONS.md, sim.oracle.clientlua.001).
- **L5 Statistics of a player under the world's care** (sleeping, temperature outdoors, wetness from rain) depend on the
  square, the room and the climate. The scenario player stands on a loaded square next to the bot, outdoors, under the server's
  real weather; cases that depend on the climate set it explicitly or avoid it (body spec).
- **L6 One server at a time per agent, about 15 seconds a run.** Server start, bot login and chunk load to the first script step
  took 13 to 16 s in total in the probes (the scenario started at server update 8 to 15 after the bot's square existed); a
  script of a few hundred cases adds seconds. The driver waits at most 300 s and kills the process group.
- **L7 The driver is for specs, not for play.** It only connects a bot and writes files in a scratch cache directory.
- **L8 Server settings of a sim run.** The runner starts the stock server with a world seed fixed (`-seed=pzr`), zombie population multipliers 0,
  and the sandbox options `MetaEvent` and `Helicopter` at 1 (never): without them random ambient and gunfire sounds reach the scenario player and
  add stress at random (seen once in body_rates, stress +1.4e-6 per update, gone with the options off). The server options `SleepAllowed` and
  `SleepNeeded` default to false on the stock server and make it reset fatigue at every update; cases that need fatigue set them through
  `setup.server`. The bot's spawn square is chosen by the server and differs from run to run (10721,10630 and 10911,10037 seen), so a case never
  names coordinates: the runner finds a free square inside a room and one outside any room within 30 squares of the bot and puts the scenario
  player there (`setup.place` `indoors` or `outdoors`).

## Ranges and edge cases

A script that raises an error inside one case loses only that case (the result line carries `ok:false` and the message; reads
taken before the error are kept). A script that runs longer than 400 ms without yielding is made to yield one update, so the
bot stays connected. Cases do not leak: the driver resets the player, the rolls, the sandbox options touched, the day length and
the update multiplier before every case; items made by a case are dropped with the case's names.

## Randomness

None in the driver. Cases of the statistical tier say how many repetitions they want (`repeat`) and the comparator applies the
5 sigma test of [sim-coverage](../../docs/parity/sim-coverage.md).

## Lua-visible API

`ZombRand`, `ZombRandBetween`, `ZombRandFloat`, `getGameTime()` (`setTimeOfDay`, `setNightsSurvived`, `setMultiplier`,
`getMultiplier`, `getTrueMultiplier`, `setMinutesPerDay`, `getMinutesPerDay`, `getDeltaMinutesPerDay`, `getWorldAgeHours`,
`getThirtyFPSMultiplier`), `getSandboxOptions()` (`getOptionByName`, `setValue`, `getValue`), `instanceItem`, `ItemContainer.new`,
`IsoPlayer.new`, `SurvivorFactory.CreateSurvivor`, `getOnlinePlayers`, `getCell():getGridSquare`, `getTimestampMs`, `CharacterStat`,
`MoodleType`, `Perks`, `CharacterTrait`.

## What the scenario mod must provide (for our engine as well)

1. The calls above with these effects: a script assignment to the three random globals is used by Lua callers, and the Java-side
   random is not controlled.
2. A player object that can be made from a script, placed on a loaded square, that updates its statistics and moodles when its
   update is called, with the multiplier read from the clock.
3. A clock with writable nights and hour, a writable multiplier factor and day length.
4. Sandbox option objects whose values the rules read.
5. Items and free containers that exist without a world.

## Harness

`tools/oracle/sim.py` (runner, new), `tools/oracle_mod/media/lua/server/PzrSim.lua` (driver mod, new),
`tests/oracle/sim/runner/` (standard case runner, reset modules), `tests/oracle/sim/probes/c1` to `c7` (the measurements above).
Checks of the run: script started and ended, no fatal server log pattern, the jar equals the lock, every case answered once, the
bot's square loaded. A run that fails a check is stored under `discarded/`.

## Triage of the zombie fight measurements (2026-11-07, harness author)

The fight (lunge, attack, stagger, knock-down, eating, wounds, thumps) has eight open numbers (docs/design/ecs.md section 42, deviation rows D040 to D044). Which stock process
can measure each, decided from O1 to O13 and L1 to L7 above and from the earlier client oracle (`tools/oracle/client_motion.py`, [client-rates](client-rates.md)). The rule behind the
split: the **server** runs no zombie mind (zombie-behaviour B6; L3), so it answers only what a script can call on an object or a character the script makes (the damage a reported
thump does to an object, what a hit does to a zombie's numbers); the **client** that owns a zombie runs its state machine, so every timing, distance and decision of the fight is read there, from a
row per client update (state name, place, facing, target) of the zombie and the player.

| # | Measurement | Process | Why | Result |
|---|---|---|---|---|
| 1 | Distance to the target at lunge start, at first attack, at the stop of the lunge | client | The lunge and the attack are states of the zombie's own machine; the server zombie stays idle (B6). The client logs state and positions at every update | measured (Fight measurements F1) |
| 2 | Lying time after a knock-down, 30 or more | client | The three states of a knock-down (fall, on the ground, get up) are the machine's; a script can set the knocked-down flag on a client zombie (as `zknock` did), the length is read from the states | measured (F2) |
| 3 | Stagger length against the weapon's stagger-time modifier | client | The modifier is a number the server can read (combat-hit H5), but the length of the stagger is the length of a state. A script calls the game's own hit function on a client zombie with weapons of different push-back and Strength | measured (F3) |
| 4 | Damage of one reported thump on a door, gate, window, wall, barricade by zombie strength 1 to 5 and by number of thumpers | server | The server applies the damage a client reports by calling the object's own hit function with the zombie; a script calls the same function (the B5 probe). The strength of each zombie is a private field, readable in the debug-mode server | measured (F4) |
| 5 | Thump rate on doors and windows by zombie kind | client | When the zombie thumps is the machine's (the thump state and its animation); the damage per thump is item 4. The client logs the sound each thump makes (radius 20, volume 20) with the update number | measured (F5) |
| 6 | The wound after a zombie attack: bleeding time, the infected flag, a second wound on the same part | client | Whether an attack lands and on which part is the owner client's decision (zombie-behaviour intro); the server only receives the result. The body of the client's player is readable part by part through the Lua API | measured (F6) |
| 7 | How fast the recent-hit count falls | client | The count lives in the zombie and is decayed by the zombie's own update; combat-hit H4 measured that it does not fall on a zombie that is not in the world. A script on the client reads the counter every second after a known number of hits | measured (F7) |
| 8 | Eating creep (direction, speed) | client | Eating is a state of a zombie that has found a downed body; the downed player is the one body a script on the client can get (a god-mode player attacked by sprinters ends lying, client-rates Z3). A dead zombie's body did not attract an idle zombie in 8 s | measured (F8), the dead-body variant not reached |

Nothing in the list is impossible with the available API. What remains open, and why, is under "Fight measurements" in [zombie-behaviour](zombie-behaviour.md) and in `spec/QUESTIONS.md`.
