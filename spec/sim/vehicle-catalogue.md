# Vehicles: parts in play, keys, noise and hits (catalogue; the shipped Lua part rules and the engine's rest, source read, no oracle run yet)

Ledger ids: the `vehicle.*` rows of `spec/ledger/vehicles.tsv` that name a rule VC1 to VC30 here          Tier: statistical unless a row says exact
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/vehicle-catalogue.md" (class E read: yes, paths only in `.local/class-e-reads/ledger-thin-areas-2026-11-17.txt`; the vehicle Lua of the install was read as class A).

[vehicles](vehicles.md) holds what the stock **server** shows (spawn, mass, engine start, battery, hit on a zombie, damage, locks), [physics](physics.md) the driving, [player-vehicles](player-vehicles.md) the seats.
This catalogue is the rest of the vehicle's life: what the parts do while a vehicle runs and stands, who may reach what, where keys come from, what a vehicle makes noise with, and what it does to things it hits.

**How to read it.** Most of it is **shipped Lua** (`media/lua/server/Vehicles/Vehicles.lua` and the timed actions): the game's own Lua runs unmodified on our runtime, so the engine owes the calls the Lua makes and the numbers it hands back, and the Lua is the specification of the rule.
Rules marked "Lua" below state the behaviour so that a replay of the Lua can be checked (lua-sweeps, SW2); they are **not** to be re-implemented in Rust. Rules marked "engine" are Java-side and need engine code. Every number is "source only" until a stock run reproduces it.
No class or method names; Lua-visible names only in the API list.

## Behaviour

Parked, a vehicle does not change ([vehicles](vehicles.md) W1). Running or driven, its parts are updated every so often with the minutes that have passed: the fuel falls, the engine warms, the battery charges or drains, the tyres, brakes, suspension and muffler wear,
a damaged trunk spills. People take parts off and put them on, fill and empty the tank, open the trunk and the glove box, start the engine with a key, sound the horn and the siren, and the engine makes noise that zombies hear.

## Rules: the part update (Lua)

- **VC1 The part update (Lua).** Each part that has an update function is called with the whole minutes since its last call. A vehicle stops being updated when its engine is cold (temperature 0), off and has no driver.
- **VC2 Fuel use (Lua; SB-V12 `CarGasConsumption` is a factor on it).** With the engine running, the tank loses fuel every update by a rate that grows with the engine speed, with the engine's quality loss and with the vehicle's mass differing from 1,000 kg (either way; moving only), is halved at a standstill,
  is higher just after a gear change and lower near the top of a gear (capped), and is a little higher with the heater on. A tank part below 70 condition leaks 0.01 now and then (chance 1 in twice the condition). Measured on the stock server: fuel does not change while parked ([vehicles](vehicles.md) B3); driving is client only (QUESTIONS sim.vehicles.fuel.001).
- **VC3 Engine temperature (Lua).** Running, the engine part warms by 0 to 2 per minute up to a ceiling of 100, raised to 200 with no hood and by a third of the hood's missing condition with a damaged one; off, it cools by 2 per minute to 0.
- **VC4 Battery (Lua; the charging half measured, [vehicles](vehicles.md) B1).** A running engine charges the battery 0.001 per minute (0.06 per game hour: measured). With the engine off, the headlights, the radio, the light bar and the siren each drain it by 0.000025 per minute while on; the heater drains 0.000035 per minute with the engine running.
  Open: the measured drain with the headlights on and a driver seated is 0.012 per game hour, eight times what one headlight part gives at that figure; four headlight parts and the part update's minute unit are not reconciled (QUESTIONS vehicle.battery.drain.001).
  Headlights, light bar and siren go dark when the battery is empty.
- **VC5 Wear while driving (Lua).** With the engine running above 10 km/h, each tyre, the suspension and the muffler lose 1 point of condition on an update with a percent chance of `4 x (the item's wear number, off-road wear number on rough ground divided by the vehicle's off-road efficiency) + speed / 200 + |steering| / 2`.
  Brakes lose 1 point with a chance of `min(80, speed lost while braking) / 20` percent.
- **VC6 Tyres leak and burst (Lua).** A tyre running above 10 km/h loses 1 unit of air with half the wear chance; with under 5 air, a burst chance of `(capacity - air) / 350` percent per update (certain at 0 air); below 15 condition, a burst chance of `(100 - condition) / 350` percent (certain at 0). A burst tyre is removed, falls as an item (air burst) or is destroyed (condition burst), and a local driver gets the tyre-explosion music event.
  The engine does not refuse a vehicle with flat or removed tyres to drive.
- **VC7 A damaged trunk spills (Lua).** With the engine running above 20 km/h, a trunk container that has items and whose door part is missing or below 60 condition drops one item on the road with a chance of `|steering| x 5 + (100 - door condition) / 100` percent per update (`+ 1` with no door).
- **VC8 Heat in the passenger compartment (Lua).** The passenger compartment's temperature moves toward the heater's setting when the heater is on, the engine is running and warm (above 30); otherwise it relaxes to 0 by 0.1 per minute. Open windows cool it by 0.1 per open window per minute (not below -5 outside, not below 0 in a room); closed windows warm the window temperature by 0.1 per minute up to 5 with the heater off.
- **VC9 A running engine's loudness and the mass** are [vehicles](vehicles.md) S8, V-L1, V-M1 (measured).

## Rules: who can reach what (Lua)

- **VC10 The trunk.** From outside, within the trunk's area, with no one seated: reachable when the trunk door is open or missing (an open pickup bed always). A bed that is open to the cabin can also be reached from inside: from the rear seats of a vehicle with more than two seats, from any seat of a two-seater.
- **VC11 Seats as containers.** The seat part must be installed; seated, it must be reachable by a switch-seat link (or be one's own seat); outside, the door beside it must be open or uninstalled, a rear seat of a two-door vehicle is not reachable.
- **VC12 The glove box.** Seated: seats 0 and 1 only. Outside: the front right door must be open (or the door part missing). Never from inside another vehicle.
- **VC13 The tank.** Reached from outside, within its area, with no one seated (fuel is taken and added by the timed actions; the Lua jerry can holds 10 litres).
- **VC14 The hood.** Opening it is allowed if any door is broken, open or uninstalled ("if the player can get in, they can pop the hood, no key"); otherwise the key opens it. A missing hood opens the mechanics view at once.
- **VC15 Taking a part off and putting one on (Lua; the permission check on the server is [vehicles](vehicles.md) P2).** The part's script names the tools, items, skills (`Mechanics:5`), traits, recipes and professions. Without a listed skill level the action is still allowed, with a **success chance**
  `100 - sum over missing skills of (20 + 15 x levels short)` percent (not below 0) and a **failure** (damage) chance of the same sum. A failed install puts the item back with 5 to 9 points less condition (a 100 percent failure draw only when the item's condition is above 1); a failed removal costs the part 5 to 9 points. A battery comes off only with the engine stopped and not starting.
  A part that needs the key checks that the door or window is not already open or broken.
  The times of the timed actions are not measured (QUESTIONS sim.vehicles.parts.002).
- **VC16 Fuel from a pump (Lua and engine).** A pump gives its stored amount; with the infinite option 1,000 ([sandbox-effects](sandbox-effects.md) SB-V13); the pump has power from the grid or a generator.
- **VC17 The key chain (Lua and engine).** A character may start with a key (the vehicle's key id on a loose key or a ring), a hot-wire ([vehicles](vehicles.md) E12), or with `VehicleEasyUse`. Locking, unlocking, opening, closing and smashing a window are timed actions whose outcome is [vehicles](vehicles.md) L1 to L6.

## Rules: keys, noise and hits (engine)

- **VK1 Where a new vehicle's key goes (engine, source only).** A new vehicle that is not a trailer, not burnt or smashed, never entered, moved or hot-wired, gets a key with a probability set by its type (70 percent when the type is not listed);
  with `VehicleEasyUse` the key is always in the glove box. A key is put in the ignition, else in the glove box, else (searching the squares within 10 of the vehicle in a random order) on a spot near it, or carried by a nearby zombie. A key in the ignition is 2 to 3 percent of spawns (measured, [vehicles](vehicles.md) V-K1). A second try may drop the key on a random free square within 10.
- **VK2 Key rings (engine, source only).** A key is sometimes placed on a ring (a special ring for some scripts) together with the key of the nearest building.
- **VK3 Zombies and keys (engine, source only).** A zombie may carry a vehicle's key unless its outfit is on the list of ZC35 ([zombie-catalogue](zombie-catalogue.md)).
- **VN1 Horn, alarm, siren (engine, source only).** The horn and the alarm each make a world sound of radius 150 and volume 150 (the horn only if the vehicle's script has a horn; the sound is the driver's, at the vehicle's square); a siren makes a repeating one of radius 100 and volume 60 unless `SirenEffectsZombies` is off ([sandbox-effects](sandbox-effects.md) SB-V11);
  a zombie thumping the vehicle makes one of radius 20 and volume 20. A car alarm can be set off by a zombie ([zombie-catalogue](zombie-catalogue.md) ZC31) or when the alarmed vehicle is opened or hit; its length and the stop are open.
- **VN2 The engine's own noise** is the loudness of [vehicles](vehicles.md) S8 turned into a world sound while it runs (SB-V10 `ZombieAttractionMultiplier`); the shipped noise table lists it ([noise-hearing](noise-hearing.md)).
- **VH1 When a vehicle hits characters and things (engine, source only).** A vehicle hits characters when its engine runs and its speed is above 0.05 (engine off: above 1.0), and breaks objects only with the engine running; a vehicle towed by another counts as the tower. Things with the car-slow-factor or hit-by-car property (fences, small trees, plants, bins) are broken or slow it.
  A hit on a lying character or a body is separate (it squishes; sounds). Damage to a hit zombie is [vehicles](vehicles.md) H1 (measured).
- **VH2 A vehicle hits an animal (engine, source only).** Damage is zero below 5 km/h; above it `60 x ease-out((speed - 5) / 155)` times the lesser of 1.5 and the animal's weight over 50 kg, rounded; the animal always dies in multiplayer ([protocol sync-animals](../protocol/sync-animals.md) AN, mp.vehicles.007). The vehicle gets a push back of the animal's mass.
- **VH3 A walking character hit by a vehicle** is [player-vehicles](player-vehicles.md) PV11 and [injury-medicine](injury-medicine.md) W8; crash damage to occupants is PV10.
- **VH4 Burnt and smashed vehicles** (scripts with "Burnt" or "Smashed" in the name) carry no key and get no alarm ([sandbox-effects](sandbox-effects.md) SB-V2); removing a burnt wreck is a timed action (shipped Lua).

## Quirks

VC4's unreconciled factor 8; VC6: the check that would stop a vehicle driving on flat or removed tyres is switched off in the shipped Lua, so such a vehicle drives; SB-V8's rear-damage double division is already a registry row candidate.

## Ranges and edge cases

Every number is source only. The measurements of [vehicles](vehicles.md) win where they overlap (battery charging, loudness at spawn, mass, hit damage).

## Randomness

Chances above are per update or per attempt in the stock build; compare counts over many vehicles, never a sequence.

## Lua-visible API

`BaseVehicle:getPartById(id)`, `getPartCount()`, `getPartByIndex(i)`, `isEngineRunning()`, `isEngineStarted()`, `getEngineQuality()`, `getEngineSpeed()`, `getCurrentSpeedKmHour()`, `getCurrentSteering()`, `getMaxSpeed()`, `getTransmissionNumber()`, `getBatteryCharge()`, `getBattery()`, `getHeater()`, `getHeadlightsOn()`, `setHeadlightsOn(bool)`,
`getLightbarLightsMode()`, `getLightbarSirenMode()`, `sirenShutoffTimeExpired()`, `hasLightbar()`, `windowsOpen()`, `isDoingOffroad()`, `getOffroadEfficiency()`, `getBrakeSpeedBetweenUpdate()`, `setNeedPartsUpdate(bool)`, `transmitPartCondition(part)`, `transmitPartModData(part)`, `transmitPartUsedDelta(part)`, `updatePartStats()`,
`VehiclePart:getCondition()`, `setCondition(n)`, `getInventoryItem()`, `setInventoryItem(item, skill)`, `getContainerContentAmount()`, `setContainerContentAmount(n, bool, bool)`, `getItemContainer()`, `getDoor()`, `getLight()`, `getDeviceData()`, `getModData()`, `getTable(name)`; the Lua callbacks named by the vehicle scripts (`Update`, `Create`, `Init`, `Use`, `InstallTest`, `InstallComplete`, `UninstallTest`, `UninstallComplete`, `CheckEngine`, `CheckOperate`, `ContainerAccess`).

## Harness

None yet. Candidates: the shipped Lua's part updates replayed in our runtime against a recorded stock vehicle (fuel and wear need a driven vehicle: the stock client only); VK1 counts over 500 spawns (server, `addVehicleDebug` is a debug spawn that may skip the key rule: check first); VN1 by a scripted horn and siren and the world-sound list.
