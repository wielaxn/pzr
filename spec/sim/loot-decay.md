# Loot spawning, item ageing and decay in the running world

Ledger ids: sim.loot.container.001, sim.loot.lists.001, sim.loot.options.001, sim.loot.corpse.001, sim.loot.load.001, sim.items.decay.world.001,
sim.items.decay.fridge.001, sim.items.decay.cooking.001, sim.items.decay.rotremoval.001, sim.items.decay.generator.001, sim.items.decay.wet.001
Tier: statistical (every loot rule: the original rolls through generators that no script can pin), exact (the ageing rules and the option factors)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/loot-decay.md". Cases are run as in [oracle-capabilities](oracle-capabilities.md) and
[scenario-format](scenario-format.md), except that loot needs a room around the container, so a dedicated probe script runs them (see Harness).
Companions: [items-containers](items-containers.md) (what an item is made of: weight, food states, fridges and ageing by `updateAge`; this spec adds
what the running world does with them), [calendar-climate](calendar-climate.md) (the clock).

Written by a spec writer on Track C: the oracle was run first (stock dedicated server, one protocol bot, silent, scratch cache, one slot behind the resource
guard) and the decompiled source (class E) was read afterwards, only to find the form of the rules the oracle had already shown (an empty container that
refused to refill; a list that was always chosen). Every rule below marked "measured" was reproduced by the oracle through the model in
`tests/oracle/sim/model_loot.py`; a rule marked "source only" was read and not measured. The distribution tables are game data (class A); the spec states how
the engine uses them, never their contents.

## Behaviour

A container in a building gets its items when its chunk first loads. The game looks at the room kind the container stands in and at the container's kind, finds
a distribution (a list of items with chances, or a set of named lists to choose from), and rolls it: some number of rolls, and in each roll every item of the
list gets its own chance to appear. The chance is the item's number from the table, scaled by the sandbox loot options of the item's kind of loot, the age of the
world, and a few other terms. Rooms keep a count of how often each named list has been used, so a room does not hold the same list twice unless the table allows.
A corpse gets its pockets filled the same way from the list of its outfit and a generic list of its sex. Food in world containers then ages with the clock:
normally at the clock's speed, slowed in a powered fridge, stopped in a powered freezer.

## Inputs

- The distribution tables loaded at start (room kinds with their container lists, the named lists, the lists for outfits). 423 room kinds, 1,940 container
  lists, 1,420 named lists and 3,345 distinct item names in the pinned build (counted from the shipped tables); 63 of the names are not items of this build or
  are empty-container variants of an item (see L5).
- The room kind of the container's square (none when the square is in no room), the square's tiles, the zones on it, the rooms of its building.
- The container kind (the same string the tile data gives: `counter`, `fridge`, `wardrobe`, `inventorymale`, ...) and its capacity.
- Sandbox options (names as in `spec/data/sandbox-options.tsv`): the 21 loot-kind multipliers (`FoodLootNew`, `OtherLootNew`, ..., `SkillBookLoot`,
  `RecipeResourceLoot`), `RollsMultiplier`, `LootItemRemovalList`, `ZombiePopLootEffect`, `MaximumDiminishedLoot`, `DaysUntilMaximumDiminishedLoot`,
  `RuralLooted`, `Zombies`, `ZombieConfig.PopulationMultiplier`, `FoodRotSpeed`, `FridgeFactor`, `ElecShutModifier`, `DaysForRottenFoodRemoval`,
  `GeneratorFuelConsumption`.
- The world clock.

## Part 1. Loot

### Rules

**Which list is rolled for a container (measured, 294 room and container pairs):**

- **L1 Resolution.** Let the room kind be `R` and the container kind `C`. If the square is in no room, or `R` has no table of its own, only the generic table
  (the room kind called "all") is used. If `R` has a table, the container's list is `R`'s list for `C`; if there is none and `C` is not on the never-generic
  list (L2) the list `R` calls "other"; if there is still none, the list `R` calls "all". If one of these three was found, `R`'s table is used for the rolls
  below; if none was found the generic table is used (so a fridge in a room that lists no fridge and no "other" gets the generic table's fridge list, if any).
- **L2 Never-generic container kinds.** These kinds never fall back to a room's "other" list: barbecue, barbecuepropane, bin, brazier, campfire, cashregister,
  clothingdryer, clothingdryerbasic, clothingrack, clothingwasher, coffeemaker, coffin, composter, dishwasher, doghouse, dumpster, fireplace, freezer, fridge,
  icecream, logs, Mannequin, medicine, microwave, newspaper_dispatch, newspaper_herald, newspaper_knews, newspaper_times, plankstash, postbox, shelter,
  stonefurnace, stove, SurvivorCrate, tent, toaster, trough, vending_gt, vending_pop, vending_snack, woodstove. Measured: fridge and bin in rooms that have an
  "other" list (they got the generic or nothing; the model with this set agrees in all 294 pairs); the other names are source only.
- **L3 What is rolled.** In the chosen table, first the table's "all" container list (if it has one), then the container's own list (or "other", L1/L2). Each
  is rolled separately and their results add. A list may itself name a "junk" list, rolled first (L4).
- **L4 A plain list** has a number of rolls `n`, an item list (name and chance, duplicates allowed and each entry rolled on its own), an optional junk list
  (same shape) and flags. Rolls: `n` times the `RollsMultiplier`, cut to a whole number, at least 1 (measured: multipliers 0.5, 1.5, 2: `int(n * m)`, floor 1).
  Each roll goes through the item entries in order; each entry spawns at most once per roll. If a flag says "only one", the whole call ends at the first
  spawn. If an item does not fit the container's remaining capacity (the weight so far, rounded as in items-containers R1, plus the item's weight above the
  capacity; an exact fit is accepted) the **call ends at once**: no later entry of the list and no later roll of that call is tried. A fill is several calls in order (the
  junk list of the container's list, the container's list; the room's "all" list is a call of its own, see L3), and a misfit ends only its own call: the next call still runs
  and can add smaller items. A container's capacity is a whole number (a stand-in set to 1.5 holds 1). Measured with certain entries (chance far above 10,000) in six orders,
  one and two rolls, capacities 0.5 to 20: 54 of 54 fills agree, and with a junk list whose first item does not fit, 10 of 10 (`check_items_wave.py` capacity, capcalls).
- **L5 Chance of one entry** (measured). `c` is the entry's number from the table. `v = (c * 100 * kind multiplier + density term) * age factor`, computed in
  32-bit floats in that order, where the kind multiplier is L9, the density term L12 and the age factor L13. The entry spawns when a whole number drawn
  uniformly from 0 to 9,999 is below `v`: its probability is `ceil(v) / 10000`, capped at 1. So `c = 0.1` at the default 0.6 (v = 6) spawns
  with 6 in 10,000, but `c = 0.01` (v = 0.6) spawns with 1 in 10,000 and `v = 12.6` with 13: a fraction in `v` rounds up to the next whole number, so every positive `v` below 1 spawns with 1 in 10,000 (quirk Q121). Measured: the model with this rounding agrees in 289 of 291 pairs of the first run, rounding down 172, rounding to nearest 203. Junk entries use `c * 1.4` and kind multiplier 1 (when it is above 0).
  Items with the "more when no zombies" property use `c * 2` when `Zombies` is 6 or `ZombieConfig.PopulationMultiplier` is 0 (measured both ways: the oracle's
  zombie-free world doubles them, a multiplier of 1 does not; 34 table items carry the property). Entries whose item does not exist are dropped when the
  tables load; an entry named with the suffix `Empty` spawns the item without the suffix when that item holds fluid (an empty bottle), and is dropped otherwise.
- **L6 Named lists (procedural).** A container list may instead be a set of named lists, each with `min`, `max`, a weight and optional conditions (tiles,
  rooms, zones). One named list is chosen per container and then rolled as a plain list (L4, its junk first). The room keeps a counter per named list
  (measured by reading the counters and by refilling one container 30 times in a row, 12 series in 4 room kinds):
  1. A list with no condition is a candidate while the room's count of it is below its `max`. If the container is in a room, a list with `min` 1 and a count
     of 0 is "due": when any list is due, the candidates are only the due lists (weights as given).
  2. A list with a **tile** condition is chosen outright when the container's own square holds one of the tiles (a tile on the next square does nothing), a list with a
     **room** condition when the container's building holds a room of one of the names, a list with a **zone** condition when the square lies in a zone whose type or whose name is
     one of the names, and a list with an **item** condition (four lists in the tables, minimum 98) when a tile of one of the names lies on another square of the container's room.
     The last matching list in the table's order wins, and when one matches no other list is a candidate; a forced list also beats a due list. Lists that have a condition are
     never candidates otherwise. The list's `max` does not gate a tile or room condition (forced with `max` 0), gates a zone condition inside a room (with `max` 0 the zone
     does not force; with `max` 2 it forces the first two fills and then the list falls back to the normal draw) and does not gate it for a container in no room (always
     forced). Measured with synthetic tables put into the running game (the tables are Lua data the game re-reads, see Harness): tile 600 of 600 each way, second tile name,
     two tiles on one square (the later list wins) 600 of 600, zone by type and by name 600 of 600, room 600 of 600, items 600 of 600, absent conditions 600 of 600 normal,
     `max` 0 cases 400 of 400 (19 series, `check_items_wave.py` conditions, cond2). Tile conditions were not placed on neighbouring rooms' squares, and zones used one square.
  3. The chosen list's count goes up by one. With every list used `max` times the container gets nothing: in 3 of 3 series a kitchen counter whose table has
     eight capped lists used one list per fill for eight consecutive fills (some of those fills gave no item) and gave nothing in the next 22 (the counter
     map was read after each fill).
  4. With no room around the container there are no counters: every list is always a candidate and nothing is due.
- **L7 Choosing among candidates (measured, quirk Q120).** The candidates are scanned in the order of a default hash map keyed by list name (bucket order of the
  string hash, ties in insertion order; this is the standard behaviour of that map and is reproduced by `java_map_order` in the model; with 16 buckets until twelve names, then more). A whole number is drawn
  from 0 to (total weight - 1) and the first candidate whose running weight sum reaches it is taken. So the first candidate in scan order has the chance
  (weight + 1) / total, the last (weight - 1) / total and all others weight / total. With two candidates of weight 1 the first is taken every time (a fridge in
  a room that lists two bottle and snack lists gave 100 percent of the first, 1,000 of 1,000). A candidate set of one forced list takes it always. Settled with synthetic tables of 3, 4, 5, 6 and 8 candidate lists of unequal weights (names chosen so that the scan order differs from the table order in every position, 6,000 fills each): all 26 item probabilities agree within 3 sigma with hash order, and insertion order fails at 40 sigma (`check_items_wave.py` hash; weight 0 counts as 1, so the last list of weight 1 is never chosen).
- **L8 Weight of a named list** is its given weight; a weight of 0 or less counts as 1.

**Options (measured, 7 containers x 18 variants = 126 pairs, 3,000 fills each, all agree):**

- **L9 Kind multiplier.** The multiplier in L5 is the sandbox option of the item's loot kind. The kind of an item comes from its properties; the engine takes
  the first that applies: generator (by name or tag; the multiplier then comes from `GeneratorSpawning`: 1 none, then InsaneLootFactor, ExtremeLootFactor,
  RareLootFactor, NormalLootFactor, CommonLootFactor, AbundantLootFactor for 2 to 7), memento, medical, mechanics, material, farming, tool, cookware,
  survival gear (each by a flag in the item script), then food (food items and display category "Food"; canned when the script says canned or the food never
  spoils, otherwise fresh), ammo (display category, ammo-case tag or an item with an ammunition type), melee weapon, ranged weapon (weapon parts, ranged
  weapons, firearm tag), key (keys and key rings), container (has capacity or is a bag), skill book, recipe resource, literature, clothing, media (has a
  recorded media category), other. The mapping was measured for all 3,345 table items by giving each of the 21 options its own value (counts: Clothing 644,
  Other 397, CannedFood 279, Food 260, Memento 237, Literature 205, Weapon 191, Material 171, Container 136, Farming 131, SkillBook 121, Tool 99,
  RecipeResource 95, Cookware 78, RangedWeapon 67, SurvivalGears 67, Mechanics 54, Ammo 49, Medical 47, Key 10, Media 3, 4 items with the generator
  multiplier); the property order is source only. Defaults: 0.8 for Other and Food, 1.2 ranged weapons, 0.4 keys, 0.6 the rest. Changing a multiplier at run
  time takes effect after the loot settings are re-read (the shipped sandbox code does that on load; a script must call the re-read).
- **L10 Rolls multiplier** is L4. **L11 Removal list.** `LootItemRemovalList` is a comma-separated list; an item whose multiplier is looked up is removed (chance 0)
  when its name as written in the table, or with its module prefix removed, equals an entry exactly. Measured: with the list `Base.Socks_Ankle_White,Pillow,Base.Newspaper`
  the bare name `Pillow` was removed and `Base.`-prefixed entries removed nothing; a list separated by semicolons removed nothing; an entry with spaces
  around it (` Base.Pillow `) removed nothing and a bare entry after a comma (`Newspaper`) removed the item. (Quirk Q122: because the tables name items without
  the module prefix, a prefixed entry never matches.)
- **L12 Zombie density term.** With `ZombiePopLootEffect` `e` above 0 the term added inside L5 is `e * min(d, 8)` for items without the "ignore zombie
  density" property, where `d` is the zombie loot intensity of the map chunk (junk entries get none). Measured: `e` = 10 gave a term of 80 in every one of 7
  pairs (the chunk's intensity was at the cap of 8 or above); the intensity itself and the cap of 8 are source only; with `e` = 0 (default) the term is 0.
- **L13 Loot dwindles with the age of the world.** `pct = MaximumDiminishedLoot * days / DaysUntilMaximumDiminishedLoot` in whole numbers, `days` the whole days
  of world age (at least 1, at most `DaysUntilMaximumDiminishedLoot`); the age factor of L5 is `1 - pct / 100`. Measured: 1,000 days at the defaults (20, 3650)
  gives pct 5 (factor 0.95 fits better than 1.0 or 0.9 in both runs: total chi-square 1,119 against 1,351 and 1,372); 3650 days with maximum 100 gives pct 100 and no loot at all; 1,000 days with maximum 100 and 2,000 days gives pct 50 (best fit, ratio 0.5 against
  0.75 and 0.25). The option `RuralLooted` (default 0.5, 0 to 2) **has no effect on this rule or on anything a script can read**
  (measured 2026-11-06, runs `r3_lt`, `r3_lt4`, `r5_misc2`): fills of a stand-in container on squares of all nine regions of the map and on squares outside every named region (region name "General"),
  with `RuralLooted` 0, 0.5, 1, 1.5 and 2 and a world age of 0.5, 100, 500 and 1,000 days (maximum 100 percent over 1,000 days): the chance of the test item equals the age factor alone in 220 of
  220 series, and in 56 further zone classes (town, forest, navigation, ranch, water, foraging and others; 1,500 fills each, three option values) in 56 of 56. The game's own readings
  `getCurrentLootedChance` and `getCurrentDiminishedLootPercentage`, which also take a square, give the same number for every one of 49 zone classes at every `RuralLooted` value (looted chance
  `max(1, floor(MaximumLooted x days / DaysUntilMaximumLooted))` capped at `MaximumLooted`: 1, 2, 8, 12, 16, 24, 25 at 0, 10, 30, 45, 60, 89 and 90 days for 25 and 90; diminished loot
  `floor(MaximumDiminishedLoot x days / DaysUntilMaximumDiminishedLoot)`). So the option is used by something outside the fill by a script and outside these readings (the fill at chunk load is the
  candidate: not reachable, see the open questions); an engine can leave it unused.

**Corpses (measured, 133 outfit and sex samples of 600 fills, all agree):**

- **L15** A corpse's pockets are rolled twice: the generic table's list named for the outfit ("Outfit_" and the outfit name) with the usual rules, then, unless
  that list switches it off with `defaultInventoryLoot` false, the generic table's list for the corpse's sex (`inventorymale` or `inventoryfemale`).
  Both are rolled with no room (no counters). A corpse made from a zombie dressed in a name the game could not resolve (reads back as no outfit) gets only the
  sex list (19 samples). Bags a corpse wears: see L18. The zombie's own pockets are a different container ("none" kind): filled like any container of an unlisted kind.

**Other facts (measured):**

- **L18 Bags found in a container get their own contents (measured).** A bag item that a fill spawns (any item that has a container of its own) is filled at once from the list of its
  own item type in the tables' top level (264 such lists, 135 of them for bags: `Bag_Schoolbag`, `Bag_ALICEpack`, `Bag_AmmoBox`, ...), junk list first, and **the list is rolled
  twice** (two independent calls, each with `RollsMultiplier` applied; the second call's items add to the first's). The chance arithmetic is L5 (kind multiplier 0.6 or 0.8, "no
  zombies" doubling for items that carry it); the zombie options (`Zombies` 3 and population multiplier 1) do not change the doubling. Per bag the item count has the variance of two
  calls (a box of ammunition with a table value of 4 rolls: 0 to 8 items, mean 3.65, variance 2.6, where one call would give at most 4). Measured with all 135 bag kinds that have a list (150 bags each, default options: 626 item totals) and 8 kinds at the default and with `RollsMultiplier` 0.5, 2 and 3 (190 item totals):
  all 816 agree within 5 sigma (bags whose expected contents reach 40 percent of their script capacity, 1 to 4 for the small cases, are left out because a full bag stops filling, L4; the
  small instrument and firearm cases hold their one certain item once, not twice). Checker `check_items_wave.py` bags. The bag's contents are an item's own container, so the room test of items-containers R1 applies inside the bag.
- **L20 Vehicles (measured in part, 2026-11-06, runs `r4_vl1`, `r5_vl2`).** A vehicle made by a script (`addVehicleDebug`) already carries loot in the containers of its parts (trunk, glove box,
  seats). The tables hold, per vehicle type (218 types), a **Normal** set of lists (one plain list with a junk list per part: glove box, front-left, rear-left and rear-right seat, trunk) and
  **Specific** sets (9 for the car, 14 for the pickup, each with its own list per part, including the front-right seat and the open bed). Each vehicle uses the Normal set or one of the Specific sets; the lists are
  rolled like L4 and L5 with the vehicle items' own multipliers. Mean items per part over 300 cars (`Base.CarNormal`): glove box 3.9, front-left 2.1, front-right 0.39, rear 2.3 and 2.5, trunk 2.5; over 300
  pickups: glove box 4.6, front-left 1.4, front-right 1.7, open bed 6.8. These fit a mixture of the Normal set (expected 3.8, 2.3, 0, 2.2, 1.7 for the car) and the average of the Specific sets (5.4, 0.35,
  3.8, 3.6, 7.0) with a Specific share of about 0.1 to 0.14 for the car and 0.43 for the pickup (from the front-right seat and the trunk alike). The share per vehicle type, which Specific set is chosen and the
  capacity stop of the small glove box (6 items in a box of capacity 5 were seen: vehicle loot is not subject to L4) are not measured; question sim.items.loot.002 stays open for them.
- **L21 A container that stands on no square is never filled (measured, 2026-11-15, run `inv_inner_fill`, probe `tests/oracle/items/inv_inner_fill.lua`).** `fillContainer` on the inside of a bag item (a key ring, a school bag, a wallet, a duffel bag; held in a character's inventory or loose) spawned nothing in 300 fills each, and neither did a container made with `ItemContainer.new('crate', square, nil)` that was not given a source square with `setSourceGrid`; the same container with the source square spawned items in 10 of 300 fills, a counter 7 and shelves 95 (kinds no list names, `zzz`, `other`, `all`, `KeyRing` and `Bag_Schoolbag`, gave nothing outdoors with the square). The fill leaves the explored flag as it was (a bag's inside starts unexplored, also when held or worn, `inv_inner_explored`). So looking at a key ring or a bag in the inventory page rolls no loot into it.
- **L16 Companions and specials.** Items whose script names a companion spawn it with them (a left knee pad brings the right one; 15 items; the companion's count
  equals its parent's). Firearms rolled from lists flagged for gun storage bring spare magazines and ammunition boxes (not modelled: counts only, 0 to 30 per
  1,000 fills). Building keys and car keys, and key rings holding no key, are removed when the building's key allowance is used up (a stand-in container in a
  one-room building kept none of 64 expected keys), recorded-media items are replaced by a random recording and removed when the category has none (home video
  tapes: 12 of 96 expected stayed). These items are left out of the comparisons.
- **L17 Chunk load against a refill.** The fills at chunk load follow the same rules: in 183 real containers around the bot the summed items at load (582) sat
  below the model's first-fill sum (659) by the room's list counters (several containers per room), and per room and container group the counts agreed within the
  small samples. One difference, answered in L19.
- **L19 The freezer half of a fridge-freezer is not filled at chunk load (measured).** In the 8 combined fridge-freezers read in two runs (two containers on one object: the fridge
  first, the freezer second, of the same tile) the fridge half was marked as explored (it held items except in an empty building) and the freezer half was empty and not marked explored
  (8 of 8; the first survey's 7 freezers were empty too; the same freezer halves gave 2.2 to 3.0 items per fill when filled by script, so the lists exist). No other object of the loaded areas had more than one container, so the reading
  "only the first container of an object is filled at chunk load" is consistent with all 183 containers of L17 but was not separated from "freezers are never filled at load"; a lone
  freezer was not found. Whether the unexplored freezer is filled when a player first opens it (the client path) is not measured (needs the client).

### Numbers (measured)

294 pairs of (room kind, container kind) in 16 room kinds (attic, bathroom, bedroom, closet, garage, garagestorage, grocery, grocerystorage, kidsbedroom,
kitchen, laundry, livingroom, restaurantdining, restaurantkitchen, slaughterhousepork, none) and 60 container kinds, 351,000 first fills, 229 of the pairs with
named lists, 117,648 item counts compared at 5 sigma: **292 of 294 pairs agree**. The two that do not each show one item at three times the expected count in the
first, 1,000-fill run (a sewing pattern in garage storage shelves: 42 against 14; a camera in living room desks: 35 against 12.6), and agree in a second world at
20,000 fills (question sim.loot.lists.002). Variants: 18 option variants x 7 containers: 126 of 126 pairs agree; corpses: 133 of 133.

## Part 2. Ageing and decay in the running world

Revised 2026-11-06. The first version of this part read the "one update, then nothing" of non-cookable foods as a catch-up at the first clock jump. That reading was wrong (the cause is D1.3), the
statement that floor items never age holds only while rotten-food removal is off (D1.4), and the old probes' jumps also moved the world age backwards in some steps (the night counter changes
at 07:00, not at midnight: oracle-capabilities O9).
The new probes (`dc2`, `dc3`, `dc4`, runs `r2_dc`, `r2_dc3`, `r3_dc4`; checker `check_items_wave.py` sections ageing, heat, rotremoval, torch) use exact jumps and show what the game does (D1 to D3). The
old observations stay true under D1.3 (`check_decay.py`: 21 of 21 sequences constant after the first update). The item-level arithmetic (what a call of the item's age update adds) is items-containers F3
and F4 and did not change.

- **D1 The world's update of a food (measured).** The game brings a food in a loaded square up to date in rounds, about every 50.6 server updates (50 or 51 in a row; first round 24 to 37
  updates after the food was put in, floor items 87 to 153). A food that is updated is aged by the clock time since it was last aged times the factor of its container (D2); the
  update also moves its heat, freezing and cooking (D3, D5). Which foods are updated:
  1. Every food gets one update soon after it is put into a container or an inventory (containers, a bag, a vehicle's trunk, glove box and seats, the connected and the script-made
     character's inventory alike; 190 of 190 events agree with D2).
  2. A **cookable** food (`IsCookable`: steak, acorn, egg, ...) is updated in every round, in any of those places. A food on the floor is not updated at all (0 events in 700 updates
     for 7 foods, cookable or not) unless D4's option is on.
  3. Any other food is updated while it still has something to change: its heat differs from the temperature of its container (1.0 in a plain container, 0.2 in a fridge or freezer),
     or it is freezing or thawing (D3). A non-cookable food in a plain container therefore gets one update and its stored age then stays behind the clock, with no further change
     (apple, bread, cheese, canned beans: 2 events in 700 updates); in a fridge it is updated for the 4 to 6 rounds its heat needs, and after a clock jump once more.
  4. When `DaysForRottenFoodRemoval` is 0 or more (D4) every food in a container and on the floor is updated in every round.
  A stored age that has fallen behind is caught up by any call of the item's own age update (items-containers F3; measured: applying it to every item after a jump made containers,
  bags, vehicle parts and inventories exact, with the fridge factor in a fridge). The update does nothing for a floor item (age 0 before and after). The character's own update
  (`player:update()`) does not age its inventory. A script that reads ages after a clock jump must call the age update itself.
- **D2 Container factors (measured, run `r2_dc`).** The age added is the clock time since the last ageing times the `FoodRotSpeed` factor (F3) times: 1 in a plain container (counter, bin,
  dresser, microwave, stove, bag, trunk, glove box, seat, inventory); `FridgeFactor` (option 1 to 6: 0.4, 0.3, 0.2, 0.1, 0.03, 0) in a fridge with power; the same factor while a food in a
  freezer is still freezing; 0 once it is frozen; 1 in a fridge or freezer whose power is cut (the clock past `ElecShutModifier` days). The factor of the container at the time of the
  update applies to the whole time since the last ageing: 190 of 190 events agree, with jumps of 6, 12 and 24 hours and the options 1 to 6 (the old note that option 4 gave 0 was the missing
  update of D1.3).
- **D3 Heat, freezing and thawing (measured).** At each update an item's heat moves toward the temperature of its container by 6.75 per game hour (0.1125 per minute; 0.1529 per round) and
  is clamped there (a jump of 6 hours finishes it): 1.0 to 0.2 in a fridge in five rounds. In a powered freezer the food also **freezes**: its freezing time rises by 25 per game hour (0.566 per
  round) to 100 (4 hours) and it is then **frozen** and does not age. A frozen food in a freezer whose power is cut **thaws**: the freezing time falls by 66.67 per game hour (1.5 hours to
  zero), its heat rises toward 1.0 at 6.75 per hour, it does not age while it is still frozen and ages at the plain rate once it has thawed (a 12-hour jump over a cut: 0.5 days added,
  not 10.5 hours' worth). Power back: it freezes again from zero. 24 of 24 steps agree.
- **D4 Rotten food removal (measured).** With `DaysForRottenFoodRemoval` N of 0 or more a food whose age has reached its rotten age plus N days is removed at the first update that sees it
  (apples at 26 offsets for N = 1, 2, 5, 10 in a counter, a bag in a counter and a fridge: 390 of 390; a cooked steak: 15 of 15; with N = -1, the default, nothing is removed). A food on the
  floor is removed one update later at the threshold (container items are aged before the test, floor items after it; with N = 0 floor items at exactly the threshold went at 138 updates and
  at 87 just above it, containers at 37). An item inside a bag counts as in a container. The option is read at every update (changing it takes effect at the next round).
- **D5 Cooking (measured).** A cookable food gets a cooking time that rises at every update (every round) by `(2/3) x heat` while its heat is above 1.6 and the oven is on, and by `heat / 30`
  while its heat is above 1.6 and the oven is off (measured: heat 3: 2.0 per round; heat 2.34: 1.559; 2.70: 1.800; 2.82: 1.880; after switching off: heat 2.10: 1.401, 1.95: 0.065, 1.80: 0.060,
  1.65: 0.055 per round; below 1.6: 0). The step is per round, not per elapsed game time: with the clock speed halved or doubled (`setMultiplier` 0.5, 1, 2) and with 30 minutes per day, 200 updates
  gave 6 or 8 (3 or 4 rounds of 2.0). The food is **cooked** when its cooking time passes `MinutesToCook` and **burnt** when it passes `MinutesToBurn`; the cooked and burnt effects of
  items-containers F2 apply from then on. Oven: `setMaxTemperature(100)` and `(200)` give oven numbers 2 and 3 as the highest temperature (reads 2.0 and 3.0); the number rises from 1 by about 0.4,
  0.3, 0.2, 0.15, 0.12, 0.12 per 50 updates and the food's heat follows it, moving by at most 0.36 per round toward it (oven on) and falling by 0.153 per round (6.75 an hour) when it is off while
  the oven number falls by 0.245 per round. Times to pass a cooking time at oven number 3, in server updates from switching on (steak 50 and 70: 1,459 and 1,965; others in
  `r2_dc`): 5 min: 292, 10: 445, 20: 698, 25: 800, 30: 953, 50: 1,459, 60: 1,712, 70: 1,965. At oven number 2 the rate is `(2/3) x 2` per round (acorn cooked at 531 updates, burnt at
  1,291; steak not cooked after 1,500). The microwave could not be made to heat food (see the open items).
- **D6 Generator fuel (measured).** A running generator without load loses 0.002 fuel (of a tank of 10) at each change of the game hour, not per update: in
  four runs of 100 updates (half an hour of the accelerated clock each) the fuel dropped at the two hour changes only (10, 9.998, 9.998, 9.996). The consumption
  equals the generator's reported total power use (0.002) at `GeneratorFuelConsumption` 0.1. With appliances attached the use is higher (source only, not measured).
- **D7 Worn clothing dries (measured).** A worn shirt at wetness 100 on a connected player lost 12.40, 12.25, 12.18 and 12.17 per 100 updates outdoors in the run
  (consistent with body-skills T10's "0.1 plus (air temperature - 5) / 10 per update" for a night temperature near 7 degrees); the drying is per update.
- **D8 Lit items (measured, runs `r2_dc3`, `r3_dc4`).** A lit torch or lighter held in either hand loses one use every 10 game minutes (0.006 for the torch, a 32nd for the lighter),
  by game time: every 375 updates at 90 minutes a day and every 125 at 30 (11 steps in 5 runs, 13 of 13 checks). A lit item that is only in the inventory, on the floor or in a container, a
  candle in either hand and a clock jump of an hour lose nothing. The battery of a torch therefore lasts 166 steps (27.7 game hours).
- **D9 Vehicle containers.** A vehicle's trunk, glove box and seat containers behave as plain containers in every rule above (the same events as a counter in 8 probes of 7 foods).

## Ranges and edge cases

Rolls: multiplier 0.5 gives at least 1 roll. A chance below 1 in 10,000 still spawns 1 in 10,000. A list weight of 0 counts as 1. Two lists of weight 1 and nothing
else: the first in scan order is taken every time. A room with every list at `max`: the container stays empty. Loot age: 0 days counts as 1 day. A name that is not an item is
dropped when the tables load. The clock going back is items-containers F3.

## Randomness

Every loot rule is a distribution (statistical tier): the sampler draws 1,000 (and 20,000 for three pairs) first fills per pair, the checker accepts a pair when every
expected item total lies within 5 sigma of the model's mean (Poisson tail for means under 25) and no unexpected item other than the L16 specials occurs. The
engine's own random draws need not match the original's order. The ageing rules are exact up to the update lag.

## Quirks

- Q120: the first candidate gets one more point of weight and the last one fewer (L7); equal weights of 1 make the first always win.
- Q121: the chance is compared against a whole number, so a fractional `v` rounds up and tiny chances become 1 in 10,000 (L5).
- Q122: prefixed names in the removal list never match (L11).

## Harness

Sampler probes in `tests/oracle/sim/probes/`: `lo6_tables.lua` (dump of the tables, local golden), `lo8_sampler.lua` and `lo8b_focus.lua` (pairs), `lo10_options.lua`,
`lo11_removal.lua` (options), `lo13_corpses.lua` (corpses), `lo4_survey.lua` (chunk load against refill), `lo23_roomlimits.lua` (counters), `lo20_decay.lua`,
`lo21_decay_lazy.lua`, `lo22_decay_more.lua`, `lo24_decay_more2.lua` (decay); runs `loot_s1`, `loot_s2`, `loot_opt`, `loot_rem`, `loot_corp`, `loot_lim`, `decay_d1` to `decay_d4`,
`loot_tables` under `.local/golden/sim/` (run ids in the provenance entry). Model `tests/oracle/sim/model_loot.py`; checkers `python3 tests/oracle/sim/check_loot.py`
(pairs, variants, corpses) and `python3 tests/oracle/sim/check_decay.py`; case lists `tests/sim/cases/loot/` (generator `tests/sim/gen_loot.py`: 294 first-fill, 123 option,
133 corpse and 19 decay lines). Harness definition: not yet wired (the engine's Lua binding and a room context are needed).

Items wave (2026-11-06): probes `tests/oracle/items_wave/probes/` (`dc2`, `dc3`, `dc4` decay; `lt2_gen` (generator `tests/oracle/items_wave/gen_lt2.py`), `lt3`, `lt4`, `lc1`, `lc2` loot, with synthetic
tables put into the running game: the loot tables are Lua tables that the probe edits and then asks the game to read again; `vl0` to `vl2` vehicles), runner scripts
`tests/oracle/items_wave/run.sh`, `run_cases.sh`, `queue.sh`, working notes `tests/oracle/items_wave/NOTES.md`; runs `r1_a`, `r2_dc`, `r2_dc3`, `r3_dc4`, `r2_lt`, `r3_lt`, `r3_lt4`, `r4_misc`, `r5_vl2`, `r5_misc2`
under `.local/golden/sim/`; checker `python3 tests/oracle/sim/check_items_wave.py` (sections hash, capacity, capcalls, conditions, cond2, rural, bags, ageing, heat, rotremoval, torch).

## Answered and open

Answered: which list a container gets (L1 to L3); the roll and chance arithmetic and the capacity stop (L4, L5); named lists, forced lists, counters, due lists and the pick order (L6 to L8); the
kind multipliers, rolls multiplier, removal list, zero-zombie doubling, density term, world-age reduction and the idle rural option (L9 to L13); corpse contents (L15); bag contents (L18); fridge-freezer
halves at load (L19); which foods the world updates and how fast (D1), container factors (D2), heat, freezing and thawing (D3), rotten food removal (D4), cooking (D5), generator hourly fuel (D6), lit
items (D8), vehicle containers (D9).
Open (spec/QUESTIONS.md): sim.loot.lists.002 (the two first-run outliers, no garage storage in the later areas), sim.items.loot.002 (the Specific share per vehicle type), sim.loot.load.002 (whether the unexplored
freezer half is filled when a player first opens it: client), sim.items.decay.microwave.001 (a microwave switched on by a script switched itself off and heated nothing).
