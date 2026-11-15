# Loot spawning in the world: when a container is filled, what state a spawned item has, respawn, rooms, corpses, vehicles, what is saved

Ledger ids: sim.loot.when.001, sim.loot.state.001, sim.loot.respawn.001, sim.loot.rooms.001, sim.loot.zombie.001, sim.loot.vehicle.001, sim.loot.save.001, sim.loot.world.001 (`spec/ledger/gameplay.tsv`)
Tier: statistical (every amount, chance and state below: the original draws them from generators that no script can pin), exact (flags, triggers, thresholds)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/loot-spawning.md". Rule numbers LT1 to LT39 are in this file, LT40 and up are in [loot-stories](loot-stories.md).
Companions: [loot-decay](loot-decay.md) (the rules L1 to L20 that say WHAT a fill rolls, and the ageing of food in the world: this spec says WHEN a fill happens, how an item looks after it, and what the rest of the world adds),
[items-containers](items-containers.md), [zombie-population](zombie-population.md), [vehicles](vehicles.md), [server-persistence](../protocol/server-persistence.md) (PS7).

Written by a spec writer on Track C: oracle runs first (stock dedicated server, one protocol bot, silent, scratch cache, behind the resource guard, probes in `tests/oracle/loot/`), the decompiled source (class E) and the shipped Lua
read afterwards to find the form of the rules the oracle had shown and the parts it could not reach (client paths, saves). Every rule carries its confirmation level: **measured** (an oracle run reproduced the number),
**data** (a shipped data file or the shipped Lua, which the engine runs unchanged), **source only** (read in the decompiled source or shipped Lua, not reproduced). Nothing here quotes the original's code; table contents
(distributions, clutter lists) are game data (class A) that the engine reads at run time.

## Behaviour

Nothing in the world is loot until its square is loaded. When a square holding a container is loaded for the first time, the container is filled from the tables ([loot-decay](loot-decay.md) L1 to L20) and marked as explored; a
container that was not filled then (the freezer half of a fridge-freezer, a dead body) is filled the first time a player opens it. Every spawned item then gets a state: its age equals the age of the world, a share of weapons and
tools are worn, a share of lighters and batteries are part used, shop lists stay pristine and trash lists are wrecked. Items lying on the floor and in rooms come from stories ([loot-stories](loot-stories.md)), not from the tables:
the only ground items that are not part of a story are generators and workstations that appear when a shed, garage or farm store is first seen. Outdoors, new chunks get corpses and blood and parking zones and roads get vehicles with
their own loot and keys. With `HoursForLootRespawn` above 0, containers that a player emptied (the looted flag) are filled again every that many game hours.

## Inputs

Sandbox options (names as in `spec/data/sandbox-options.tsv`): the 21 loot-kind multipliers and the options of loot-decay.md; `HoursForLootRespawn`, `MaxItemsForLootRespawn`, `SeenHoursPreventLootRespawn`, `ConstructionPreventsLootRespawn`;
`GeneratorSpawning`; `TimeSinceApo`; `MaximumRatIndex`, `DaysUntilMaximumRatIndex`; `RemoveStoryLoot`, `RemoveZombieLoot`; `CarSpawnRate`, `EnableVehicles`, `KeyLootNew`, `RecentlySurvivorVehicles`, `LockedCar`, `CarAlarm`, `ChanceHasGas`,
`InitialGas`, `VehicleEasyUse`, `CarGeneralCondition`; `ZombieLore.ChanceOfAttachedWeapon`. Server option `SafehousePreventsLootRespawn`. Per-list flags in the distribution tables (data): the list keys for shop, trash, worn, rotten,
cooked, may-burn, no-auto-age, only-one, no-ammunition and gun-storage lists, and the table of rooms where spawned bags stay empty. The world clock. The zone of a square (`TownZone`, `TownZones`, `TrailerPark` and others, `spec/data/map-files.md`).

## Part 1. When a container is filled

- **LT1 First fill at load (measured, 328 containers in the loaded area of two runs; source and shipped Lua).** On the server and in solo (never on a client), when the squares of a chunk are loaded, every object of a square that has a
  container and whose first container is **not explored** is filled by the normal fill (L1 to L20 of loot-decay.md), marked explored, and its contents are sent to the clients. World items lying on the ground are not containers of this
  rule. Of 328 containers in the loaded area, 312 were explored at load; the 16 that were not (16 of 16) were freezers (see LT2). A container saved as explored is never filled again by this rule (a reloaded world keeps what players left).
  The fill runs once per container per world, not once per session.
- **LT2 Only the first container of an object is filled at load (source only; consistent with 16 of 16 measured, answers L19).** An object that holds two containers (a fridge-freezer: fridge first, freezer second) has only its first container
  looked at by the load rule; the second stays unexplored until LT3. No object in the loaded areas had a lone unexplored container other than a second half.
- **LT3 First open (shipped Lua, source only; client path not run).** The shipped Lua fills an unexplored container the moment a player opens it (the inventory page showing it, the open-container action, the click handler of the
  world object): on a single-player or hosting machine it fills with that player as the one the table is rolled for and then marks the container explored; on a client it asks the server (a request packet), the server marks it explored,
  fills it and sends the contents to everyone near. So a freezer half and a dead body get their items at the first open, by the same rules L1 to L20. A freezer in a room with no list for it gets the generic table (L1).
  (Closes question sim.loot.load.002 as source only.)
- **LT4 The corpse of a zombie is not explored when it is made (source only).** A body made from a zombie starts with its container unexplored, so its pocket loot (L15) is rolled at the first open (LT3); a body made from a player or a
  reanimated player starts explored and gets no table loot. What a zombie wears and carries is put into the body when it dies (LT30); the table loot is added on top at the first open.
- **LT5 Order with stories (source only).** For a chunk that is loaded the first time, the story step of its buildings ([loot-stories](loot-stories.md) LT42) runs before the fill of the squares of that chunk. A story that fills or empties
  a container marks it explored, so the fill does not run on it; a story that only adds items to a container (the oven and microwave dressing of the default house) leaves it unexplored, and the fill then adds the table items on top.
- **LT6 Explored and looted flags (measured by script, source for the transitions).** Each container has an explored flag and a looted flag, both readable and settable by Lua (`isExplored`, `setExplored`, `isHasBeenLooted`,
  `setHasBeenLooted`) and both saved with the container (save row save.items.container.001). Explored: set true by the fill, by opening, and by any transfer of an item into, out of or within the container (source only); cleared only
  by script or by a client command that resets a container. Looted: set true when a player takes an item out of the container (source only), cleared only when respawn (LT20 to LT27) adds items.
- **LT7 Bags spawned in rooms that do not fill them (data, source only).** When a spawned item has a container of its own, it is filled from the table of its own item (L18), unless the room the container stands in is one of the
  rooms the shipped Lua lists in its "no container fill" table (shops that sell bags: army surplus, camping, clothing, pawn, bookstore, car supply, and fast-food rooms; 16 names in the pinned build), in which case the bag stays empty.
  A fill of a corpse or a bag by table entry applies the same rule (L15, L18).
- **LT8 Event.** After every table fill the engine raises `OnFillContainer(room or kind, container type, container)` (events spec ui/events.md; arguments: the room name, the string "Zombie", "Zombie Bag", "Container" or "Random Dead Body" for the
  special fills). The shipped log script reads it. (data; the event row exists, `ui.events.OnFillContainer.001`.)

## Part 2. The state of a spawned item

Measured with synthetic lists in the generic table (certain entries, chance far above 10,000 as in loot-decay.md), stand-in containers on a free outdoor square, 300 fills per list, items read at once after the fill
(run `loot_r3`, probe `lt5_state`, world age 3 hours unless stated; checker `tests/oracle/loot/check_state.py`). Nothing else was happening: no player action, no clock jump during a fill. The first run (`loot_r2`) read the same
probe at world age 300 hours by mistake and is discarded for foods; its non-food rows agree with `loot_r3`.

- **LT10 A fill gives a food the age of the world (measured, 7 foods x 7 world ages x 200 fills x 2 list kinds).** The age read from a food right after a fill equals the age of the world in days at that moment (0.125 days at
  3 hours, 2.0 at 48 hours, 5.0, 10.0, 30.0, 100.0 and 365.0 days at the matching hours; one value per food, no spread), and the food is rotten when that age reaches the food's rotten age (apple at day 10 but not day 5; steak at day 5
  but not day 2; bread and carrots at day 10; cheese and egg at day 30; canned beans never). The "no auto age" flag of a list made no difference (14 of 14 age steps identical for the plain and the flagged list). Control (run `loot_st3d`, probe `lt6_control`): an apple made by script at world age 10 days has age 0 and is not rotten, still age 0 after being put in a container, and age 10 days and rotten after `setAutoAge()`; so the fill ages every food it makes to the age of the world, flag or not. So loot created late in a game
  is already old: after 30 game days no fresh fruit, bread or meat spawns from a fill. (The same rule gives the "fresh" state in a new world: the age is the clock, which is 0.1 days at the start.) A food made by Lua (`instanceItem`) keeps
  age 0 until it is aged (control above); items-containers F3 describes its age.
- **LT11 Worn condition of weapons and tools (measured).** In a plain list, an item that is a hand weapon or shows its condition (hammer, axe: measured; pistol, screwdriver, shirt, jacket, bottle, bag: not) has a chance of about 0.4 to be given
  a condition drawn uniformly from 1 to its maximum. Measured fractions below the maximum: hammer 0.32, 0.39, 0.34, 0.37, 0.39 and axe 0.39, 0.34, 0.36, 0.38 over nine lists that do not set a condition (expected 0.36 = 0.4 x 9/10); fractions at
  condition 1: 0.04 to 0.09 (expected 0.04); mean condition of a hammer 7.9 to 8.3 of 10 (expected 8.2). A list with the shop flag leaves every one at its maximum (300 of 300 hammers, 300 of 300 axes).
- **LT12 Part-used drainable items (measured).** In a plain list a candle has a chance 0.4 to be partly used (0.36 to 0.42 over eight lists; use left uniform over 0 to 1 of the full amount; mean left 0.78 to 0.83), a battery likewise (mean
  left 0.78 to 0.83, full = 0.994 for the battery); a lighter, which is marked as "usually less than full", is partly used with chance 0.84 to 0.90 and its mean left is 0.40 to 0.46, skewed to the low end (counts per tenth of full over
  300: 53, 38, 44, 34, 25, 35, 13, 5, 2, 51; in steps of one 32nd). A list with the shop flag leaves them full (0.994 to 1.0, 300 of 300).
- **LT13 Lists flagged as trash (measured).** Every weapon or tool is left at condition 1 (hammer, axe, pistol, screwdriver: 1,200 of 1,200); every drainable has one use left with chance about 0.9 (lighter, battery, candle: mean left 0.05
  to 0.07; 268 to 282 of 300 in the lowest tenth); foods are rotten with chance 0.95 to 0.98 (apple, bread, steak) and their food values are cut (hunger value mean 0.72, 0.70 and 0.91 of the normal for apple, bread, steak); of a cookable
  food (steak) 0.33 are cooked and 0.39 burnt; clothing is damaged (jacket 0.69, shirt 0.57 below maximum condition) and wet (mean wetness 11.0 and 12.5).
- **LT14 Lists flagged as worn (measured).** Weapons and tools are damaged in 300 of 300 (hammer, axe, pistol, screwdriver; condition 1 in 0.42 to 0.49, mean 2.4 to 3.0 of the maximum), drainables are used (mean left 0.12 to 0.14, all
  below full), foods are rotten with chance 0.78 to 0.79, clothing is damaged with chance 0.22 to 0.25.
- **LT15 Lists flagged as rotten (measured).** Foods are rotten with chance 0.70 to 0.76 in addition to LT10 (at 3 hours: apple 0.75, bread 0.70, steak 0.76); other items are as in the plain list.
- **LT16 Lists flagged as cooked or may-burn (measured).** A cookable food from a cooked list is cooked in 300 of 300 (steak). From a may-burn list it is burnt with chance 0.26 and cooked otherwise (0.74): as expected for one in four.
- **LT17 Lists flagged as only-one (measured).** One item per fill (300 fills, 300 items): the fill ends at the first spawn (L4).
- **LT18 Firearms from a list (measured, 300 pistols per list).** In a plain list 0.09 to 0.11 of the pistols hold rounds (mean 0.6 to 0.9 rounds in the chamber and magazine together), and each pistol brings spare ammunition: a spare magazine
  with chance 0.31 to 0.35, a stack of loose rounds with 0.43 to 0.53 and a box with 0.45 to 0.53 (counts per 300: 94, 130, 149; second list kind 97, 152, 158; third 86, 179, 143). A list flagged "no ammunition" gives no rounds, no spares and no boxes
  (0 of 300 each) and nothing else changes. A list flagged "gun storage" gives a loaded pistol in 300 of 300 (15 rounds, a full magazine), about 1.28 spare magazines per pistol (385 of 300) and 0.29 boxes, and no loose rounds. A trash list gives none. (This
  is L16 measured; the loot of a shop's gun shelves therefore carries its ammunition.)
- **LT19 Shop lists (measured, 300 fills).** A list flagged as a shop spawns every item pristine: condition at maximum for hammer and axe (600 of 600) and shirt and jacket, drainables at 0.994 to 1.0, no extra damage; food ages as LT10.
  What a shop flag does to bags and wetness of laundry is not measured.

## Part 3. Loot respawn (measured on the stock dedicated server with a script clock; run `loot_r1`, probe `lr1_respawn`, checker `tests/oracle/loot/check_respawn.py`)

Set-up: 328 containers (325 on level 0, all in `TownZone` squares) around the bot, six states by group (54 or 55 containers each: emptied and looted; emptied and not looted; items kept and looted; emptied, looted and not explored; filled to 6 items
and looted; untouched), world age set by script (ordinary clock jumps), 30 server updates after each jump, options set live. Zombies off (`Zombies` 6 as the sim runner sets), a bot standing in the area, nothing else changing.

- **LT20 Trigger (measured; corrects PS7.1 of server-persistence.md).** With `HoursForLootRespawn` H above 0 the server walks every loaded chunk when the whole number of H-hour periods of the world age goes up (floor(age in hours / H)), and also on
  the first update after the option is switched on while the age is at least H, and again for every chunk when it is loaded. It is not at the hour 7 + k x H of the day clock: the "7" is an offset in the stored value only. Measured with H = 24: nothing at
  ages 100 to 119.5 hours after the first pass at 100 (the period count 4 stays), a pass at 120.2 (count 5), one pass for a jump of 48 hours at 168.5 (counts 6 and 7 together), one at 192.5 and one at 216.5; with H = 7 a pass at 231.5 (count 33). A world
  age below H never respawns. The world age 0 is 07:00 of the first day, so for H = 24 the pass is at 07:00 each day. Only the server (or solo host) runs it; a client never does (source only).
- **LT21 Which containers (measured; zone, construction and safehouse tests source only).** A container is refilled when all of: its explored flag is set; its looted flag is set; it holds fewer items than `MaxItemsForLootRespawn` (default 5; strictly fewer);
  it is not a dead body, a player-built object or a compost bin; the square at ground level of its column lies in a zone of type `TownZone`, `TownZones` or `TrailerPark` (all 325 containers were in `TownZone`; other zone types were not placed: registering a
  zone over an existing one did not change what the square reported); the zone has no construction flag while `ConstructionPreventsLootRespawn` (default true) is on (no zone had one; switching it off changed nothing, 38 of 54 refills each way); the zone was not seen
  within `SeenHoursPreventLootRespawn` hours when that option is above 0; and the square is not in a safehouse while the server option `SafehousePreventsLootRespawn` (default true) is on. Measured per group over eight passes (counts of containers refilled out of the group):
  emptied and looted 42 of 54, 42 of 54, 40, 39, 40, 38 (the others rolled no item); emptied and not looted 0 of 55 in every pass; emptied, looted and not explored 0 of 55 in every pass; filled to 6 and looted 0 of 55 with the maximum at 5, and 42 of 55
  with the maximum at 20 (mean added 5.1); untouched 0 of 54 in every pass; items kept and looted: 30, 16, 8, 3 and 2 of 55 as their counts grew past 5, and 42 of 55 with the maximum at 20. With `SeenHoursPreventLootRespawn` = 1000 and the bot standing in the town, 0 of 328 were refilled in the pass
  (all zones around the bot were seen within 1,000 hours).
- **LT22 The refill adds to what is there (measured).** The fill of LT1 runs on the container again; items already in it stay (no pass removed an item in 1,300 container passes); the added items follow L1 to L20. If the number of items changed, the looted flag is cleared (measured:
  every container that grew had its flag cleared, 42 of 42, 30 of 30, 16 of 16, and none of the containers that rolled nothing changed it); a container that rolled nothing keeps its looted flag, so it is tried again at the next pass. The new items get age 0 (source only; compare LT10).
- **LT23 The amount (measured).** For emptied and looted containers the added item count had mean 4.17, 3.90, 3.62, 3.92, 4.53, 4.50 over the passes (n = 38 to 42 grown containers each, containers that rolled nothing not counted). Containers whose table is a set of named lists
  gave far less on refill than on the first fill because the room keeps counting its lists (L6 3): counters 0.56 items per refill against 3.80 at the first fill (54 and 70 containers), kitchen cabinets and shelves of the same rooms (shelves 4.23 against 3.66, wardrobes 5.56 against 5.09, dressers 4.93 against
  4.26, bins 4.75 against 4.63) came back with about their first-fill amount. So the room list counters are not cleared by a respawn pass: a room whose lists are used up stays empty for a long time (L6 3).
- **LT24 Room counters are not saved (source only).** The per-room counters of used lists exist in memory only; a world loaded again starts with every counter at 0.
- **LT25 Buildings (source only).** A pass over a chunk also stamps each building touched with the pass hour and, when the building's own stamp is older than the chunk's, resets the number of building keys already spawned in it to 0 (so keys can spawn again after a respawn). The stamp is saved per
  building, the pass hour per chunk (LT37).
- **LT26 Network (source only).** On a server, the added items of a refilled container are sent to the clients near it as an add-item packet; an open container shows them at once.
- **LT27 Zombies are a separate rule (measured elsewhere).** Zombie respawn is the population manager's ([zombie-population](zombie-population.md) P15 to P20). Loot respawn and zombie respawn have separate options and triggers.

## Part 4. What the rest of the world adds

- **LT30 Zombie pockets and worn items (source only for the order; the loot rolls are L15).** When a zombie dies (or a body is made from a zombie), its inventory is rebuilt: everything it wears, everything attached to it (weapons on the body), and its
  "spawn at death" items (the key of a story vehicle, a press card, a note) are put into the body's container; with `RemoveZombieLoot` on, attached weapons whose loot modifier is 0 are never made. The table loot of L15 is rolled at the first open
  (LT4). A zombie that is a reanimated player or was fake dead gets no rebuild.
- **LT31 Weapons attached to zombies (measured in part; the chance read at first use).** When a zombie is dressed by the population manager and its visuals are made, with probability `ZombieLore.ChanceOfAttachedWeapon` percent (default 6) one
  attached-weapon definition from the shipped Lua table (`AttachedWeaponDefinitions`: a chance weight, a body location, the weapons it may use, blood and holes, a day limit "days survived") is chosen by weight among the definitions whose day limit has passed
  (world age days, a float) and whose outfit list, if any, contains the zombie's outfit; a custom outfit entry replaces the global roll with its own percent. The weapon gets a random condition from max(2, max - 5) to its maximum, a random number of
  rounds if a firearm, and blood on its body parts. Measured: with the option set to 100 after the world was made, 5 of 123 stock-population zombies carried an attached weapon (4.1 percent, consistent with the default 6 percent; the chance is read once and kept, so a
  later change did not apply); kinds seen at day 0: knives in the leg and the back, a cleaver in the back, a screwdriver, a scissors, a tin opener, a hand axe (locations "Knife Right Leg", "Knife Left Leg", "Knife in Back", "MeatCleaver in Back"). Zombies made by script
  (`addZombiesInOutfit`) got none in 1,250 (500 at day 0, 300 at day 40, 300 at day 100, 150 with the option at 50): script-made zombies skip this step.
- **LT32 Generators and workstations in rooms first seen (source only; the entry points are measured to exist).** When a room is first spotted (the room's "done" flag; a player entering or seeing it), and the room is a shed, a garage, a
  garage storage, a storage unit or a farm storage, a generator is placed on a random free square of the room with probability 1 in n, with n = 4 for shed, garage storage and farm storage and 7 for garage and storage unit, changed by `GeneratorSpawning` (1 none: no generator
  and no workstation; 2: n + 20; 3: n + 3; 4: n + 2 (the shipped default); 5: n; 6: n - 2; 7: n - 3). In a building the map marks rural, a random workstation is placed in the room with the same chance, independently. The generator is one of three models (equal); in a rural building one of four (the fourth, an
  old generator, is added). The loot multiplier of the generator items follows `GeneratorSpawning` (loot-decay L9). Not run: the rate was not measured because rooms are spotted once and the loaded area holds too few of these rooms; the room-spotted entry points `getCell():roomSpotted(room)` and `ProcessSpottedRooms()` are Lua-visible and can drive a test (task in agent-queue).
- **LT33 New chunks get corpses and blood outdoors (source only).** Only for a chunk generated now (not read from a save), on the server or solo, with zombies enabled: with probability 1/p, p = min(20, 5 + `TimeSinceApo`), a corpse is made, and independently with probability
  1/(2p) blood patches. Both are gated by the chunk's zombie intensity z = intensity x 0.1 (the map's per-chunk number): for z below 1 the chance is z, else a number is drawn from 0 to floor(z) - 1 and the corpse is made when it is above 0 (one corpse whatever the number); a corpse is a body on a 2x2 clear square
  (x and y offsets 0 to 9 tried up to 100 times, inside the chunk) with 14 blood splats within 1.5 squares (1 in 10: 50, 1 in 40: 100), a skeleton with chance 1/(15 - `TimeSinceApo`), otherwise 1 in 3 with 1 to 3 zombies eating it or 1 in 10 a fake-dead corpse (of which 1 in 5 crawling); rats near a corpse with the chance
  below 1/400 x rat index (halved in poor squares and trailer parks, doubled in rich, halved underground). Blood: n patches (z below 1: chance z for one; else 0 to floor(z) - 1; plus 10 with probability 1/40) of 5 splats (1 in 10: 10, 1 in 40: 20) on a free square, type 8 to 19.
  The rat index is `MaximumRatIndex` x days / `DaysUntilMaximumRatIndex` (days at least 1, at most the limit; at least 1 when the maximum is above 0).
- **LT34 Ground items (source only).** The map files carry no loot; no table puts an item on the floor. Every item lying on the floor of a fresh world comes from a story (loot-stories.md), from LT32, from a corpse or a vehicle, or from a player. Ground items put by stories
  are exempt from the sandbox cleanup of world items.

## Part 5. Vehicles

- **LT35 Vehicle loot (measured in part: loot-decay L20; source for the choice).** A vehicle gets the contents of its containers (glove box, seats, trunk) when it enters the world: for every container part not yet explored, clear, roll, mark explored. The table is found by the vehicle's script name
  (with the skin number first: a skin-specific table uses its Normal set only), and a Normal set (the heavy, luxury, sports and standard variants) or one of the Specific sets is chosen: the Specific set with probability (specialLootChance + 1) percent when the script gives a value (default 8, so 9 percent; stock scripts set 40, 80 or 100 on 14 of them),
  else Normal; a story that names a loot id (a fisherman's, hunter's, survivalist's, evacuee's, rancher's, rich man's, construction worker's or carpenter's vehicle) uses the Specific set with that id and skips the roll. Measured earlier (L20): car Specific share 0.10 to 0.14 (9 percent, expected 0.09: the shares of L20 fit), pickup 0.43 (script value 40: expected 0.41).
  The rest of L20 (counts per part) stands.
- **LT36 Vehicles in the world (source only; the parts the oracle cannot make are marked).** Vehicles are made once for a brand-new chunk, never for a chunk loaded from the save, only when `CarSpawnRate` is not 1 and `EnableVehicles` is on. The vehicle zones of the map (types `Vehicle` and `ParkingStall`; names such as parkingstall, junkyard,
  trailerpark, farm and many brand names) are looked up in the vehicle zone table of the shipped Lua (`shared/VehicleZoneDefinition.lua`, data): per stall (3 wide, 5 long; or 5 by 3 when the zone is 4 to 6 wide and at most 3 or at least 6 high, or when the zone's direction property says east or west) the row's spawn rate (default 16) gives the chance (r + 1)/100 where r is the spawn rate after
  `CarSpawnRate`: 2: ceil(r/10), 3 (default): ceil(r/1.5), 4: r, 5: 2r (the decompiled text of this case was wrong; the doubling is read from the compiled code); a row that forces spawning is 100. A burnt row has its own chance; a special-service row is replaced by a plain row 80 percent of the time; any other row turns into a random service row 5 percent of the time. Traffic jams (zone names with "TrafficJam", only when the option `TrafficJam` is on) spawn
  a car per 3 by 6 cell with probability 81 percent; polyline vehicle zones put a car every 5 squares with no roll. Alarm probability by `CarAlarm` (2: 3, 3: 8 (shipped default), 4: 15, 5: 25, 6: 50 percent; never on burnt or smashed ones); rust by the row's quality; the doors are locked by `LockedCar` (1 never, 2: 15, 3: 30, 4: 50 (default), 5: 65, 6: 80 percent, one more percent than the number); gas and battery
  by `ChanceHasGas`, `InitialGas`, the world age and `TimeSinceApo`; `VehicleEasyUse` unlocks all, fills tank and battery and puts the key in the glove box. A "well kept" car (good battery, locked per option, three quarters full tank) appears with probability by `RecentlySurvivorVehicles` (1: 0, 2: 10 (default), 3: 30, 4: 50 percent) the first time.
- **LT36a Keys (source only).** When a vehicle enters the world (not one that has moved, been started or is burnt; not the scripts that never spawn a key), with probability `chanceToSpawnKey` of its zone row (default 70; junkyards and traffic jams 20) a key is made: with probability `KeyLootNew` x 25 percent (10 percent at the shipped 0.4) in the ignition if a door is unlocked, then the same probability in the glove box,
  else in a container (counter, desk, shelves, wardrobe, dresser, locker and similar kinds) not yet explored within 10 squares, or on a zombie standing within 10 squares that may carry keys (not an inmate, stripper, naked or bathrobe one), or on the ground; crashed and smashed vehicles use only the zombie or the ground. The key carries the vehicle's key id.
- **LT37 What is saved (source only).** Container: items, explored, looted (save.items.container.001). Chunk file: the pass hour of loot respawn, the list of rooms whose indoor zombies were made, corpses, objects, items (save.chunks.container.001). Building (map meta file): alarmed, key id, seen (a story was offered), visited, the respawn stamp, the alarm decay; the list of one-per-world survivor
  stories already used. Zone (map zone file): the zone's "seen" count (`hourLastSeen`) and construction flag. Vehicles database: every vehicle made, and which chunks were already offered vehicles. Mod data `UniqueVehiclesSpawned` (profession vehicles). Not saved: room list counters (LT24), a zone story or road story that was chosen but not yet generated, the per-session chance totals of the story pick.
- **LT38 Differences from our implementation (as of 2026-11-15).** The crates hold the rolls L1 to L13 and L18 (`pz-items` `loot_fill`, read from the install's tables by `pz-lua-classes` `support/loot`), the first fill of a map object's first container when the Lua first lists its square (not at chunk load, D491), the first-open fill by `ItemPicker.fillContainer`, the explored flag, `OnFillContainer` and the item state of LT10 to LT19 (`loot_fill/state`: worn tools, part-used drainables, rotten, cooked and burnt foods, torn and wet clothing, the rounds of a firearm and its spares) with fitted shares (D520 to D523). They hold no respawn, no corpse outfit lists or pocket loot (D496), no story, no vehicle zones, no world-fill and no key or media logic (D497). Harness of ours: `crates/apps/client/tests/loot_fill.rs` with `tests/oracle/loot/check_ours.py`, `check_state_ours.py` and `check_state_survey.py`.

## Ranges and edge cases

Respawn: H = 1 passes every hour; H above the world age never passes; the option can be switched on or off live; a container with count equal to the maximum is not refilled; a container that rolled nothing keeps the looted flag. A chunk saved with a pass hour in the future (the option was lowered) is pulled back to the present
pass hour. First fill: a container with the explored flag set by script is never filled; setting the flag false makes the next load or open fill it again. Item state: a drainable with one use has 1 use whatever the flag; a food never rotten by the table (canned) keeps age = world age and no flag.

## Randomness

Every amount and every share above is a distribution; checks accept a measured value within 5 sigma of the stated share (n = 300 fills per list; shares of 0.4 have sigma 0.03). Respawn counts per pass: 38 to 42 of 54 grow for the emptied and looted group (sigma 3.3); the pass is not random (it happens or not).

## Quirks

- Q123: the first fill looks at the first container of an object only; the second half of a fridge-freezer waits for the first open (LT2).
- Q124: the room list counters are never reset by a respawn, so counters and shelves that use named lists refill far less than they were first filled (LT23).
- Q125: a food made by a fill has the age of the world (LT10): in a game older than the rotten age of a food, every spawn of that food is already rotten.
- Q126: the attached-weapon chance is read once at first use and kept (LT31).

## Lua-visible API

`ItemPicker.fillContainer(container, player)`, `ItemPicker.updateOverlaySprite(object)`, `ItemPicker.getLootModifier(name)`, `ItemPicker.getSquareRegion(square)`, `ItemPicker.squareHasZone(square, zone)`, `ItemPicker.Parse()` (re-reads the tables), `ItemContainer:isExplored()`, `:setExplored(bool)`,
`:isHasBeenLooted()`, `:setHasBeenLooted(bool)`, `:requestServerItemsForContainer()`, `:getItems()`, `:getType()`, `:getSourceGrid()`, `:setSourceGrid(square)`, `:removeAllItems()`; `getSandboxOptions():getOptionByName(name):getValue()/setValue(v)`, `:getCurrentLootedChance(square)`, `:getCurrentDiminishedLootPercentage(square)`;
`getCell():roomSpotted(room)`, `getCell():ProcessSpottedRooms()`; `IsoGridSquare:spawnRandomGenerator()` is not Lua-visible under that name; `IsoRoom:spawnRandomWorkstation()`, `IsoRoom:isRural()`; `BuildingDef:getKeySpawned()`, `:setKeySpawned(n)`, `:isAllExplored()`, `:setAllExplored(bool)`, `:isHasBeenVisited()`, `:isRural()`;
`IsoZombie:getAttachedItems()`, `IsoGameCharacter:setAttachedItem(location, item)`; events `OnFillContainer`, `OnSeeNewRoom(room)`, `OnZombieDead(zombie)`; `ItemSpawner`, `ItemPickerJava` and `ItemPickerJava$KeyNamer` are exposed as class names with no callable methods.

## Harness

Probes in `tests/oracle/loot/probes/` (run with `tests/oracle/loot/run.sh RUN PORT probes... [-- sim.py options]`, behind the resource guard): `lr1_respawn.lua` and `lr2_zones.lua` (respawn; `lr2` showed that a registered zone does not override the square's zone), `lt5_state.lua` (item state), `zw1_attached.lua`
and `zw2_real_attached.lua` (attached weapons: script-made and stock-population zombies), `bc1_census.lua` (buildings after first load). Checkers `check_respawn.py`, `check_state.py`. Runs (under `.local/golden/sim/`, not committed): `loot_r1` (`20261112T002624Z-5d933f`), `loot_r2` (`20261112T002752Z-acea12`, `lt5` at the wrong world age: discarded for foods),
`loot_r3` (lt5 and zw1), `loot_r5` (zw2). Case lists for the implementer: statistical windows in the numbers above; harness definition not yet wired.

## Answered and open

Answered: when a container is filled (LT1 to LT5), the flags (LT6), the state of spawned items by list flag (LT10 to LT19), the respawn trigger, selection and amount (LT20 to LT23, LT25, LT26), zombie attached weapons (LT31), room-spotted generators (LT32, source), world fill (LT33, source),
vehicle loot and zone spawn (LT35, LT36, source), what is saved (LT37).
Open (spec/QUESTIONS.md): sim.loot.respawn.002 (zones other than `TownZone`, construction flag, safehouse test), sim.loot.rooms.001 (rate of generators in rooms first seen), sim.loot.state.002 (item state of shop-flagged bags and laundry, firearm rounds mix), sim.loot.world.002 (corpse and blood fill rates per new chunk),
sim.loot.vehicle.002 (parking zone chance by `CarSpawnRate`, key placement rates).
