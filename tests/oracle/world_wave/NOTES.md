# World wave: working notes (animals, farming, fire, power, world, doors, population, vehicles)

Written 2026-11-05 by the spec writer / harness author of the "close the open items" wave (Track C, oracle only: the decompiled game, `../pzr-reference` and the shipped Lua's
behaviour were not read; no edit under `crates/`). Refresh after each round. For a fresh agent: read this, then the open list (`python3 tools/open_items.py --area sim.animals`
and the other prefixes), then the section of the item you continue.

## Layout of this folder

| File | What |
|---|---|
| `run.sh RUN PORT probes... [-- sim.py options]` | Joins the probe files in order (always `probes/wlib.lua` first), runs them in one stock server session behind the guard (role `worldwave`, bot, fast stop). Output `.local/golden/sim/RUN/<stamp>/out.jsonl`, console `.local/scratch/RUN.out`. |
| `probes/wlib.lua` | Helpers: `try`, `opt` (sandbox option object), `methods(o)` (function names of a live object), `sites(gap, radius, ok, limit)` (scatter of squares), `section(name, fn)` (pcall wrapper; errors lose only the part), `floorname`, `objnames`. |
| `probes/w0_explore.lua` | What the loaded world holds by class, which global names exist, methods of sandbox/cell/climate/animal objects, a zombie spawn test, a yield-in-pcall test. |
| `probes/w1_fire.lua` | Fire: start energy against tile properties, spread groups (dry, FireSpread off, rain 0.1/0.3/1.0, street), what burns indoors, zombies, the bot on fire. |
| `probes/wa1_animals.lua` | Animals: clock.002, starve, wool, milk cap, age option, mating season. Needs `--data alib.lua=tests/oracle/animals/probes/alib.lua`. |
| `probes/wf1_farm.lua` | Farming: sowing luck for 12 months x 3 skills, water by PlantResilience, rain, inside plants. |

## Rules learned (traps)

- Slots are contested (nav keeps one for hours, lighting/combat/items waves take the rest): a run waited 10+ minutes for a slot. Put many parts in one session; never hold a slot idle.
- `addZombiesInOutfit` returns an empty list when the sandbox option `Zombies` is 6 (the sim runner's default). Run with `--sandbox Zombies=3` and zombies can be made by script
  (this was the cause of the earlier "zombie spawn returns nothing" blocker; `tests/oracle/save/probes/s3_probe_zombie.lua` says the same).
- `sleep` over 120 s in a command is cut; poll with short commands.

## Runs

| Run | Probes | Result |
|---|---|---|
| `ww1` (discarded folder: the doors part errored, everything before it is valid) | w0_explore, w1_fire, wp1_power, wa1_animals, wf1_farm, wd_all | `.local/golden/sim/ww1/discarded/20261106T033532Z-82960a/out.jsonl`. Fire, power table, animals, farming, doubles doors valid. Bot spawn (10695, 9383). |
| `ww2` | wf2_fire, wa2_animals, wp2_power, wd_all, wv1_vehicles | `.local/golden/sim/ww2/20261106T035409Z-044bdb`. Valid. Bot at the farm (10720,10600): hutches, troughs. |
| `ww3` | wa3_animals, wp3_range, wp4_gametime, wd_all2 (wd2), wv2_cold | valid. Bot at 10911,10037 (no farm: B3/B4 empty). The `SpawnPoint` ini line did not move the bot. |
| `ww5` | wa4_animals, wf2_fire | valid. Bot at 10720,10195. Body, hutch eggs, fire validation. |
| `ww6` | wf3_water_stress | valid (waited 36 minutes for memory and a slot). Water below the need (F12), stress by kind (AN-ST1). |

## Findings of round 1 (numbers are from ww1)

- Yield inside pcall fails in the driver ("Can not yield outside of a coroutine"): `section()` runs unprotected (`YIELD_OK=false`), so one error ends the session. Check scripts with `luac5.1 -p`.
- The bot's area (10695, 9383, Muldraugh) holds real appliances: Stove x12 (microwaves and stoves), Television x7, Radio x2, Barbecue x4, FeedingTrough x2, IsoHutch x6, IsoCompost x14,
  crops (Carrots, Tomato, Potatoes...), 87 LightSwitch. They answer the typed methods (Toggle, Activated, getDeviceData...). `getGeneratorPowerConsumption`: light switch 0.002 when on, fridge 0.13, television 0.03 when on.
- Fire: pools of 282 grass and 100 street squares at gap 5. Spread (56 grass fires of 100/500): dry 45 lit a neighbour, FireSpread off 0, rain 0.1/0.3/1.0 0 each (56 each); street energy 200: dry 37 of 50, rain 0.5 0 of 50.
  Initial spread delay uniform 0..249; first spread tick about 0.31 x delay + 40; first kids are 8-neighbours; kid energy 5 (65 -> 30, cost 35), kid life 308..2424, kid delay 9..993.
  Some dry fires end early (67..130 updates instead of 167): cause open (round 2: G1).
  +50 start energy: a vegetation-flagged object on the square (50 of 55); the 5 exceptions are d_plants (wild flowers).
  The bot standing on a burning square: caught fire after 4 updates, health -0.34..0.4 per update while the fire burned (about 0.134 x the multiplier of 3). Server zombies do not burn (SetOnFire: health stays 1.0 for 360 updates, never dies).
- Animals: starvation takes 0.125 percent of the current weight each hour (exact in cow, sow, ewe; hen and rabdoe within float noise), all kinds, either need at 0.8, 0.9 or 1.0; refeeding gives nothing back hourly.
  Wool grows at its step per hour whatever the hunger or thirst (0 to 1) and stops at the maximum. A lost hour step: 25 of 60 animals missed one step between update 72 and 74 of a 144 run (round 2: A1 records sleep state).
  Mating season (isInMatingSeason): ewe, ram, sow out in months 1 to 7 (February to August, zero based), in otherwise; boar, cow, bull, hen, cockerel, turkeyhen, rabbits, doe, buck, raccoon, rat, mouse always; gobblers only in month 3.
  Age option does not change the limits of an existing animal. Milk cap rises only when age moves fast and/or milk is taken (round 2: A3).
- Farming: sowing skill adds exactly +1 start health per level (47..53 at skill 0, 57..63 at 10) and cuts the chance of a curse in the risky months. Months table for all 12 months at skills 0/5/10 (1,980 rows).
  Water falls 5 points a day outdoors (100 -> 95 -> 90 -> 85 over 72 hours), at any PlantResilience 1 to 5 (no visible effect); rain adds 180 x intensity points per hour (0.1 gave +18 an hour, 0.3 +54, 1.0 filled in the first hour); inside plants lose 0.2 water an hour and 1 health an hour, rain does nothing indoors, KillInsideCrops did not change the first 12 hours.
  No pest grew in 200 hours.
- Power draw: the ElecShut draw call did nothing again (the modifier read 14 after setting -999 first: set refused?).
- Doors: double door leaves: a first toggle of the north leaf is sometimes a no-op (round 2 wd_trial rows).

## Commands

- Run: `tests/oracle/world_wave/run.sh RUN PORT probes/wlib.lua probes/X.lua ... -- --sandbox Zombies=3 --data alib.lua=tests/oracle/animals/probes/alib.lua`. The doors library needs `probes/wd_all.lua` or `wd_all2.lua` (= `tests/oracle/doors_containers/probes/lib.lua` + `wd1_doors.lua` or `wd2_doors.lua`; rebuild with the `python3` one-liner in this file's history: concatenate the two files).
- Check: `python3 tests/oracle/sim/check_wave.py [fire|animals|farming|vehicles|power|ww3|ww5]` (0 differ expected). Model `tests/oracle/sim/model_wave.py`.
- Syntax check a probe before queueing: `luac5.1 -p FILE.lua` (a failed compile or an unprotected error costs a slot wait of 5 to 25 minutes).
- Wait for a slot with `timeout 118 bash -c 'until grep -q "got slot" .local/scratch/RUN.out; do sleep 3; done'`. Slots are taken by 3 to 5 other agents; the memory guard (8 GB) also delays.

## Traps

- Lua patterns have no alternation: `string.find(m, "a|b")` matches the text "a|b". `wlib.filt(methods, "a|b")` splits on `|`.
- `addDoor` returns two values; do not put it last in a table constructor.
- Look for animal bodies, plants and objects only inside the loaded area (about 52 squares from the bot); outside it `getGridSquare` is nil and a search finds nothing (this hid the animal bodies for a whole session).
- The reading of fire objects after burning shows the burnt floor name; take the ground of a square before lighting.
- `ElecShutModifier` refuses values below its minimum (-1): setting -999 first leaves 14.

## State per item (2026-11-05, after six runs)

| Item | State | Where |
|---|---|---|
| sim.animals.clock.002, wool.001, milkcap.001, agemod.001, starve.001, season.001 | answered (checker rows) | animals-farming AN-C1, AN-W1, AN-M1, AN-A1, AN-S1/S2, AN-R1 |
| sim.animals.body.001, eggs.001 | partly (body exists and weighs; eggs 1 a day) | AN-B1, AN-B2, AN-E1; open: butcher outputs, rot stage, hatching |
| sim.animals.trough.001 | narrowed | constructor argument list unknown (`IsoFeedingTrough.new(square, sprite)` refused); world troughs max feed 25 and 50 |
| sim.animals.world.001, behaviour.001, meta.001 | open | no walking bot; client for behaviour |
| sim.animals.stress.001 | partly (rates by kind; effects on products not measured) | AN-ST1 |
| sim.animals.genome.002 | open | need gene/allele call lists (run w0 animal part without pcall) |
| sim.farming.months.001, skill.001, rain.001 | answered | F8, F10, F11 |
| sim.farming.water.001 | answered | F9, F12 |
| sim.farming.engine.001 | engine item, not measurable | - |
| sim.fire.spread.002, spreadoption.001, rain.002, character.002 | answered | FI9 to FI13 |
| sim.fire.start.002, materials.001, campfire.001, zombie.001 | partly | FI8, FI14, E16; zombie needs client |
| sim.fire.smoke.001 | open (client rendering) | - |
| sim.power.appliances.001, range.001, battery.001 | answered / partly | E13 to E17 |
| sim.power.draw.001 | open | needs created worlds; refused values |
| sim.power.generator.fail.001, temperature.001 | open (client) | - |
| sim.world.* (6 rows) | moved to the gameplay ledger | spec/ledger/gameplay.tsv |
| sim.doors.zombie.path.001, multi.002 | answered | N12, D-T1 |
| sim.doors.sync.001, keys.002, zombie.client.001 | open | sync needs the capture proxy and a second bot; keys.002 a walking bot; zombies the client |
| sim.vehicles.loudness.001, alias.001, mass.002 | answered | V-L1, V-A1, V-M1 |
| sim.vehicles.key.001, engine.002, damage.002, zombiehealth.001 | partly | V-K1, V-E1/E2, V-W1, V-Z1 |
| sim.vehicles.lock.002, access.001, hotwire.001, parts.002, fuel.001, physics.001, collision.001 | open (client or not run) | - |
| sim.pop.* (13) | not run | need a walking bot and long game-time trips (`tests/oracle/population/prun.py`, 5 to 15 minutes of server per setting) |
