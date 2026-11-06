# Physics: what the physics library does in play (driven vehicles, impacts, ragdolls, edge cases), measured on the client

Ledger ids: sim.vehicles.physics.001, sim.vehicles.collision.001 (both partly answered), sim.physics.edge.001, sim.physics.ragdoll.001, sim.physics.engine.001, sim.physics.net.001 (open)
Tier: statistical (curves and impacts fitted with stated bands); qualitative for the edge cases (outcome classes)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/physics.md". Design study that uses this spec: [physics](../../docs/design/physics.md). Related: [vehicles](vehicles.md)
(server side: spawn, mass, damage calls, the zombie hit formula), [vehicles data](../data/vehicles.md) (script numbers), [ragdolls data](../data/ragdolls.md) (ragdoll scripts),
[simulation ownership](../protocol/simulation-ownership.md) (who is authoritative), [client rates](client-rates.md) and [movement and combat](movement-combat.md) (a walking
character is not a physics body).

Written oracle first (spec writer and harness author, Track C, research only; the compatibility rule applies: every rule here is on numbers a vehicle script gives, nothing
needs data that only the shipped vehicles have). The decompiled source (class E), the shipped Lua's behaviour and the closed native physics library were **not** read or inspected. Every
number below was measured on the stock client in its own solo world (the client motion oracle: hidden display, silenced, scratch profile, `.local/client.lock`, one run at a time)
with the scripts in `tests/oracle/physics/`; the model `tests/oracle/sim/model_physics.py` was checked against the runs with `tests/oracle/sim/check_physics.py` (counts in the
Harness section). Rules marked "open" are measured facts without a rule behind them or questions this pass could not answer.

## Behaviour

On the client, a vehicle is a rigid body simulated at the client's update rate (60 a second; rows of the oracle are one per update, 16.67 ms apart). The player in the driver
seat sets the throttle, brake and steering with the keys; the engine turns the throttle into a force at the wheels through a gear; the brake is a constant deceleration;
a collision stops the car within a few updates and joins it to what it hit. A script cannot give a vehicle speed or heading on the client either (see the quirks), so every
speed below was reached by driving. Units: speeds in km/h, distances in tiles (**1 tile is 1 metre**: the linear velocity in metres per second equals the speed divided by 3.6, 21
rows checked), accelerations in metres per second squared. Vehicle coordinates: the forward vector reads as (east, up, south).

## Inputs

The vehicle script's numbers (mass, engine force, maximum speed, wheel, suspension and steering numbers), the parts' conditions, the surface (street or grass), the keys (W throttle, S
brake or reverse, Space brake, A and D steering), and the driver's presence.

## Outputs

Per update: position, linear velocity, forward vector, speed, throttle value, steering value, braking flag, gear, engine rpm, the up vector's dot with the world up, part conditions, the driver's
overall body health.

## Rules: driving

Four vehicles measured (CarNormal 1,109 to 1,119 kg, engine force 4,000; SmallCar 938 to 948, 3,600; SportsCar 1,038 to 1,052, 5,700; StepVan 1,456 to 1,487, 3,700), road, engine started,
runs `phys-d1`, `phys-s2`, `phys-s3` (goldens under `.local/golden/physics/`). Mass is the mass read from the spawned vehicle (it varies by a few kilograms between spawns because the
installed parts differ).

- **A1 Acceleration in a gear is constant** (speed rises on a straight line in time; no drag shows up to 86 km/h). In gear 1 with the throttle open it is **K times the engine force over the mass**, K =
  0.951 (CarNormal), 0.968 (SmallCar), 0.889 (SportsCar), 0.989 (StepVan): 3.41, 3.68, 4.86 and 2.49 m/s2, 12.3, 13.2, 17.5 and 9.0 km/h each second. The model takes K = 0.95 and the checker allows 7 percent (4 of 4 agree). Open: what makes K
  differ between scripts (the gear ratio tables of the scripts are the likely reason; a fit over all 241 scripts was not made).
- **A2 The throttle moves 1/37.5 per update** (0.0267, 1.6 a second) towards the key: from the first update with W held it reaches 1 after 37 updates (0.62 s), and it falls to 0 at the same rate after
  W is released (4 of 4 vehicles, 37 updates each).
- **A3 Gears.** The automatic transmission starts in gear 1 and moves up when the engine rpm reaches about 2,930 (CarNormal, SmallCar; rpm falls to 2,506 after the shift), about 2,970 (SportsCar) and
  about 3,500 (StepVan; rpm falls to 2,807). The shift is made at **47.7 km/h (CarNormal), 45.9 (SmallCar), 68.2 (SportsCar), 42.3 (StepVan)**; the gear numbers the game reports are 1, 3 and (for the StepVan) 4.
  In the next gear the constant acceleration falls to **0.61, 0.59, 0.55 and 0.63 of gear 1's** (7.4, 7.8, 9.6 and 5.6 km/h each second); the StepVan's third gear gives 5.1, 0.91 of the second. Engine rpm
  rises linearly with speed in a gear: 48.4, 45.4, 34.0 and 66.9 rpm per km/h in gear 1 (idle 680, or 20 for the SmallCar whose engine reads 20 until it is running), and 52.8, 43.7 and 74.8 in gear 3.
- **A4 Top speed was not reached on the 100-tile road.** CarNormal (script maximum 90) reached 70.8 km/h at 78 tiles and was still gaining 7 km/h each second; SportsCar (120) 86.2 and still
  gaining 9.6; StepVan (70) 61.5 (gear 4); SmallCar (70) passed 72.1 km/h at 78 tiles and was **still gaining 7.8 km/h each second, above its script maximum of 70**, so the maximum speed is not a hard cap at
  that value in this range (open: where each vehicle levels off; the longest straight street found near the spawn is 103 tiles, `sim.physics.net.001` lists what is needed).
- **A5 With the wheels blocked the engine revs to 3,000** and the throttle value stays 1 (CarNormal pressed against a kerb for 1,000 updates: speed 0.02 to 0.06, rpm 3,000, nothing moves, nothing
  breaks; 3 trials).
- **E1 Letting go of the throttle brakes the car** (engine braking): after the throttle has fallen to 0 the speed falls on a straight line at **3.35 to 3.39 m/s2** (CarNormal, from 22 km/h; 4 trials), **3.08** (SmallCar) and **1.88** (StepVan); 0.93, 0.81 and 0.75 of the gear-1
  acceleration the same vehicle makes at full throttle. From 30 km/h with the throttle already closed a CarNormal is at rest after 130 updates (2.2 s) and 10 tiles. (The model gives the band 0.70 to 1.00 of the gear-1 acceleration; 5 of 5 agree.)
- **B1 Braking is a constant deceleration.** Space and S (while moving forward) give the same: CarNormal from 21 km/h stops in 1.43 tiles and 0.47 s with S or Space (12.5 m/s2, both keys 12.5 and 12.6), from 41 km/h in 5.35 and
  5.23 tiles, 0.88 and 0.92 s (13.4 and 13.0); SmallCar 5.41 tiles (12.6); StepVan 4.56 tiles (15.0); SportsCar 4.96 tiles (14.4). The brake flag is set 2 to 3 updates after the key, and the speed is a straight line
  in time from there (so the distance is the square of the speed over twice the deceleration, plus the latency). The deceleration does not depend on the starting speed (21 and 41 km/h) and is not
  lower for the heavier vehicle (the heaviest, the StepVan, stops shortest). Model: distance between `v t_lat + v2/(2 x 15.6)` and `v t_lat + v2/(2 x 12.4)`; 7 of 7 agree.
- **B2 A driver who leaves a moving car brakes it**: CarNormal at 30 km/h with the driver out and the throttle still reading 1 stopped in 60 updates and 3 tiles (about 12 m/s2), and the
  car stayed where it stopped for 360 updates (1 trial).
- **B3 Reverse.** Not measured (S while stopped).
- **S1 Steering** is not a fixed lock: the steering value follows the key at about 0.026 per update at 40 km/h (0.13, 0.49, 0.74 at 5, 20 and 40 updates after A is pressed) and about 0.019 at 55 km/h (0.09, 0.38, 0.62), and stops at a ceiling that falls with speed: 0.66 at 32 to 41 km/h and 0.54 at 48 to 55 km/h, which is the data spec's steering clamp (CarNormal script: clamp 0.3 at the script's maximum speed 90, 0.9 at rest;
  at 32 km/h the formula gives 0.68, at 50 km/h 0.53; V33). A is a turn towards the north of the road (negative heading change).

## Rules: turning circles

A full circle was not obtained: the open grass north of the street holds objects that stopped the car within 5 tiles in 8 of 8 attempts (runs `phys-s4`, `phys-s3`), and a street is 5 tiles wide. The turn was measured on the street instead, in the first second of a left turn at speed
(runs `phys-s3`, four trials of CarNormal at 41 and 55 km/h; the car then struck the road edge, so only the first 30 updates are used): the path curvature (change of heading per tile run) over a 4-update window against the steering value at the same update is

| Speed | Steering value | Curvature (per tile) | Radius (tiles) |
|---|---|---|---|
| 41 to 32 km/h | 0.18 / 0.38 / 0.54 / 0.66 | 0.032 / 0.076 / 0.102 / 0.124 | 31 / 13 / 9.8 / 8.1 |
| 55 to 48 km/h | 0.13 / 0.29 / 0.43 / 0.54 | 0.023 / 0.049 / 0.059 / 0.066 | 43 / 20 / 17 / 15 |

- **T1 The smallest turning circle at 32 to 41 km/h is about 8 tiles in radius (steering ceiling 0.66) and about 15 tiles at 48 to 55 km/h (ceiling 0.54).** The curvature is not proportional to the steering value (0.18 per unit at 0.18, 0.19 at 0.66 and 0.12 at 0.54 when faster), so the wheel angle
  is not the steering value itself; a straight line through the origin fits the 112 readings with a root-mean-square error of 0.014 per tile. At low speed (clamp 0.9) the radius is unmeasured (extrapolated 5.8 tiles); the same for other vehicles (SmallCar, StepVan and SportsCar were not turned).
  The yaw therefore follows speed and steering; no sideways skid was seen at these speeds (the heading kept turning on the path; the car pressed against the road edge instead, X2).

## Rules: impacts

Vehicle into a parked vehicle (runs `phys-s3`; the mover held W from rest and met the parked vehicle after 4, 8, 14 and 26 tiles of run-up; the speeds are the mover's last reading before contact):

- **I1 An impact between vehicles is almost perfectly plastic: the two end up with one speed and move on together, and come to rest within about a second.** Speeds are read one update after the first update in which the mover lost more than 2 km/h (contact). CarNormal (1,115 kg) into a parked CarNormal (1,129 kg): from
  14.6 km/h the mover reads 7.9 and the target 6.2 (common speed 0.54 of the speed before contact); from 27.1: 14.5 and 11.7 (0.54); from 42.4: 17.1 and 17.6 (0.40). Perfectly plastic equal masses would give 0.50; the pair is at rest 24, 44 and 66 updates later and 0.5,
  1.4 and 2.7 tiles on. SmallCar (938 kg) at 29.2 into a StepVan (1,462 kg): 12.0 and 11.9 (0.41; the equal-speed value is 0.39), at rest after 40 updates and 0.5 tile. StepVan (1,467 kg) at 24.5 into a SmallCar (937 kg): 13.9 and 16.5 (0.57 for the mover; the equal-speed value is 0.61), at rest after
  46 updates and 1.7 tiles. SportsCar (1,052 kg) at 65.2 km/h into a StepVan (1,439 kg): 17.1 and 22.7 one update after contact (0.26; the equal-speed value is 0.42, so only about 60 percent of the momentum is kept at this speed), at rest after 21 updates and 0.8 tile. No bounce was seen: after
  contact the mover's speed never changes sign (one reading of -2.1 km/h on a rear-end hit in the van's case is the pair's rocking). The rule: the common speed is the momentum over the total mass up to about 30 km/h, and falls below it at higher speeds (0.40 against 0.50 at 42 km/h, 0.26 against 0.42 at 65); the pair then
  decelerates much harder than a coasting car (about 6 to 10 m/s2).
- **I2 What an impact does to the vehicles' parts** (condition drops, integers, sum over the parts that changed): CarNormal at 14 km/h: mover engine door 4, windshield 3, front right door 2, window 5; target trunk bed 4, trunk door 2. At 27 km/h: mover engine door 4, windshield 10, front right door 9, window 8; target trunk bed 1, trunk
  door 2. At 42 km/h: mover engine door 13, headlights 16 and 16, windshield 20; target trunk bed 6, trunk door 6, rear window 3. SportsCar at 62 km/h: mover engine door 25, headlights 22 and 22, front right door 24, window 24, windshield 17; the heavy StepVan nothing. The
  drops grow with speed (roughly the square of it: windshield 3, 10, 20 at 14, 27, 42 km/h) and fall mostly on the mover's front and the target's rear; the vehicle's own weight in the damage was not isolated (open). These are the real
  collision strengths for the damage calls of [vehicles](vehicles.md) D3 and D4 (strength x gives engine door drop 0.76 x - 6 to 0.78 x + 4, so the strengths were about 13, 13, 25 and 40 for the impacts at 14.6, 27.1, 42.4 and 65.2 km/h, rising with speed but not in step with it: one more reason to treat the engine door as a mean and the windshield as the clearer gauge).
- **I3 The driver.** The overall body health (0 to 100) of the seated driver fell by **0.47** (CarNormal at 14.6 km/h), **1.13** (27.1), **1.97** (42.4), **0.53** (SmallCar at 29.2 into the van), **0.79** (StepVan at 24.5) and **1.23** (SportsCar at 62), one trial each, with the oracle's god mode at its default (so it does not stop this
  loss) for the second and later and off for the first. A driver loses about 0.5 to 2 points in an impact up to 65 km/h; no injury entry was read (open: where the larger injuries start).
- **I4 A glancing hit on a kerb or the road edge** (CarNormal at 63 km/h at 3.7 degrees from the street's edge, three trials from the exploration runs): the speed fell from 63 to 52 km/h in 20 updates, to 43 in 40 more, and to **0 in one update**,
  and the car **stayed pressed against the edge with the throttle held for 1,000 updates** with the engine at 3,000 rpm and its heading drifting by 0.001 degrees each update (the car creeps along its edge); nothing broke, it did not climb the kerb and it did not roll.

## Rules: zombies and ragdolls

What the client shows of a zombie body, in runs `phys-s5` to `phys-s9`:

- **Z1 A driven vehicle did not touch an ordinary standing zombie in this setup.** 45 passes and two rows of six (runs `phys-s3`, `phys-s5`, `phys-s6`, `phys-s7`) of CarNormal at 7 to 48 km/h within 0.01 to 0.8 tile (the first 14 passes of `phys-s3` were 0.7 or more off the line) of a zombie made by the script (idle, not chasing yet), with the driver's god mode on and off, with the zombie
  made unable to walk or left plain, and across a row of six zombies: **no health loss, no state change, no floor, knock-down or ragdoll flag, no reaction of the vehicle** (its speed followed the throttle and braking laws). In the same world the server-side damage call (`vehicles.md` H1) kills such a zombie at 10 km/h. Cause open: a driven vehicle may need
  a zombie that has noticed the car, a zombie placed by the world's population, or a condition of the vehicle (a speed measured in the physics step, a driver who is not a script-made one); `sim.physics.ragdoll.001` keeps the question. No impact speed, kill speed or push on zombies could be measured on the real path.
- **Z2 A zombie killed, set to zero health or knocked down by a script is not a ragdoll.** Killing one zombie, killing 8 at once and 30 at once, setting health to 0 and knocking one down (5 tests, each run twice: once with the zombie made unable to move, once plain; runs `phys-s8` and `phys-s9`): the flags "is a ragdoll", "ragdoll simulation active" and "fully ragdolling" were
  **false in every update read (600 to 900 per test)**. A killed body is dead from the first update, goes through the fall-down state to the on-ground state, lies on the floor from update 85 (1.4 s) until about update 385 (6.4 s), then the floor flag clears (the body is removed or the corpse takes over; 30 of 30). A knocked-down zombie lies on the floor from update 85 to 331 (4.1 s), then
  gets up (the get-up state) and has moved 1.9 tiles. So the fall of a dead or knocked-down body in these paths is **animation, not physics**; the physics ragdoll is entered by another trigger (a weapon or vehicle impact with force, or an option) that was not found.
- **Z3 The ragdoll data and cap.** The ragdoll scripts hold 11 body parts, 10 joints (4 hinges, 6 cone twists) and per-weapon impulses (`spec/data/ragdolls.md`); the client has an option for the number of ragdolls simulated at once: **default 20, range 5 to 60** (`spec/data/client-options.tsv`, `maxActiveRagdolls`). No case where it matters was reached.
- **Z4 Six zombies around a parked car with the driver inside for 15 s** left the car where it was and took 24 off one window part: zombies hit a car but do not push it (1 trial).


## Edge cases

Outcome classes per case, each with the number of trials. "stays" is the car resting where it stopped. Everything here was run on the client; cases not run are in the list after the table.

| # | Case | Trials | Outcome class | Notes |
|---|---|---|---|---|
| X1 | Car pressed against a kerb or wall with full throttle | 4 | stays, engine at 3,000 rpm, no creep, no damage | A5, I4 |
| X2 | Left turn at 40 and 55 km/h into the road edge | 4 | stops dead within 40 updates (0.7 s), turns 27 to 34 degrees (62 in one trial), **no flip, no roll** (up-vector dot 0.984 at the lowest) | the steering value only reached 0.6 to 0.8 |
| X3 | Two vehicles spawned on the same square | 1 | **pushed apart by 1.9 tiles within 5 updates and at rest**, no launch, no jitter after 20 updates | the first reading after the spawn shows speeds of 0.35 and -0.34 km/h |
| X4 | Driver leaves a car moving at 30 km/h | 1 | stops in 60 updates, stays | B2 |
| X5 | A script gives a speed (km/h) or sets the angles of a driven car | 5 | **ignored** (speed 0 after 30 rows; heading unchanged) | quirk list |
| X6 | A car struck head-on by another at 14 to 42 km/h | 4 | joins the mover, both slow together; **no bounce** | I1 |
| X7 | Vehicle spawn yaw | 248 | the debug spawn facing east leaves the car at a random yaw, uniform in -11.4 to +11.3 degrees (mean 0.04, standard deviation 6.6) | affects any straight run: 11 percent of spawns are within 2 degrees |
| X8 | Six zombies around a parked car with the driver inside (15 s) | 1 | the car **did not move**; the rear left window lost 24 condition (the zombies hit the car) | Z4; the zombie bodies were tracked; no push |
| X9 | A driven car passes through a standing zombie, or a row of six | 45 + 2 | **no interaction** (no damage, no state change, no ragdoll) | Z1; cause open |
| X10 | A zombie killed, set to zero health or knocked down by a script, 1, 8 and 30 at once (5 tests, each with the zombie able to move and made unable) | 10 | falls and lies 4 to 6 s, **never a ragdoll** | Z2 |

Not run (in the order the owner listed them; each needs more than the stock map near the spawn offered, or a longer pass): rollover and resting on the side or roof (the steering tests did not roll the car: cause open, the
script's roll influence is 0.5 to 1.0), wedging between a wall and a fence or into a building corner, driving over a pile of zombies, a vehicle on stairs, ramps, level edges or water (none was found near the spawn),
a vehicle at a slope with the handbrake, a trailer (hitting or towing), very high speed into a wall (the road allowed 86 km/h at most and no wall faced it), a ragdoll landing in a wall or on a vehicle (no ragdoll was ever entered), many ragdolls at once.

## Quirks (registry candidates are in `docs/parity/fixes.md`)

- **The client ignores a script's request for a vehicle speed or its angles.** A call that sets a speed in km/h (the server oracle saw the same, `vehicles.md` W2) changes nothing on the driven client either; so does the call that sets the angles (heading unchanged after 20 updates).
- **The vehicle's maximum speed in the script is not a hard cap** in the range reached (A4).
- **The spawn yaw is random** (X7).

## Ranges and edge cases of the model

The model's bands are the measured ones; outside the speeds measured (up to 86 km/h for acceleration, 41 for braking) nothing is claimed.

## Randomness

Random: the spawn yaw (X7), the parts' conditions at spawn (so the mass and the damage a part shows), K per vehicle only through the mass. Everything else above repeated to the third digit between trials of the same vehicle (acceleration within 1 percent; braking
within 3 percent).

## Lua-visible API

This spec names no calls (the pass was briefed to keep them out). The oracle read through the public Lua API the vehicle's speed, velocity, forward vector, throttle, steering value, braking flag, gear, engine rpm, up-vector dot, mass, engine power, maximum speed, each part's
condition, the driver's overall body health, and for a zombie its health, its floor, ragdoll and ragdoll-simulation flags; and it used the calls that enter and leave a vehicle, start the engine, mark it hot-wired and remove it. The names are in the probe scripts under
`tests/oracle/physics/`; the engine must answer them as the measurements above show.

## Harness

Scripts: `tests/oracle/physics/` (`plib.lua` shared helpers, `drive1.lua` driving tests, `crash1.lua` impacts and edge cases, `suite1.lua` and `suite2.lua` runners, `explore1.lua` and `explore2.lua` the first
looks, `script_params.py` the script numbers of the install into `.local/golden/physics/`, `readers.py` and `golden.py` the readers and the golden summary, `make_cases.py` the case files). Run:
`PZR_CLIENT_LOCK_POLL_S=0.05 python3 tools/oracle/resource_guard.py run --role physics -- python3 tools/oracle/client_motion.py --accept-tos --label NAME --script tests/oracle/physics/suite1.lua --seconds 3000`,
then `python3 tests/oracle/physics/golden.py NAME RUN_DIR --force` (NAME `drive` for the driving run `phys-s2`, `crash` for `phys-s3`, `crash2` for `phys-s5`) (a physics run is flagged invalid by the runner when a test raised a script error; the other tests are usable) and
`python3 tests/oracle/sim/check_physics.py`. Cases: `tests/sim/cases/physics/` (`accel` 8, `brake` 7, `engine_brake` 5, `impact` 8). Checker result: 28 of 28 agree, 0 differ (2026-11-05; goldens `drive/phys-s2-20261105T215936Z-c88155`, `crash/phys-s3-20261105T221643Z-5c04af`, `crash2/phys-s5-20261105T230233Z-2f3675`).
Runs: `phys-x1`, `phys-x2` (exploration), `phys-d1`, `phys-s1` (invalid, vehicles stuck), `phys-s2` (accelerations, brakes, engine braking, overlap spawn, leaving a car), `phys-s3` (impacts, flips, zombies beside a car), `phys-s4`, `phys-s5`.
Validity: every run is flagged by the runner's own checks (script reached its end, no audio stream, no Lua error of our mods in the client log); runs with script errors are named in the provenance entry.

## Open questions (all in spec/QUESTIONS.md)

sim.physics.net.001 (what the vehicle state packets hold and at what rate; needs a capture of a driving client), sim.physics.edge.001 (the unrun edge cases), sim.physics.ragdoll.001 (ragdoll duration and displacement), sim.physics.engine.001 (what sets K, the
shift speeds and the top speed per script), sim.vehicles.physics.001 and sim.vehicles.collision.001 (partly answered here).
