# The player and vehicles: seats, entering, leaving, switching, driving controls, occupant damage, being hit

Ledger ids: sim.player.states.veh.* (spec/ledger/player.tsv)          Tier: exact for the seat rules and the blocked tests, statistical for damage
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-vehicles.md". Companions: [vehicles](vehicles.md) (what a vehicle is: scripts, parts, locks, engine start, battery, damage), [vehicles data](../data/vehicles.md)
(the `passenger` blocks: positions `inside`, `outside`, `outside2`, `switchSeat` links, doors), [player-states](player-states.md) (the machine), [injury-medicine](injury-medicine.md) (W8: the damage a hit by a vehicle does),
[physics](physics.md).

Written by a spec writer who read the decompiled source (class E; paths in the provenance entry) and the shipped Lua that drives entering and leaving, and confirmed what the stock server can reach:
a scenario script puts a script-made character into the seats of spawned vehicles and calls the same seat routines the shipped timed actions call (`tests/oracle/player/probes/pf2_vehicle_seats.lua`).
Walking to the door, the door animations, driving physics and the real collision are client and physics matters and are **not measured**.

## Behaviour

A player gets into a vehicle by a chain of shipped timed actions (walk to the seat's outside point, unlock, open the door, enter, close the door); the engine's part is the set of seat primitives
below. While seated the character is in another action group (`player-vehicle`, 8 states), cannot be hit like a walker, recovers endurance like a sitter, and, in the driver's seat, passes the keys to the vehicle's
controller. Leaving needs the vehicle to be stopped and the exit point to be clear.

## Rules: the seat primitives

- **PV1 The machine of a seated character is the action group `player-vehicle`** (data, `media/actiongroups/player-vehicle`, initial `idle`, 8 states): `idle`; `enter` (left when the variable `bEnteringVehicle` is no longer set); `exit` (left when `bExitingVehicle` is no longer set); `switchseat` (left when `bSwitchingSeat` is no longer set); `aim` (entered from `idle` when `aim` is true, leaves on `aim` false and no attack animation, goes to `exit` or `switchseat` on their variables); `actions` (child while a timed action is performed); `melee`, `ranged`, `shove` (swings from the seat). Every update the player's update compares the current group with the vehicle or walking group and swaps it (the swap resets the state to `idle`, clears the entering, exiting and switching variables and the hit reaction when leaving the vehicle). Verified by the data table (`states_table.py --group player-vehicle`).
- **PV2 Entering** (engine routine `enter(seat, character)`): refused when the character is null, when the character is in another vehicle that will not let it go, when the seat has **no installed seat part item** or the seat has **no `outside` position** (measured: in the small car script seats 2 and 3 have none: `enter` false, `getEnterSeatDistance` -1). On success the character is in the seat (`getSeat` returns it, `isSeatOccupied` true, `getVehicle` returns the vehicle), **collision is switched off** (`isCollidable` false), and in a network game the enter packet is sent. **The engine does not refuse an occupied seat**: measured, a second character entering a taken seat gets `enter` true, takes the seat, and the first character's seat becomes -1 (its `exit` then fails); it is the shipped timed action and menu that check `isSeatOccupied`. The driver is the character in seat 0 (`isDriver`, `getDriver`). Measured in pf23 (11 vehicle scripts asked, 2 spawned: CarNormal with 4 seats all enterable and SmallCar with 2 enterable of 4).
- **PV3 The shipped entering chain** (Lua, not engine work; flow only): the player's seat choice menu offers each seat; choosing a seat whose `outside` point is blocked tries a free switch-seat route (PV6); then it queues: walk to the seat's outside point (`pathToVehicleSeat`), unlock the door with the key (the key is taken from the door if left there; otherwise an unlock action) when locked, open the door, **enter** (the timed action is valid while the seat is free; it does nothing if the character is more than **2 squares** from the seat's outside point, measured as the squared distance 4), close the door. Heavy items in the hands are dropped on entering. A seat with an item in it (cargo in the seat container) is first cleared: the shipped menu moves the items to the trunk or another seat until the seat holds at most a quarter of its capacity. The entering animation ends when the character's variable `EnterAnimationFinished` is set by the animation; the action then completes (the animation is a client matter, the duration is not measured).
- **PV4 Leaving** (shipped action `ISExitVehicle` calls the engine routine `exit(character)`): the action is valid only while the vehicle **is stopped**, meaning its absolute speed is below **0.8 km/h** and the gas pedal is not pressed. `exit` clears the seat (collision on, vehicle none, saved seat -1), stops the horn when no driver remains, and then the shipped action places the character at the seat's `outside` position (`setCharacterPosition(chr, seat, "outside")`). The engine test `isExitBlocked(seat)` is a line-clear check from the seated position to the `outside` position (the second `outside2` for the second door); the player-aware test also treats the exit square as blocked in a network game when the square is a safehouse the player may not enter. The shipped menu picks a different seat to switch to when the exit is blocked.
- **PV5 Seats are a list** by the script's passenger blocks: seat 0 is the driver's; `getMaxPassengers` is the count of passenger blocks; `isSeatInstalled(seat)` tells whether the seat part exists; the vehicle's `getEnterSeatDistance(seat, x, y)` returns the squared distance from (x, y) to the seat's `outside` point, or to `outside2`, or -1.
- **PV6 Switching** (`canSwitchSeat(from, to)`, `switchSeat(character, to)`): allowed only along a `switchSeat` link declared in the passenger block of the origin seat (data), to a seat that is free. The shipped action (`ISSwitchVehicleSeat`) shuts the engine off first when the character is the driver and the engine runs, plays the switch animation, then moves the character (clear the old seat, set the new one with the new seat's `inside` offset); the vehicle's horn stops when the new state has no driver. Switching requires the target seat not occupied.
- **PV7 Passengers** sit with the same seat primitives; a non-driver seat takes no vehicle controls; an unoccupied driver seat lets the engine speed fall toward idle by `50 x (multiplier / 0.8)` per update (source). A passenger can aim and shoot (not the driver with a firearm), read, eat, sleep (PS22: the vehicle roof protects from precipitation: `hasRoof(seat)`).

## Rules: driving

- **PV8 The driver's controls** are read by the vehicle's controller (the keys forward, backward, left, right, brake, start/stop, horn, lights are shipped key bindings handled in the vehicle code) every update while the character is the driver, the engine is operational, the character's movement is not blocked and: the driver is **not aiming a firearm** and is **not loading** (`isLoading`). Otherwise the controls are released. Physics: [vehicles](vehicles.md) D6 and [physics](physics.md); not specified here.
- **PV9 Statistics while seated** (source): endurance recovers every update at the immobile endurance rate (table key of [tunable-constants](tunable-constants.md)) `x endurance-regeneration option x recovery mod x sitting multiplier x (1 - 0.8 fatigue) x multiplier` unless asleep ([movement-combat](movement-combat.md) E3); the foot injury timer is held at 0 (no barefoot damage); trees do not hurt; fall time is 0; the player is not seen by zombies as a walker (the visibility reduction in a vehicle is in [vision](vision.md)).

## Rules: damage to the player

- **PV10 Crash damage to occupants** (the vehicle's routine for each occupant when the vehicle is damaged by a crash; sandbox `PlayerDamageFromCrash` must be on; god-mode occupants are skipped; source, measured in pf2 `crash` rows): the number of parts hurt is 1, 1 to 2 (damage above 40) or 2 to 3 (above 70); each part is drawn uniformly from the 17 parts (hand left to foot right); the damage of a part is a uniform draw from `damage - 15` to `damage` (at least 5), times 0.8 Fast Healer / 1.2 Slow Healer, times the injury severity (0.5 low, 1.5 high), times the vehicle script's player damage protection, times 0.9; above 40 a deep wound with chance 1 in 12; above 50 a fracture with chance 1 in 10 (the neck and groin get a deep wound instead; needs the bone-fracture option; fracture time as in the vehicle-hit rule); above 30 a window-glass scratch with chance 1 in `12 - (number of windows with condition below 15)` (a second 1 in 5 makes it a deep wound with glass in it). A crash event `OnPlayerGetDamage` with type `CARCRASHDAMAGE` is raised for every occupant.
- **PV11 A walker hit by a vehicle** (source, with the damage measured in [injury-medicine](injury-medicine.md) W8): the damage routine of the player returns 0 in god mode and when the sandbox `DamageToPlayerFromHitByACar` is below 1; the parts hurt are `int(2 + damage x 0.07)`, each drawn from all parts, each with damage a uniform draw from `damage - 15` to `damage` (at least 5), times the healer trait factor, the severity factor and 0.9; a deep wound above 40 with chance 1 in 12; a fracture above 10 with chance 10 percent (80 percent for the head above 30; 60 percent for parts below the groin above 10) when fractures are on; the fracture time is a nested uniform draw (10 to damage + 10, up to damage + 20 to damage + 30). **Knock-down:** for the speed `v` of the hit above 3.5, knock-down chance in percent is `int(100 x (((v - 3.5) / 11)^2))`, certain above 14.5; it needs the server option `KnockedDownAllowed` in a network game; a knocked-down player gets the reanimate timer 20 and the plain hit reaction is set if none was.

## Not covered

Walking to a vehicle door and the door and seat animation timings; hotwiring and key rules (shipped Lua: `ISVehicleMenu`; the engine start sequence is [vehicles](vehicles.md)); trailers and towing; the player in a trunk (no state exists: the trunk is a container); engine noise and its hearing radius ([noise-hearing](noise-hearing.md)); vehicle-against-zombie and vehicle-against-player contact detection (physics).

## Measured

Run `pf23_climb_veh` (valid, 15 s; golden copy `.local/golden/player/pf23_out.jsonl`): CarNormal (4 seats) and SmallCar (4 seat blocks) only spawned; the other 13 names asked of the spawn call (PickUpTruck, PickUpVan, StepVan, OffRoad, SportsCar, CarTaxi, VanSpecial, ModernCar, SUV in that run) returned no usable vehicle in the probe's row of squares, so seat counts of other kinds are **not measured** (probe `pf7_vehicle_more.lua` is written and queued).
- Seat distances `getEnterSeatDistance` from the vehicle centre: 1.33, 1.33, 1.65, 1.65 (CarNormal seats 0 to 3), 1.08 (SmallCar seats 0 and 1). Switch links: every pair of the 4 seats of CarNormal and of SmallCar is allowed (12 of 12 each). A switch from seat 0 to 1 moves the character (seat 1 occupied, seat 0 free).
- Leaving was not measured as a successful exit: in the probe the first character had been displaced by the second (PV2), so its `exit` returned false and its seat stayed -1. `isEnterBlocked`/`isExitBlocked` were true for seats 0 and 2 and false for seats 1 and 3 of CarNormal in the squares used (the cars stood in a row; the result depends on what stands beside the door, so it is not a rule).
- Seated recovery: the endurance of a script character set to 0.5 rose by 0.000433 per update in a seat (0.5022 after 5 updates) and did not change outside a seat in the same script (the scenario character does not recover standing: movement-combat E-rules), at the server's default multiplier.
- The crash-damage routine (PV10) was **not reached** in this run (the spawn for it failed); queued in `pf7_vehicle_more.lua`.

## Lua-visible API

`BaseVehicle:enter(seat, chr)`, `exit(chr)`, `getSeat(chr)`, `isSeatOccupied(seat)`, `getCharacter(seat)`, `getDriver()`, `isDriver(chr)`, `getMaxPassengers()`, `getPassengerCount()`, `isSeatInstalled(seat)`, `getPartForSeatContainer(seat)`, `getPassengerPosition(seat, id)`,
`getEnterSeatDistance(seat, x, y)`, `isEnterBlocked(chr, seat)`, `isExitBlocked(seat)`, `isEnterBlocked2`, `isExitBlocked2`, `isPassengerUseDoor2`, `canSwitchSeat(from, to)`, `switchSeat(chr, seat)`, `setCharacterPosition(chr, seat, id)`, `playPassengerAnim`, `playSwitchSeatAnim`,
`isStopped()`, `getCurrentAbsoluteSpeedKmHour()`, `hasRoof(seat)`, `addRandomDamageFromCrash(chr, damage)`, `damagePlayers(damage)`, `IsoPlayer:getVehicle()`, `isSeatedInVehicle()`, `getUseableVehicle()`, `onHitByVehicleApplyDamage(vehicle, speed)`.

## Harness

`tests/oracle/player/probes/pf2_vehicle_seats.lua` through `tests/oracle/player/states_run.sh` (server), `tests/oracle/player/states_table.py --group player-vehicle` (the 8-state group).

## Coverage ledger

| Topic | Status |
|---|---|
| Group `player-vehicle` (8 states) | examined, data (PV1) |
| Seat primitives enter, exit, switch, blocked tests, distances | examined in source; enter/switch/distance measured on 2 vehicle kinds (PV2, PV5, PV6) |
| Entering chain (path, unlock, open, enter, close) | read in shipped Lua, flow only (PV3); timings **not measured** |
| Driving controls and physics | source only (PV8), physics **NOT examined** |
| Crash damage to occupants | source only (PV10); probe written, not run |
| Walker hit by a vehicle | source only (PV11); damage numbers by injury-medicine W8 |
| Seat kinds beyond CarNormal and SmallCar, trailers, towing, trunk (no player state exists), engine noise, hotwire | **NOT examined** (time; hotwire is shipped Lua and vehicles.md) |

## Searches run

PV1: the table of media/actiongroups/player-vehicle (states_table.py --group player-vehicle). PV2 to PV7: reads of the vehicle class's enter, exit, switch-seat, seat-distance and blocked-test routines; shipped Lua ISEnterVehicle, ISExitVehicle, ISSwitchVehicleSeat, ISVehicleMenu (enter, switch, seat move); grep of the player class for vehicle branches and the use-key handler. PV8, PV9: the player update's vehicle branch and the vehicle controls routine. PV10, PV11: the vehicle crash routine and the player's vehicle-hit routine and constants. Lua surface counts for each queried name in `.local/lua-api/surface.txt`. Exact paths: `.local/class-e-reads/player-states-2026-11-07.txt`.
