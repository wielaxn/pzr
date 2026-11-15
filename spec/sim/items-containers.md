# Items and containers: weight, capacity, room, food, drainables, fluids, condition

Ledger ids: sim.items.weight.001, sim.items.capacity.001, sim.items.room.001, sim.items.transfer.001, sim.items.food.state.001,
sim.items.food.aging.001, sim.items.food.weight.001, sim.items.drain.001, sim.items.condition.001, sim.items.fluid.001 to .004
Tier: exact (no rule here has a random draw; the one place the game rolls for items, wear on use, belongs to the combat and
crafting specs)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/items-containers.md". How the cases are run: [oracle-capabilities](oracle-capabilities.md),
[scenario-format](scenario-format.md). Item data: [item-scripts](../data/item-scripts.md), [item-derived-properties](../data/item-derived-properties.md),
[fluids](../data/fluids.md).

Written by a spec writer who read the decompiled source (class E) to find the rules; every rule was then reproduced by the oracle
through 1,199 cases (below) and a model written from the rules (`tests/oracle/sim/model_*.py`, checker `check_items.py`: 0 of 1,199
differ). A rule marked "source only" was read and not measured. The pinned build is a prerelease: where the notes of the build
mention items (encumbrance fixes for some moveables, a lighter refill recipe, item fading) the rule below is what the pinned build
does; nothing here was compared with an older build.

## Behaviour

Items have a weight that depends on what they hold and whether the carrier wears or holds them. Containers have a capacity in
weight units that depends on their kind, the carrier's traits and, for bags, the bag's own weight. A container accepts an item when
the weight already inside plus the item's weight fits the capacity, with a rounding rule, and when a few other conditions hold. Food
changes with the game's clock and with how it is kept; its values depend on its state. Drainable items (candles, matches, lighters)
count uses. Fluid containers hold up to eight fluids that blend by rule. Items have a condition that is clamped.

## Inputs

Item script values (item-scripts.md): `Weight`, `Capacity`, `WeightReduction`, `MaxItemSize`, `AcceptItemFunction`, `HungerChange`,
`ThirstChange`, `StressChange`, `EnduranceChange`, `BoredomChange`, `UnhappyChange`, `DaysFresh`, `DaysTotallyRotten`, `UseDelta`,
`WeightEmpty`, `KeepOnDeplete`, `ConditionMax`, `ConditionLowerChanceOneIn`, `BadCold`, `GoodHot`, `IsCookable`. The world clock
(nights, hour). Sandbox options `FoodRotSpeed`, `FridgeFactor`, `ElecShutModifier`. The carrier's traits `Organized`, `Disorganized`.
The constant `EquippedOrWornEncumbranceMultiplier` 0.3 (`media/lua/shared/defines.lua`, class A).

## Rules

All arithmetic on weights, capacities and food values is 32-bit float, in the order written, unless the rule says integer or
double. "Reads" are Lua API calls (class D names).

### Weight

- **W1 Item weight.** `getActualWeight` is the script `Weight` of the item, 0 when the item has no display name of its own
  (item-derived-properties D22), and never negative: `setActualWeight(w)` stores `max(w, 0)`. `getWeight` is the script `Weight`
  (not below 0) and is not changed by `setActualWeight`. Cases: items.weight.plain.* (9). Oracle: items_weights.
- **W2 Contents weight.** `getContentsWeight` of an item is: for a bag, the sum of the unequipped weights of the items inside, added
  in list order from 0; for an item with a fluid container, the fluid amount (1 litre counts 1); for a weapon with ammunition, the
  ammunition count times the ammunition item's weight (source only); otherwise 0. Measured: 67 plain items with a fluid component read
  their full amount as contents (survey probe W1, 5,092 items), a bag with ten items of 0.1 reads 1.0000001192 (float sum).
- **W3 Unequipped weight** is `getActualWeight + getContentsWeight`. **W4 Equipped weight** (carried in a hand or worn) is
  `(actual + contents) * 0.3`; for a bag it is `actual * 0.3 + contents * f` with `f = 1 - reduction / 100` (and `f = 1` when the
  reduction is 0). The bag's reduction applies only while the bag is held or worn. Cases: items.weight.bag.* (30). Example: schoolbag
  (weight 1, reduction 70) holding 3 items of 2.5 (case items.weight.bag.r70.n3.w2p5): contents 7.5, unequipped 8.5, equipped
  `1 * 0.3 + 7.5 * 0.3 = 2.55` (read 2.5499999523).
- **W5 Hotbar weight** (`getHotbarEquippedWeight`) is `(actual + contents) * 0.7`, or `* 0.3` for items with the tag
  `LIGHT_WHEN_ATTACHED` (measured 2026-11-06: an item given an attached slot by a script, `setAttachedSlot(1)` and `setAttachedSlotType`, and the tag added at run time through the
  item's tag list, on a hammer, an axe, a pan, a torch and a schoolbag: 0.7 and 0.3 of the weight in 5 of 5 items and both tag states; run `r3_ms`). 21 stock items
  carry the tag (run `r4_misc`, a scan of all 5,092 items): 11 packed sleeping bags, 6 packed tents and tent kits, and the 4 canteens (`Canteen`, `CanteenClay`, `CanteenMilitary`,
  `CanteenMilitaryFull`).
- **W6 Carried weight of a character** (`getInventory():getCapacityWeight`, `getInventoryWeight`) is the sum, in inventory order, over
  the items directly in the inventory: the equipped weight for an item held in either hand or worn, the hotbar weight for an item
  attached to a hotbar slot and not equipped (source only), otherwise the unequipped weight (measured: an attached item adds 0.7 of its weight to the carried weight, 0.3 when it is also held in a hand, and its full weight again when
  the slot is cleared; 5 of 5 items; the character's `getInventoryWeight` gives the same sum). Items inside a bag are counted through
  the bag's weight only. Cases: items.weight.character.* (7). A bag held in a hand counts as equipped.
  **W6b Weight of a bag's contents** (`getInventoryWeight` on a bag item, 30 cases items.weight.bag.*): the sum, in list order, of the items inside, each by its equipped weight when the
  bag is held in a hand or worn and by its unequipped weight otherwise (float sum); an empty bag gives 0.
- **W7 Encumbrance.** `isOverEncumbered` is carried weight divided by the character's maximum weight greater than 1. The maximum is 8
  for a new character before any body update (probe C5, C6); the body spec gives its dependence on Strength.
- **W8 Food and drainable weight** follow F5 and D3.
- **W9 Custom weight of a food** (answers sim.items.food.handweight.001, run `r3_ms`). `setActualWeight(w)` on a food stores `w` but the food keeps reporting its computed weight (F5)
  until the custom-weight flag is set (`setCustomWeight(true)`; `isCustomWeight` is false for a new item). With the flag set `getActualWeight` returns the stored value whatever the hunger
  left (an apple with weight set to 2, then half its hunger removed: 2; the stored value changes again with `setActualWeight(1)`: 1); clearing the flag returns to the computed weight (0.1 for
  half an apple). `getWeight` keeps the script weight for an ordinary food (0.2) and equals `getActualWeight` for a food with `ReplaceOnUse` (a remoulade jar of 0.5 set to 3: both 3). Eating half
  of a custom-weight food leaves its weight at the stored value (2) and eating all of it removes the item.

### Capacity and effective capacity

- **C1 Stored capacity.** A free container (`ItemContainer.new()`) reads back its capacity limited above to 100; below the
  limit nothing changes, so 0 and negative values read as set (-5 reads -5). A container that belongs to an item (a bag) is limited to
  50. The player's own inventory container reads 50. Cases: items.capacity.free.* (11), items.capacity.reduction.* (16).
- **C2 Bag capacity.** The bag item's `getCapacity` is the inner container's capacity (C1) limited to the integer part of
  `50 - bag weight`, truncated toward zero. A bag of weight 1 and capacity 50 reads 49 on the item and 50 on its inner container; a
  bag weighing 60 with capacity 15 reads `int(50 - 60) = -10`. Cases: items.capacity.bag.* (63).
- **C3 Traits.** `getEffectiveCapacity(character)` of a container that is not a character's own inventory (and not the floor) is: with
  `Organized`, `int(max(capacity * 1.3, capacity + 1))`; with `Disorganized`, `int(max(capacity * 0.7, 1))`; otherwise the
  capacity. The trait is applied to the C1 value; for a bag item the result is limited again to `int(50 - weight)`. The player's own
  inventory is not affected (reads 50 with either trait). Cases: items.capacity.trait.* (54). Example: capacity 15, Organized: 19;
  capacity 10, Disorganized: 7; capacity 100, Organized: 130 (free container).
- **C4 Weight reduction** is an integer clamped to 0..100 when set (-10 reads 0, 150 reads 100), on the item and on its inner
  container alike. It affects only W4.

### Room

- **R0 Rounding before a room test.** `fpc(x)` = multiply `x` by 100 (float), drop the fraction, add 1 first if the fraction was at
  least 0.5, divide the integer by 100 (float). It rounds a positive weight half up to hundredths.
- **R1 Room for an item or a weight.** `hasRoomFor(character, item or weight)` is true when `fpc(capacity weight) + w <=
  effective capacity`, where `capacity weight` is the carried weight (W6) for a character's inventory and the contents weight (W2)
  for any other container, and `w` is the item's unequipped weight (or the number given). The sum is not rounded: a container of
  capacity 10 holding 9.995 has `fpc` 10.00 and so refuses an item of 0.005 (10.00 + 0.005 > 10), where unrounded 9.995 + 0.005 would fit.
  Cases: items.room.free.* (70), items.room.sum.* (6), items.room.bag.* (7: bags in the inventory, not held). The sums of many small float weights are the point of the rounding: ten
  items of 0.1 in capacity 1 leave no room for an eleventh, and the container reads full.
- **R2 Free capacity and full.** `getFreeCapacity(character)` is `max(effective capacity - fpc(capacity weight), 0)`;
  `isFull` is `getFreeCapacity <= 0`. Cases: same files.
- **R3 Traits change room** through the effective capacity: capacity 10 with 7 inside and a candidate of 4 fits for Organized (13),
  not for Disorganized (7) or for no trait. Cases: items.room.trait.* (12).
- **R4 A held bag also needs the carrier's room.** When the bag is held in a hand and the candidate is not already in the carrier's
  inventory, room additionally requires `fpc(carrier's carried weight) + w <= carrier's inventory effective capacity` (50). A worn
  bag has no such rule. Measured: loose weight 49 plus a held bag: a candidate of 0.5 fits and one of 1 does not; the worn bag accepts
  both. Cases: items.transfer.heldbag.* / wornbag.* (28). (The rule reads the carrier's capacity weight, so the bag's own equipped
  weight counts in it.)
- **R5 Maximum item size.** A bag whose script has `MaxItemSize` s > 0 refuses any candidate whose weight is above s (equal fits),
  whatever the free capacity: Tote and Toolbox (2.0) accept 2 and refuse 2.01. This test is made for the `hasRoomFor(character,
  number)` form as well. Cases: items.transfer.maxsize.* (12).
- **R6 Adding does not check room.** `AddItem` puts the item into the container whatever the capacity: three items of 4 go into a
  capacity-5 container (capacity weight 12, free capacity 0, full, `hasRoomFor` false). The checks are the caller's (shipped Lua).
  Cases: items.transfer.addpast.* (4).
- **R7 Accepted items.** `isItemAllowed(item)` and therefore `hasRoomFor(character, item)` refuse an item when the container's script names an accept
  function (a shipped Lua function called with the container and the item, answer `true` to accept) and it does not return true. The function is looked up by
  name on its first use and kept (tunable-constants T8). Measured for every item of the build (5,092; run `s1_accept`, `check_s1.py --probe s1_accept`): the key ring
  and the large key ring accept 17 item types, the six keys (category `Key`) and eleven others (by item name:
  `Base.BottleOpener_Keychain`, `CarKey`, `CombinationPadlock`, `CompassDirectional`, `DogTag_Pet`, `DogTag_Pet_Blank`,
  `Handiknife`, `Key1`, `KeyPadlock`, `Key_Blank`, `Necklace_DogTag`, `Necklace_DogTag_Female`, `Necklace_DogTag_Male`, `P38`, `Padlock`, `Pocketwatch`, `Whistle`); the wallet
  and the photo album accept 617 types (papers, cards, money, photos, seeds, books); the bullet strap accepts 8 loose rifle and pistol round types, the shell strap
  `ShotgunShells`, the shoulder holster `44Clip`, `45Clip` and `9mmClip`; a schoolbag, which names no function, accepts every
  item but the animal item. The engine adds one rule of its own: **an animal item (`Base.Animal`) is accepted by no container** (a schoolbag, a key ring, a wallet, a free
  container and a character's inventory all refuse it). The accept function's first argument is the container, its second the item (the holster's function reads the
  container's items). A container made with `ItemContainer.new()` has no function and takes everything; `setAcceptItemFunction("AcceptItemFunction.KeyRing")` gives it one
  (it then refuses a battery and takes a key), and `setOnlyAcceptCategory("Key")` makes it take the items whose `getCategory` is that text alone (`getAcceptItemFunction` and
  `getOnlyAcceptCategory` read back the text, nil when none). **`AddItem` does not ask**: `AddItem` of an object or a type text, `addItem`, `DoAddItem`, `DoAddItemBlind`,
  `AddItems(text, n)` and `AddItems(item, n)` all put a battery into a key ring (and `AddItem` of a held battery moves it out of its bag); the refusal is the caller's
  (the shipped transfer action and the pages ask `isItemAllowed` and `hasRoomFor` first). Other refusals read in the source and not measured: vehicle seats, floor weight above 50,
  heavy items for a character in a vehicle, clothing racks, toasters and coffee makers (source only).
- **R7b Category of an item** (`getCategory`, answers sim.items.category.001; all 5,092 items of the build, run `r1_a`, `check_items_wave.py` categories). The category follows the script's item
  type: `base:food` gives "Food" (722 items), `base:clothing` "Clothing" (1,395), `base:weapon` "Weapon" (409), `base:container` "Container" (308), `base:literature` "Literature" (559),
  `base:weaponpart` "WeaponPart" (11), `base:key` "Key" (6), animals "Animal" (1), `base:alarmclock` and `base:alarmclockclothing` "AlarmClock" (2 and 16), and the types `base:normal`
  (1,098), `base:drainable` (150), `base:moveable` (383), `base:radio` (17) and `base:map` (15) all "Item". The category is not the display category of the script (a bag of the type
  container reads "Container" whatever its display category says). The key ring's function does not compare the category alone (R7: 17 types).
- **R8 Stacking.** The engine has no stacking rule for item lists. Stacks shown in the inventory pane are grouped by shipped Lua. The only
  engine "can stack" test is for clothing (equal mod data and palette) and is used by merging code (source only).

### Food

Script values are converted when an item is made: `HungerChange`, `ThirstChange`, `StressChange`, `EnduranceChange` divided by 100
(Apple `HungerChange = -16` reads -0.16), `BoredomChange` and `UnhappyChange` kept as written. `Age` is in days and starts at 0.
`getOffAge` is `DaysFresh` and `getOffAgeMax` is `DaysTotallyRotten`. Perishable means `DaysFresh` below 1,000,000,000.

- **F1 States.** Fresh: age < `DaysFresh`. Stale: `DaysFresh <= age < DaysTotallyRotten`. Rotten: age >= `DaysTotallyRotten`
  (`isFresh`, `isRotten`; stale is neither). Items with 1,000,000,000 never leave fresh in any realistic age (age 100,000 is fresh).
  Cases: items.food.state.* (204): 7 foods, up to 8 ages around the thresholds, cooked and burnt flags.
- **F2 Values by state.** With `b` the converted base value (burnt = `setBurnt`/script, cooked = `setCooked`):
  - Hunger (`getHungerChange`): 0 when `b` is 0. Else if cooked: `b * 1.3`. Else if burnt: `sign(b) * max(|b| / 3, 0.01)`; else if stale:
    `sign(b) * max(|b| / 1.3, 0.01)`; else if rotten: `sign(b) * max(|b| / 2.2, 0.01)`; else `b`. (quirk Q087: the cooked test comes first, so a
    cooked food that is stale, rotten or burnt keeps the full cooked value, 30 percent above fresh uncooked.)
  - Thirst: burnt `b / 5`; cooked `b / 2`; else `b`.
  - Stress: burnt `b / 4`; stale `b / 1.3`; rotten `b / 2`; else cooked `b * 1.3`; else `b`.
  - Endurance: burnt `b / 3`; stale `b / 2`; else cooked `b * 2`; else `b` (rotten uncooked: `b`).
  - Boredom: `b`, plus 20 when burnt, plus 10 when stale, plus 20 when rotten (additions stack).
  - Unhappiness: `b`, plus 20 burnt, plus 10 stale, plus 20 rotten; plus 2 when `BadCold`, cookable, cooked and heat below 1.3; minus 2 when
    `GoodHot`, cookable, cooked and heat above 1.3. A new item's heat is 1.0 (frozen +30 and fertilised food: source only).
  Example (measured): Apple age 0: hunger -0.16, thirst -0.07; cooked: -0.208 and -0.035; burnt: -0.05333 and -0.014, boredom and
  unhappiness +20.
- **F3 Aging by the clock.** An item remembers the world age (hours) at which it was last aged (its creation moment at first). Aging
  (`updateAge`, called by the world's item update every so often) with the current world age `e` (float): if the remembered value is
  negative or above `e` it becomes `e` (the clock went back: nothing is added), then if `e` is above it, `age += (e - last) * s / 24`
  in days with `s` the rot speed (below) and the remembered value becomes `e`. Rot speed `s` by `FoodRotSpeed` option 1..5: 1.7, 1.4,
  1.0 (default), 0.7, 0.4. Non-perishable foods age too (their thresholds are out of reach). Cases: items.food.aging.* (142):
  three foods, five speeds, nine durations, two updates in a row, the clock going back by 1, 5 and 30 hours.
- **F4 Fridges and freezers without a power network.** If the outermost container is of type fridge or freezer and has no power network behind it (a free container has none; with a network
  the source reads whether it has electricity, source only), the elapsed hours are
  changed by the sandbox `ElecShutModifier` m (days) and `FridgeFactor` option 1..6 -> 0.4, 0.3, 0.2 (default), 0.1, 0.03, 0.0: when
  `m > -1` and the remembered hour is below `m * 24`: `w = min(m * 24, e)`, increase `= (w - last) * factor`, plus `e - m * 24` when
  `e` is above `m * 24`; otherwise the elapsed hours are unchanged (m = -1, or past `m * 24`). Cases: items.food.fridge.* (162);
  crate containers are unaffected. A freezer behaves as a fridge here; freezing (the `frozen` state and `freezingTime`) did not
  change the measured ages (source only).
- **F5 Weight follows what is left.** For a food without `ReplaceOnUse` and without a custom weight: `getActualWeight` =
  script weight times `u`, where `u` = `HungerChange(instance) * 100 / script HungerChange` when the script hunger is negative, else
  the same with thirst when the script thirst is negative, else 1. Half the hunger left gives half the weight; hunger 0 gives 0;
  a positive instance value gives more than the script weight. `getWeight` stays the script weight. Cases: items.food.weight.* (32).
  With `ReplaceOnUse` (the food leaves an empty container behind; Remoulade, 0.5 with its 0.1 jar) the form is `(script weight - empty weight) * u +
  empty weight` and `getWeight` equals `getActualWeight`: at hunger -0.6 (u = 6) Remoulade weighs 2.5, not 3.0; first found by a random scenario
  (random items seed 1), now in the cases. Foods with extra ingredients add their weights (source only).
- **F6 Not specified here (needs a heat source or the player):** cooking progress (heat above 1.6 over minutes), burning, eating
  effects on the character (body spec), frozen state, poison, hatching, rotten-food removal (source only: removed when age passes the
  rotten threshold by the `DaysForRottenFoodRemoval` option).

### Drainable items

- **D1 Uses.** A new drainable has `floor(1 / UseDelta)` uses (float division: `UseDelta` 0.1 gives 10, not 9). `getCurrentUsesFloat` is
  uses times `UseDelta` (Candle: 333 uses, 0.999). `getMaxUses` is the same floor.
- **D2 Setting.** `setCurrentUsesFloat(x)` clamps x to 0..1 and sets uses to `round(x / UseDelta)` (half up); `setCurrentUses(n)` sets
  `n` without a limit (400 uses on a 10-use item reads 400 and 40.0 as a float). Cases: items.drain.setfloat.* (32), setuses.* (16).
- **D3 Weight with a `WeightEmpty`.** When the script has `WeightEmpty` e other than 0 the actual weight is `(Weight - e) * (uses *
  UseDelta) + e` (float); otherwise it stays the script weight. (A `ReplaceOnDeplete` item uses the same form with the replacement's
  weight; source only.)
- **D4 Use.** `Use()` takes away one use. When uses are then 0 or below: an item with `KeepOnDeplete` stays where it is with its
  weight unchanged (further `Use()` calls keep counting down: uses read -1, -2; quirk Q084); otherwise it leaves its container (the
  container's item count drops) and, for `ReplaceOnDeplete`, is replaced by another item (source only). Otherwise the weight is
  updated per D3. Cases: items.drain.use.* (28), new.* (4).

### Condition

- **K1 New** items have condition equal to `ConditionMax` of the script (Axe 13, Hammer 10, schoolbag 10, pan 10) and
  `getConditionLowerChance` equal to the script's `ConditionLowerChanceOneIn` (Axe 35, Hammer 30, schoolbag 10, pan 12).
- **K2 Setting.** `setCondition(c)` stores `c` limited to 0..max (max 13: 14 reads 13; -5 reads 0); `isBroken` is condition <= 0.
  `setConditionMax(m)` stores `m` without a limit (0 allowed, 100 allowed) and a following `setCondition` is limited by the new maximum.
  Cases: items.condition.* (52). How condition falls with use (the chance 1 in `ConditionLowerChanceOneIn` per use, repair, bag
  capacity shrinking with condition) is rolled in Java or shipped Lua and belongs to the combat, crafting and fixing specs.

### Fluid containers

Fluid definitions (categories, blend lists, colours) are the data of [fluids](../data/fluids.md). Capacities and amounts are floats in
litres.

- **L1 Capacity** is set to `max(c, 0.05)`; a container of capacity 1 with nothing in it reads amount 0, free = capacity, empty,
  not full. Cases: items.fluid.capacity.* (9).
- **L2 Adding** `addFluid(fluid, a)` does nothing when `a <= 0` (negative is treated as 0), when the container is full (amount within
  1e-4 of capacity) or when `canAddFluid` is false; otherwise adds `min(a, capacity - amount)`. A second addition of the same fluid
  adds to the same entry. Reported amount, free capacity and fullness follow L8. Cases: items.fluid.add.* (13), nearfull.* (3).
- **L3 Removing** `removeFluid(r)`: nothing when `r <= 0` or empty; else `r` is limited to the amount and taken from every fluid in
  proportion to its share (computed at the last amount read); an entry left within 1e-4 of 0 is dropped. Cases: items.fluid.remove.* (7).
- **L4 Blending** `canAddFluid(fluid)` is false when the container already holds eight kinds and the fluid is not one of them, and
  otherwise requires that for every fluid inside, each fluid's blend lists allow the other (a fluid always blends with itself):
  a whitelist allows a fluid when its fluid names (if any) include it and its categories (if any) include one of the fluid's
  categories, a blacklist allows the opposite; an **empty** list allows everything (Blood has an empty whitelist and blends with
  Water and Tainted Water, nothing else blends with Blood; quirk Q085). Measured over eleven stock fluids (Water, Bleach, Petrol, Tainted Water, Beer,
  Whiskey, Cola, Blood, Cow Milk, Honey, Coffee), container holds -> may add: Water and Tainted Water accept all but Petrol; Petrol only Petrol;
  Bleach accepts Water, Tainted Water, Bleach; the beverages (Beer, Whiskey, Cola, Cow Milk, Honey, Coffee) accept Water, Tainted Water and
  each other, not Bleach, Petrol or Blood; Blood accepts Water, Tainted Water, Blood. Cases: items.fluid.blend.* (121, every ordered pair).
- **L5 Mixtures.** `isMixture` is more than one kind inside; `getPrimaryFluid` is the kind with the largest amount (first in order on a
  tie); `getRatioForFluid` is the kind's amount over the total; `getColor` is, per channel, the sum over kinds of ratio times the
  fluid's colour, added in order. The colours are the fluid definitions' (Water 0.529, 0.808, 0.98). Mixing different colours of
  the same fluid (dyes) blends in a colour space that is not specified here (source only: LCH). Cases: items.fluid.mix.* (5).
- **L6 Transfer.** `FluidContainer.CanTransfer(source, target)` is true when both exist and differ, the source is not empty, the target
  is not full and not input-locked, every fluid of the source can be added to the target, and the total number of kinds does not
  exceed eight. `FluidContainer.Transfer(source, target, amount)` does nothing when `CanTransfer` is false; else moves `min(amount,
  source amount, target capacity - target amount)` taking from the source and adding to the target in proportion to the source's
  shares. Cases: items.fluid.transfer.* (16).
- **L7 Shrinking.** `setCapacity` to a smaller value than the contents: if the container's amount was read since its last change, every
  fluid is cut to `new capacity * (fluid amount / old capacity)` (0.8 in capacity 1 shrunk to 0.5 holds 0.4; 1.0 to 0.5 holds 0.5);
  if it was not read (the usual case after an add), nothing is cut and the stored fluid stays (the reads then show the capacity as
  the amount with the true amount still in the fluid entry). (quirk Q083.) Cases: items.fluid.shrink.* (14), shrinkread.* (6).
- **L8 Reads near full.** `getAmount` reports the capacity when the true total is within 0.001 below it or above it (a stored 0.9995 in
  capacity 1 reads 1 while `getSpecificFluidAmount` reads 0.9995); `isFull` is within 1e-4; `getFreeCapacity` is 0 when it would be
  within 1e-4 of 0. (quirk Q086.)

## Ranges and edge cases

Weight 0, negative (to 0), 49.99; capacity -5, 0, 1, 50, 51, 100, 101, 150; reduction -10, 0, 100, 150; room at exactly full, 0.005
over, 0.01 over; ten additions of 0.1; time going backwards; zero and positive food hunger; uses below zero. Save and load of these
values is the save spec's. Items made by Lua `instanceItem` get no random values in these rules.

## Randomness

None in the rules above. (Spoilage is deterministic; the chance that an item loses condition per use is rolled where it is used.)

## Lua-visible API

`instanceItem`, `ItemContainer.new`, `ItemContainer:AddItem/getItems/getCapacity/setCapacity/getEffectiveCapacity/getCapacityWeight/
getContentsWeight/getFreeCapacity/isFull/hasRoomFor/isItemAllowed/getWeightReduction/setWeightReduction/setType/isFridge/isFreezer/
getMaxWeight`, `InventoryItem:getActualWeight/setActualWeight/getWeight/getUnequippedWeight/getEquippedWeight/getContentsWeight/
getHotbarEquippedWeight/getCondition/setCondition/getConditionMax/setConditionMax/isBroken/getConditionLowerChance/getCategory/
getInventory/getMaxItemSize/getCapacity/setCapacity/getEffectiveCapacity/getInventoryWeight`, `Food:getAge/setAge/isFresh/isRotten/
isCooked/setCooked/isBurnt/setBurnt/getHungChange/setHungChange/getHungerChange/getThirstChange/getStressChange/getBoredomChange/
getUnhappyChange/getEnduranceChange/updateAge`, `DrainableComboItem:getCurrentUses/setCurrentUses/getCurrentUsesFloat/
setCurrentUsesFloat/getMaxUses/getUseDelta/Use`, `FluidContainer.CreateContainer/CanTransfer/Transfer`, `FluidContainer:setCapacity/
getCapacity/getAmount/getFreeCapacity/isFull/isEmpty/addFluid/removeFluid/canAddFluid/contains/getPrimaryFluid/getPrimaryFluidAmount/
getSpecificFluidAmount/getRatioForFluid/isMixture/getColor`, `Fluid.Get`, `IsoPlayer:getInventory/getCharacterTraits/
setPrimaryHandItem/setSecondaryHandItem/setClothingItem_Back/getInventoryWeight/getMaxWeight/isOverEncumbered`.

## Cases and harness

Case files `tests/sim/cases/items/` (generators `tests/sim/gen_items.py`, `gen_food.py`, `gen_fluids.py`, `gen_wear.py`): capacity
145, weights 46, room 95, transfer 47, food_state 204, food_weight 32, food_aging 142, food_fridge 162, fluids 194, drainable 80,
condition 52: **1,199 cases**. Golden: `.local/golden/sim/items_<file>/` (one valid run each; the runs of this session are listed in the
provenance entry). Checker: `python3 tests/oracle/sim/check_items.py` (model `model_items.py`, `model_food.py`, `model_fluids.py`,
`model_wear.py`). Harness definition: `tests/sim/harness/sim_items.toml`.

## Not covered (blocked or other specs)

- **Transfer durations and the transfer action's steps** are shipped client Lua (oracle-capabilities L4): the engine owes the numbers
  it reads, which these cases verify. Question sim.oracle.clientlua.001.
- Cooking progress and burning (needs a heat source), eating effects (body spec), world-container rules (floor limit 50, vehicle seats,
  corpses), item fading in the world (render), frozen food, electricity-supplied fridges, mixing same-fluid colours, hotbar slots.
