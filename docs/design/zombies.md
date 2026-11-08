# Zombies: `pz-zombies`

Status: first behaviour built 2026-11-06 (implementer, Track C: from `spec/sim/noise-hearing.md`, `client-rates.md`, `navigation.md` N16 to N22
and the oracle goldens only; the decompiled source and the shipped Lua were not opened). Ledger rows: `sim.noise.spread.001`,
`sim.zombies.hearing.001`, `.002`, `sim.zombies.senses.002`, `sim.zombies.speed.002`, `sim.pathfinding.follow.001`. Harness:
`tools/parity/zombie_senses/`. Population built 2026-11-06 (section 7; rows `sim.population.spawn.001`, `.outfits.001`, `.respawn.001`,
`.virtual.001`, `.events.001`; harness `tools/parity/zombie_population/`).

Scope of this step: a zombie that is made by a test or a script stands, notices a player by sight, hears sounds, reacts with the measured timing,
follows a route to a target or to the spot it chose, and crosses windows, fences and doors as the spec says. No combat, no wandering, no animation.
(Combat, the lunge, attack, stagger, knock-down and eating, wounds and thumps, is the separate fight plugin: ecs.md section 42.) The population (how many zombies there are and where they come and go) is section 7.

## 1. Components and the system

A zombie is an entity of kind `Zombie` with four components:

| Component | Crate | What |
|---|---|---|
| `Position { x, y, level }` | `pz-actors::placement` | exact place in squares; the square is the floor of each coordinate (the middle of (3, 5) is (3.5, 5.5)) |
| `Facing(radians)` | `pz-actors::placement` | direction of `(dx, dy)`, east 0, south a quarter turn |
| `ZombieStats` | `pz-zombies::stats` | speed kind, walking speed (squares per second), sight 1 to 3, hearing 1 to 3, strength, two fixed rolls for noticing |
| `Mind` | `pz-zombies::mind` | `Goal` (none, a spot, a target), `Phase`, the route being walked, the request in flight |

A player is a `Player` entity with a `Position`; `World::place_character` gives an existing character one. Players are the only targets today.

`ZombieStats` are drawn when the zombie is made (`World::spawn_zombie(lore, crawler, position, facing)`, from the world's random stream) from the
`ZombieLore` options: speed kind (B1: one kind per option, or fast shamblers and shamblers evenly, sprinters by `SprinterPercentage`),
walk type evenly among the types with a measured speed (fast shamblers 1, 3, 4, 5, since type 2 never occurred in the oracle; shamblers
`slow1` to `slow3`), sight and hearing (B4: fixed, 1 to 3, or 2 or 3 for the stock option 5), strength (B2).

`ZombieSystem::update` is the whole Zombies phase, in this order:

1. read the players (handle, position) once;
2. take the answers to earlier requests for routes from the desk and give them to their zombies;
3. step every zombie (`step::step_zombie`): it reads its own components and the shared `StepEnv` (tick, tunables, world, players, sounds) and writes its
   own components and a `StepOut` (a route request, sounds it made). Its random draws come from `WorldRng::for_stream(phase_seed, entity)`, so the result
   of a step does not depend on the order of the zombies or on how many threads run them. The loop is sequential today; the step is already the unit
   of a parallel loop (disjoint writes by construction);
4. hand the requests to the desk and return the sounds the zombies made, both in entity order.

`pz-zombies` cannot depend on `pz-sim`. The simulation implements `RouteDesk` (`pz-sim::zombie_desk`, over `PathService`: ask, take the answer, read the
piece on the edge between two squares) and gives the system the sounds. `PhaseContext` has `noise: &mut NoiseQueue` (anything can `post` a `Sound`; the
Zombies phase takes them all, in the order posted) and `zombies: &ZombieSystem`; `PhaseContext::phase_seed()` is the seed a phase derives per-entity
streams from.

## 2. Hearing (noise-hearing N3 to N9)

`hearing::worth(sound, hearing stat, distance, places)` is `volume x (1 - k d^2 / reach^2)`, 0 when negative, `reach = radius x (3.0, 1.0, 0.45)` and `k`
1, 1.2 or 1.68 by the rooms of the two squares (read from `WorldView`: outdoors is no room). The distance counts 3 squares per level. A free zombie
(no goal, standing) responds when the worth, judged from the zombie's whole-number square, is above zero (N5); a sound made by a zombie never draws one
(N9), and a zombie with a target or a goal ignores sounds. The response is drawn once (`reaction::draw_reaction`): the zombie leaves idle after
0 to 0.8 s, turns for 2.1 to 3.75 s (both from the deciles of the oracle's 181 reactions, so the medians and the spread are the oracle's), then walks. The
route to the spot is asked for when the turn begins, so it is ready when the turn ends. The spot is the sound's square moved by up to Manhattan distance
divided by 2.5 squares in each direction with a clear line, or a random spot within 2 squares (4 for poor hearing) without one (N8, source only).

## 3. Sight (client-rates S1 to S8)

A free zombie notices a player on its level when the line is clear (`pz-vision` `line_between` over a `LazyBlock`, the server's diagonal rule) and
either the player is inside the cone (half angle 115 degrees, the middle of the measured 110 to 120) and the zombie's own `notice_roll` is under the
share at that distance (`SightTunables::notice_share_by_stat`, a line through the cells of S2 and S8 for eagle, normal and poor sight), or it is outside
the cone, within 22 squares, and its `outside_cone_roll` is under 0.11 (S1's residue, "not sight" in the spec, with no distance law). The rolls are fixed
per zombie, which gives the measured "at once or not at all": a zombie that does not notice at 15 squares does notice when the player comes within 10.
The notice makes the player the zombie's target at once.

## 4. Following (navigation N16 to N22)

`Phase::Walking` with a route, or waiting for the answer to a request. The zombie walks at `walk_speed` along the corner points (no slowing at a
corner: the leftover step of a tick carries on to the next piece). On a straight run (a route of two points) it walks at the target's live position (N22: "walk
straight at the target all the time"); on a route with corners it walks to the next corner and, on arriving at each corner that is not before a
crossing, asks again from there and keeps walking the old route until the new one is handed back (N22). **RULE CHANGE (2026-11-06, navigation N35, supersedes this corner renewal):** the follower must keep its route until a check about every 10.5 s after the route was made and, at a check, drop the route and ask again only if the target has moved; it does not renew at a corner (a last corner still asks again). A target farther than 17.35 squares (the middle of
16.9 and 17.8, N21) is dropped; the zombie walks on to the end of its route.

A route point flagged `CROSSING` is looked up through the desk (the piece on the edge between the two squares):

| Piece | What the zombie does | Spec |
|---|---|---|
| open door | walks through | N17 |
| closed door | stands (`Phase::AtDoor`, reported as idle) and looks again every 1.45 s; a lone zombie never opens or hits it | N17 |
| closed window | hits it every 2.4 s for its strength (glass 50: 17 hits of 3, 40.8 s, a 20/20 sound each), then climbs 4.0 s | N18 |
| open, broken or smashed window, a bare sash | climbs 4.0 s | N18 |
| low fence | hops 4.33 s | N19 |
| player-built wall | walks up to it and then behaves as with no route: stands and asks again | N20 |
| tall fence | never in a route (the finder goes round) | N19 |

No route: the zombie stands and asks again every 1.45 s (path-find state for 0.52 s of it, then idle). A route whose first piece is a crossing is walked to the
square's middle first. Names of states (`ZombieState`): idle, turn alerted, walk toward (a route of two points), path find, hit window, climb window, climb fence.

## 5. What is a named input, and what is not built

- **Door and window state (built 2026-11-06, [world](world.md) deviation 20).** The state is read from `WorldView::object_state`: `RouteDesk::door_is_open` in `pz-sim`'s `ZombieDesk` is `pz_nav::door_is_open_between`, and the nav view gives `Window { open }` from the window's state (open with no barricade; smashed, locked and barricaded count as shut). Nothing in `pz-zombies` changes for the state itself. One follower fix came with it: `arrive` no longer asks for a renewed route at the point before an open door (the renewed route starts with the same point under the zombie's feet, so it asked for ever and never crossed); a zombie now walks through an open door (`pz-sim/tests/door_states.rs`). The glass health of a window being broken is the zombie's own (a second zombie starts from 50 again), and a broken window is not written to the world: the zombie does not yet make the `SmashGlass` change when the glass goes.
- **Sounds live one update** (the original keeps them 16 updates). A zombie that is busy when a sound is made never hears it later.
- **Not built** (the spec has the numbers or the open question): N7 idle wandering (half of idle zombies move within 20 s); N9's deaf period and the
  re-path hold-off of a zombie already walking to a sound; the 1,000-update memory rule (Z6: a target that is out of sight 15 to 18 squares away goes at
  1,000 updates, any memory option); the stance of the player (a walking player is noticed from behind by 16 of 20 zombies within 10 squares, case
  `motion.sight.walk_behind`); the client's position steps every 5 updates (the zombie moves every tick at its speed); lunge, attack, stagger, eat, get up (Z2 to Z4);
  crawlers' own movement rules; walk type 2 of the fast shamblers; the sprinter percentage's mixing rule beyond "sprinters first, the rest evenly" (B1: unconfirmed);
  noise made by the players and the world (footsteps N1, makers N10: the posting side, `NoiseQueue::post` is the call); rain and clothing factors of hearing (read 1.0 in the oracle).
- **Open in the spec:** where the outside-cone notices of S1 come from (the sound flag was false for all), and how much of the 11 percent is a hearing effect.

## 6. Tests and the harness

- `cargo test -p pz-zombies` (24 unit tests: stats draws, the worth law and the places, whole-number square, the spot, the sight law, the cone, the line, reaction ranges, crossing kinds), `cargo test -p pz-sim --test zombies`
  (17 tests in a running world: hearing, sight, walking speed, a corner, the next-corner rule, no route, the drop distance, window, closed window, fence, door, determinism).
- `python3 tools/parity.py run zombie_senses`: `compare.py --prepare` writes the oracle's trials as scenes (the places of every zombie and the sound of the golden
  react trials, the rows of the sound manager, the cells of the sight tables), `sim/examples/zombie_probe` runs them in a world (the probe is in `pz-sim`
  because the world is: `pz-zombies` may not depend on `pz-sim`; it shares `examples/shared/zombie_scenes.rs` with the tests) and `compare.py` holds the rows to
  the checkers of `tests/oracle/sim/check_noise.py` and `check_motion.py` (imported) and to a two-sample test of the reaction distributions and of each sight cell at 5 sigma.
  The follow rules (N16 to N22) have no stored golden trial; the harness holds the probe's numbers to the spec's. Two cases are named known (N7 control, walking player from behind).

## 7. Population (2026-11-06)

Built by an implementer on Track C from `spec/sim/zombie-population.md` (P1 to P22), `zombie-behaviour.md` B3, the oracle goldens under
`.local/golden/zombies/` (labels `B_ R_ M_ H_ T_ A_ PM_ PQ_ PR_ PC_ PP_ PT_ HORDE_30`) and `pz-world`'s map; no decompiled source and no shipped Lua read.
The code is `zombies/src/population/`, the world's side is `pz-world::zombie_map`, the wrapper in the simulation is `pz-sim::PopulationService`.

### 7.1 Shape: state, rules, wrapper

The coordinator asked for rules that can become scheduled systems later. The population is built in three parts that never mix:

| Part | What | Where |
|---|---|---|
| **State** (what can become a resource) | `PopulationState`: a `ChunkMemory` per chunk (created or not, when it was left, its records, how many reloads), the loaded set, the cells' spreads, the home cells, the building index, the arrivals due later, a serial. `Rules`: the options, the `PopulationTunables`, the `OutfitMix`. Plain data, no references into the world | `population/system.rs` |
| **Pure rules** | `PopulationState::step(&StepContext, &[ZombieSnapshot]) -> Changes`, the steps under `population/system/` (`load`, `absence`, `arrivals`), and the free functions `amount::*` (counts), `outfits::OutfitMix::*`, `ground::Ground::*` (open squares, walls), `indoor::roll_room_groups`, `spawn::{make_zombie, maybe_sit_against_wall, draw_health}`, `absence::{respawn_share, redistribution_share, refill_share}`. They read plain inputs and a random stream, change only the state they are given, and return `Changes { despawn, spawn: Vec<NewZombie>, report }`. They write to no entity store and to no world | `population/*.rs` |
| **Thin wrapper** | `PopulationSystem::update(entities, env, now_hours, loaded_now)`: reads the zombies into `ZombieSnapshot`s (`read_zombies`), builds the `StepContext`, calls `step`, applies the changes (`apply`: `despawn` and `NewZombie::spawn`, the one place a population zombie is written). In the simulation, `PopulationService::update` (`pz-sim/src/population.rs`) turns the players' entities into the loaded set (`LoadedAreaShape::union_around`) and calls it from the Zombies phase before the zombies move | `system.rs`, `pz-sim/src/population.rs`, `pz-sim/src/world/zombies.rs` |

Randomness is by named streams (`streams.rs`: `FirstLoad`, `Indoor`, `Restore`, `Rearrange`, `CellSpread`, `Events`), each keyed by what it is about (the chunk, the cell, a load or event serial), never by the order of the work: two runs with
the same seed and the same loads give the same zombies (test `the_same_seed_gives_the_same_population`, and in a running world `the_same_seed_gives_the_same_zombies`). Nothing is parallel yet; a chunk's first load needs only the state of that chunk and its cell,
so it can be.

### 7.2 What happens, in the order of `step`

1. **Zombies outside the loaded set become records** (P8). A record keeps the place, the outfit and the sex and whether the zombie stood in a room; nothing else (health, stats and what it was doing are made again, P13). A zombie that no population made has an empty outfit on record. A removed or killed zombie leaves no record (P15). Chunks that left the set remember the world age they left at.
2. **A chunk entering the set for the first time is populated** (P1 to P7, P19). Outdoors: the chunk's stored intensity (through the noise mask, `pz-world::zombie_map`) gives the chance of a group; the group's size is the factor (population-multiplier curve times the start-to-peak line at the world day) rounded up or down by chance; each zombie takes a random open square (ground, no room, nothing solid), a sex, an outfit of that sex's mix, and tries to sit against a wall. Rooms: each building rolls once, when the chunk of its north-west corner is made, for one group (1 to 8) in one outfit in one of its rooms. `Zombies` 6 makes nothing; `Distribution` 2 uses a flat chance for every chunk.
3. **A chunk entering again** (P12 to P18). First the records of the returning chunks of a cell are treated together, by how long they were away: a cell other than the cell the world started in, away for at least `RedistributeHours`, keeps 20 percent of its outdoor records and moves the rest (two thirds to any chunk, a third to a chunk with intensity); an area that holds under half of what its first load would give (an emptied one) gets back a share of the missing, by redistribution (a fixed share once away `RedistributeHours`) and by respawn (a share per completed `RespawnHours` interval after the unseen hours, times the multiplier), in the north row of the loaded area and spread over its chunks. Then the records become zombies on their squares with new health and new stats; an outdoor zombie may sit down beside a wall within 3 squares (not on a square another zombie of the area stands on); the buildings of the chunks roll for new room groups again unless the area was empty.
4. **Arrivals that are due** (P10, P22): a gunshot or an alarm (`PopulationSystem::console_event`) brings 1 to 6 zombies to the north row of the loaded area 0.03 to 0.09 game hours later; a helicopter brings none; `call_horde(count, line, now)` brings exactly `count` zombies to the border where the line crosses it, a little inside, 0.05 to 0.09 hours later.

A loaded, watched area changes in none of these steps (P20). The loaded set is the union of the players' areas, so a second player on the same square adds nothing (P21). The area of one player is `LoadedAreaShape` (24 by 16 chunks by default, the town's shape; the oracle's shapes vary with the place, so the harness passes the exact chunks of each census).

### 7.3 The numbers, and which are fits

All in `PopulationTunables` (`population/tunables.rs`) with their rule. Measured and used as given: the chance of a group by stored value 1, 2, 3 (0.67, 0.47, 0.44; values above 3 use 0.44), the flat chance 0.175 of `Distribution` 2, the female share 0.52, the toughness health ranges (B3), the room group sizes (107 groups) and their outfit shares, the outdoor outfit shares by sex (2,373 outdoor zombies), the border and arrival counts (3 to 10 after a gunshot and an alarm), the horde's inset 1.1 and spread 1.8.
**Open rules, modelled as the measured result** (each is a named parameter; none is a claim about how the original does it):

| Parameter | Value | Why it is a fit | Question |
|---|---|---|---|
| `curve` (population multiplier) | 1.0 up to 0.65, then `(setting/0.65)^1.63` | two points: 0.3 and 0.65 equal, 1.3 gives 3.1 times | `sim.pop.totals.001` |
| `cell_spread` | 0.05 | the totals of six fresh worlds were wider than independent chunks (sd 11 against 8), the eight world-day runs were narrower; the middle. The shape of a chunk's count at other settings is also a fit (counts of exactly the stored value at multiplier 1.3, 0 or 3 at a factor of 3) | `sim.pop.totals.001`, `sim.pop.counts.001` |
| `sit_roll_chance` | 0.28 | 37 percent of the open squares of chunks with intensity have a wall edge within 3 squares and 10.3 percent of zombies sit; 57 of 59 of the oracle's sitters stand beside a wall edge of the engine's map | `sim.pop.sit.001` |
| `redistribution.keep_share`, `uniform_share` | 0.2, 0.67 | 12 of 65 and 12 of 53 stayed; 21 of 50 outdoor zombies in zero chunks afterwards | `sim.pop.redistribute.001` |
| home cell exempt from the rearrangement | the cells the first loaded area touches | the town cell kept 61 of 67 and 51 of 57, the east cell 12 of 65 | `sim.pop.redistribute.001` |
| `redistribution.refill_below_share`, `refill_share`, `border_row_share` | 0.5, 0.22, 0.42 | an emptied town area got 24 and 5 back, an untouched one nothing; 11 of 24 and 14 of 36 in the north row | `sim.pop.border.001` |
| `respawn.step_share` | 0.18 per completed interval, linear in the multiplier | 36, 10 and 8 back for (12 h, 1), (12 h, 0.3), (24 h, 1); 0 with unseen hours 60; the 24 h row is 2 sigma under the fit | `sim.pop.respawn.rate.001` |
| room groups on reload | chance 0.045 per building, not in an emptied area | +1, +1, +6, +4 new room zombies on four town reloads, none in the east, none in the emptied area (P15) | `sim.pop.indoor.001` |
| `events.*` | 1 to 6 per gunshot or alarm, delays | the cause that pulls zombies to the border is not known | `sim.pop.border.001` |
| outfit mix | one measured mix for every zone | only the town zone was exercised; the zone definition table is Lua | `sim.pop.zonemix.001` |

Not modelled: rally groups (`sim.pop.rally.001`), the first two-player outlier (`sim.pop.players.001`), the scheduled helicopter and meta events (`sim.pop.events.001`), zone and room outfit tables from the Lua runtime, zombies walking toward the loaded area while only records (the original's probable picture of P17), crawlers, fake-dead zombies and skeletons (none in 887), the memory option.
Redistribution and respawn are decided when an area is loaded again, from how long it was away, not hour by hour for the records of unloaded chunks; for what a census can see this is the same (P16 to P18 are all comparisons of the area before leaving and after returning), and it costs nothing while nobody looks.

### 7.4 Tests and the harness

- `cargo test -p pz-zombies` (58 unit tests: 34 are the population: options, streams, counts, outfits, a sitting zombie beside a wall, and one test per rule P1 to P5, P7, P8/P12 to P15, P16 to P18, P19, P20, P21, P22, P10, determinism),
  `cargo test -p pz-sim --test population` (5: a player's area is populated, a watched area stays, leaving and returning, a second player on the same square, determinism).
- `python3 tools/parity.py run zombie_population`: `compare.py --prepare` turns each of 69 golden runs into a replay (the options of its case line; the ages, the loaded chunks and the listed chunks of each census; the oracle's clear and modify steps; the console commands before the event censuses; the east area the player walked to between the emptied census and the return);
  `zombies/examples/population_probe` replays them on the population over the real map (`WorldBuilder`, erosion on, the noise mask of the seed `pzr`) five times each with other streams and writes the censuses in the oracle's own line format; `compare.py` points the research checker `check_population.py` at each replicate (its 18 verdicts, exact ones in 5 of 5, statistical ones in at least 4 of 5) and adds 5-sigma sections: per-chunk counts and chances by value (P2), the multiplier rows (P5), the world-day runs (P19), the kinds of zombie (P6, P7), reloads (P12 to P14), away areas (P16 to P18), events, horde and second player (P10, P21, P22), and the map (every listed chunk's intensity equals the oracle's, the oracle's zombies stand on squares the engine calls open, its sitters beside a wall).
  Result 2026-11-06: 59 checks hold, 0 fail (19200 of 19200 intensities equal; P2 shares of chunks with none, one, two or more: oracle 0.473, 0.517, 0.011, engine 0.499, 0.492, 0.009; P12 on the old square 0.90 and 0.90; P16 24 of 118 against 151 of 570 in place; respawn 8 to 36 back; the horde exactly 30 at the border in 5 of 5).
  The engine's outdoor rate per chunk with intensity is 0.52 against the oracle's 0.56 (z -1.8), consistently a little under in every row: the wall seat moves a few zombies across chunk edges and the cell spread is a guess.

