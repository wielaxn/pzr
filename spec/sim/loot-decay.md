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
  spawn. If an item does not fit the container's remaining capacity (the container holds the sum of weights, with the room test of items-containers R1) the
  call ends at once (source only for the stop; 1 of 294 pairs was near capacity and agreed).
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
  2. A list with a tile condition is chosen outright when the container's square holds one of the tiles; likewise a list with a room condition when the
     building holds a room of one of the names, and a list with a zone condition when the square lies in one of the zones (and the list's count is below its
     `max` in a room). The last matching list wins, and when one matches no other list is a candidate. Lists that have a condition are never candidates otherwise.
     (Tile, room and zone conditions are source only; the oracle squares had none that fired. Conditions on items in the room: source only, not modelled.)
  3. The chosen list's count goes up by one. With every list used `max` times the container gets nothing: in 3 of 3 series a kitchen counter whose table has
     eight capped lists used one list per fill for eight consecutive fills (some of those fills gave no item) and gave nothing in the next 22 (the counter
     map was read after each fill).
  4. With no room around the container there are no counters: every list is always a candidate and nothing is due.
- **L7 Choosing among candidates (measured, quirk Q120).** The candidates are scanned in the order of a default hash map keyed by list name (bucket order of the
  string hash, ties in insertion order; this is the standard behaviour of that map and is reproduced by `java_map_order` in the model). A whole number is drawn
  from 0 to (total weight - 1) and the first candidate whose running weight sum reaches it is taken. So the first candidate in scan order has the chance
  (weight + 1) / total, the last (weight - 1) / total and all others weight / total. With two candidates of weight 1 the first is taken every time (a fridge in
  a room that lists two bottle and snack lists gave 100 percent of the first, 1,000 of 1,000). A candidate set of one forced list takes it always. How strongly the scan order is tested: with hash order the model agrees in 289 of 291 first-run pairs, with insertion order in 288; the difference is the two-candidate fridge, so the order is confirmed for two candidates only (question sim.loot.hashorder.001).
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
  0.75 and 0.25). For a square outside every named region the rural factor `RuralLooted` multiplies the percentage after cutting the factor to a whole number
  (so the default 0.5 gives 0): source only; the oracle's squares were all inside a region (no pair showed the factor), see the open questions.

**Corpses (measured, 133 outfit and sex samples of 600 fills, all agree):**

- **L15** A corpse's pockets are rolled twice: the generic table's list named for the outfit ("Outfit_" and the outfit name) with the usual rules, then, unless
  that list switches it off with `defaultInventoryLoot` false, the generic table's list for the corpse's sex (`inventorymale` or `inventoryfemale`).
  Both are rolled with no room (no counters). A corpse made from a zombie dressed in a name the game could not resolve (reads back as no outfit) gets only the
  sex list (19 samples). Bags a corpse wears are filled from the outfit list's bag entry or the bag's own list (source only; the oracle compared the
  top level of the corpse's pockets only). The zombie's own pockets are a different container ("none" kind): filled like any container of an unlisted kind.

**Other facts (measured):**

- **L16 Companions and specials.** Items whose script names a companion spawn it with them (a left knee pad brings the right one; 15 items; the companion's count
  equals its parent's). Firearms rolled from lists flagged for gun storage bring spare magazines and ammunition boxes (not modelled: counts only, 0 to 30 per
  1,000 fills). Building keys and car keys, and key rings holding no key, are removed when the building's key allowance is used up (a stand-in container in a
  one-room building kept none of 64 expected keys), recorded-media items are replaced by a random recording and removed when the category has none (home video
  tapes: 12 of 96 expected stayed). These items are left out of the comparisons.
- **L17 Chunk load against a refill.** The fills at chunk load follow the same rules: in 183 real containers around the bot the summed items at load (582) sat
  below the model's first-fill sum (659) by the room's list counters (several containers per room), and per room and container group the counts agreed within the
  small samples. One difference: 6 of 6 kitchen freezers and 1 of 1 freezers elsewhere held nothing at load, while a fill by script gave them 2.4 to 3 items on
  average (question sim.loot.load.001).

### Numbers (measured)

294 pairs of (room kind, container kind) in 16 room kinds (attic, bathroom, bedroom, closet, garage, garagestorage, grocery, grocerystorage, kidsbedroom,
kitchen, laundry, livingroom, restaurantdining, restaurantkitchen, slaughterhousepork, none) and 60 container kinds, 351,000 first fills, 229 of the pairs with
named lists, 117,648 item counts compared at 5 sigma: **292 of 294 pairs agree**. The two that do not each show one item at three times the expected count in the
first, 1,000-fill run (a sewing pattern in garage storage shelves: 42 against 14; a camera in living room desks: 35 against 12.6), and agree in a second world at
20,000 fills (question sim.loot.lists.002). Variants: 18 option variants x 7 containers: 126 of 126 pairs agree; corpses: 133 of 133.

## Part 2. Ageing and decay in the running world

Foods placed in containers of loaded world squares by a script were aged by the clock (jumps of 6 hours to 2 days, then a few hundred updates). Probes
`lo20`, `lo21`, `lo22`, `lo24`; checker `check_decay.py`.

- **D1 Continuous updating (measured).** Cookable foods (a steak) in a world container are brought up to date within a few updates of any clock jump, every time:
  after jumps of 6, 6, 24 and 24 hours the age grew by the elapsed days times the container's factor (D2) in 24 of 24 samples (tolerance 0.03 days, which the
  updates between the jumps explain), and after jumps of 2 and 2 days with a power cut between in 28 of 28.
- **D2 Container factors (measured).** Plain containers (counter, dresser, bin, microwave, stove): the clock's speed times the `FoodRotSpeed` factor of
  items-containers F3. A powered fridge: times the `FridgeFactor` factor (0.2 at the default 3; measured 0.4 at option 1, 0.3 at 2, 0.03 at 5, 0 at 6;
  option 4 gave 0 where 0.1 was expected because that update had not run when read, so 4 of 5 scored options agree). A powered freezer: no ageing at all, whatever
  `FridgeFactor` (age 0.0000148 days after 12 clock hours; the food was frozen, freezing time at its full 100). When the power is cut (the clock past
  `ElecShutModifier`) fridges and freezers age at the plain speed, as measured on 2 further days (fridge 0.40 + 2.00 = 2.40, freezer 2.00). This replaces F4 of
  items-containers for world containers: that rule (slow by `FridgeFactor` when the container has no network) holds for a free container only.
- **D3 Foods that do not cook are caught up once (measured, 21 of 21 sequences).** An apple, a loaf and a cheese put into the same containers aged by the
  first jump (0.25 days after 6 hours) and never again in the next three jumps (0.25, 0.25, 0.25 after 12, 36 and 60 hours), in plain and chilled containers
  alike. Items on the floor did not age at all in 4 days (they showed 0). So ageing of a non-cookable food in a world container is a catch-up at some event
  (see the open question sim.items.decay.catchup.001), not a continuous process; a script reading ages after a clock jump must not expect them to move.
- **D4 Rotten food removal (measured, bracket).** With `DaysForRottenFoodRemoval` 1, rotten steaks (age 4.1 to 4.3, rotten from 4) stayed 12 hours later
  (ages 4.10 to 4.30) and were gone after the next 12 hours (age about 5.6 to 5.8). Removal happens somewhere between 0.3 and 1.6 days past the rotten age for
  option 1 (3 of 3 foods). With the default -1 nothing is removed (all earlier runs).
- **D5 Cooking in an oven (measured in part).** An active stove warms to a temperature number of 3 (its maximum reads 200 and the warm-up saturates at 3) in about 300
  updates; a food inside rises to the same heat (1.3 at the start, 3 after about 400 updates). The food's cooking time grows by 8.00 per 200 updates at heat 3
  (0.04 per update), identically at 90, 8 and 3 minutes per day (7.87, 8.00, 8.00; the first was still warming), so cooking is per update, not per game minute.
  A steak (50 minutes to cook, 70 to burn) reached 39.8 after 1,200 updates at heat 3 and was neither cooked nor burnt; the threshold crossing (cooked at 50, burnt
  at 70) was not reached. Not measured: microwave, other cooking appliances, pans.
- **D6 Generator fuel (measured).** A running generator without load loses 0.002 fuel (of a tank of 10) at each change of the game hour, not per update: in
  four runs of 100 updates (half an hour of the accelerated clock each) the fuel dropped at the two hour changes only (10, 9.998, 9.998, 9.996). The consumption
  equals the generator's reported total power use (0.002) at `GeneratorFuelConsumption` 0.1. With appliances attached the use is higher (source only, not measured).
- **D7 Worn clothing dries (measured).** A worn shirt at wetness 100 on a connected player lost 12.40, 12.25, 12.18 and 12.17 per 100 updates outdoors in the run
  (consistent with body-skills T10's "0.1 plus (air temperature - 5) / 10 per update" for a night temperature near 7 degrees); the drying is per update.
- **D8 Not reached.** The battery of a torch held lit by the connected player did not drain in 400 updates (0.996 stayed 0.996), a vehicle trunk's food showed 0.0009
  days after a 6-hour jump (not caught up in the window), condition loss and durability by use (rolled where used: combat, crafting, fixing specs), dirt over time,
  fires and fuel burn, boredom of food in frozen state beyond the numbers above.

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

## Answered and open

Answered: which list a container gets (L1 to L3); the roll and chance arithmetic (L4, L5); named lists, counters, due lists and the pick bias (L6 to L8); the
kind multipliers, rolls multiplier, removal list, zero-zombie doubling, density term and world-age reduction (L9 to L13); corpse contents (L15); fridge, freezer, power cut,
plain containers and cookable foods (D1 to D2); once-only catch-up of other foods (D3); generator hourly fuel (D6); oven cooking per update (D5).
Open (spec/QUESTIONS.md): sim.loot.load.001 (empty freezers at load), sim.loot.lists.002 (two first-run outliers), sim.loot.rural.001 (the rural factor),
sim.loot.conditions.001 (tile, room, zone conditions), sim.items.decay.catchup.001 (when a non-cookable food catches up, the floor, the trunk),
sim.items.decay.cooking.002 (cooked and burnt thresholds, other appliances), sim.items.decay.battery.001 (battery drain), sim.items.decay.vehicle.001.
