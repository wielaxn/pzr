# Fire, electricity and fluids in the running world: index, method and what the stock server reaches

Ledger ids: sim.fluids.*, sim.power.*, sim.fire.* (listed in the three parts)
Tier: exact for the rules marked verified; statistical for fire spreading
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/fire-power-fluids.md" (covers the four files of this set).

Parts:

- [fluids-water](fluids-water.md): drinking effects (stats, alcohol, poison, taint, traits), what a container reports, rain collection, item fluid containers, water supply.
- [electricity-generators](electricity-generators.md): the grid shut-off day, generator reach, fuel use per object, noise, batteries.
- [fire](fire.md): start numbers, burning time, spreading, indoor damage, rain, characters on fire.

Written by a spec writer on Track C, oracle first, research only (no `crates/` edit, nothing committed). No Lua call names, class names or method names appear in these files
(exact calls stay in the local probe scripts under `tests/oracle/fire_power_fluids/` and in the `.local` goldens); sandbox and server option names, item and fluid names and tile
names are game data and are written as they appear in the data. No number comes from the shipped Lua. The decompiled game was read only after the oracle had shown an effect,
for two questions (the alcohol stomach factor and the 0.75 of tainted water), and each was then confirmed again by a sweep of new oracle cases (provenance entry).

## How the oracle reaches these systems

The stock dedicated server runs with one connected protocol bot, which makes it load the chunks around the bot (oracle-capabilities O5). Scripts run in the server's update loop,
so anything the world does over time (rain filling a container, a fire burning, a generator's noise and hourly fuel) is observed by letting server updates pass (10 a second), with
the clock sped up to one minute a day where hours must pass. Objects the script makes with the game's own constructors behave as in play (a fire object, a generator, a floor item); a
sprite alone makes only a plain object with the tile's container (a fridge) but without the appliance's behaviour. A character made by a script is updated only when the script calls its
update (so it is not burnt by a fire under it, and the zombie spawn needs the outfit name `Generic01` and a chunk with population allowed).

Runs (stock build, silent, behind the resource guard, one slot; the first two were set aside by the runner because of an error of the probe in its last section, the rows before the error are complete and used): `fpf_r1` (first survey), `fpf_r2` (rain, drinking grids, power; stopped by an error of the probe in its last
section, the rows before it are complete), `fpf_r3` (power v2, 61 fluids, fire), `fpf_r4` (fire statistics), `fpf_r5` (fixtures and a switch with a generator), `fpf_r6` (larger fire
sample, zombies), `fpf_r7` (start energy on 140 squares) and `fpf_cases` (384 cases). Goldens are under `.local/golden/sim/` and are not committed.

## Agreement

`python3 tests/oracle/sim/check_fpf.py` runs the model (`tests/oracle/sim/model_fpf.py`, written from the rules of the three parts and the install's fluid scripts) against all of the
above. Result at the end of this pass: see "Counts" below; the rules checked and the number of checks per rule are printed by the checker.

## Counts (2026-11-05)

`python3 tests/oracle/sim/check_fpf.py`: **3,591 comparisons agree, 0 differ** (plus 384 "case answered once" validity checks). By rule:

| Rule | Agree | What is compared |
|---|---|---|
| E1 grid power by world age | 101 of 101 | cases, 9 modifiers around each limit |
| E3/E7 generator reach | 2,492 + 27 | squares of a circle of 20 at levels 0 to 2; level reads in a second run |
| E4/E9 fuel use | 4 + 3 + 4 + 1 | base at 4 options; fridge increments; fuel per hour at 3 options; one full object sum |
| E5/E11 generator noise | 1 of 1 | 100 sounds in 100 updates, 0 stopped |
| F1 share | 7 of 7 | cases |
| F2 per-litre effects | 168 + 122 | cases (136 fluids, 24 mixtures, 8 clamps); all 61 fluids at 1 and 0.1 litre |
| F4 alcohol and stomach factor | 30 of 30 | hunger sweep (26) and clamps |
| F5 poison, taint, traits | 10 of 10 | trait and mixture cases (more in F2) |
| F7 container readings | 68 of 68 | cases |
| W1/W2 rain collection | 60 + 9 + 10 + 2 | per update; intensities; ten items; roofed and carried |
| FI1 fire start numbers | 108 + 140 + 12 + 12 | argument grid; 140 squares (fitted vegetation bonus: marked); burnt; indoor |
| FI2 burning time | 120 + 67 | life against the multiplier; durations |
| FI3 first spread | 12 of 12 | cost 0, 35 or 80 and the new fire's energy |

Not compared by the model (measured and written in the specs): the sink and switch readings, the fire's spread chances, indoor burning, health lost while burning.


## Answered and open at a glance

| Area | Answered (rule ids) | Open (QUESTIONS ids) |
|---|---|---|
| Fluids | drink share, per-litre effects, no-effect fluids, alcohol, poison, container readings, rain per update and what it joins, item survey (F1 to F7, W1 to W5) | sim.fluids.read.002, .watershut.002, .rain.002, .boil.001, .pour.001 |
| Electricity | shut-off day, generator reach, fuel per hour, use per object, noise, empty tank, torch charge (E1 to E11, B1); appliances of the world, mains-only televisions, battery radios, barbecue fuel, range read at creation (E13 to E18) | sim.power.draw.001, .appliances.002 (stove heat), .generator.fail.001, .temperature.001 |
| Fire | start numbers, burning time, spread cost, indoor damage, rain and life, health lost while burning (FI1 to FI6); vegetation bonus, spread delay and first spread, cost by ground, option and rain stops, standing in fire, materials (FI8 to FI14) | sim.fire.life.002 (early end), .materials.001 (rest), .zombie.001 (client), .campfire.001 (heat, fuel values), .smoke.001 |

Client-only behaviour (the rendering of fire, smoke and lights going out, the sounds of generators, fires and fridges, the interaction menus and their timed actions) is not an engine
rule and is listed as open in the questions above, not specified here.

## Compatibility rule

Nothing here makes data or mods work in the engine that would not work in the original: every rule is the original's own behaviour, quirks included (Q150 to Q156 are the quirk
candidates; their registry rows belong to `docs/parity/fixes.md` and are not added in this research pass).
