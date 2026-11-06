# Containers of map objects, items on a square, and moveables: what the engine gives and what it leaves to the game's Lua

Ledger ids: sim.containers.sprite.001, sim.containers.freezer.001, sim.containers.map.001, sim.containers.floor.001, sim.moveables.item.001, sim.moveables.data.001, sim.moveables.rules.001 (the old backlog row sim.world.containers.001 is moved here)
Tier: exact (no rule here has a random draw)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/containers-moveables.md". Companions: [items-containers](items-containers.md) (weight, capacity, room, transfer: the rules for *any* container),
[loot-decay](loot-decay.md) (what a map container is filled with, and how food ages in fridges and freezers: not repeated here), [tile-definitions](../data/tile-definitions.md) (the tile
properties read below), [doors-windows](doors-windows.md), [anti-cheat](../protocol/anti-cheat.md) (the server's checks on item moves).

Written by a spec writer on Track C, oracle first, research only: the decompiled game and the shipped Lua were not opened and no number comes from either; no class, method or Lua call name appears in
this file (exact calls are in the probe scripts under `tests/oracle/doors_containers/probes/`). The stock server was asked about every container sprite of the install (1,266), about the
containers of the loaded map, about the item each of 700 moveable sprites becomes, and about items lying on a square. The pickup and placing *actions* of moveables, and who may open a
container, are the game's client Lua and the server's anti-cheat checks, which the stock server's script interface does not reach (Moveables rules M4 to M6 and the open items).

## Behaviour

A map object (a counter, a shelf, a fridge, a crate) holds items when its tile says it is a container. The tile names the **container type** and may give a **capacity**, sounds and a freezer
compartment; the object made from the sprite has exactly those. Items lying on the ground of a square belong to the square, not to a container, and the engine adds as many as it is
told to. A **moveable** is an item that stands for a tile: picking a piece of furniture up makes the item, placing the item makes the tile again; the item's name, weight and sprite come from the
tile's data.

## Inputs

Tile properties (class A, `spec/data/tile-definitions.md`): `container` (the type), `ContainerCapacity`, `ContainerPutSound`, `ContainerTakeSound`, `ContainerOpenSound`, `ContainerCloseSound`,
`ContainerPosition`, `IsFridge`, `Freezer`, `FreezerCapacity`, `FreezerPosition`; for moveables `IsMoveAble`, `PickUpWeight`, `PickUpTool`, `PickUpLevel`, `PlaceTool`, `MoveType`, `CustomName`,
`GroupName`, `SpriteGridPos`, `ForceSingleItem`, `CanScrap`, `ScrapSize`, `ScrapUseSkill`, `ScrapUseTool`, `CustomItem`. The weights and capacities of items-containers apply to the contents.

## Outputs

For an object made from a sprite: its container count, and for each container its type, capacity, effective capacity, fridge and freezer flags, weight reduction, the four sounds, whether it is a
stove or a microwave, its ageing and cooking factors. For a square: the number of items on it and their weight. For a moveable item: name, weight, category.

## Rules

Evidence tags: `dc_cases` (case lines `dc.container.*` in `tests/sim/cases/doors_containers/`, 1,266 lines), `dc_s5` (probe session: freezer compartments, the loaded map, 700 moveable items,
floor containers), `dc_s3` (probe session: floor items). Model `tests/oracle/sim/model_containers.py`, checker `tests/oracle/sim/check_doors_containers.py` (all counts below are its output).

### Containers of map objects

- **C1 A sprite with the tile property `container` makes a container with these values.** Type = the property's text. Capacity = `ContainerCapacity` when the tile has it, **else 50**. Effective
  capacity = capacity (no trait applies to a map container read with a bare character). Weight reduction 0. Put, take, open and close sounds = the tile's `ContainerPutSound`,
  `ContainerTakeSound`, `ContainerOpenSound`, `ContainerCloseSound` (absent when the tile has none: 1,259 of 1,259 containers). The container is a fridge exactly when the tile has `IsFridge` or its type is
  `fridge` (54 sprites with the fridge type; the 6 `displaycasebutcher` sprites carry `IsFridge`); it is a **stove** when the type is `stove` (32 sprites) and a **microwave** when the type is
  `microwave` (8). Tiles: 1,266 container sprites in 63 types (the commonest: counter 257 sprites, shelves 192, overhead 66, desk 62, fridge 54, wardrobe 48). Measured on all 1,266 sprites
  (`dc_cases`: 1,259 of 1,259 for type, capacity, fridge, freezer, reduction, four sounds and count; 7 of 7 vegetation sprites make no container, C4).
- **C2 The containers of the loaded map are the sprite's containers.** For the 92 container objects of the map around the bot (types counter, shelves, desk, fridge, wardrobe and others),
  type and capacity equal C1's for the object's sprite in 92 of 92 (`dc_s5`). A map object has one container per sprite (C3 for fridges); items inside are the loot spec's matter.
- **C3 A fridge with a freezer compartment has two containers.** A sprite with the property `Freezer` (48 of the 54 fridge sprites) makes the fridge container of C1 **and a second container of
  type `freezer`** with capacity `FreezerCapacity` (5 or 20), the freezer flag set and the fridge flag clear, and the position `FreezerPosition` (High or Low) when the tile has one (48 of 48, `dc_s5`).
  The container count reads 2 for these sprites, 1 for every other container sprite (1,211), 0 for C4.
- **C4 Vegetation makes no container.** The 7 sprites of the types `fruitbusha` to `fruitbushe` have a `container` property but make no container object (the call that asks for the container
  fails): 7 of 7. (Picking fruit from a bush is a farming matter.)
- **C5 Cold containers age food slowly in the object itself.** The fridge containers (54 sprites) and `displaycasebutcher` (6) report an ageing factor of **0.02** and a cooking factor of 0 where
  every other container reports 1 and 1 (60 of 1,259; the freezer compartment was not read here). That is the value a world container passes to its food; how a powered fridge, a powered
  freezer and an unpowered one then age food, and the FridgeFactor option, are in [loot-decay](loot-decay.md) D (`sim.items.decay.fridge.001`), not repeated.
- **C6 Capacity table by type** (tile data, `python3 tests/oracle/doors_containers/survey.py containers`): the capacities are 5 to 100; the ones that vary inside a type are shelves (5 to 50),
  desk (5, 7, 10, 20, 50), counter (20, 30, 40, 50), fridge (20, 40, 50), crate (40, 60, 80), locker (10, 30, 40, 50), trough (35, 50, 70, 100). A type with one capacity: wardrobe 25, shelter 20, dresser 20, stove
  (5, 15, 20), plankstash 7, cardboardbox 25, coffin 30, dumpster 30, militarycrate 50, microwave 5, dishwasher 10. Types whose sprites carry no capacity hold 50 (209 of 257 counters, 66 overhead cabinets).
- **C7 Who may put what in.** Capacity, weight, room and the held-bag rules are those of [items-containers](items-containers.md) R1 to R7 (the container does not know whether it is a map object).
  No map container refused an item by category here (the "only accepts this category" reading is empty for all 1,259). Adding items from a script is not checked against capacity (items-containers R6).
  The move of an item by a player is a request the server answers with its own checks (anti-cheat T1 to T4: no distance rule for ordinary containers, 30 tiles measured).

### Items lying on a square

- **F1 The engine adds any number of items to a square.** 300 planks (weight 3 each) were added one after the other to one square: the square held 300 items of total weight 900, nothing was
  refused or merged (`dc_s3`: counts after 1, 10, 50, 100, 200, 300 items); removing them all left 0. The weight of the items on a square is the sum of their weights. There is no stacking
  of floor items in the engine: grouping shown in the inventory pane is shipped Lua (items-containers R8).
- **F2 The floor as a container** has the type `floor` and capacity 50, effective capacity 50 (`dc_s5`). A container made for a square by a script answered *yes* to "is there room" for items of weight 1, 30, 49, 50,
  51 and 60, and for items of 0.5 to 3.5 while 48 weight already lay on the square (6 + 5 of 11 yes). So the **floor refuses nothing at this level**; the limit of 50 that the items spec names (R7) belongs to the
  client's drop action (open: sim.containers.floor.001).

### Moveables

- **M1 The item a moveable sprite becomes.** The item `Moveables.Moveable` read from a sprite keeps the sprite as its world sprite and has the category Item. Its **weight is the tile's
  `PickUpWeight` divided by 10, or 1 when the tile has none** (700 of 700 sprites, one per group name and custom name, chosen at random from the 1,183 groups; `dc_s5`: `PickUpWeight` 150
  gives 15, 6 gives 0.6, 1 gives 0.1). The **actual weight reads 0 for an item that has no name of its own** (46 of 700: sprites for which the game has no name text; their name reads as the item's
  own type name), which is items-containers W1 applied to a named item; the plain weight still reads `PickUpWeight / 10`.
- **M2 The item's name** is a translated text built from the tile's `GroupName` and `CustomName` (for example group "Dark Rounded Glass" and custom name "Display Counter" gives "Dark Rounded Glass Display
  Counter") followed by " (i/n)" for the i-th of n parts when the sprite is one tile of a multi-tile piece (those have a `SpriteGridPos`; 2,459 of the 6,489 moveable sprites). The text is translation
  data (`spec/data/translations.md`), not an engine rule: some names differ from the tile's strings in spelling (Gray against Grey), so the exact text must be taken from the translation tables of the install.
- **M3 Which tiles are moveable** (tile data, `python3 tests/oracle/doors_containers/survey.py moveables`): 6,489 sprites have `IsMoveAble`; 6,197 of them have a `PickUpWeight` (1 to 600 in tenths: 10 for 1,055
  sprites, 20 for 721, 50 for 677, 100 for 1,341, 150 for 437, 200 for 929, 400 for 134), 1,183 are containers (of 1,266 container sprites; 83 container sprites are not moveable), 2,459 are parts of a multi-tile piece,
  1,373 have `ForceSingleItem`. The tool needed to pick up (`PickUpTool`): none 3,663, Hammer 1,658, Crowbar 561, Electrician 209, Shovel 203, Screwdriver 84, Cutter 57, Wrench 54; to place (`PlaceTool`): none 3,788,
  Hammer 2,127, Electrician 213, Shovel 201, Screwdriver 84, Wrench 54, Crowbar 16, Cutter 6; the skill level needed (`PickUpLevel`): none 4,237, 2 for 1,655, 1 for 401, 3 for 150, 4 for 22, 5 for 24. `MoveType`
  (what kind of thing the tile is when moved): none 3,275, WallObject 2,034, Window 444, FloorRug 319, Vegitation 164, FloorTile 133, WindowObject 120. `CustomItem` names a ready-made item for 481 sprites (tents, sleeping
  bags, hides, a coffin). 57 sprites carry a `PickUpWeight` but not `IsMoveAble`.
- **M4 to M6 (not measured here): who can pick up and place, what it costs, what comes out.** Whether a character may lift a given piece (the tool and level checks against M3), the time of the action, what
  happens to the contents of a picked-up container and to a connected appliance, the result of scrapping (`CanScrap`, `ScrapSize`, `ScrapUseSkill`) and the placing rules (`BlocksPlacement`, `IsLow`, `IsHigh`, wall and
  window objects) are done by the game's client Lua; the stock server never loads it, and this pass did not read it. They are listed as open (sim.moveables.rules.001) and have an owner-decidable
  route: a client run, or a Track P port of the shipped actions.

## Agreement (2026-11-05)

`python3 tests/oracle/sim/check_doors_containers.py` (shared with the doors spec): **7,404 comparisons agree, 0 differ** over both specs. This spec's part: C1 1,259 + 7 (container sprites by type, capacity, sounds, flags,
count; vegetation), C2 92 (map containers), C3 48 (freezer compartments), M1 700 (moveable item weights). Not compared by the model (read in the probes and written above): floor items, the floor container, ageing
factors, the tile counts of the moveable survey.

## Quirks

None found in this area. (A moveable's weight reads 0 when it has no name text, M1: a consequence of an items rule, items-containers W1.)

## Ranges and edge cases

A sprite without a `container` property makes no container (not measured, the case list holds container sprites only). A capacity written in a tile as 0 or a negative number does not occur in the
install (the lowest is 5). Items inside a moveable item (a picked-up shelf) are not covered. Save and load of containers is the save spec's matter.

## Randomness

None. Every number above is a data lookup or a sum.

## Lua-visible API

Names are in the probe scripts of `tests/oracle/doors_containers/probes/` (class D lists); not repeated here.

## Harness

`tests/oracle/doors_containers/run_cases.sh dc_cases` (the `dc.container.*` lines of `tests/sim/cases/doors_containers/all.jsonl`, generator `tests/sim/gen_doors_containers.py`),
probes `c1_containers.lua`, `c2_floor.lua`, `d4_map_and_curtains.lua` (floor containers), `m1_moveables.lua` through `tests/oracle/doors_containers/run.sh`, tile lists from
`tests/oracle/doors_containers/make_lists.py`, counts from `survey.py`, checker `python3 tests/oracle/sim/check_doors_containers.py`.
