# Vehicles: what the stock server shows (spawn, mass, engine start, battery, hits, damage, locks, containers) and what it does not

Ledger ids: sim.vehicles.spawn.001, sim.vehicles.mass.001, sim.vehicles.engine.001, sim.vehicles.battery.001, sim.vehicles.hit.zombie.001,
sim.vehicles.damage.001, sim.vehicles.lock.001, sim.vehicles.container.001, sim.vehicles.world.001, sim.vehicles.parts.001 (partly open),
sim.vehicles.physics.001 (open), sim.vehicles.collision.001 (partly open)
Tier: exact for the spawn state, mass, hit damage, locks, battery and start-attempt rules; statistical for part conditions at spawn, vehicle damage
envelopes and the start success rate
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/vehicles.md". How the cases are run: [oracle-capabilities](oracle-capabilities.md). Vehicle scripts (what a
vehicle is made of): [vehicles](../data/vehicles.md). Items and containers: [items-containers](items-containers.md).

Written oracle first (spec writer, Track C; the compatibility rule applies: nothing here depends on a rule that only vanilla data could satisfy, the rules are on the numbers a vehicle script and its parts give). Every number below was measured on the stock dedicated server with the probes in `tests/oracle/vehicles/probes/`
and the model `tests/oracle/sim/model_vehicles.py` was checked against the runs with `tests/oracle/sim/check_vehicles.py` (counts in the Harness section).
The decompiled source (class E) was **not** read. The shipped Lua was not read for any number. Rules marked "open" are measured facts without a rule behind
them or questions the stock server cannot answer; they are in `spec/QUESTIONS.md`.

## Behaviour

The stock dedicated server can make a vehicle from any vehicle script by name, next to a loaded square, and keep it for as long as a probe wants. A vehicle
made this way is complete: it has all the parts its script lists, with items installed in them, part conditions, a fuel tank (usually almost empty), a battery
(almost full), containers with a little loot, a key number, doors that are locked or not, and an engine that is off. What the server then does with it is
small: a vehicle nobody drives is **static** to the physics (it never moves, whatever speed or push a script gives it), its parts do not wear, its battery does
not change unless an engine runs or a driver sits with the lights on, and its fuel does not fall. The server answers questions about it (can this door be
opened, is the engine running), runs the engine start sequence, charges the battery of a running engine, and applies damage when a script asks for it.

Everything that needs a driven vehicle (acceleration, gears, braking, steering, top speed in practice, fuel use while driving, collisions found by the physics,
what a crash does to the driver) is made on the client's physics and is **not reachable** with the stock server. Those questions are open.

## Inputs

- The vehicle script ([vehicles](../data/vehicles.md)): mass, engine force, engine quality, engine loudness, part list with item types and container sizes,
  passenger positions, maximum speed.
- The state a probe sets: engine part condition, engine quality, battery charge, fuel in the tank, the key in the ignition, door locks, window state, headlights,
  who sits in the driver seat.
- The world clock (day length) for the time-passing rules.

## Outputs

What a script can read: the mass, the engine numbers (quality, loudness, power, maximum speed), the engine state name, the battery charge, the fuel percentage,
each part's condition and installed item and container, door and window state, lock answers, the vehicle's position, and for a zombie the health after a hit.

## Rules: spawning

Measured on a spawn of every vehicle script that has parts (221 of the 241 scripts; the 20 without parts are the burnt wrecks) six times each, 1,326 spawns, in
run `veh_v10` (`20261105T102439Z-83e7c4`, golden under `.local/golden/sim/`; probe `v10_survey.lua`, list `tests/sim/cases/vehicles/vehicle_all.tsv` made by
`tests/sim/gen_vehicles.py`).

- **S1 Every vehicle with parts spawns.** 1,326 of 1,326 spawns succeeded at the first square tried. A spawn can also come back unfinished, with mass 0 and no engine
  numbers (seen in 2 of the first 10 runs, on a first spawn four squares from the bot; the cause was not found), so a probe checks that the mass is above zero and tries
  another square if not.
- **S2 The vehicle is ready in the same update.** Mass, engine numbers, parts and containers are all set when the spawn call returns; no update has to pass.
- **S3 State at spawn.** Engine off (state name "Idle"), not hot-wired, no alarm, no rust, all 1,326 of 1,326. A key number is assigned
  (random). In 156 of 1,326 spawns (12 percent) the key itself was placed somewhere in the world, and 124 (9 percent) carry a "good car" flag.
- **S4 Thirteen names are type names: a spawn by one of them gives one of several real vehicles, chosen at random with unequal chances.** In the survey of all 241 names (run
  `veh_v28`, 3 spawns each, 723 spawns, 0 failures) 228 names always gave their own script (684 of 684 spawns had the script's mass), and these 13 gave another vehicle
  in some spawns. A second run (`veh_v29`, 60 spawns per name) gave the chances below (counts out of 60; the three ordinary names CarNormal, VanMail and SmallCar gave themselves 60 of 60).
  The mass, parts, engine force and every other script value belong to the vehicle that was really made. Which vehicles a name may give is in the table; why the chances are what they are is open
  (sim.vehicles.alias.001).

  | Name asked | Vehicles given (out of 60) |
  |---|---|
  | CarLightsPolice | CarLightsKST 18, CarLightsMuldraughPolice 21, ModernCarLightsMeadeSheriff 21 |
  | PickUpVanLightsPolice | PickUpVanLightsStatePolice 60 (always another vehicle) |
  | PickUpVanBuilder | VanCoastToCoast 41, VanBeckmans 9, VanKerrHomes 5, PickUpVanMarchRidgeConstruction 4, PickUpVanBrickingIt 1 |
  | VanBuilder | VanCoastToCoast 49, VanKerrHomes 6, PickUpVanKimbleKonstruction 3, VanBeckmans 2 |
  | PickUpVanLightsCarpenter | PickUpVanLightsKentuckyLumber 37, VanRosewoodworking 21, VanJohnMcCoy 1, VanMicheles 1 |
  | VanCarpenter | PickUpVanLightsKentuckyLumber 46, VanRosewoodworking 14 |
  | PickUpVanMetalworker | VanMeltingPointMetal 42, VanJonesFabrication 7, VanRiversideFabrication 4, PickUpVanHeltonMetalWorking 3, VanSchwabSheetMetal 3, PickUpVanWeldingbyCamille 1 |
  | VanMetalworker | VanMeltingPointMetal 48, PickUpVanHeltonMetalWorking 5, VanSchwabSheetMetal 3, VanJonesFabrication 2, VanRiversideFabrication 2 |
  | StepVan_Mechanic | VanMobileMechanics 50, VanMooreMechanics 3, VanBrewsterHarbin 2, VanPlattAuto 2, StepVan_CompleteRepairShop 1, StepVan_LouisvilleMotorShop 1, VanKorshunovs 1 |
  | VanMechanic | VanMobileMechanics 43, StepVan_CompleteRepairShop 6, VanMooreMechanics 6, StepVan_LouisvilleMotorShop 4, VanPlattAuto 1 |
  | VanGardener | VanLouisvilleLandscaping 45, VanTreyBaines 15 |
  | VanSeats_Mural | VanSeats 59, VanSeats_LadyDelighter 1 |
  | RaceCarBurnt | RaceCarBurnt 57, RaceCar12 1, RaceCar34 1, RaceCar58 1 |
- **S5 Engine power equals the script's engine force**, except where S4 applies and for trailers (power 0, no engine, quality 0 although the script names a force): 1,224 of 1,224 checked
  spawns, and 30 of 30 trailers at 0.
- **S6 Maximum speed** reads the script's maximum speed and does not vary between spawns of one script (564 of 564 spawns of scripts that name it in their own text
  equal it; the other 690 take it from a template: values seen over all spawns 60, 65, 70, 75, 90, 100, 105, 120).
- **S7 Engine quality** is 100 for half of the spawns and 95 to 99 for the rest (1,296 spawns; 656 at 100, then 99: 134, 98: 135, 97: 121, 96: 117, 95: 133); the
  script's own engine quality (70 for the cars sampled) is not what the spawn shows. Trailers have 0. 1,326 of 1,326 in the range.
- **S8 Engine loudness** at spawn depends on the muffler item that came with the vehicle; the commonest values are 32 to 36 (modern mufflers), 40 to 50 (normal),
  48 to 60 (old), with occasional higher values (up to 78) and 0 for trailers. A closed rule for the loudness was not found (open, sim.vehicles.loudness.001).
- **S9 Battery charge at spawn** is above 0.8 and at most 1 (median 0.98; 44 percent of the spawns are at 1.0). Vehicles with no battery part (trailers) read 0.
  1,326 of 1,326.
- **S10 Fuel at spawn.** 51 percent of spawns have an empty tank, 90 percent are below 19 percent full; the tank part has a capacity that depends on the tank item
  that was installed: the nine tank item types give 39, 49, 59 (small, normal, big, first kind), 55, 65, 75 (second kind) and 35, 45, 55 (third kind) at full condition and
  a little less when the item is worn (a trunk's capacity varies between spawns of one car in the same way: 39 to 59 seen for one car's tank, 47 and 53 for its trunk).
- **S11 Part conditions at spawn.** 78 percent of parts are at 100; the rest are between 65 and 99 (7,992 of 7,992 part lines in range; mean 96). All
  item-bearing parts have their item installed except the lightbar part (never) and a few vehicles that lack a seat, glove box, radio or a headlight (213 to
  215 of 216 for those parts). The engine part, the heater and the passenger compartment never hold an item (7,992 of 7,992).
- **S12 Locks at spawn** are random per door: front doors locked in 118 of 216 vehicles that have them (55 percent), rear doors 17 of 42, the engine door never,
  the trunk door 54 of 94 (the trunk lock flag equals the trunk door's lock in 94 of 94). Passenger count of a spawn equals the number of passenger positions
  in the script (1,326 of 1,326).
- **S13 Container sizes** at spawn (capacity, in the container's own weight unit): glove box 3, 5 or 10; trunk bed 45, 50, 130 or 160 for most vehicles (open beds 88 to 110) and
  varying a little between spawns of one script; each seat 20. A trunk, glove box and rear seats hold a little loot at spawn (about 13 weight units in the trunk of the
  car probed).

### Mass

- **M1 Mass is the script's mass plus the weight of every installed part's item plus the weight of everything in the part containers**, rounded to the nearest
  whole number. 221 of 221 vehicles (first spawn of each; the sum is within 0.5 of the mass, once on the exact half).
- **M2 Mass is not kept up to date.** Putting six axes (weight 3 each) into the trunk left the mass as it was, also after two more updates; asking the vehicle to
  recompute its mass then gave the old mass plus 15 for five axes, and removing them and recomputing gave the old mass back (probe `v14_install.lua`). An
  implementation must therefore recompute the mass at spawn, and whenever a part is installed or removed or the game asks, not on every container change.
  What triggers the recompute in play (opening a container, installing a part, the physics tick) is not measured here (open).

## Rules: engine start

Measured with cars that were given a key (or not), a charged battery and a full tank, started once each, for 70 to 100 updates (runs `veh_v18`, `veh_v20`,
`veh_v24`, `veh_v30`: 3,432 attempts; `veh_v3`, `veh_v5`, `veh_v11`, `veh_v26` for the single sequences and the key rules).

- **E1 The sequence.** The start call puts the engine into the state "Starting" or goes straight to "StartingSuccess" or "StartingFailed" in the same update. A
  success becomes "Running" 15 to 18 updates (about 1.6 seconds) after the call; a failure becomes "Idle" at the same time. 3,432 of 3,432 attempts settled in
  that way; a start that "retries" first goes through a retry state about 21 updates apart, up to five times seen, and settles with success or failure at the
  end (one attempt was still retrying when the poll ended). A driver in the seat makes no difference to the timing except that the first update shows "Starting" and the success one update later in 6 of 10 starts (0 of 10 without a driver).
- **E2 An engine at condition 0 never starts and uses no battery** (54 of 54).
- **E3 A battery at or below 0.125 never starts the engine, and the attempt still takes 0.025** (120 of 120). Between 0.125 and 0.13 the line is crossed: 0.125
  failed 6 of 6, 0.13 succeeded 6 of 6. Start success also needs the battery to be present: with no battery part the call does nothing and costs nothing.
- **E4 A battery at 0.13 or more with engine quality 100 starts every time** (378 of 378 attempts at any engine condition above 0).
- **E5 One attempt takes 0.025 of charge** (0.025000036 at the instant of the call). The charge read some seconds later is 0.001 to 0.002 higher because a
  running engine recharges (B1).
- **E6 The key.** The default way to start needs a key in the ignition: with no key, or with a key only in the driver's pocket, the engine does not start and the
  attempt costs 0.025 (6 of 6 per case). Any key in the ignition works, **even one that belongs to another vehicle** (2 of 2 cases, with and without a
  driver). A hot-wired vehicle starts without a key, also when its hot-wire is marked broken. When the call is given the "allow starting without the key"
  flag the engine starts with no key at all (6 of 6 cases). A driver in the seat changes none of this. About 2 percent of fresh spawns (36 of 1,683 in runs `veh_v28` and `veh_v29`) already have
  their key in the ignition and start without one being given; this is the likely cause of the one start without a key seen in run `veh_v25` (not reproduced in 14 further
  no-key cases).
- **E7 Start success is statistical and depends on engine quality, not on engine condition.** Quality 100 always starts (140 of 140). Below 100 the rate falls slowly and then
  quickly, pooled over the runs (charged battery, condition 70 or more), started / tried: quality 70 to 99: 472 of 600 (0.79); 50 to 60: 255 of 354 (0.72); 30 to 40: 297 of 480
  (0.62); 15 to 25: 199 of 360 (0.55); 5 to 10: 187 of 474 (0.39); 2 and 3: 97 of 360 (0.27); quality 1: 0 of 180. A smooth curve like 0.15 + 0.14 times the natural logarithm of the
  quality fits 2 to 60 within the noise, flat at about 0.78 from 70 to 99, with quality 1 a special case (never). This is a fitted table, not a derivation (run `veh_v24`, `veh_v30`;
  sim.vehicles.engine.002). Engine condition from 1 to 100 does not change the start rate when the quality is 100 (378 of 378 attempts with a charged battery started).
- **E8 Stalling depends on engine condition.** After a successful start the engine runs without stalling for at least 100 updates when its condition is 60 or
  more (160 of 160). Below that it can stall into the state "ShuttingDown" and then "Idle": condition 40: 14 of 32 attempts stalled within 100 updates; 30: 10 of 20; 20:
  20 of 32; 10: 18 of 20; 5: 30 of 32; 2 and 1: 40 of 40. The stall comes 16 to 100 updates after the start, sooner for lower conditions. A shut-down
  asked for by a script also goes through "ShuttingDown" (still there after 10 updates, "Idle" by 100).
- **E9 Things that do not stop a start** (one attempt each, run `veh_v25`). Engine door open, doors locked, a flat tyre, headlights on, a missing muffler, nearly empty tank (0.85 percent).
- **E10 Things that stop a start but still cost the 0.025:** an empty tank, a missing tank part. With no tank the fuel reads "not a number".
- **E11 Starting without a driver works** (the vehicle only needs the call). Whether fuel is used or the engine needs gas beyond the first second is B3.
- **E12 Hot-wiring depends on a skill number.** One hot-wire attempt takes a number from 0 to 10 (which of the character's skills the game passes is client code, open) and ends in
  one of three ways: the vehicle is hot-wired, the hot-wire is marked broken (jammed), or nothing changes. Over 300 attempts per number (run `veh_v32`): hot-wired 14 (number 0), 36, 41, 57, 60, 87, 84, 104, 89, 123,
  135 (number 10), a line of about 0.045 + 0.04 times the number; jammed 30 (number 0), 29, 17, 27, 17, 16, 14, 5, 8, 4, 4 (number 10), about 0.10 - 0.009 times the number, never below 0.013;
  the rest unchanged. A jammed hot-wire still lets the engine start (E6). A script can also set the hot-wired state directly. Fitted lines, 33 of 33 level checks agree.

## Rules: battery and time

Measured by running vehicles for up to six game hours with the day length shortened (runs `veh_v19`, `veh_v22`; the day length is a script setting).

- **B1 A running engine charges the battery at 0.06 per game hour** (0.0601 measured, 0.001 per game minute), lights on or off, nobody or a driver in the car,
  until the charge reaches 1.0 (4 running cars over 6 to 10 game hours; 100 updates are 2.7 game minutes at the default day length of 90 minutes).
- **B2 With the engine off the battery does not change**, with the headlights on or off, with nobody in the car or a passenger in a back seat (10 cars over 6 to 10 game hours). **With a
  driver sitting in the driver seat and the headlights on, the battery falls by 0.012 per game hour** (0.5 to 0.428 in six hours); with the lights off it does
  not. (Measured with an engine that was off at the start and stayed off.)
- **B3 Fuel does not fall** while the engine idles, for 1,600 updates (10 game hours), with a driver or without (4 running cars, tanks full). Fuel use is a
  property of driving (open, needs the client).
- **B4 Not tested:** a running engine whose tank a script empties.

## Rules: zombie hit by a vehicle

Measured with script-made zombies (health uniform in 1.80 to 2.10, 400 of 400), by asking the game for the hit a vehicle at a given speed does to one
(probes `v8_hit.lua`, `v12_hits.lua`, `v23_mass_hit.lua`; runs `veh_v12` 880 hits, `veh_v23` 36 hits and 10 odd inputs).

- **H1 Damage of a hit is (speed - 2) squared over 32.4, for speeds above 2 km/h, else 0.** 880 of 880 hits equal the formula to six digits (speeds 0 to 100). Examples:
  speed 5 gives 0.278, 10 gives 1.975, 20 gives 10, 30 gives 24.2, 60 gives 103.8. A negative speed gives 0.
- **H2 The hit takes that much health from the zombie, never below 0** (800 of 800).
- **H3 A zombie dies when the damage reaches its health.** With the health range 1.80 to 2.10 the speed that kills is 9.6 to 10.3 km/h: at 8 none of 40 died, at 10
  23 of 40 died, at 12 all 40. The speed that kills a zombie of health h is 2 + the square root of 32.4 h.
- **H4 Mass, vehicle script and hit direction do not change the damage** (a 270 trailer, a 938 small car, a 1,448 step van, vans of 1,100, five directions; 36 of 36 and 10 odd inputs equal the formula). The hit sets no "on floor" or "knocked down" state of its own (zero of 880).
- **H5 What the hit does to the vehicle is not measured** by this call (see D1 for the damage calls the game has for it).
- **H6 Open: the real collision path.** How a driven vehicle finds a zombie, the speed it passes, the vehicle's own damage from the hit, and whether a hit near
  a wall or at an angle is different, needs the client's physics (sim.vehicles.collision.001). Whether zombies of the sandbox's other toughness settings have a
  different health was not tested (sim.vehicles.zombiehealth.001).

## Rules: damage to the vehicle

Measured by setting every part to condition 100 and asking the vehicle to take the damage a crash of strength x would do (13 values of x from 1 to 100, 60 repeats each,
two cars; run `veh_v21`, 7,800 calls; four call kinds that the game has: a front hit by a character, a rear hit by a character, a crash at the front or the
rear, and a general damage call that behaves like the front crash). Condition is an integer 0 to 100; "drop" is how much it fell.

- **D1 Front hit by a character (strength x).** The engine door drops by x - 10 to x + 2 (at least 1, at most 100); for x of 5 or more it is hit every time (1,200 of
  1,200 inside the range). The windshield drops the same from x of 15 (5 to 17 at x of 15 up to 70 to 82 at x of 80). Each front headlight drops by 1 to 3 (probability near 1 from x of 8; 0.1 at x of 1), each
  front tyre by 1 or 2 (about half the time).
- **D2 Rear hit by a character** is the same with the trunk bed and trunk door taking x - 10 to x + 2, rear headlights 1 to 3, and the fuel tank 1 or 2 (almost
  always from x of 5). The rear windshield drops by exactly x from x of 15 (720 of 720 calls with x from 15 to 80).
- **D3 Front crash (and the general damage call) of strength x.** The engine door always drops, by about 0.76 x - 6 to 0.78 x + 4 (3,120 of 3,120 inside; width
  about 9 around 0.77x - 3). A front headlight that is hit drops by exactly floor(x / 1.3) (3,525 of 3,525); both headlights are hit from x of 30. Each side door and its
  window are hit together, 15 to 30 percent of the time, with the same drop as the engine door. In fresh cars the windshield followed the engine door (25 of 25 per
  value); in the run that reused one car it never dropped (0 of 1,560), cause open (sim.vehicles.damage.002). From x of 100 the engine
  part itself drops by 73 to 78 in about half of the crashes.
- **D4 Rear crash of strength x.** The trunk bed and trunk door drop by 0.6 x - 6 to 0.6 x + 3 (at least 1; 1,560 of 1,560 inside); a rear headlight that is hit
  drops by exactly floor(0.59 x) (1,531 of 1,531); the muffler drops like the trunk bed from x of 30; side doors and windows 15 to 30 percent.
- **D5 Nothing else about a part changes**: drops are integers, never raise a condition and stop at 0 (7,800 of 7,800 calls). Blood on the front read 0.01 after one front hit (1 case).
- **D6 Open.** What strength a real collision passes, and what happens to a seated driver, are not measured (needs the client).

## Rules: doors and locks

Measured with a character standing beside the vehicle, a key in the pocket or a key ring (own key, another vehicle's key, none), door locked or not, window whole,
broken (condition 0) or open (run `veh_v17b`, 144 states, six doors; probe `v17_locks.lua`; and `veh_v25`, 12 states).

- **L1 A side door** (front or rear, left or right) can be reached through its window: it can be opened if it is not locked, or if the character has **this
  vehicle's key** (loose or on a key ring), or if the window is broken or open. It can be locked only when it is unlocked and the character has the key or the window is
  broken or open. It can be unlocked under the same conditions when it is locked. Another vehicle's key is the same as no key (144 of 144 states agree).
- **L2 The engine door and the trunk door** need this vehicle's key to be locked or unlocked, whatever the window state; an unlocked one opens without a key.
  The engine door is never locked at spawn but can be locked.
- **L3 Asking to flip a lock does what the matching "can" answer allows**, nothing otherwise (144 of 144).
- **L4 A door whose part item is not installed answers like an installed one** (12 of 12 states).
- **L5 Hot-wiring does not help to open a locked door** (1 of 1). A door at condition 0 with the key still opens and unlocks (1 of 1).
- **L6 The trunk lock** is a separate flag that a script sets and reads; it is true in about half the spawns and equals the trunk door's lock.
- **L7 Open (one oddity).** In the first lock run one spawn's rear right door answered no to everything in all 24 states (installed, key, window ignored); in
  the second run all doors followed L1. Cause unknown (sim.vehicles.lock.002).

## Rules: containers and parts

- **C1 Fill limits.** A seat holds 20 weight units, the glove box 5 (3 or 10 in some vehicles), the trunk bed 53 in the car probed. A script filled each with the
  same axe until the container refused: 6 in a seat, 1 in the glove box, 17 in the trunk (axe weight 3).
- **C2 The vehicle's contents do not have to be reachable by the character** for the container to take items; whether a character can open it depends on the
  character's distance and the door/trunk state, which the stock server does not answer for a script-made character (the access check answered "no" for a
  character at 2 squares; open, sim.vehicles.access.001).
- **P1 Install and uninstall data.** Each part's install and uninstall tables say which skill (Mechanics 1 to 7), which recipe magazine (basic, intermediate or advanced
  mechanics), which tools (wrench, screwdriver, lug wrench, jack), what must be installed or uninstalled first, which door must be open, and the time (100 to 500).
  This is data and is in [vehicles](../data/vehicles.md).
- **P2 The server's permission check never says yes.** In 11,655 questions (587 parts with an uninstall table and 587 with an install table in the 20 sampled vehicles, each in ten to eleven tool, skill, recipe, door and prerequisite states) the answer was no every time, including a character with the recipe, skill 8, the right tool in the right hand, standing in the
  part's area, and the connected bot (a real player) in 14 more questions (run `veh_v31`). The real check is the shipped client mechanics code, which the dedicated server cannot run; so skill, tool and time effects on install and uninstall
  and the condition the part gets are open (sim.vehicles.parts.002). What the engine must supply for that Lua is listed in the data spec (part tables and the
  character's skill and recipe lists), not here.

## Rules: the world

- **W1 A parked vehicle does not change.** For 1,600 updates (10 game hours at four-minute days) the part conditions, mass, position, fuel and
  battery of every probed car stayed as set (9 of 9), except by B1 and B2. The vehicle's "simulation level" stayed at full.
- **W2 The vehicle is static to the physics** on the server: a script that gave it a speed of 30, or pushed it with a force, saw speed 0 and an unchanged position
  after 50 updates; its state read "at rest, not simulating physics, authority: server". So the server cannot show acceleration, braking, top speed or steering. Open
  (needs a driver on a client): sim.vehicles.physics.001.
- **W3 Nothing happens on its own to part conditions, rust, fuel or blood in the time measured.** Rust and blood decay over longer times were not measured.

## Quirks

- Thirteen type names spawn one of several real vehicles (S4). Not a defect; the engine must provide the same names and the same random choice among the same vehicles.
- A start with a key that belongs to another vehicle works (E6). Registry row not added: the key number may be checked on the client, which the stock server cannot show (sim.vehicles.key.001).

## Ranges and edge cases

Speeds below 2 do no damage; engine condition 0 and battery 0 cost nothing to try; a tank part that is removed reads fuel as not a number; a vehicle without a
battery part reads battery 0; a trailer has power 0 and quality 0 and no engine state changes were tried on one.

## Randomness

Random: part conditions at spawn (S11), engine quality (S7), loudness (S8), tank and trunk sizes, locks, loot, key placement, which vehicle a type name gives (S4), start success (E7), retry, stall time (E8), which
side doors and windows a crash hits (D3, D4), the width of the engine door drop. Everything else above is exact. Run ids for the distributions: `veh_v10`, `veh_v20`,
`veh_v24`, `veh_v21`.

## Harness

`tests/oracle/sim/check_vehicles.py` (model `model_vehicles.py`) prints one line per rule with "N of M agree"; the run of 2026-11-05 over the 18 golden runs named in the provenance
entry gave **60,171 of 60,171 checks agree, 0 disagree**. By rule: S1 spawn (1,326 spawns, 0 failures), S3 state 1,326, S4 aliases (13 of 13 names in the table, most likely vehicle right 13 of 13, 684 of 684 other spawns
own their script), S5 power 1,224 and trailers 30, S6 maximum speed 564, S7 quality range 1,326, S9 battery range 1,326, S11 parts 7,992 + 7,992, S12 passenger count 1,326, M1 mass 221 of 221;
E1 timing 3,432 + 3,432, E2 54, E3 120, E4 378, E5 378, E6 key cases 24 + 24 + 5, E7 eight quality brackets (statistical), E8 stall by condition 160 + 1, E10 5; E12 hot-wire 33; B1/B2 battery 9 + 7 + 7, B3 fuel 9, W0/W1 parked 9 + 9;
H1 hit formula 880 + 144, H2 800, H3 800; D1 1,200 + 360 (low strengths), D1h 3,120, D2 1,200 + 360, D3 3,120, D3h 3,525, D4 1,560, D4h 1,531, D5 7,800; L1/L2/L3 locks 144 + 144, L4 12. Probes and runner: `tests/oracle/vehicles/`
(`run.sh`, `probes/vlib.lua` and `v1_spawn.lua` to `v32_hotwire.lua`). Case lists: `tests/sim/cases/vehicles/` (`vehicle_all.tsv`, `sample_vehicles.tsv`,
`part_ids.tsv`, made by `tests/sim/gen_vehicles.py`). Checks of each run: the usual sim run checks; vehicle runs also reject a spawn with no mass.

## World wave additions (2026-11-05, spec writer and harness author, Track C, oracle only; runs `ww2`, `ww3`)

Probes `tests/oracle/world_wave/probes/wv1_vehicles.lua`, `wv2_cold.lua`; checker `python3 tests/oracle/sim/check_wave.py vehicles ww3` (model `tests/oracle/sim/model_wave.py`).

- **V-A1 The type names are the shipped Lua's choice, with these chances (sim.vehicles.alias.001; 13 names x 500 spawns).** The spawn of a type name asks the shipped Lua (the profession vehicles table, which holds one list of vehicles per map region: Louisville, March Ridge, Muldraugh, Riverside, Rosewood, ...), so the
  engine owes nothing but running that Lua and the spawn hook; the chances below are the differential target (counts out of 500, the 60-spawn table of S4 agrees at 5 sigma: 53 of 53 vehicle counts). CarLightsPolice: KST 169, Muldraugh police 164, Meade sheriff 167. PickUpVanBuilder: Coast to Coast 390, Beckmans 32, Kerr Homes 31, March Ridge
  Construction 26, Kimble Konstruction 20, Bricking It 1. VanBuilder: Coast to Coast 376, March Ridge Construction 36, Beckmans 32, Kimble 30, Kerr 26. PickUpVanLightsCarpenter: Kentucky Lumber 334, Rosewoodworking 164, John McCoy 1, Micheles 1. VanCarpenter: Kentucky Lumber 323, Rosewoodworking 177.
  PickUpVanMetalworker: Melting Point 365, Schwab 39, Helton 33, Riverside Fabrication 33, Jones 29, Welding by Camille 1. VanMetalworker: Melting Point 379, Riverside 33, Helton 31, Jones 31, Schwab 26. StepVan_Mechanic: Mobile Mechanics 378, Platt 34, Moore 27, Complete Repair 22, Louisville Motor Shop 19,
  Brewster Harbin 19, Korshunovs 1. VanMechanic: Mobile Mechanics 383, Moore 27, Louisville 26, Brewster 24, Platt 23, Complete Repair 17. VanGardener: Louisville Landscaping 381, Trey Baines 119. VanSeats_Mural: VanSeats 499, Lady Delighter 1. RaceCarBurnt: itself 497 and three race cars 1 each.
  PickUpVanLightsPolice: always State Police (500). The running game's table holds one list per map region (Louisville, March Ridge, Muldraugh, Riverside, Rosewood) with these vehicles among them; how the lists, the name and the spawn place combine to give the chances above was not isolated (the debug spawns stood within 40 squares of each other).
- **V-L1 Engine loudness at spawn (sim.vehicles.loudness.001; 480 spawns of 12 scripts).** The loudness is `int(script loudness x f)` where f is 0.4 for a modern muffler item, 0.5 for a normal one and 0.6 for an old one (script loudnesses 55, 80, 90, 100, 110, 120 give 22/27/33, 32/40/48, 36/45/54, 40/50/60, 44/55/66, 48/60/72),
  in 434 of 480 spawns; in the other 46 (9.6 percent) it is higher by a factor from 1.03 to 1.375 (draw not understood; independent of the muffler's condition 65 to 100, of the script and of the kind). It is never lower than the rule.
- **V-L2 Muffler changes.** Setting the muffler's condition to 100, 50, 10 and 0 left the loudness as it was (12 of 12 scripts); removing the muffler item (part item set to nothing) made it the script's own loudness within two updates (12 of 12; no factor, no random increase).
- **V-M1 When mass is recomputed (sim.vehicles.mass.002).** Six axes put in the trunk left the mass at 1,114 after 0, 1 and 20 updates; asking the vehicle to update its total mass gave 1,132 (+18). Putting an axe in the glove box changed nothing at once; removing a part's item (the battery) made the mass 1,130, that is
  the new item added (+3) and the battery taken (-5) together: removing or installing a part item recomputes the whole mass, adding to a container does not. Opening containers did not recompute it in these tests.
- **V-K1 Key in the ignition at spawn (sim.vehicles.key.001).** 100 of 3,200 spawns of 8 scripts (3.1 percent; 7 to 17 of 400 each) and 106 of 6,500 alias spawns had the key in the ignition, all in the town zone of the spawn place (the zone distribution table has chances of 20 for junkyard and traffic-jam
  zones; the debug spawn was in a town zone). The chance of a town spawn is therefore about 2 to 3 percent. Whether the client checks the key number is not measurable on the server (open, needs the client).
- **V-E1 Start success by engine quality, fine table (sim.vehicles.engine.002; 3,420 attempts, 23 qualities).** Fresh battery, full tank, engine condition 100, 20 degrees: quality 1 started 0 of 120; 2: 18 percent; 3: 32; 4: 28; 5: 46; 6: 43; 8: 51; 10: 46; 12: 44; 15: 46; 20: 51; 25: 62; 30: 51; 40: 67; 50: 71 (180); 60: 69; 70: 70; 80: 75; 90: 79; 95: 78; 98: 78; 99: 82; 100: 100 (120 each unless noted). The
  fit `min(0.80, 0.15 + 0.14 ln q)` for 2 to 99 stays within 2.6 standard errors of every point; quality 100 always starts, 1 never. The failed attempts end as "failed" at once in 60 percent, and as a retry chain in up to 41 percent at quality 1 (retries settle in 15 to 110 updates). A battery of 0.14, 0.2 or 0.5 (131 of 180
  at quality 50) and a tank of 1, 5 or 20 (126 of 180) changed nothing against 0.70.
- **V-E2 Cold lowers the start success of a poor engine (new; 7 temperatures x 160 attempts at quality 50 and 100).** With the climate temperature forced to -20, -10, 0, 10, 20, 30, 40 degrees a quality 50 engine started 57, 53, 61, 66, 63, 73, 69 percent; quality 100 started 160 of 160 at every temperature. The model takes 0.0025 per degree
  below 20 off the quality curve (all 14 points inside 5 standard errors).
- **V-W1 Windshield damage (sim.vehicles.damage.002).** On a car reused 8 and 12 times with the windshield condition set back to 100 (with and without clearing the window object's damaged flag) a front crash of strength 40 took 29 to 33 points every time (71, 71, 68, 68, 68, 69, 67, 71);
  fresh cars gave 25 to 68. Reuse is therefore not what stopped the loss in the earlier run (0 of 1,560 in `veh_v21`); that run's two cars were a CarNormal and a VanMail and the cause (a part id the van lacks, or the order of the damage calls) is not found: the question is narrowed to "which of the two cars of `veh_v21` had no windshield loss, and why".
- **V-Z1 Zombie health.** Zombies made by the spawn call with the population option Zombies at 3 read health 1.000 at all four toughness settings (30 each); the earlier 1.8 to 2.1 were another way of making them. The health of zombies drawn by the population is a separate draw (zombie-population P13) and was not
  measured per toughness here (sim.vehicles.zombiehealth.001 stays open: needs the population on).

## Open questions (all in spec/QUESTIONS.md)

sim.vehicles.physics.001 (acceleration, gears, braking, top speed in play), sim.vehicles.fuel.001 (fuel use while driving), sim.vehicles.collision.001 (collision
strength and damage from the real path; zombie kill in play), sim.vehicles.parts.002 (install and uninstall checks, time, skill effects), sim.vehicles.loudness.001,
sim.vehicles.alias.001, sim.vehicles.key.001, sim.vehicles.access.001, sim.vehicles.lock.002, sim.vehicles.zombiehealth.001, sim.vehicles.mass.002 (when the mass is recomputed in play).
