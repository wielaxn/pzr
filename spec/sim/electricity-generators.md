# Electricity: the grid shut-off day, generators, fuel, noise, batteries

Ledger ids: sim.power.grid.001, sim.power.grid.effects.001, sim.power.generator.reach.001, sim.power.generator.fuel.001, sim.power.generator.noise.001,
sim.power.battery.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/fire-power-fluids.md". Index: [fire-power-fluids](fire-power-fluids.md). Companions:
[loot-decay](loot-decay.md) (D2: fridges and freezers age food at the plain speed once the grid is off; D6: the first generator fuel measurement),
[calendar-climate](calendar-climate.md) (the clock the shut-off day is measured on), [oracle-capabilities](oracle-capabilities.md) O9 (world age from the clock).

Written on Track C, oracle first. All rules were measured on the stock dedicated server (silent, scratch cache, one slot behind the resource guard). The decompiled
game was not read for this file.

## Behaviour

The world has a public power grid that works from the start of the game until a shut-off day, set by the sandbox in days. After that day everything that needs mains
power stops working (light switches cannot be turned on; fridges and freezers stop slowing food). A generator, a placed object with a fuel tank, supplies power to
every square within a circle around it while it is switched on, whatever the grid does. It burns fuel at a rate that grows with what it powers, and it makes a
steady noise.

## Inputs

- Sandbox: `ElecShutModifier` (days, default 14, minimum -1), `GeneratorFuelConsumption` (default 0.1; 0 to 100), `GeneratorTileRange` (20), `GeneratorVerticalPowerRange` (3),
  `ElecShut` (1 to 9, the world-creation choice; see E2).
- The world age in hours (24 per night counter plus the hour offset, oracle-capabilities O9).
- For a generator: its fuel (tank 10 at the start), whether it is switched on, its position, and the objects within its circle.

## Rules

### The grid

- **E1 The shut-off day (measured, 101 cases + 120 probe reads).** The grid works while the world age is at most `ElecShutModifier * 24` hours and not any more once it is
  more (inclusive: at exactly 120.0 hours with a modifier of 5 the grid still worked, at 120.01 it did not). A modifier of 0 therefore means off from the first update
  (it is on only at the exact age 0) and a modifier of -1 or less means off from the start; no value of the modifier means "never": the stock option "never" must
  be stored by the world creation as a very large number of days (not reached, E2). Read the same on an indoor and an outdoor square, with or without an update
  in between. Ages tested: modifiers -1, 0, 1, 2, 3, 5, 14, 30, 100 with ages from 0 to 2,424 hours around each limit. Cases: fpf.grid.* (101).
- **E2 The option that picks the day is not a rule of the running world (measured negative).** Setting the `ElecShut` choice from 1 to 9 while the modifier stayed at 5
  changed nothing at any age (9 choices, 3 ages each); the day is the modifier. The game's own draw of the modifier from the choice (a call that wants one number)
  returned without changing the modifier for choices 1 to 9 with the argument equal to the choice and with 0, so the mapping from the 9 choices to a number of days
  is made somewhere the server script cannot call. Open question sim.power.draw.001 (needs a world creation, or the new-game screen).
- **E3 Generator power is separate from grid power (measured).** A square powered by a generator answers "has electricity" yes only when a generator reaches it; with
  the grid on and no generator the same question answers no on every square tried. The grid question and the generator question are independent.

### What the grid shut-off changes (measured in part)

- **E4 Light switches (measured).** Six light switches around the character could be switched while the grid was on and could not after the shut-off day, on both
  ages (grid on at world age 10 h, off at 3,000 h with a modifier of 5). A switch's own lit state did not change (two that were lit stayed lit; only the ability to
  switch changed). With the grid off, a generator switched on 18 squares (squared distance) from a fourth switch made it switchable again and powered its
  square; switching the generator off made it unswitchable within one update (a toggle while powered turned it off and it stayed switchable).
- **E5 Food in fridges and freezers (measured earlier, loot-decay D2 and items-containers F4).** Food in a powered fridge ages at the fridge factor, in a freezer it
  freezes; after the shut-off day it ages at the plain speed.
- **E6 Not reached.** Stoves and ovens, microwaves, televisions and radios, washing machines and dryers, an alarm clock: no such object could be made on the server
  (a tile made from its sprite is a plain object without the appliance's behaviour, three construction forms tried per tile). Indoor temperature does not depend on
  the grid in anything the server showed. Questions sim.power.appliances.001 and sim.power.temperature.001.

### Generators

- **E7 Reach (measured, 2,492 squares in one run, 27 level reads in another).** While a generator is switched on, a square is powered when the horizontal distance to
  the generator satisfies `dx*dx + dy*dy <= 400` (a circle of radius 20, boundary included: the square at (20, 0) is powered, (20, 1) with 401 is not) and its level is
  within 3 of the generator's. Levels 0, 1 and 2 above the generator were measured; no loaded square exists at level 3 or below near the test site, so the vertical limit
  rests on the generator's own reported limits (-3 to 3 at the default range of 3). Indoor and outdoor squares behave the same. Switching the generator off unpowers every square
  within one update. Changing the tile range option (5, 10, 20, 35) or the vertical range option (0 to 5) after the generator exists changed nothing: the circle stayed
  at 20 and the reported limits at -3 to 3 (the options are probably read when the generator is made; not tested: question sim.power.range.001).
- **E8 The "connected" flag has no effect on the server (measured).** Setting a switched-on generator to not connected and back changed neither its reach nor its use.
- **E9 Fuel use (measured).** The total use of a generator per game hour is `option * (0.02 + sum of the consumptions of the powered objects in range)` with `option`
  the fuel consumption setting. Consumptions measured: a fridge or a freezer 0.13 (each of three added fridges raised the use by 0.013 at option 0.1), a light switch
  0.002 each. At option 0.1 a generator with ten switches and one fridge in range used 0.017 (model 0.1 * (0.02 + 0.13 + 10 * 0.002) = 0.017); at options 1 and 0.5 the
  same set used 0.29 and 0.145 (a different site); at option 0 the use is 0. The generator's own base is therefore 0.002 at the default option. The use did not
  change with the generator's condition (100, 80, 50, 20, 5, 0). Cases: probes e2/e3/e4 (see Harness).
- **E10 Fuel burns once per game hour (measured, 12 hour changes at three options).** At each change of the game hour the tank loses exactly the total use of that moment
  (0.029, 0.29, 0.145 in the three runs); nothing is lost between hour changes (the tank did not change within a game hour at 1 minute per day; loot-decay D6 saw the same at 8 minutes per day). A tank with less than one hour's use stops the generator at the next hour change and reads 0 (fuel 0.003 and use 0.029: switched off 15 updates
  later at 1 minute per day, fuel 0).
- **E11 Noise (measured).** A running generator makes one world sound at its square at every update, with radius 20 and volume 1 (100 sounds in 100 updates); a stopped
  one makes none. The sound reaches zombies by the rules of [noise-hearing](noise-hearing.md).
- **E12 Not reached.** Start failure by condition (a condition-dependent chance to fail is read by the interface, not by the server script), refuelling by item, the
  carried generator as an item, whether a switched-off light switch counts toward the use (the ten switches were counted whatever their state: untested), and the effect of
  being inside a building with no windows.

### Batteries and charges (measured in part)

- **B1 A hand torch's charge falls by its use step per use (measured).** The torch's charge (0.996 new) falls by 0.006 for each use: 100 uses reduced it to 0.396. The
  step is the item's data (a drainable item's use delta, item-derived-properties). When uses happen (a lit torch carried by a character) is the character code's job
  and did not run for the server's bot in 400 updates (loot-decay D8).
- **B2 A light switch with a battery (inconclusive).** Three world light switches given a battery at full power and switched on kept power 1 over 8 game hours (8
  reads at 1 minute per day, 1.2 game hours apart); they also reported that they could not be switched, because the grid was off for the test. The drain rule is
  open: question sim.power.battery.001.

## World wave additions (2026-11-05, spec writer and harness author, Track C, oracle only; runs `ww1`, `ww2`, `ww3`)

The earlier blocker (appliances could not be made on the server) is gone: the loaded world holds real ones. A scan of the 113 by 113 squares around the connected character (Muldraugh) found 12 stoves and microwaves, 7 televisions, 2 radios, 4 barbecues, 104 light switches (three levels), 14
compost bins, 6 hutches and 2 feeding troughs, and they answer the same calls as in play. Probes `wp1_power.lua`, `wp2_power.lua`, `wp3_range.lua`, `wp4_gametime.lua`; checker `python3 tests/oracle/sim/check_wave.py power ww3`.

- **E13 Generator consumption per object (sim.power.appliances.001; about 18,000 objects of the area read).** Only a few kinds report a consumption: a light switch that is on 0.002 (off 0), a fridge or freezer 0.13, a television that is on 0.03 (off 0), a stove or microwave that is on 0.09 (off 0;
  4 of 4). Radios, barbecues, mannequins and the other objects report 0. The generator's total is the E9 formula over these. A stove or microwave can be switched on only when the square has electricity: with the grid on it switched on and reported 0.09; with the grid off and no generator the
  toggle did nothing (3 of 3 stoves); with a generator in range the toggle switched it on and switching the generator off switched the stove off.
- **E14 Televisions and radios (device data).** A television is mains-only: it can be switched on with the grid on (3 of 3) and not with the grid off (the `getIsTurnedOn` read false after the attempt), and its battery value does not move. A radio has a battery: it can be switched on with the grid off and its battery fell
  by its use delta every 50 updates (1.0, 0.99988, 0.99977, 0.99953, 0.99942 for a use delta of 0.000117; the second radio 0.00015); with the grid on the radio ran and its battery did not move (2 of 2). The use deltas are item data (0.000117 to 0.00023 seen). This answers sim.power.battery.001 for world radios and televisions;
  a battery in a light switch could not be given (`setHasBattery` left it off) and a carried torch or portable radio is still the character's job.
- **E15 Stove and microwave heat on the server (partial).** After switching on, a stove's temperature read 1.1, 1.3, ... 2.1 over 120 updates and 1.0 to 1.2 over 3 game hours: the server does not heat it in any useful way (maximum 200 for a stove, 100 for a microwave); the heat the player feels and the oven's cooking are client/Lua business. New question
  sim.power.appliances.002 (stove heat and cooking on the client).
- **E16 A barbecue burns one fuel unit per game minute (4 of 4).** With 100 units and the barbecue lit it read 80, 60, 40, 20, 0 at 20-minute steps of the clock and went out at 0 (a lit propane barbecue the same). Setting the fuel amount by script worked (100 read back). This is the first measured fuel rate of a fire appliance
  (sim.fire.campfire.001, first part); campfires and fireplaces were not in the area (the campfire system exists in the server Lua: it has functions to add, light, feed and put out a campfire, so a campfire can be driven from a script; not measured here).
- **E17 The range options are read when the generator is made (sim.power.range.001; 5 options).** A generator made after the tile range option was set to 5, 10, 20 or 35 powered squares out to exactly 5, 10, 20 and 35 on the east axis (the next square was dark), at level 0 and one above; changing the option afterwards, and switching
  the generator off and on, did not move the circle of the existing generator (4 of 4). The vertical limit of a new generator is plus and minus the vertical option (1, 2 and 5 read -1..1, -2..2, -5..5; the option 0 read -3..3). Q154 is confirmed.
- **E18 The shut-off draw (sim.power.draw.001) stays open.** The draw call left the modifier alone again for all nine choices (a modifier set to -999 first was refused: the options keep their allowed range, so the read always gave 14). The mapping needs worlds created with each choice: a new-game screen or a first server start per choice (new
  question note below). Indoor temperature does not follow the grid in anything the server showed (sim.power.temperature.001 stays a client question).

## Ranges and edge cases

A modifier of 0 or less is off at all ages above the exact start; the clock's day counter steps at 07:00 so a script that sets the clock to exactly 07:00 sees the counter step at
the next update (age 120 h becomes 144 h): set times just after 07:00 when a case depends on the age. Two generators on the same squares were not tested.

## Randomness

None.

## Quirks

- Q153: a grid modifier of 0 or -1 is "off from the start", not "never" (E1).
- Q154: changing the generator range options at run time does not move the circle of a generator that already exists (E7), if the circle is read at creation.

## Harness

Cases `tests/sim/cases/fire_power_fluids/grid.jsonl` (101, one server session with the rest, `tests/oracle/fire_power_fluids/run_cases.sh`). Probes `tests/oracle/fire_power_fluids/probes/`
`e1_shutoff`, `e2_power`, `e3_gen2` (run `fpf_r2`: reach by square, flags, fuel by option, noise, condition, switches), `e4_power2` (run `fpf_r3`: use by objects, range options, battery
reads). Model `tests/oracle/sim/model_fpf.py`, checker `python3 tests/oracle/sim/check_fpf.py`.

## Answered and open

Answered: the shut-off day rule and its edge, generator reach, use per object, fuel per hour, empty tank, noise, torch charge per use, light switches off the grid. Open
(spec/QUESTIONS.md): sim.power.draw.001, sim.power.appliances.001 (stoves, televisions, radios, washers: make them from the world's own objects), sim.power.range.001,
sim.power.temperature.001, sim.power.battery.001, sim.power.generator.fail.001 (start failure by condition).
