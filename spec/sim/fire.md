# Fire: lighting, burning time, spreading, what burns, characters on fire

Ledger ids: sim.fire.start.001, sim.fire.life.001, sim.fire.spread.001, sim.fire.indoor.001, sim.fire.rain.001, sim.fire.character.001, sim.fire.campfire.001
Tier: exact (start numbers, burning time), statistical (spreading)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/fire-power-fluids.md". Index: [fire-power-fluids](fire-power-fluids.md). Companions:
[calendar-climate](calendar-climate.md) (rain), [frame-time-multiplier](../time/frame-time-multiplier.md) (the 30 fps multiplier), [noise-hearing](noise-hearing.md).

Written on Track C, oracle first: stock dedicated server, silent, scratch cache, one slot behind the resource guard, one protocol bot. The decompiled game and the shipped
Lua were not read for this file. The oracle has a small world (the connected character's neighbourhood: 8 to 15 clean outdoor squares per run), so the
spreading numbers are small samples, stated as such; what the oracle could not reach is listed at the end and in spec/QUESTIONS.md.

## Behaviour

A fire is an object on a square with two numbers: an **energy** (how strongly it burns and how much it can give away) and a **life** (how long it still burns). It burns away
by itself in a fixed time. While it burns it may light the squares around it, which costs it energy; the new fires start weaker. Indoors a fire destroys the
floor covering, walls, doors, windows, curtains and furniture it burns on and leaves burnt tiles. A character standing in the fire or set alight loses health at a rate that
follows the update multiplier.

## Inputs

- The two start numbers given to the new fire (the game's lighting actions use 100 for energy and 500 for life), the square's floor.
- The sandbox option `FireSpread` (default true) and the server option `NoFire`.
- The update's 30 fps multiplier (3.0 at the server's 10 updates a second).

## Rules

- **FI1 Start numbers (measured: 108 reads of a grid of start arguments, 140 squares at 100/500, 24 more).** A fire lit with start energy `a` and start life `b` on a square with no fire
  exists when `a` is above 0 (an energy of 0 lights nothing). Its life is `b` (every row). Its energy is `max(5, a - offset)` where the offset depends on the floor: **35** on natural
  ground (blends_natural tiles), **80** on asphalt (blends_street tiles), **0** on interior floors (carpet, tile, wood: 42 squares), on exterior paving (tilesandstone) and on burnt
  ground (a second fire on a square the first one burnt gets `a`: 12 squares). Measured for `a` of 10, 25, 50, 100, 150, 200, 300, 500 and `b` of 50 to 2,000. Examples: `a` 100 on
  grass gives 65, on asphalt 20; `a` 50 on asphalt gives 5; `a` 200 on asphalt gives 120. A vegetation object on the square can add **50** on top (65 becomes 115 in 20 of the 45 natural
  squares that held an object besides the floor: the tall grass overlays numbered 24, 25, 28, 48, 49, 50, 52, 53, and two flowers; the grass overlays 40, 65, 66, 68, 69, the ferns and the fence did not). Which
  property of the tile makes the bonus is open (sim.fire.start.002). In one run (r6) the first two natural squares gave 100 (offset 0) for reasons not found: sim.fire.start.002.
- **FI2 Burning time (measured, 121 updates + 67 fires).** At every update the life falls by the update's 30 fps multiplier (2.80 to 3.00 at the server's pace); after 120 updates the
  sum of the multipliers and the drop agreed to under 1. The life shown is a whole number. A fire of life 500 therefore lasts 167 to 171 updates (about 17 seconds)
  and was gone at that time on every ground, at every energy and under rain 1.0 (67 of 67 fires). The fire does not need fuel and its energy does not change its time (it only
  changes what it can spread: FI3).
- **FI3 Spreading (statistical, small samples).** While it burns, a fire can light a neighbouring square at distance 1 or 2 (both axes within 2). A spread costs the spreader energy and the
  new fire gets the spreader's remaining energy minus the same cost (at least 5), or the parent's energy when the cost is 0. The first spreads of 12 fires showed three costs: **35** (on
  natural ground: 65 -> 30 with a new fire of 5; 200 -> 165 with 130 on burnt natural ground), **80** (on asphalt: 120 -> 40 with a new fire of 5; 5 of 5 single lights) and **0** (the r6 squares: the
  parent kept 100 and the new fires started with 100). What picks the cost is not known (sim.fire.spread.002). A new fire has its own life: 357 to 560 in eleven (parents
  of 500), but 1,000 to 3,000 where the cost was 0 (a grass fire that kept spreading for the whole 450-update window: 9 and 11 squares lit by two fires), and its spread delay
  (the fire's waiting number) was 1 to 1,320. A fire of energy 5 was never seen to spread. On natural ground 12 of 12 fires (r3) and 3 of 4 (r4) lit a neighbour within
  their 167 updates, the first 38 to 133 updates after lighting; in r4 the four fires of energy 200 lit 5, 5, 7 and 12 squares. On asphalt, energy 120 lit a neighbour in 5 of 8 fires,
  energy 20 in 1 of 5. Indoors 6 of 12 fires lit 1 or 2 neighbours (energy 100). **The sandbox option `FireSpread` off stopped spreading in the one controlled test:**
  0 of 4 fires with the option off against 2 of 2 in the same session with it on (grass, same energy). The chance per update was not isolated: sim.fire.spread.002.
- **FI4 What burns indoors (measured, 12 squares, one 500-life fire each).** The floor tile becomes the burnt floor tile (11 of 12; the twelfth was a street tile in a doorway and
  stayed), wall tiles on or beside the square become burnt wall tiles (7 of 12), and these objects disappear: curtains, window sashes and the glass window, doors with their frames, sofas and armchairs, bathroom fixtures, a roof-top furniture piece, wooden exterior walls (replaced by burnt wall tiles). One floor rug stayed and another disappeared. A light switch on a burning exterior wall disappeared. Which exact materials are flammable is a property of the tiles and is open: question sim.fire.materials.001.
- **FI5 Rain does not shorten a fire but it stops it spreading (measured, small).** Under a forced rain of 1.0, fires of life 500 had life 321 after 60 updates, equal to the dry fires of the
  same time (321), and all lasted 167 updates: rain did not put them out. In the same session on fresh grass squares of energy 100, 2 of 2 dry fires spread (to 9 and 11 squares) and 0 of 2 under rain
  (0 of 4 more under rain on burnt ground in another run, and 0 of 3 on asphalt of energy 120). So rain appears to prevent spreading; the sample is small (sim.fire.rain.002).
- **FI6 A character on fire loses health in proportion to the update multiplier (measured).** A made player set alight and updated 10 times lost, per update, 0.1363 health at a
  multiplier of 1, 0.2683 at 2, 0.6336 at 4.8 and 1.2878 at 9.6 (that is 0.132 to 0.136 per unit of multiplier), and its pain rose by about 0.1 per update regardless of the
  multiplier. The character's own fire numbers: a kill rate of 0.0038 and a spread probability of 6 for the player. Whether standing on a burning square sets a
  character alight, how long it burns, what a zombie does, and the death of a zombie were **not reached**: the zombie spawn call returned no zombie at six squares in three runs (with the outfit name `Generic01` too), and the made
  player is not part of the world update. Questions sim.fire.zombie.001, sim.fire.character.002.
- **FI7 Smoke (not measured).** The smoke-lighting call placed nothing readable and a burnt fence tile appeared on the square from the earlier fires: nothing can be said.

## Not reached by the stock server

- Campfires, fireplaces, braziers and wood stoves: no object of these kinds could be made from a tile on the server (the plain object made from the sprite lacks the
  fire behaviour; the three constructor forms tried were refused), and the built campfire is created by the game's client Lua. Their fuel use, burning time per fuel, heat
  radius and the fuel values of flammable items are therefore **not specified** (questions sim.fire.campfire.001, sim.fire.fuel.001, sim.fire.heat.001).
- Lighting sources (lighter, matches, kindling) and extinguishing by water or a fire extinguisher are client actions (timed actions in the shipped Lua): the dedicated server
  does not load them (oracle-capabilities L4). The fire object can be put out by a script (the square's stop-fire call); the actions' durations and conditions are for the
  Lua runtime, not the engine.
- Burning vehicles, explosions, burning corpses, fire and noise, the light a fire gives (light radius 1 was read on a lit fire object), the safehouse rule `SafehouseAllowFire`.

## Ranges and edge cases

Start energy at or below 0: no fire. Start life below 1: the fire is gone at the next update (not tested). Two fires on one square: not tested. A fire starts on any square
that exists, indoor or outdoor; no roof check was seen.

## Randomness

The first spread time, the number of squares lit, and the child's life and delay are random (draws in the game's own generator, which no script can pin: oracle-capabilities O2). The
engine need only match the distributions once they are measured with a larger sample; the start numbers, burning time and the energy rule are exact.

## Quirks

- Q155: the offset taken off a fire's start energy depends on the ground (35 natural, 80 asphalt, none on burnt, indoor or paved floors; some plants add 50), so the same lighting action makes a weaker fire on asphalt (FI1).
- Q156: the new fire from a spread does not inherit the parent's life; it gets a random one (357 to 560 mostly, up to 3,000 seen against a parent's 500) (FI3).

## Harness

Probes `tests/oracle/fire_power_fluids/probes/fi1_fire`, `fi2_fire` (run `fpf_r3`), `fi3_fire_stats` (run `fpf_r4`), `fi4_fire_big` (`fpf_r6`), `fi5_offset` (`fpf_r7`). Model `tests/oracle/sim/model_fpf.py` (`fire_start`, `spread_child_energy`),
checker `python3 tests/oracle/sim/check_fpf.py` (rules FI1 to FI3).

## Answered and open

Answered: start numbers by ground, burning time, the energy cost and size of a spread, indoor effects, rain does not shorten a fire, health lost while burning. Open: everything under
"Not reached", the chance and delay of spreading, the fire option, materials, rain and spreading, zombies.
