# World containers and floor items: which container belongs to an object, which ones the loot window lists, how a container is opened, what lies on the floor, how it is picked up and when it disappears

Ledger ids: sim.world.container.find.001, sim.world.container.list.001, sim.world.container.open.001, sim.world.floor.object.001, sim.world.floor.pickup.001, sim.world.floor.remove.001, sim.world.container.corpse.001 (`spec/ledger/gameplay.tsv`)
Tier: exact (every rule here is a lookup, a threshold or a list order; the one random quantity is the place of a dropped item inside its square)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/world-containers.md and spec/sim/world-interaction.md". Companions: [containers-moveables](containers-moveables.md) (what a container sprite makes: C1 to C7, floor items F1, F2),
[inventory-engine](inventory-engine.md) (the container and item operations: CO1 to CO12, the drop square TR5, the pick-up TR6), [timed-actions](timed-actions.md) (the transfer, drop and grab actions: TA30 to TA45, TA54), [items-containers](items-containers.md) (weight, room),
[loot-spawning](loot-spawning.md) (when a container is filled: LT1 to LT7), [items-on-surfaces](../render/items-on-surfaces.md) (where a floor item is drawn), [sync-items](../protocol/sync-items.md) (K41 removal, corrected here), [world-interaction](world-interaction.md) (the keys, the picking and the world menu that start the actions below).

Written by a spec writer who read the decompiled source (class E) and the shipped Lua for the questions below and ran the stock **client** (solo world, motion harness, scratch profile, hidden display, silenced) for the loot window and the menus.
Rules are marked **measured** (a stock run reproduced them; run ids in the provenance entry), **data** (the shipped Lua, which our engine runs unchanged, so the engine owes only the names it calls), **source only** (read, not reproduced).
No code or comment of the original is quoted; names are Lua-visible names (class D) or tile and script keys.

## Behaviour

A map object holds its containers (a counter, a fridge with a freezer, a wardrobe, a crate); items lying on the ground belong to their square as **world item objects**, each with a place inside the square. Nothing in the engine opens a container: the
window that shows one is the shipped Lua's loot window, and it **lists by itself** every container within one square of the player (and the pile of floor items, as one more entry); the player picks one in the window. The interact key does not
open containers and the right-click menu has no entry for them. A left click on a container object near the player selects its container in the window. A player drops an item to the square next to or under it (the rule is the shipped Lua's: [inventory-engine](inventory-engine.md) TR5)
and picks one up through the world menu's Grab entry. Floor items of a few kinds vanish when a square is loaded again long after they were dropped (the sandbox removal rule).

## State of our code (2026-11-12, inventory by a read-only pass over `crates/`)

| Piece | Today | What S3 needs |
|---|---|---|
| Container sprite rules (C1 to C7) | specified and checked (`check_doors_containers`); `pz-world` has no container on its objects | containers on world objects, loaded from the map's saved containers and from the sprite rules |
| Containers in saves | the codec reads and writes `containers` of an object and the item records (`libs/save`) | load them into the world, give them a parent link and a square |
| Item store (`pz-items`) | free containers, character inventories, `add_item`, `remove_item`, room and capacity rules | a holder variant for an object or a corpse, an explored flag, the floor container |
| World item objects (`IsoWorldInventoryObject`) | save codec only (`FloorItem`: offsets, drop time, flags); the world loader turns them into plain objects without a sprite | the object, the square's list, add and remove edits, the drop time |
| Drop and pick up | nothing (specs: TR5, TR6, TA36, TA45) | the engine calls `AddWorldInventoryItem`, `getWorldObjects`, removal |
| Loot window list | not built (shipped Lua) | the squares, objects and containers the Lua walks: the names of WC4 to WC8 |
| Removal after hours | only `removal_list_contains` in the sandbox helpers | the load-time rule WC22 |
| Drawing of floor items | none | [items-on-surfaces](../render/items-on-surfaces.md) |
| Generator and corpse as world objects | codec only | WC19, WC24 |

## Inputs

The container sprites and their tile properties ([tile-definitions](../data/tile-definitions.md)), the saved containers of a chunk, the player's place (the floor of x and y, the level, the facing), the squares around it, the world clock (hours),
the sandbox options `HoursForWorldItemRemoval`, `WorldItemRemovalList` and `ItemRemovalListBlacklistToggle`, the option `OptionDropItemsOnSquareCenter` (client option) and the zoom of the screen.

## Outputs

The list of containers the loot window shows, its order and titles; the container a click selects; a floor item's square, place and drop time; the entries of the Grab menu; what a load does to old floor items.

## Rules

### A. The containers of an object

- **WC1 An object has 0, 1 or 2 containers (measured for the sprite rules, containers-moveables C1 to C3; the call names are Lua-visible).** `getContainerCount()` gives the number, `getContainer()` the first, `getContainerByIndex(i)` the one at index i (0 based), `getContainerType`-style
  reads go through the container (`getType()`). A fridge with a freezer part has the fridge first and the freezer second. The container's parent link (`getParent()`) is the object, so `container:getParent():getSquare()` is the object's square. **Measured** in the loot lists of run `wi-menus3`
  (fridge and freezer of one sprite both list with the same parent sprite; a counter with a microwave on its square lists both).
- **WC2 Which of two containers a click selects (source only).** For an object with fewer than two containers the click selects the first. With two, the point of the click inside the object's picture decides: a point in the **upper half** of the picture's height selects the **second** container (the freezer),
  any other point (and a click with no point inside the picture) the first. The call is `getContainerClickedOn(x, y)` with the screen point of the click.
- **WC3 A container is also something an item has, something a corpse has and something a vehicle part has (measured for the first two).** An inventory item of category Container lying on the floor offers its own inner container (a school bag lying on the square lists as "Small Backpack", container type `Bag_Schoolbag`, 0 items, `wi-menus3`); a corpse offers
  one container with the type `inventoryfemale` or `inventorymale` (the corpse listed as "Corpse" with 7 items, `wi-menus3`); the parts of a vehicle are the vehicle spec's matter.

### B. The loot window's list (shipped Lua, measured)

The loot window is the shipped inventory page in loot mode; the engine owes the calls it makes. The page refreshes its list when it is made, when the player's **facing direction changes** and when the player's **current square changes** (checked every update of the page), and when the Lua handlers of the events `OnContainerUpdate` and `OnRefreshInventoryWindowContainers` ask it to (data). A refresh that finds the container the window shows still in the list keeps showing it.

- **WC4 Squares looked at (data, measured).** The nine squares around the player's position: `x - 1 .. x + 1` and `y - 1 .. y + 1` of the floor of the player's float position, on the player's level, taken row by row (`dy` from -1, then `dx` from -1). A square that does not exist is skipped. A square other than the player's own is skipped
  when the player's current square cannot reach it (`canReachTo` false: a wall, a closed door or a window between). Measured: standing in a kitchen the list holds the containers of the counter squares of both sides within reach and not those behind the wall (`wi-menus3`).
- **WC5 What a square gives, in this order (data, measured).** (1) Every **world item** of the square (`getWorldObjects()`) is added to the one floor container of the player (the floor container is emptied first at each refresh; the floor entry therefore shows the items of all reachable squares together, in square order then object order); a world
  item of category Container also gets **its own entry** at that point, with the item's name as title. (2) The **static moving objects** of the square that have a container (corpses): an entry titled by `IGUI_ContainerTitle_<type>` ("Corpse" for the human body's container); the loop over a square's static objects **ends at an animal body** (the rest of that square's bodies are not listed).
  (3) The square's **objects in object order**: for each object, each of its containers in index order: title is the translation text of `IGUI_ContainerTitle_<container type>`, else of `IGUI_ContainerTitle_<display type>`, else the container's custom name; a container with a custom name uses the name; the types without a text show as "!Needs IGUI_ContainerTitle defined for: type" (a missing translation is a visible defect, not an error).
  (4) The **vehicle** whose container the square holds (once per vehicle). The entries of one square stay together in that order, and the squares follow WC4. **Measured titles** of the install's English table: counter and overhead cabinets "Cupboard", fridge "Fridge", freezer "Freezer", microwave "Microwave", stove "Oven", wardrobe "Cabinet", dresser "Drawer", shelves "Shelves", floor "Ground" (`wi-menus3`).
- **WC6 The floor entry is last (data, measured).** After the squares, one entry for the player's floor container with the title of `IGUI_ContainerTitle_floor` ("Ground"); it is always present (0 items when nothing lies on the nine squares). Its capacity is the floor container's maximum weight. The floor container is a free container (type `floor`, no parent, no square) that the Lua makes once per player and keeps
  explored; adding a world item's item to it does not move the item (the item keeps its world item link). **Measured:** in every capture the last entry was "Ground" with the count of world items on the nine squares (0, 1, 2, 3; a bag counts as one item plus its own entry).
- **WC7 A locked player-built container shows a lock instead of opening (data, source only for the lock test).** For a built object (`IsoThumpable`) that is locked to this character the entry has no click action and a lock picture; for one locked by a padlock whose key the player carries, an open-lock picture.
- **WC8 Unexplored containers are filled when listed (data; loot-spawning LT3; measured as "no change" for explored ones).** Each entry made from an object, a corpse or a vehicle part calls the page's explore check: a container that is not explored is filled by the loot tables (`ItemPicker.fillContainer`) and marked explored; on a client the server is asked instead.
  The play-time effect is the freezer half of a fridge and every zombie corpse filling at the first listing. Measured: all 15 containers read at load (3 fridges, 3 counters, 3 wardrobes, 3 shelves, 2 stoves, `wi-menus3`) were explored with their items already (the load-time fill of loot-spawning LT1), and listing them changed no count.
- **WC9 The square in front (data, source only for the effect).** When the facing direction changed since the last refresh, the page notes the square in front of the player (the neighbour in the facing direction, diagonals included) and the first entry made from it; the window keeps showing the container it showed before the refresh (the page restores it), so the note has no visible effect in the measured build.

### C. Opening a container

- **WC10 The interact key does not open a container (measured, `wi-interact`; source).** The decision of [player-interaction](player-interaction.md) PI4 has no container result. A press at a fridge, a counter, a light switch finds nothing: the Lua event `OnContextKey` fires and the loot window does not change (rows of the interact run).
- **WC11 The right-click menu has no entry that opens a container (measured, `wi-menus`, `wi-menus3`).** On a fridge, a counter, a wardrobe and shelves the only entries were `Disassemble` (shipped Lua, greyed when the player cannot), `Sit on ground` and `Walk to`, plus an entry of the thing that shares the square (a microwave: "Turn on", "Settings").
  The old "open container" action exists in the Lua but is queued by nothing (timed-actions TA54).
- **WC12 A left click on an object with a container selects its container in the loot window (data; source for the click event).** The click handler of the shipped Lua runs on the event `OnObjectLeftMouseButtonUp` with the picked object (world-interaction WI30). Its conditions, in order: the object's square is seen by the player; on a client the safehouse allows loot; the object has a container
  and the player is not aiming; a locked built container refuses. Then: the player's square must be within one square of the object's square in x and y, on the same level, and not blocked towards it (`isBlockedTo`); if it is not, and the option "auto walk to containers" is on and the object is within 3 squares (distance on the map, squares), the shipped walk action goes to a free adjacent tile (the walk replaces the queue); nothing else
  happens when it is farther. When it is near: the container clicked on (WC2) is explored if needed (WC8), becomes the loot window's container, the window is made visible and uncollapsed. No timed action runs; the opening time is zero. **Source only** for the numbers 1 and 3 (client run pending, WI-Q open item).
- **WC13 Containers on a player-built object, a lock and a code (data).** `isLockedToCharacter(player)` and the padlock calls are the engine's answer to the Lua; the rules are in [doors-windows](doors-windows.md) for doors and in the building spec for others.

### D. Items on the floor

- **WC14 A world item object has an item, a place and a drop time (source for the fields, measured for the place).** `IsoWorldInventoryObject` holds: the item (whose container link is cleared), `xoff`, `yoff`, `zoff` (fractions of the square for x and y, height in tiles for z), the drop time (the world age in hours when it was made; -1 for none), a flag
  "ignore the sandbox removal rule", a flag "extended placement" and the item's world z rotation. When the object is made with an offset of **exactly 0** for x or y, that offset is replaced by a random value from 0 to 0.999 in thousandths (so a script that wants the corner must pass a tiny number); the item's z rotation, when unset, becomes a random whole number of degrees from 0 to 359.
  The object's name is the item's name. **Measured** (`wi-menus3`): three items added at the offsets 0.4, 0.5, 0.6 with y 0.5 and height 0 lay at the world positions x = square + 0.4, 0.5, 0.6 and y = square + 0.5, z = 0; `getWorldPosX()`, `getWorldPosY()`, `getWorldPosZ()` read those values (the offset getters `getXoff` and friends error on the stock client: they are not part of the Lua-visible surface).
- **WC15 `square:AddWorldInventoryItem(...)` (measured forms; source for the special items).** `AddWorldInventoryItem(typeText, x, y, z)` makes the item from the script, makes the object and appends it to the square's object list and to its world object list, and returns the item; `AddWorldInventoryItem(item, x, y, z)` does the same for an existing item (the form the drop uses).
  Special items: a **generator** item becomes a generator object on the square (measured: `square:getGenerator()` then answers, `wi-menus3`; the string form makes only a plain world item, 0 generators); a **corpse** item (human or animal corpse) becomes a dead body at the place (measured: `createRandomDeadBody` makes the body that the corpse menu then lists); an **animal item** becomes a live animal.
  No call checks weight or room ([containers-moveables](containers-moveables.md) F1).
- **WC16 Order in the square (measured in earlier spec I1, source).** A world item is appended last in the square's object list; the world object list holds the items in the order they were added. The Grab menu and the loot floor entry follow the world object list order (WC20, WC5).
- **WC17 Dropping (data, measured: inventory-engine TR5, timed-actions TA36, TA37, TA44).** The shipped drop picks the square and the place; our engine owes `AddWorldInventoryItem`, `getWorldObjects`, `removeFromHands`-style item calls and the floor weight; the client drop limit (a square holding 50 or more takes nothing; an item fits when the square's weight plus its own is within 50 or it weighs 50 or more)
  is TR5. The place inside the square is `ZombRandFloat(0, 1)` for x and y, or 0.3 to 0.6 in steps of 0.1 with the option `OptionDropItemsOnSquareCenter` (TA36); the height is the square's apparent height at the place. The 3D placement cursor passes its own place and rotation and flags the object so that the removal rule ignores it (TA44).
- **WC18 Picking up: the menu (measured).** The world menu's Grab entry is built from the world items near the **pointer**, not near the player: for each square of the clicked objects and the squares within 1 tile of the pointer's map point, every world item whose screen point is within **48 pixels / zoom** of the pointer (squared distance at most 48 squared at zoom 1) counts.
  **Measured** (`wi-menus3`, zoom 1): an item at 0, 20, 40 and 47 pixels from the pointer gave the Grab entry; at 49, 60 and 90 pixels it did not (the menu then held only "Sit on ground" and "Walk to"). The screen point of an item is `getScreenPosX(player)` and `getScreenPosY(player)`.
  The items are grouped by displayed name (the item's `getName()`; a food item first updates its age, so its name carries its freshness text, "Apple (Fresh)"): one entry per name in the order the shipped table lists them (in the measured case, three names, the order they were first met: Nails, Claw Hammer, Apple; the `Extended 3D Placement` list is sorted by name). Entry forms (measured): one item "Nails", a name that occurs twice "Nails (2)" (one entry that grabs both),
  three or more "Nails (3)" with a submenu "Grab one", "Grab half", "Grab all"; two items of weight 3 or more "Firefighter Axe (2)" with a submenu "Grab one", "Grab all". The entry of one item and of a pair is the action `onGrabAllWItems` itself; "Grab one" is `onGrabWItem`, "Grab half" `onGrabHalfWItems` (half rounded up: items are queued until the count reaches the list size over 2).
  A second entry **"Extended 3D Placement"** is added when any of the grabbed items has a world static item, is clothing or is a weapon (measured for nails, an apple, a hammer, a school bag, a T-shirt: always shown; each item its own entry under the one sorted by name). The Grab entry is **removed** when a wall lies between the first item's square and the player's square. A corpse on the pointer's square adds an entry "Corpse" under Grab (WC24).
  The items listed for a joypad are all world items of the clicked squares.
- **WC19 Picking up: the action (data; timed-actions TA45, measured times).** `onGrabWItem`, `onGrabHalfWItems` and `onGrabAllWItems` walk the player next to the square first: **no walk when the player is within 1.6 of the square's centre in x and in y and its current square can reach the item's square** (`luautils.walkAdj`), else the path to the nearest free adjacent tile; then one grab action
  per item (one action for the whole list of a name; the merge rule of TA45). The time is `120 x min(weight, 3) x max(0.4, carried / max carry)`, 0.5 with Dextrous, 2 with All Thumbs or awkward gloves, 1 when timed actions are instant (TA45, constructor measured). On the engine side: the item leaves the square's lists, `getWorldItem()` becomes nil, the item joins the main inventory, the loot floor entry shrinks (TR6).
- **WC20 Corpse and generator as pick-ups (data, source only).** A generator is taken through its own entry ("Take Generator", WI menu table), a corpse through "Grab > Corpse" with the tooltip "Hold the Interact key to grab/drop a corpse" (measured, `wi-menus3`): the grab of a corpse is a separate shipped action and uses the corpse-dragging state ([player-states](player-states.md)).

### E. When floor items disappear

- **WC21 No removal while the world runs (source only).** The server and the solo world never delete a floor item by age while its square stays loaded. The only age rule runs when a square is **loaded from the saved chunk** (including the first load of the session).
- **WC22 The load-time removal rule (source only; corrects sync-items K41's wording).** Let `age` be the world age in hours at the load, `D` the item's drop time (-1 when unknown), `H` the option `HoursForWorldItemRemoval` (0 to 2,147,483,647; default 24), `L` the list `WorldItemRemovalList` (default `Base.Hat, Base.Glasses, Base.Maggots, Base.Slug, Base.Slug2, Base.Snail, Base.Worm, Base.Dung_Mouse, Base.Dung_Rat`), `B` the option
  `ItemRemovalListBlacklistToggle` (default false), `full` the item's full type ("Base.Hat_Cowboy"), `prefix` the text of `full` before its first underscore ("Base.Hat"). An item is **dropped** (not added to the loaded square) when all of these hold:
  (a) it is not flagged "ignore the sandbox removal"; (b) `age > D + H`; and (c) at least one of: (c1) `D > -1` and `H > 0` and ((B false and `full` in L) or (B true and `full` not in L)); (c2) (B false and `prefix` in L) or (B true and `prefix` not in L).
  So a **prefix match removes the item with no need for H > 0 or a known drop time** (only the age test (b) remains: with D = -1 and H = 24 the item goes once the world is older than 23 hours; with H = 0 and D = -1 it goes at once when the world age is above -1, that is always), while a full-type match needs a drop time and H > 0. An item whose script is flagged obsolete is dropped on every load.
  Everything else stays. The default list therefore removes hats, glasses and the small animals (every `Base.Hat_*` variant by prefix; `Base.Hat` itself by (c1) after a day), not tools or food. The rule is not applied to the contents of containers, to corpses, or to anything but world items.
- **WC23 The sandbox "ignore" flag (source, TA44).** Items dropped by the 3D placement cursor, and items Lua marks with `setIgnoreRemoveSandbox(true)`, are exempt (a). The save keeps the flag (the `FloorItem` record has it).
- **WC24 Corpses and their container (source only for removal).** A dead body is a static moving object, not a world item; its removal is the corpse rule (`HoursForCorpseRemoval`, default 216 hours, -1 never; [corpses](../save/corpses.md)) and removes the body with its container. A body's container type is `inventoryfemale` or `inventorymale`; it is unexplored for a body made from a zombie (loot-spawning LT4), explored otherwise.
  Its capacity for the loot window is the container's own (the button capacity), and the transfer rules are the container rules ([items-containers](items-containers.md)).

### F. Saved state

- **WC25 What a chunk keeps (data: the existing codec, `libs/save/src/object/floor_item.rs` and `libs/save/src/item/record.rs`).** A world item object saves its item, the three offsets, the drop time, the ignore flag and the extended-placement flag; a container saves its type, items, explored flag and looted flag. Loading a saved chunk applies WC22 to the world items and keeps every other saved container and item as saved.
- **WC26 `DistToProper` and an object's place (measured, 2026-11-15, run `inv_dist_proper`, probes `tests/oracle/items/inv_dist_proper.lua`, `inv_dist_proper2.lua`).** `IsoObject:getX()`, `getY()` and `getZ()` of a map object are the coordinates of its square. `square:DistToProper(square)` is the flat distance between the two squares' coordinates (the square at (10721, 10630) to the one at (10715, 10624): 8.485). `square:DistToProper(character)` is the flat distance between the square and the character's square (0 for the same square, 2 two squares along a row; the character stood in the middle of its square in every row). `character:DistToProper(object)` is the flat distance from the character's place to the object's `getX`/`getY` (a character at (10721.5, 10630.5) and an object on (10721, 10630): 0.707). A square asked for the distance to a map object has no such form: the call raises "No implementation found for function". The shipped walk-to-container helper asks the square form, so a container on a square within 2 of the character's square needs no walk (WC19).

## Differences from our implementation

| Rule | What the stock does | What ours does (2026-11-12) |
|---|---|---|
| WC1, WC3 | containers belong to objects, items, corpses | no object container, no corpse; free containers only |
| WC4 to WC8 | the Lua lists squares, objects and containers; fills unexplored ones | no loot window, no square or object lists on the Lua side |
| WC12 | a left click selects the container | no picking, no click event |
| WC14 to WC16 | world item objects with places and drop time | the loader turns saved floor items into sprite-less plain objects |
| WC18, WC19 | the Grab menu, the grab action | nothing |
| WC22 | load-time removal | no rule |

## Quirks

- A freezer half and a body fill at the first listing, not at load (WC8): a player standing next to a fridge sees the freezer fill when the loot window refreshes. Not a defect; listed so that our loader does not fill both halves at load.
- The Grab menu's grouping uses the displayed name, so the same item at two freshness levels is two entries (an apple "Fresh" and an apple "Stale"): a consequence of the Lua, nothing to do.
- WC22: the prefix alternative removes hats whatever their age as soon as the world is `H - 1` hours old; documented as source only, the multi-day measurement is the open question `sim.world.floor.remove.001`.

## Ranges and edge cases

A square outside the loaded window gives nothing (WC4); the loot list never contains a container two squares away; the loot list of a player on stairs uses the player's level only. A world item whose square was removed during the refresh is skipped.
An item added with a negative height is kept as given. Two players on one machine each have their own floor container (WC6). The Grab menu counts items of **all** squares near the pointer, so items on two neighbouring squares group into one entry.

## Randomness

The place of a drop (WC17: uniform in the square, or 0.3 to 0.6 in tenths), the zero-offset replacement (WC14: uniform 0 to 0.999 in thousandths) and the random rotation (0 to 359) are drawn per item; the world clock gates removal; nothing else here is random. Parity is statistical for these places.

## Lua-visible API

`IsoGridSquare:getWorldObjects()`, `getStaticMovingObjects()`, `getObjects()`, `getVehicleContainer()`, `canReachTo(square)`, `AddWorldInventoryItem(item|type, x, y, z)`, `transmitRemoveItemFromSquare(object)`, `getGenerator()`; `IsoObject:getContainer()`, `getContainerCount()`, `getContainerByIndex(i)`, `getContainerClickedOn(x, y)`;
`IsoWorldInventoryObject:getItem()`, `getWorldPosX/Y/Z()`, `getScreenPosX(player)`, `getScreenPosY(player)`, `getSquare()`; `ItemContainer:getType()`, `getDisplayType()`, `getCustomName()`, `getParent()`, `isExplored()`, `setExplored(b)`, `requestServerItemsForContainer()`, `getEffectiveCapacity(player)`, `getMaxWeight()`, `removeItemsFromProcessItems()`;
`IsoDeadBody:getContainer()`, `isAnimal()`, `isFemale()`; `ItemPicker.fillContainer(container, player)`; `getPlayerLoot(n)` (the Lua page: `refreshBackpacks()`, `backpacks`, `setNewContainer(container)`); the class table `ItemContainer` with `new(type, square, parent)`.

## Harness

Stock captures: `tests/oracle/world_interaction/menus_client.lua` (parts `containers`, `floor`, `corpse`: the loot lists of containers and floor piles, the Grab menu, the pointer-radius test), run through `tools/oracle/client_motion.py` (`wi-menus`, `wi-menus3`); report `python3 tests/oracle/world_interaction/menus_report.py show RUN`.
Our side (to build): the same script through the engine runner, then `menus_report.py compare STOCK OURS`; unit tests for WC22 (a table of ages, drop times, `H`, `L`, `B` and full types) and WC14 (zero offset). Open probes: the removal rule needs a loaded square from disk (`sim.world.floor.remove.001`), WC12's distances need a pointer click (`sim.world.container.click.001`).

## Coverage ledger

Examined: the container sprites (earlier), the loot window refresh, the left click on objects, the world menu's pick-up part, the drop and pick-up actions (via S1 and S2), the world item object and its creation, the load-time removal. Not examined: the loot window's drawing and its collapse rules (UI), vehicle containers, animal items and corpses in hands,
the multiplayer container packets ([sync-items](../protocol/sync-items.md)), trade containers.
