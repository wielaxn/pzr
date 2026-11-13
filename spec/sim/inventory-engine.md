# Items and inventories as the shipped Lua calls them: the engine half of the inventory pane, loot pane, hotbar and the item actions

Ledger ids: sim.inventory.surface.001, sim.inventory.create.001, sim.inventory.create.002, sim.inventory.create.003, sim.inventory.container.001 to .005,
sim.inventory.find.001, sim.inventory.food.moves.001, sim.inventory.hands.001, sim.inventory.worn.001, sim.inventory.attached.001, sim.inventory.drop.001,
sim.inventory.transfer.001, sim.inventory.transfer.002, sim.inventory.pane.001, sim.inventory.events.001, and the closing of sim.containers.floor.001
Tier: exact (every rule is a lookup, a sum or a list operation; the only random values are named in section CR and in the Randomness section)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/inventory-engine.md". Companions that this file does not repeat: [items-containers](items-containers.md) (weights W1 to W9,
capacity C1 to C4, room R0 to R8, food F1 to F6, drainables D1 to D4, condition K1, K2, fluids L1 to L8: 1,199 verified cases), [player-inventory](player-inventory.md)
(hand, worn and attached slots PN1 to PN11), [clothing](clothing.md) (body locations, layering and exclusion W1 to W5), [containers-moveables](containers-moveables.md) (map
containers C1 to C7, floor items F1, F2, moveables), [timed-actions](timed-actions.md) (the action engine and the first-slice actions, S2), [player-interaction](player-interaction.md)
(PJ1 to PJ9), [call-census](../ui/call-census.md) (what the interface Lua called in a live session).

Written by a spec writer who read the decompiled source (class E) for the container operations, the item factory, the event call sites and the character's worn and
attached calls, and the shipped Lua (class A) of the inventory pane, the loot pane, the hotbar and the transfer, equip, wear, drop and pickup actions. Every rule marked
**measured** was then reproduced by the probes `tests/oracle/items/s1_*.lua` (stock server, two runs, 251 observations each, 0 differences between the runs:
`python3 tests/oracle/items/check_s1.py`); a rule marked **source only** was read and not measured; **data** comes from the install's scripts or Lua data files.
Golden: `.local/golden/sim/s1_items/20261112T083205Z-6f9d7a` and `20261112T081531Z-67742e` (not committed).

## Behaviour

The interface Lua (inventory window, loot window, hotbar, tooltips, the equip, wear, transfer, drop, pick-up, eat and read actions, the clothing screens) owns the rules of
what is shown, grouped, sorted, allowed and how long it takes. The engine owns the objects it asks: **items** (made from item scripts), **containers** (an ordered list of items
with a type, a capacity and a parent), the **character's slots** (two hands, the worn list, the attached list) and the **squares' floor items**. This spec lists, for each of those
objects, the exact calls the Lua makes (the surface, section SU), the answers and the changes they make, and the events. Behaviour that the Lua decides on its own (the pane's
grouping and sort order, the transfer time, the floor limit, the stacks) is written down where it is part of the measured result so the Rust runtime can be checked against the stock,
and is marked **Lua**: the Lua runs unmodified; there is nothing to implement but the names it calls.

## Inputs

Item scripts (`DisplayCategory`, `ItemType`, `Weight`, `count`, `ConditionMax`, `OnCreate`, `Palettes`, the type-specific keys listed in [item-scripts](../data/item-scripts.md) and
[item-property-map](../data/item-property-map.tsv)); the body location and attached location definitions (Lua data files of the install: `shared/NPCs/AttachedLocations.lua`, the
body location group built by the shipped Lua, [clothing](clothing.md) W1); the world clock (`getGameTime():setNightsSurvived/setTimeOfDay` in the probes); the sandbox option
`FoodRotSpeed` and `FridgeFactor` (items-containers F3, F4); the character's traits (Organized, Disorganized, Dextrous, AllThumbs: C3 and the transfer time).

## Outputs

The state of the containers (the item lists in order), of the item objects (the container link, the equip link, the world item), of the character (hands, worn list, attached list),
of the squares (world items); the Lua events of section EV; the flags `drawDirty` and `dirty` of a container.

## Rules

### SU. The engine surface the first slice calls

- **SU1 Size (measured counts, data).** The class list of the build has 1,044 Lua-visible classes ([surface](../lua-api/surface.md)); 28 of them are item and inventory classes
  (`InventoryItem` 646 members, `ItemContainer` 292, `Food` 778, `HandWeapon` 918, `Clothing` 725, `DrainableComboItem` 677, `InventoryContainer` 660, `Literature` 682, `Radio` 687,
  `AlarmClock` 665 and the rest: the subclasses repeat every member of `InventoryItem`). A static scan of 64 files of the install's interface Lua (inventory pane, page, item, tooltip, mouse drag,
  window controls, loot window, hotbar, equipped-item panel, clothing panels, the transfer, grab, open-container, wear, unequip, equip, eat, drop, read, attach, consolidate and base
  actions, the action queue, `luautils`) finds **427 members** that these files call by name and that exist on the classes (a member count is an upper bound: the scan does not know
  the receiver). The census of a live session ([call-census](../ui/call-census.md): new game, open the inventory, hover, context menus, drag, equipment, 45 screens) saw **23 of them called
  with an almost empty inventory** (counts below). The full table with signatures, the callers' area and our implementation state is [inventory-engine-surface.tsv](inventory-engine-surface.tsv),
  generated by `python3 tests/oracle/items/surface.py` from the install. Members by class (scan): `InventoryItem` 181, `ItemContainer` 76, the character classes 38 (hands, worn, attached,
  inventory, drops), `Food` 18, `HandWeapon` 17, `Clothing` 14, `Literature` 13, the worn list 13, the attached list 10, `AlarmClock` 11, the square 7 (floor items), `InventoryContainer` 6, `Radio` 6,
  `DrainableComboItem` 5, the body location group 5, `WeaponPart` 4, `Moveable` 2. By the part of the Lua that calls: pane 331, actions 215, hotbar 67, loot 49, clothing screens 15, `luautils` 40
  (a member is counted for every area that calls it). Our classes answer **39 of the 427** on 2026-11-12 (`ItemContainer` 8, the hand setters, the weights, the condition members).
- **SU2 Always-needed members (measured by the census, any session with an inventory window).** `ItemContainer`: `AddItem`, `FindAndReturn`, `contains`, `clear`, `getItems`, `getItemsFromCategory`,
  `getType`, `getParent`, `getContainingItem`, `getOutermostContainer`, `getCapacityWeight`, `getEffectiveCapacity`, `getMaxWeight`, `isEmpty`, `isEmptyOrUnwanted`, `isExplored`, `getCustomName`, `getVehiclePart`,
  `isOccupiedVehicleSeat`, `setDrawDirty`, `removeItemsFromProcessItems`. Item members (on the subclass the item has): `getName`, `getDisplayCategory`, `getCategory`, `getUnequippedWeight`, `getInventory`
  (bags), `getVisual`, `getTex` and `getR/G/B/A` (icon and tint), `hasTag`, `isItemType`, `IsFood`, `isHidden`. Character: `getInventory`, `getPrimaryHandItem`, `getSecondaryHandItem`, `getMaxWeight`, `getWornItems`.
- **SU3 The members behind the rules below.** Every member named in a rule below is part of the surface; a member that appears in the table and in no rule is a plain read or write of an item or container
  field (a getter or setter of a script value or a flag the Lua keeps: `getDisplayName`, `setJobDelta`, `isFavorite`, `setFavorite`, `getModData`, ...) and needs only the item's data (section CR) and storage.
  The hand, worn and attached members are PN1 to PN5 and CE below; the floor members are TR5.
- **SU4 Item classes by script type (measured, all 5,092 items of the build).** The class of an item follows the script's `ItemType`: food, drainable, weapon, clothing, container, literature, key,
  key ring, weapon part, map, alarm clock, alarm-clock clothing, radio, moveable, animal, normal (a plain item with no members of its own). Category counts as in items-containers R7b; the 5,092
  scripts were all made without error (`new.all`: Item 1,663, Clothing 1,395, Food 722, Literature 559, Weapon 409, Container 308, AlarmClock 18, WeaponPart 11, Key 6, Animal 1).

### CR. Making items from scripts (`instanceItem`, `AddItem(type)`, `AddItems`)

- **CR1 Type text (measured, `new.form`, `add.*`).** `instanceItem(text)` accepts the full type `Module.Type` and the short type `Type` (the module `Base` is assumed for the short form): `Base.Apple` and `Apple`
  give the same item. The text is case-sensitive (`base.apple` gives nil). An unknown type or an empty text gives nil (no error). `Moveables.Moveable` gives an item of full type `Base.Moveable` (class and
  weight rules of containers-moveables M1); a sprite form `Moveables.<sprite name>` gives a moveable that keeps the sprite's name as its type (source only; `containers-moveables` M1 measured the sprite form
  through the moveable item API, not through this text).
- **CR2 The Empty suffix (measured).** When no script has the given name and the name ends in `Empty`, `instanceItem` looks for the script without the suffix; it succeeds only for an item that has a fluid
  container (the item is made and its fluid container is emptied): `Base.WaterBottleEmpty` and `WaterBottleEmpty` give a `Base.WaterBottle` with fluid amount 0; `Base.AppleEmpty` gives nil. `ItemContainer:AddItem(text)`
  has no such fallback: it gives nil for `Base.WaterBottleEmpty`.
- **CR3 Ids (measured: 3,000 items, no repeat).** Every new item has a random positive whole-number id between 1,233,423 and 2,147,483,646 (drawn per item; not a counter, not unique by construction). The id is
  the identity that the container's id lookups and the network use (CO9). A container refuses a second item with an id it already holds (CO1).
- **CR4 Defaults of a new item (measured on 19 kinds; `new.common`).** Condition equals the script's `ConditionMax` (10 when the script has none; Generator 100); `getCount` is the script's `count` (Nails 5, everything
  else measured 1); not favourite; no container (`getContainer` nil); no world item (nil); attached slot -1 and slot type nil; job delta 0; not equipped, not worn; mod data empty unless the script gives default values
  or the creation hook (CR6) writes some; food age 0 and heat 1; drainable uses equal the maximum (D1); a fluid container item holds its script's fluid (WaterBottle 1 of 1 litre, PetrolCan 10 of 10).
  Weights follow items-containers W1 to W9; the weight of a fluid container item includes the fluid (W2). Every script key maps to one item field by [item-property-map](../data/item-property-map.tsv);
  the type-specific classes read the keys of their own type (the lists in [item-scripts](../data/item-scripts.md)).
- **CR5 `setActualWeight` is honoured only where the weight is a stored value (measured, `weight.set`: set to 7).** A plain item (Nails), a bag (Schoolbag: unequipped weight 7, `getWeight` stays 1) and a piece of clothing
  (T-shirt: unequipped and `getWeight` both 7) take it. A weapon (Hammer, Plank: a plank is a weapon in this build) and a food (Apple) keep their own computed weight (weapon: the script weight plus the attached parts;
  food: items-containers F5).
- **CR6 The creation hook (measured, `hook.result`; data: counts by function below).** When the item's script has an `OnCreate` key naming a Lua function, the function is called with the new item after the item is made and
  configured, on the game's main thread (the server's main thread in the probes), and the item is then flagged initialised (`isInitialised` true). Items made on another thread are initialised later (source only). The functions
  of the stock scripts (data, counts of items): `ItemCodeOnCreate.onCreateSubjectBook` 122, `onCreateRecipeMagazine` 84, `onCreateSubjectMagazine` 50, `Fishing.onCreateFish` 20, `onCreateIDCard` 10, `onCreateRandomColor` 8,
  `onCreateGasMask` 6, `onCreateMonogram` 4, `onCreateHairDyeBottle` 3 and the rest of the 61 functions (367 items in all) on 1 or 2 items each. Measured results: `Base.Newspaper` and `Base.Magazine` get mod data (`collectibleKey`, `literatureTitle`) and a name with a random
  title and date ("Old Newspaper: Paducah Post", "Jokes & Jokes: December 1970"); `Base.BookCarpentry1` gets its title (pages 220); `Base.FishingRod` gets mod data `fishing_HookType`, `fishing_LineType`; `Base.Hat_GasMask` gets
  `filterType`, `usedDelta`. The engine owes the call and the item methods the functions use (the item's mod data table, `setName`, `setNumberOfPages`, ...); the functions are shipped Lua.
- **CR7 What is random at creation (measured).** The item id (CR3); the tint of a clothing item (100 distinct tints in 100 T-shirts, one texture choice); the key id of a padlock (50 of 50 distinct; a plain key has one fixed value
  in the sample); the title and date of newspapers and magazines and the name on an ID card (60 of 60 distinct) through the hook (CR6); the palette of an item whose script lists `Palettes` (one drawn by the engine, uniform;
  source only). Not random in the samples: condition (1 distinct value in 50 hammers and 50 T-shirts), the channel of a radio and the map of a map item (1 distinct in 60). A drawn value is compared as a distribution, never by sequence.
- **CR8 `AddItem(text)` makes the item and puts it in the container (measured, CO2); `AddItems(text, n)` makes n items and returns them as a list (5 gives a list of 5); `AddItems(item, n)` makes n NEW items of the same full
  type and does not add the given item (5 + 3 items in the container).**

### CO. Container operations

Containers are the player's inventory, a bag's inner container, a free container (`ItemContainer.new()`, CO11), a map object's container and the floor container the Lua builds (`ItemContainer.new("floor", nil, nil)`:
type "floor", capacity 50, effective capacity 50, maximum weight 50, not explored, no parent).

- **CO1 `AddItem(item)` (measured).** Returns the item. If the item is in another container it is removed from there first (the old container's list shrinks, its flags are set; the food ageing of CO10 applies). The item then
  appends to this container's list and its container link is this container. Refusals: a nil item (returns nil); an item that already is in this container by id (returns the held item, nothing changes: adding the same object twice
  leaves one entry); an item that contains this container, directly or higher up (a bag into its own inner container, an outer bag into the inner bag's container: both return nil and change nothing). **There is no room,
  weight, accept-rule or type check** (items-containers R6): the callers (the Lua) check `hasRoomFor` and `isItemAllowed` first.
- **CO2 `AddItem(text)` (measured).** Makes the item (CR1; nil for an unknown text, a lower-case text, an empty text or an Empty-suffix text without a script of that name), appends it, sets the container link; a food added this way
  takes the container's temperature as its heat (source only). It does **not** age anything (CO10) and does not call the item's "added" step.
- **CO3 Order (measured: `find.order`).** `getItems()` is the container's own list in insertion order. A removal keeps the order of the rest. An item moved to another container appends at the end of that list. The list that
  `getItems()` returns is the live list (source only): the pane reads `size()` and `get(i)` (0-based) and rebuilds its own view when the flag of CO6 is set.
- **CO4 `Remove(item)` (measured).** Removes that item (identity); its container link becomes nil; removing an item that is not in the list does nothing. On a character's own inventory it first clears every hand that holds the item
  (measured: primary hand nil afterwards; the hand events of CE1 fire) and leaves a worn item worn (clothing W4: worn count stays 1). `DoRemoveItem(item)` removes the item and clears the link but **does not touch the hands** (measured:
  a bat in the primary hand stays there after `DoRemoveItem`); it is what the shipped transfer calls. `DoAddItem(item)` and `DoAddItemBlind(item)` are `AddItem(item)` (source only; the shipped transfer to the floor calls `DoAddItemBlind`). `removeItemWithID(id)` removes the item with that id from this container only and returns true (measured), `removeItemWithIDRecurse` also searches inner bags.
- **CO5 Removing by type text (measured; quirk Q332).** `Remove(text)` takes the first item whose **short** type equals the text (`Hammer` removes a hammer; `Base.Apple` removes nothing: the full type does not match here, measured).
  `RemoveOneOf(text)` and `RemoveOneOf(text, inBags)` match the short or the full type (a full-type text works); with `inBags` true it also searches inner bags in list order. For an item with **more than one use** (a drainable; a food counts
  its hunger in hundredths as uses: a fresh Apple has 16) the call takes away one use and the item **stays in the list**; `Remove(text)` also clears that item's container link at the same time (measured: a candle with 333 uses read 332 uses,
  `contains` true, container link nil; a fresh Apple with 16 uses read 14 after one `Remove("Apple")` and also stayed listed with the link cleared: the use count of a food is derived back from its rounded hunger, so one use less can read two less). `RemoveOneOf` takes the use and
  **keeps** the link (measured: Apple and Candle both still linked to the container). An item with one use or none (a hammer) leaves the list. `RemoveAll(text)` removes every item whose short or full type equals the text and returns the removed items as a list; `RemoveAll(text, n)`
  stops after n (measured: 5 nails, `RemoveAll("Nails", 2)` returns 2, 3 stay; the full-type form removes the rest). `clear()` and `removeAllItems()` empty the list (`isEmpty` true).
- **CO6 The two flags (measured: `flags.*`).** A free container starts with `isDrawDirty` true and `isDirty` true. Adding or removing an item sets both (the test sets them to false first and sees true after the add and after the remove).
  `setDrawDirty(false)` is the Lua's acknowledgement: the pane polls `isDrawDirty()` every frame and rebuilds (and then clears the flag) when it is true. The transfer, the hotbar and many item actions set it themselves.
  `isDirty` is the sync flag of the network layer (source only for its use). No Lua event fires from a container operation (measured: none of OnContainerUpdate, OnClothingUpdated in any of the add and remove probes).
- **CO7 Finding by type text (measured, source for the order).** A type text matches an item when: the text has no dot and equals the short type; or the text has a dot and equals the full type or the short type. A text with `/` is a list of
  alternatives (`Hammer/Axe`, no spaces), and `Type:Food`, `Type:Weapon`, `Type:AlarmClock` match the class of the item (measured: `findItem("Axe/Apple", true, false)` gives the axe, `("Apple/Axe", …)` the apple: the alternatives are tried in the order written, each over the whole scope; `Type:Food` gave the apple, `Type:Weapon` the first weapon; `contains("Axe/Nope", true)` true). `contains(text)` and `containsType(text)` search this container
  only; `contains(text, true)` and `containsTypeRecurse(text)` search the inner bags too, at every depth, this container's own list first, then each inner bag in list order, each bag the same way (source only for the order;
  measured: an axe in a bag is found with the bag flag and not without it). `contains(item)` is identity. **Broken items:** the two-argument forms skip items with condition 0 or less; the three-argument form
  `contains(text, inBags, includeBroken)` and `findItem(text, inBags, includeBroken)` count them when the third argument is true (measured: a container with one broken hammer: two-argument false, three-argument with true gives the hammer).
  The parameter is called `ignoreBroken` in the Lua-visible signature and means the opposite.
- **CO8 The finder family (measured for the starred forms; the rest source only).** `getFirstType*`, `getFirstCategory*`, `getFirstTag*`, `getFirstEval*`, `getSome*(…, count)`, `getAll*`, `getCount*`, `getItemCount*`, `getNumberOfItem*`,
  `getItemsFromType`, `getItemsFromFullType`, `getItemsFromCategory`, `FindAndReturn*`, `Find*`, `getBest*`, `containsTag*`, `containsEval*` and their `Recurse`, `Eval` and `EvalArg` variants (about 150 names, 76 of them in the scanned
  Lua) are one search with three choices: the match (type text, category text, tag, a Lua predicate function with or without an extra argument), the scope (this container only, or this container and all inner bags: `Recurse`), and the result (the
  first match, up to n matches, all matches, a count, a yes or no, the best by a Lua comparison function or by the highest condition). Measured on a container with 2 apples, a schoolbag holding a hammer, an apple, an axe and a second schoolbag
  with one apple: `getAllType("Apple")` gives 2, `getAllTypeRecurse` 4, `getCountType` 2, `getCountTypeRecurse` 4; `getFirstType("Base.Apple")` works (full type); `getFirstTypeRecurse("Axe")` finds the axe in the bag, `("Nope")` gives nil;
  `getItemCount("Base.Apple")` 2, with the bag flag 4; `getNumberOfItem("Apple")` 2, `getNumberOfItem(text, false, true)` 3 (one level of bags only); `getItemsFromCategory("Food")` 2 (this container only); `getFirstCategory("Container")` the schoolbag;
  `getFirstCategoryRecurse("Weapon")` the hammer in the bag; `getAllCategoryRecurse("Weapon", list)` hammer, hammer, axe (this container's own hammer first, then the bag's items in list order); `getBestCondition("Hammer")` the hammer with the highest condition (condition 7 of 3, 0, 7); `getFirstTag`/`containsTag` take a tag value (`ItemTag.KEY_RING`) and gave false and 0 for no match.
  The Lua predicate and comparison variants call the Lua function with the item (and the extra argument) and use its truth value; the engine owes the call. Measured (`eval.*`, a counting predicate over a hammer, a schoolbag, an apple and, inside the bag, a hammer and an axe): the predicate is called in list order and the search stops at the first match
  (`getFirstEval` saw only the hammer; `containsEval` saw hammer, bag, apple); a `Recurse` variant calls it on this container's whole list first and then on the bag's items (`getFirstEvalRecurse` for the axe saw hammer, bag, apple, hammer, axe); `getAllEvalRecurse` saw all five and returned 2 hammers; `getCountEval` is not recursive (1 hammer, saw three items);
  `getSomeEvalRecurse(pred, 1)` stopped after the first hammer; `getFirstEvalArg(pred, arg)` passes the argument as the second parameter; `getBestEvalRecurse(pred, compare)` returned the hammer (over the axe) for a comparison that returns -1 when the first type text is less than the second and 1 otherwise; **an error raised in the predicate does not reach the caller**: the call returned nil with no error (the engine's protected call swallows it).
- **CO9 Ids (measured).** `getItemWithID(id)` finds an item of this container only and gives nil for an item inside a bag; `getItemWithIDRecursiv(id)` (the name is spelled so) searches inner bags; `containsID(id)` is the same test as
  `getItemWithID`; `getItemById(id)` is the 64-bit form used by the vehicle and the network code (source only).
- **CO10 Where an item is (measured: `where.*`, `obj.nesting`).** `item:getContainer()` is the container whose list holds it (nil when none). `container:getParent()` is the character for a character's own inventory and nil for a bag's inner
  container; `getContainingItem()` is the bag item for an inner container; `getCharacter()` is the character (inventory) or nil; `getOutermostContainer()` follows the chain of bags upwards to the container that is not inside an item
  (an item in a bag in the inventory: the inventory); `isInCharacterInventory(character)` is true for the inventory and for every bag inside it at any depth; `isInside(item)` is true when the item is the bag whose inner container this is, or a bag higher up the chain of bags
  (limited to 16 levels), and false for an item that is merely inside this container (measured: false for `bagc:isInside(bag2)` with bag2 inside bagc; source for the levels); `isInCharacterInventory` also follows at most 16 levels;
  `containsRecursive(item)` is true for an item at any depth (measured true). `getType()`: "none" for a free container and for a character's inventory, the item's type name for a bag (`Bag_Schoolbag`), the tile's
  type for a map container, "floor" for the floor container; `setType` changes it and `isFridge`/`isFreezer` follow the type (items-containers F4). `getMaxWeight()` is the character's maximum carried weight for a character's own inventory (8 for a new
  character, body-skills S1) and the container's capacity otherwise (50 for a free container, 77 after `setCapacity(77)`); `getCapacity` and `getEffectiveCapacity` follow items-containers C1 to C3.
- **CO11 Constructors (measured).** `ItemContainer.new()`: type "none", capacity 50, no parent, no square, no containing item, draw dirty and dirty true. `ItemContainer.new(name, square, parent)`: type = the name, parent and source square as given
  (`"kitchen"` with a square and a player gives type "kitchen", capacity 50, `getParent()` the player, `getSourceGrid()` the square); with nil square and nil parent it is the floor container of the Lua when the name is "floor".
  `ItemContainer.floatingPointCorrection(x)` is items-containers R0 and is called by the Lua.
- **CO12 Food ages when it changes container (measured: `age.*`; corrects items-containers F3).** A food's remembered "last aged" time starts **unset**, not at its creation. The first call that ages it only sets the time (nothing is added): a food made
  by `instanceItem`, left loose for a day and then added to a container reads age 0. Putting a food into a container with `AddItem(item)` and taking it out of a container with `Remove`/`AddItem` to another one ages it first by the time since the last
  aging, in the container it is leaving (rules F3 and F4: the fridge factor 0.2 for a free container of type fridge, the rot speed option). Measured (FoodRotSpeed 1, day length unchanged): apple added to a box at day 2, removed at day 3: age 1.0; added to a box at day 3, moved to a
  fridge at day 4: age 1.0, taken out at day 6: age 1.4 (the two days in the fridge count 0.2 each); a food added with `AddItem(text)` and read two days later without any aging call: age 0 (the world's item update ages it; items-containers F3).
  A food that was never added to a container is not aged by `updateAge` the first time either (age stays 0, the time is set).

### CE. The character's slots (extends player-inventory PN1 to PN8, measured on script-made players)

- **CE1 Hand events and links (measured: `hand.*`, `two.*`; run s1 probe 3).** `setPrimaryHandItem(item)` fires `OnEquipPrimary(player, item)`; the item's equip link (`getEquipParent`) becomes the player and `isEquipped(item)` is true; the animation
  variable `Weapon` reads `1handed` for a bat. Putting a different item in the primary hand while the old one is in neither hand clears the old item's equip link (nil); while the old item is also in the secondary hand its link stays. Setting a hand to an item
  that is already in the other hand fires only the event of the hand set. A two-handed weapon in the primary hand and another item in the secondary hand stay (the engine does not move the other hand: PN1). `removeFromHands(item)` always returns true,
  clears each hand that holds the item and fires `OnEquipPrimary(player, nil)` and/or `OnEquipSecondary(player, nil)` once per hand cleared (a knife in both hands: both events); an item in no hand: returns true, no event, no change; the variable `Weapon`
  is the empty text after the primary hand is cleared.
- **CE2 Worn list (measured: `worn.*`).** `getWornItems()` is the list in layering order ([clothing](clothing.md) W1: shoes, T-shirt and hat worn in that order read hat, T-shirt, shoes) with `size()`, `get(i)` (0-based) giving an entry with
  `getLocation()` and `getItem()`, and `getItem(location)`. `getWornItem(location)` gives the item at a location or nil. **A location is an object, not a text**: the Lua passes `item:getBodyLocation()` or a constant of the class table `ItemBodyLocation`
  (`ItemBodyLocation.HAT == hat:getBodyLocation()`: true; the text of a location reads `base:hat`); `setWornItem("base:hat", item)` with a text raises "No implementation found for function: setWornItem". `setWornItem(location, item)` replaces what is at
  the location (the old item stays in the inventory unless it no longer fits: CE3) and applies the layering and exclusion of clothing W2; `setWornItem(location, nil)` and `removeWornItem(item)` remove (removing an item that is not worn does nothing;
  the item stays in the inventory); `removeWornItem(item, false)` is the same without the drop of CE3; `clearWornItems()` empties the list; `isEquipped(item)` is true for a worn item and for an item in a hand, `isEquippedClothing(item)` for a worn item, `item:isWorn()` is
  true while worn and false after removal. No Lua event fires from these calls on the server for a script-made character (measured: no OnClothingUpdated, OnEquip* from wear and remove); the engine recomputes the speed, vision, hearing and discomfort
  modifiers of the worn list on the server after a change (source only) and the Lua actions trigger `OnClothingUpdated` themselves (EV3).
- **CE3 A replaced item that no longer fits is dropped (measured; extends PN4).** Wearing an item over a worn one at the same location when the player's inventory is over its capacity (60.3 carried of 50): the old item is removed from the
  inventory and lies on the floor of the player's square (floor count 1, `shoes_in_inv` false); with room it stays in the inventory (carried 3.3). The drop is made for a player on the server or in single player, never on a pure client.
- **CE4 Attached items (measured: `attach.*`).** `initAttachedItems(groupName)` makes the character's attached list for a group of locations (the Lua data file `shared/NPCs/AttachedLocations.lua` defines the group `Human`: 53 locations such as
  `Belt Left`, `Holster Right`, `Axe Back`, `Knife Left Leg`); a script-made character has an empty group until it is called (`setAttachedItem` then does nothing and `getAttachedItems():size()` is 0). `setAttachedItem(location, item)` with a
  known location stores it (`getAttachedItem(location)` gives it; `size()` 1; the item stays in the inventory), with an unknown location nothing is stored; `removeAttachedItem(item)` clears it. The item fields the hotbar writes
  (`setAttachedSlot`, `setAttachedSlotType`, `setAttachedToModel` and their getters) are plain storage: they keep their value after the attachment is removed (slot 1 stays 1). The carried weight counts an attached item at 0.7 of its weight (measured again:
  an axe of 3 reads 2.1; items-containers W6). For a local player `setAttachedItem` also fires `OnClothingUpdated(player)` (source only).
- **CE5 Drop calls (measured: `drop.*`).** `dropHeavyItems()` with a pack in the primary hand and `dropPrimaryHandItem()` with a bat there: the item leaves the hand and the inventory and lies on the player's square; the events in this order:
  `OnEquipPrimary(player, nil)`, `OnContainerUpdate()` (no argument), `onItemFall(item)`. Several items stack on one square (the pack and the bat). The drop of the hand items at death and the network forms are player-inventory PN6, PN7.

### TR. Moving an item: the shipped transfer action (Lua) on the engine's operations

The move of an item between two containers is the shipped action class run by the queue. **It is Lua.** The engine owes the calls below with the answers below; the numbers in this section are what the stock's Lua computed on the server for a script-made
player (probe `s1_transfer.lua`, the action built with its own constructor and its own validity test, the move made by its own transfer function).

- **TR1 What the move calls (data: the Lua).** For two containers and one item: `getType`, `isInCharacterInventory(character)`, `getCapacityWeight`, `getMaxWeight`, `getEffectiveCapacity(character)`, `contains(item)`, `hasRoomFor(character, item)`, `isItemAllowed(item)`,
  `isRemoveItemAllowed(item)`, `isExistYet()`, `isVehicleSeat()`, `getParent()`, `isInside(item)`, `getContainer()` of the item, and the item's `getActualWeight`, `getUnequippedWeight`, `isFavorite`, `getID`, `getFullType`, `getCategory`; for the move itself `DoRemoveItem` on the
  source, `AddItem` on the destination (`DoAddItemBlind` for the floor), `removeAttachedItem`, `removeFromHands`, `removeWornItem(item, false)` and the global `triggerEvent("OnClothingUpdated", character)` when the item was worn or held; afterwards `setDrawDirty(true)`,
  `setHasBeenLooted(true)` on both containers. `ItemContainer.chainContainsContainingItem(container, id)` (a static call) guards a move of a bag into its own contents (the move then does nothing).
- **TR2 The time of one transfer (measured: 44 constructor results).** `maxTime` is computed by the constructor from the item's `getActualWeight` w (limited above to 3), the two containers and the character: a base of 120; 50 instead when the source is the character's own inventory and the destination is
  outside the character's inventory tree, and when the source is outside it and the destination is inside it (a move from a bag to the inventory, from the inventory to a bag and between two outside containers keep 120); times w; times the destination's fill ratio (the destination container's carried weight over its maximum weight, only when the source is
  the character's own inventory and the destination is a container inside the character's inventory tree; 1 otherwise; at least 0.4 and with no upper limit); times 0.1 when the destination is the floor and the source is the inventory, 0.2 when the destination is the floor and the source is outside the character's inventory tree;
  times 0.5 for the trait Dextrous and 2 for All Thumbs or awkward gloves; an explicit time argument replaces it; a favourite item dropped outside the inventory takes 0; a character with the instant-action flag takes 1; in a multiplayer client the time is -1 until the server answers.
  Measured with Nails (weight set to the listed value): inventory to a bag in the inventory 4.8 for w 0.1 (120 x 0.1 x 0.4) and 144 for w 3 and for w 8 (clamped); to the floor 0.5 for 0.1 and 15 for 3 and 8; inventory to a crate and crate to inventory 5.0 for 0.1 and 150 for 3 and 8; bag to inventory
  12 for 0.1 and 360 for 3 and 8; floor to inventory 5.0 and 150; fill ratio: a bag holding 6 items of weight 2 (ratio 0.8) and a candidate of weight 1: 96; holding 9 (ratio 1.2): 144; empty bag 48 (ratio floored at 0.4); the explicit time 10 gives 10; Dextrous halves (24 against 48) and All Thumbs doubles (96); a
  favourite item to the floor 0, to a bag 48. Also set by the constructor: `stopOnRun` true; `stopOnWalk` false for inventory to bag, bag to inventory and inventory to floor, true for any move that touches a container outside the character's inventory (crate, floor to inventory); `loopedAction` true, one queued item. The pick-up of a Nails item from the floor: 2.5 (weight 0.05 x 50).
- **TR3 What a move does (measured: `move.*`).** Inventory to bag: the item is in the bag's list and out of the inventory's, `getContainer` is the bag's inner container; bag to inventory the reverse; a move whose destination already holds the item does nothing. A held item moved out of the character's
  inventory leaves the hand (primary nil). A worn item moved into a bag leaves the worn list (worn count 0). The move checks `isValid` first: it is true for a destination that already holds the item (the Lua treats it as done), true for the same container (an oddity of the Lua: `move.valid_same` true), false when the destination has no room
  (a bag of capacity 15 holding 60: false). Validity is not re-checked by the transfer function itself.
- **TR4 Room tests are the engine's (measured in items-containers R1 to R7).** `hasRoomFor(character, item)` is called with the item's unequipped weight and includes the rules R4 (held bag), R5 (maximum item size) and the accept function R7; the floor is not tested by `hasRoomFor` (TR5).
- **TR5 The floor limit of a drop (closes sim.containers.floor.001; Lua, measured: `floor.*`).** A drop to the floor container picks a square: the character's own square if the square is a solid floor, not a solid object, reachable (no blocked or window edge, same stairs state) and has room for the item; otherwise the first of the eight
  squares around, scanned from the north-west one row by row (dy -1 to 1, dx -1 to 1), that passes the same tests; otherwise the drop is refused. **Room on a square:** let `T` be the sum of the unequipped weights of every item lying on the square (a bag counts with its contents: a schoolbag of weight 1 holding 6 gave 7), `c` the destination
  container's effective capacity (50 for the floor container), `w` the item's unequipped weight (an item that is itself already lying on this square or inside a bag lying on it is taken out of `T` first). The square has room when `T < c` **and** (`fpc(T) + w <= c` **or** `w >= c`). So an item weighing 50 or more can be dropped on any square whose total is under 50, however much is there
  (measured: 30 on the floor plus 70: dropped on the same square; 108 lying there after 48 plus a 60 item), and nothing at all can be dropped on a square with 50 or more (measured: 50 on the floor, candidates 0.01 and 60: both moved to the neighbour at (-1,-1)).
  Measured boundaries (T on the floor, candidate): 49.5 + 0.5 accepted here; 49.5 + 0.51 next square; 40 + 10 here; 40 + 10.001 next; 0 + 50 and 0 + 50.01 here; a total of 49.99 (stored as the float 49.9900016784668) + 0.01 refused (the float sum is 50.0000016). The result is the client's drop
  limit; the engine's floor container accepts everything (containers-moveables F2), and `AddWorldInventoryItem` itself checks nothing (F1).
- **TR6 Picking up from the floor (measured: `pickup.*`).** The world object of the item is removed from its square, the item's world item link becomes nil, and the item is added to the destination; `getTotalWeightOfItemsOnFloor` drops by the item's weight. Adding to the floor: the item is added to the floor container's list without link, then the Lua calls the square's
  `AddWorldInventoryItem(item, x, y, z)` which gives back the item, stores a world object holding it (`item:getWorldItem()` is that world object, `getWorldObjects():size()` grows by 1) and sets the position the Lua computed (a random place in the square: `ZombRandFloat(0, 1)` for x and y, or 0.3 to 0.7 with the option "drop items on the square centre", z from the square's apparent height: Lua).
  A generator or a corpse added this way becomes an object or a body instead of a world item (source only).

### EV. Events

- **EV1 `OnEquipPrimary(player, item or nil)` and `OnEquipSecondary(player, item or nil)` (measured).** Fired inside the hand setters, after the hand holds the new value and before the hand models are rebuilt and `Weapon` is set, once per change of a hand (not when the same item is set again). `removeFromHands` and the drops fire them with nil.
- **EV2 `OnContainerUpdate` (measured: with no argument from the drop calls; source for the rest).** A container operation (CO1 to CO5) fires no event. The event is the interface's "something around the player changed" signal and is fired by world-side changes: with no argument by the drop calls, a vehicle's container list changing,
  a door, curtain, thumpable, tree or washer changing, a corpse being added (it passes the square or the body); with the square or the object as argument by the network packets that add or remove a map item and by the dead body and falling clothing code. The pane's own handler `ISInventoryPage.OnContainerUpdate` marks the page dirty.
  The engine owes the event name and its call sites as the other specs name them (doors, vehicles); for the first slice: the drop calls (CE5) and the shipped actions that trigger it themselves.
- **EV3 `OnClothingUpdated(player)` (source only, call sites; the Lua listeners are the hotbar, the character screen, the make-up window).** Fired by the shipped Lua after unequipping, cutting hair, trimming the beard, make-up, and by the transfer for a worn item; by the engine for a **local** player when an attached item changes (hotbar), when a hole, a patch, blood or dirt is added to
  clothing, when a hat falls off, and when a character is dressed from an outfit. The wear action itself does not trigger it (the Lua listeners rely on the engine's own call for the visual changes).
- **EV4 `onItemFall(item)` (measured, with the drop calls) and `OnRefreshInventoryWindowContainers(page, phase)` (fired by the Lua page, phases "begin", "beforeFloor", "buttonsAdded", "end").** The second is a Lua-to-Lua event and needs only the global `triggerEvent`/`Events` machinery.

### PA. What the pane sees (Lua; measured result for the comparator)

- **PA1 Order and grouping (Lua).** The pane reads the container's list (CO3), builds one entry per distinct displayed name (`getName(player)` with prefixes "equipped:", "hotbar:", "keyring:" for equipped, hotbar-attached and key-ring items), counts items and sums `getUnequippedWeight`, and sorts the entries
  with the comparator of its current sort mode. The default grouping and the four sorts (name ascending and descending, category ascending and descending; weight) put equipped entries after the others (`equipped` true sorts later) and compare names with the library function `string.sort(a, b)`.
- **PA2 `string.sort(a, b)` (measured, `string.sort`).** The engine's string library has a `sort` function: it is true when `a` is greater than `b` by comparing the strings' 16-bit units from the left, so it is case-sensitive and orders by code unit (`"B"` before `"a"`; `"é"` as the two bytes 195 169 is greater than `"z"`; a prefix is less than the longer string): `("a","b")` false, `("b","a")` true, equal strings false, `("B","a")` false,
  `("ab","abc")` false, `("","a")` false. Because the pane's comparators use `not string.sort(a, b)` an equal name is "not greater" (true); two distinct entries never have equal names. For weight and category sorts, ties between different names are broken by the order in which the Lua's own table iteration produced them (the Lua table's `pairs` order), which is not an engine rule and may differ.
- **PA3 The pane needs no engine ordering beyond CO3 and the names of SU2.** Nothing in the pane sorts by item id or by insertion time.

## Corrections to earlier specs

- **items-containers F3 ("its creation moment at first")** is wrong for the first aging: the remembered time starts unset and the first aging call sets it without adding age (CO12). The aging cases of items-containers (142 verified) add the food to a container before the clock moves and are consistent with this.
- **items-containers R7b / W1 examples that use `setActualWeight` on a weapon** (a plank, a hammer): the weapon keeps its script weight (CR5); the verified cases use plain items.
- **containers-moveables F2** says the floor limit of 50 belongs to the client's drop action: confirmed and written down in TR5.

## Quirks

- **Q332** `Remove(text)` and `RemoveOneOf(text)` of an item with more than one use take a use away and leave the item in the list; `Remove(text)` also clears its container link (CO5).

## Ranges and edge cases

Empty container, nil item, nil text, an item that contains its container, the same item twice, a broken item in a search, an unset aging time, a hand cleared twice, a location that is a text, an unknown attached location, a drop with all nine squares full (refused: the Lua's square search finds nothing and the transfer is invalid; not measured with nine
full squares, source from the Lua), a stack of items of weight 0.05 (the transfer merges up to 20 small items of one type into one action: timed-actions TA rules).

## Randomness

Item ids (uniform over 1,233,423 to 2,147,483,646), clothing tints, the padlock key id, the hook-drawn titles and names (CR7); the position of a dropped item inside its square (Lua: uniform 0 to 1 per axis, or 0.3 to 0.7 with the option). Everything else is deterministic.

## Lua-visible API

Names the first slice owes (signatures in [inventory-engine-surface.tsv](inventory-engine-surface.tsv)): `instanceItem`, `ItemContainer.new`, `ItemContainer.floatingPointCorrection`, `ItemContainer.chainContainsContainingItem`, `ItemContainer:AddItem/AddItems/DoAddItemBlind/Remove/DoRemoveItem/RemoveAll/RemoveOneOf/removeItemWithID/clear/removeAllItems/contains/containsType/containsTypeRecurse/containsID/findItem/getFirst*/getAll*/getSome*/getCount*/getItemCount*/getNumberOfItem/getItemsFrom*/getBest*/FindAndReturn/Find/FindAll/getItems/isEmpty/isEmptyOrUnwanted/getType/setType/getParent/getContainingItem/getOutermostContainer/getCharacter/getSourceGrid/getMaxWeight/getCapacity/getCapacityWeight/getEffectiveCapacity/hasRoomFor/isItemAllowed/isRemoveItemAllowed/isInCharacterInventory/isInside/isExistYet/isDrawDirty/setDrawDirty/isDirty/setHasBeenLooted/getItemWithID/getItemWithIDRecursiv/getItemById`,
`InventoryItem:getContainer/getEquipParent/getID/getName/getDisplayName/getDisplayCategory/getCategory/getType/getFullType/getModule/getCount/isFavorite/setFavorite/getModData/getWorldItem/setWorldItem/getAttachedSlot/setAttachedSlot/getAttachedSlotType/setAttachedSlotType/getAttachedToModel/setAttachedToModel/isEquipped/isWorn/getJobDelta/setJobDelta/getActualWeight/setActualWeight/getUnequippedWeight/getEquippedWeight/getHotbarEquippedWeight/getContentsWeight/getBodyLocation/canBeEquipped/isInitialised/hasTag/isItemType/isHidden/IsFood`,
`IsoGameCharacter:getInventory/getPrimaryHandItem/getSecondaryHandItem/setPrimaryHandItem/setSecondaryHandItem/removeFromHands/isEquipped/isEquippedClothing/getWornItems/getWornItem/setWornItem/removeWornItem/clearWornItems/getAttachedItems/getAttachedItem/setAttachedItem/removeAttachedItem/initAttachedItems/dropHeavyItems/dropPrimaryHandItem/dropHandItems`,
`WornItems:size/get/getItem` and its entries' `getLocation/getItem`, `ItemBodyLocation` (class table of constants), `IsoGridSquare:getWorldObjects/getTotalWeightOfItemsOnFloor/AddWorldInventoryItem/removeWorldObject/TreatAsSolidFloor`, `string.sort`, the global `triggerEvent`, the events `OnEquipPrimary`, `OnEquipSecondary`, `OnClothingUpdated`, `OnContainerUpdate`, `onItemFall`, `OnRefreshInventoryWindowContainers`.

## Harness

Probes `tests/oracle/items/s1_container_ops.lua`, `s1_item_creation.lua`, `s1_equip_wear.lua`, `s1_transfer.lua` (the four joined, one server session with a protocol bot: `python3 tools/oracle/sim.py --script ... --id s1_items --bot --fast-stop`), checker `python3 tests/oracle/items/check_s1.py [--ours FILE]`,
surface table `python3 tests/oracle/items/surface.py`. The ledger rows are in `spec/ledger/gameplay.tsv`. Our side: the same four files run through our Lua host with a `ctx` (`player()`, `emit`, `tick`), its lines compared by the checker.

## Coverage ledger

Examined: container add, remove, find, counts, order, flags, ids, constructors, item creation and its randomness, the creation hook, hands, worn list, attached list, drops, the shipped transfer (time, validity, move, floor limit, pick-up), the events, the pane's comparator, the surface and its counts.
Not examined (listed in QUESTIONS.md): the clients' own calls of `setWornItem` (events on a local player, no client run); the world container objects (S3); `Radio`, `Key`, `Literature`, `AlarmClock`, `WeaponPart`, `Moveable` members beyond the getters (item-type specs and S3); item mod data sync; the hotbar's own slot rules (Lua: ISHotbar);
transaction packets of multiplayer transfers (protocol specs); vehicle seat and trunk rules (vehicles spec); trading; stacking of the pane beyond PA1; `getName(player)` texts (translations).
