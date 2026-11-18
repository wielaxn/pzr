# Which objects stop the player: poles, bins, signs, benches, trees, fences

Ledger ids: sim.player.collide.objects.001 to sim.player.collide.objects.011          Tier: exact (the rule, measured on 180 walks into 56 kinds of street object and on 239 walks into 230 kinds of indoor furniture)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/object-collision.md". Companions: [player-collision](player-collision.md) (PK1 to PK17: the per-update test this file feeds),
[movement-combat](movement-combat.md) (W1 to W5: the edge rules), [doors-windows](doors-windows.md), [containers-moveables](containers-moveables.md), [vehicles](vehicles.md),
[player-traversal](player-traversal.md) (the climb over a fence), data [tile-definitions](../data/tile-definitions.md).
Origin of the question: owner report of 2026-11-12, queue task CO1: "poles and trash cans and whatnot are supposed to be collidable in the stock; in ours they are not".

Each rule says how it is known: **measured** (a stock motion-oracle run), **data** (the install's tile definitions as the stock loaded them, golden `tiles_dump`), **source** (class E read) or
**earlier** (an existing spec's measured rule).

## Behaviour

What stops a walking character at an object is decided by the object's tile definition and by nothing else. The engine joins the flags of every object of a square into
the square's own flags and tests a step from one square into the next against two things: whether the entered square is **solid** (flag `solid`, or flag `solidtrans`), and
whether the edge between the two squares carries a **collide** flag (`collideN` or `collideW`, kept by the square on the east or south side of the edge). A square that is solid stops
the character at the edge of the square from every side; there is no footprint smaller than a square and no test against the object's drawn size. An object whose tile has no such flag
does not stop a character, whatever else its tile says (a container, furniture the player can pick up, a vehicle-stopping pole, a tile that refuses building on it). Vehicles and ragdolls
meet a second, separate set of shapes (below).

## Inputs

For each square: the tile definitions of its objects (flags `solid`, `solidtrans`, `collideN`, `collideW`, `HoppableN`, `HoppableW`, `TallHoppableN`, `TallHoppableW`, `CantClimb`, the
window and door flags, the type `tree`, `stairs*`), the kind of object (a door, a window, a window frame, a thumpable that the player built), the neighbours' flags.

## Rules

- **OB1 A square stops a character when any of its objects' tiles has `solid` or `solidtrans`.** The test is made for the square the step enters, from any of the eight directions; a stairs part entered
  from the right side is the exception (PK2). The stop is at the near edge of the square, 0.30 to 0.50 tile short of it by PK3 (**measured** here: every blocked walk stopped 0.46 to 0.50 tile short of the edge,
  the walk's own sway included; see "Results"). The footprint is the whole square: a bench, a barrel, a boulder, a dumpster and a mailbox stop the character exactly where a wall of the square would. Source and
  earlier (W5, 1,936 edges, 0 differ), **measured** on the walks below.
- **OB2 `solidtrans` is solid for walking, with one exception.** A square whose objects have `solidtrans` (and none `solid`) stops a character like a `solid` one, **unless** at least one of these holds: the square itself carries
  `HoppableN` or `HoppableW`; the square south of it (x, y + 1) carries `HoppableN` or `HoppableW`; the square east of it (x + 1, y) carries `HoppableN` or `HoppableW`; the square carries a window flag (`windowN`, `windowW`, `WindowN` or
  `WindowW`); the south neighbour carries `windowN`/`WindowN`; the east neighbour carries `windowW`/`WindowW`. The flags are those of the joined square (all its objects), so a counter, a bench or a bin next to a low
  fence or under a window can be entered. After the exception the step is still tested against the edges (OB3): a target square whose own fence piece or window frame collides on the crossed edge still stops it. The
  exception does not apply to `solid` (source). **Measured**: 17 of 17 walks passed, 3 of 3 plain `solidtrans` squares blocked, the 2 walks across the square's own collide edge blocked.
- **OB3 A collide flag on an edge stops the crossing of that edge**, from both sides, and only that edge: a fence piece with `collideN` stops the step across the north edge of its square (the walk from the
  south into the square is free, the step from the square to the north is refused; the walk from the north is refused at the edge); the east and south edges of a square are the west and north edges
  of its neighbours. The hoppable flags do not change this: a low fence and a tall fence stop a walking character alike (the climb is a different act, PK7, [player-traversal](player-traversal.md)). **Measured.**
- **OB4 No other property of a tile stops a character.** None of these changes the walk: `BlocksPlacement` (a tile that refuses building or placing on it), `IsMoveAble` (furniture or an object the player
  can pick up), `container`, `IsLow`/`IsHigh`, `HitByCar`, `StopCar`, `PhysicsShape`, `CustomName` and `GroupName`, `Material`, the object type `isMoveAbleObject` (given to every tile with `StopCar` when the tile
  definitions are read), `lightswitch`, `bed` (a seat), `vegitation`, `canBeCut`, the lamp and light properties. So a tile that is a pole, a sign, a parking meter, a small mailbox, a standpipe, a flag pole, a road
  cone, a wheelie bin, a round bin, a cardboard box, an oakwood bench, a plastic chair, a hedge, a bush, a fence post or a placed generator, none of which carries `solid`, `solidtrans` or a collide flag, **does not
  stop the player** in the stock. **Measured** (see "Results"), source for the absence of any other test.
- **OB5 Trees stop a character only through the flag of their tile.** The tree object type changes what counts as a free square for placing things and slows the walk through its branches, but not the collision:
  a tree tile with `solid` stops, one without does not. By the tile definitions (221 of 421 tree-type tiles carry `solid`): the ordinary `vegetation_trees_01_8` to `_11`, `_13` to `_15`, `_17` do, `_12`, `_24`, `_25` do not; of the
  jumbo sets the size 7 and 8 trunk tiles (`e_*JUMBOXL_1_*`, `e_*JUMBOXXL_1_*`) mostly do, the size 5 and 6 tiles (`e_*JUMBO_1_*`) and the small ones (`e_*_1_*`, size 1 to 4) do not (the jumbo tilesets of size 5 and 6 and the
  extra tiles have `solid` taken off as the definitions are read). A lot tree tile is made only on a square whose floor tile is `blends_natural_*` (map-files O12), and the stock's erosion replaces many of the lot's tree tiles
  near the start. **Measured**: size 7 and 8 trunks stop (5 of 5), size 5 and 6 tiles and the erosion's small trees do not (3 of 3 and 3 of 3). Source, data.
- **OB6 Vehicles and ragdolls see a second set of shapes.** For every ground square the engine builds static collision shapes for the physics world that vehicles and ragdolls use: a column for the street-light and
  pylon tiles (names `lighting_outdoor_*`, three of `recreational_sports_01_*`, and any tile with `PhysicsShape` = `Tree`), a column for every tile of object type `isMoveAbleObject`, a tree shape for trees,
  a box for `solid`, `solidtrans` and `blocksight`, wall planes for `collideN`/`collideW`/windows/closed doors, and the shapes the tiles name with `PhysicsShape` (`Solid`, `WallN`, `WallW`, `WallS`, `WallE`, `Tree`,
  `Floor`) or `PhysicsMesh`. The walking character is not tested against them. This is why the same pole stops a car and not a person. Source only; vehicles are not driven here.
- **OB7 Objects the player builds or places are tested by their own flags, not by the tile's.** A wall, a fence, a door or a window frame a character builds is a thumpable object: it stops the crossing of its
  edge (north or west) unless it is open, passable (`canPassThrough`), a stairs part or a corner part; a thumpable whose whole-square flag is set (tents, rain barrels, traps, the lamp on a pillar, a moved
  furniture the moving code marks) stops every step into its square. The shipped Lua sets the flag by the Lua-visible call `setBlockAllTheSquare` (class D). Source only.
- **OB8 Things that never stop the walk**: floor items, dead bodies, fires, rain and splashes, curtains, overlays, a window or door that is open (D1/D2), ground cover and the floor itself. Source only.
- **OB9 The check is by square, not by the object's bounds.** A step is tested at the square of its new place and at the feeler point 0.5 tile ahead (PK1); no object has a smaller or larger hit area than its
  square. **Measured** (stop distance by approach direction: every blocked walk, from every of the four directions, stopped at the square's edge).
- **OB10 Ghost mode and no-clip** skip the whole test (PK6, `isNoClip`). Source.
- **OB11 Furniture is stopped by the same rule and by nothing smaller than the square (OB1, OB2, OB3, OB9).** The tile of a fridge, a cooler, a shelf, a rack, a counter, a stove, a wardrobe, a washer or a machine carries `solidtrans` (or `solid`) and fills its whole square: the walking character stops 0.47 to 0.50 tile short of the square's edge from every side, however far off the middle of the object's side it meets it (stop 0.492 at the offsets 0.1, 0.3, 0.7 and 0.9 of the side, 0.47 where a wall was beside the path; [Results, furniture](#furniture-measured-2026-11-12-task-fu1)). The drawn sprite does not fill the square, so the character stops a little more than half a tile from what is drawn (the pictures below; not measured in tiles); that gap is the rule, not a hit box that is too large. **Measured** (255 walks, 254 equal to ours).
- **OB12 The pieces of a multi-tile piece of furniture each carry their own tile flags.** Of the 700 furniture items of the tile definitions with more than one piece 667 have the same verdict on every piece (a two-tile cooler or fridge, a wardrobe, a counter run: all pieces `solidtrans`); 33 items differ: the end piece of a shop rack (the hooks panel at the end of the Beige Rack Shop and Zippee racks, pieces `_11`, `_12`, `location_shop_zippee_01_11`, `_12`), the end of the Long shop shelves (`_43`, `_44`), one piece of each tent, pottery wheel, loom, hamster wheel and fitness contraption, the barrier post. A piece without the flag is walked through, the others of the same item stop the character: measured on the rack ends (`_11`, `_12`, zippee `_12`: PASS) and the rack bodies beside them (`_8` to `_10`, `_13` to `_15`: BLOCK), on three tent pieces and the loom pieces. A fridge, cooler, shelf or counter with one free piece does not exist in the definitions. **Measured** (tile data and 14 walks).
- **OB13 Wall-mounted furniture (`IsHigh`) never stops the walk.** All 329 `IsHigh` pieces of the furniture sheets (wall shelves, wall-mounted counters and cabinets drawn on the wall, notices, lamps) are free: the wall shelves of the Beige Wall Shop set (`location_shop_generic_01_28` to `_31`) are walked through (measured, `_31`: PASS). The white wall shelves with wooden brackets of a shop are walk-through tiles in the stock as in ours; what stops the character near them is the solidtrans rack or counter beside them. **Measured.**
- **OB14 The four facings of one thing may differ.** Seven things have a facing without the flags that the other facings have: Piano (Western: north and south stop, east and west do not), Fossoil candy stand (same), Loom (east: one piece flagged, one not), Tires (three stacked: the north facing is free), Road sign (rest area: north free), Barrier post, Twiggy's sign. The tile definitions are the whole rule: a character walks through the free facing as the data says. **Measured** on the fitness contraption and the hamster wheel (`recreational_sports_01`: the pieces without the flags PASS 3 of 3, the flagged ones BLOCK 3 of 3) and on the loom pieces (PASS 2 of 2); the piano, the candy stand and the tires have no free facing with a clean lane in the scanned cells: data only for them.
- **OB15 Pieces that carry a collide flag and `solidtrans` at once** (the medical waiting-room chairs `location_community_medical_01_56` to `_63`, the theatre chairs `location_entertainment_theatre_01_0` to `_3`; 12 pieces) stop from every side by `solidtrans` and on their own edge by the collide flag; two signs (`constructedobjects_signs_01_11`, `_27`) have a collide flag alone and stop only the crossing of their edge. The OB2 exception does not hold for a medical chair that carries its own `HoppableN`: see question `sim.player.collide.furniture.chair.001` (stock BLOCK 1 of 1, ours PASS).

- **OB16 The low-fence flag of a joined square is dropped on an edge where another object collides without being hoppable.** The flags of a square are those of its objects joined, with one exception on the two hoppable flags: `HoppableN` (`HoppableW`) is on the square only when at least one object has it and **no other object of the square carries `collideN` (`collideW`) without `HoppableN` (`HoppableW`)**. The tile data of each object keeps the flag (the object's own property set and its sprite's both list it); it is the square that does not. So a rail, a low house wall or a service-counter wall piece on a square that also holds a full wall piece on the same edge no longer counts for OB2, and a hoppable chair (`solidtrans`, `collideN`, `HoppableN`) on a square with a wall piece on its north edge does not count for itself either. **Measured** on the stock's squares: in the 47 squares of the runs `tbl`, `tblobj`, `furn`, `objcol`, `objcolb` that hold an object with a hoppable flag, the flag was missing from the square in the 6 where another object collided on the edge without it and present in the 41 where none did (`tests/oracle/object_collision/`, rows `pmo` with the objects' own flags). Whether the rule is "any other object" or "an object before it in the square's order" is not told apart: all 6 squares had the wall first. The walk across the edge (OB3) is as before. Question `sim.player.collide.hoppable.order.001`.
- **OB17 Tables, counters, desks, bars, workbenches and picnic tables are one rule, not kinds of their own.** The 617 table-like items of the tile definitions (customnames Table, Low Table, Round Table, Fancy Table, Desk, Counter, Bar, Workbench, Picknic Table, School Bench, Stand and the others of the survey in the roadmap entry of 2026-11-17) carry `solidtrans` on every piece (Table 176 of 176, Desk 20 of 20, Low Table 20 of 20, Picknic Table 16 of 16, Workbench 12 of 12; Counter 292 of 386 with the 94 free ones wall-mounted or low shop pieces; Bar 12 of 24, the free half being the back-bar shelves), so the pieces of one multi-tile table never differ by their own flag. What the owner sees as "two tiles of the same table behave differently" is OB2 and OB16 at the squares around them: a table is entered where a low fence or a window lies on, south of or east of its square (OB2) and refused where that fence is hidden by a wall on its edge (OB16). **Measured**: 50 walks into 41 table, counter and desk tiles of 14 sheets, from every side, with the neighbour cases (plain 8, low fence south or east 22, window south or east 18, window with a fence 2): the stock entered 38 and refused 12 (8 plain and the 4 of OB16); ours equals it in 50 of 50 after OB16 (4 differed before). A first batch of 38 walks (run `tbl-20261117T073952Z-41336b`) had the same one difference (37 of 38 equal).

## Results (measured, stock) and the table of kinds

**Method.** `tests/oracle/object_collision/find_squares.py` finds, in the start map (Muldraugh, cells 40 to 43 by 35 to 40), squares that hold one object of a kind with a clean lane (every square has a
floor and nothing that stops, slows or hops) in front of it; 180 walks (164 at walking gait, 3 squares per kind, and 16 at run gait for the fences, hedges, cones, bushes and gates). The player starts at the middle of a square three squares
before the last free square and walks 240 updates (4 s) along a compass direction (`WD`, `SD`, `SA`, `WA`), standing 60 updates before; the stock replay (`tests/oracle/player_motion/replay.lua`) clears the zombies,
logs the player's place, the collided flags and the collided object each update, and for the lane squares the objects, the square flags, `isFree`, and the engine's own grid verdict for the first step into the target
(`testCollideAdjacent`, `isBlockedTo`). **BLOCK** = the walk never crosses the edge and stands short of it; **PASS** = it goes in; **HOP** = it climbs (a run into a hoppable edge, TV2). Stock runs
`objcol-20261112T110438Z-c808ee` (151 scenarios, 225 runs counting the clean-run retries; 0 Lua errors) and `objcolb-20261112T113753Z-192d01` (29 scenarios, 41 runs counting the retries); converted logs `.local/golden/player_motion/objcol-a`, `objcol-b`,
`objcol-all.json`; ours `objcol-ours-a`, `objcol-ours-b` (`probe.py --no-build`, the release build of 2026-11-12 06:00, `-nosound`).
What else was happening (checked): no zombie (cleared at the start of each walk); a vehicle stood within 12 squares in 17 walks and beside the path in 3 (the verdicts equal ours there); the stock's weather and fog do not touch
the walk; every blocked walk stopped at the same distance whatever the object (below); the retried runs were clean runs of 0.5 steps (hitch check of the replay).

**What the stock did.**
- **The engine's own query is the whole rule (OB1 to OB3, OB9).** In all 164 walking walks the first-step query `testCollideAdjacent` read true exactly when the walk was blocked, and false when it passed; the square's `solid` or
  `solidtrans` flag (or the `collideN`/`collideW` flag on the crossed edge) was present in every one of the 88 blocked walks (84 walking, 4 running), and the only walks that passed although the flag was present were the 17 of the OB2 exception below.
- **Stop distance.** 88 blocked walks stopped 0.438 to 0.499 tile short of the edge (mean 0.484; the 0.44 are the run-gait stops at tall fences), the same for a bench, a dumpster, a fence and a
  gate and from every one of the four directions: the feeler of PK3. Ours: 0.467 to 0.496 (114 blocked walks). The collided flag of the blocked side and `isCollidedThisFrame` were set in the stock for every blocked walk; the collided object was reported only for a door (a gate).
- **OB4 (poles and the rest walk through).** 63 of 63 walks into tiles with none of the flags passed: street light poles (`lighting_outdoor_01_0`, `_16`, `_17`), pylon feet, stop and street name signs, small
  mailboxes, standpipes, flag poles, road cones, wheelie bins, round bins, cardboard boxes, oakwood benches, plastic chairs, placed-generator tiles, low hedges, berry bushes, fence posts. The engine says the same: `isFree` is true and the query false.
  **The owner's belief that poles and trash cans are collidable in the stock does not hold for these tiles: the stock lets the character walk through them.** The bins that do stop a character are the garbage bins and dumpsters (tiles with
  `solidtrans`/`solid`), not the wheelie bin, the round bin or the box.
- **OB2 (the exception, measured).** A `solidtrans` square (a garbage bin, a counter, a table, a bench, a boulder, a crate) is **not** refused when it, or the square south of it, or the square east of it, has a hoppable fence
  piece, or when a window sits on it, on the north edge of the square south of it, or on the west edge of the square east of it: 17 of 17 walks into such a square passed (batch a: the 2 garbage-bin walks, the south neighbour's fence piece; batch b: `st_south_hop` 3, `st_east_hop` 3, `st_own_hop`
  2, `st_own_window` 2, `st_south_window` 2, `st_east_window` 3), 3 of 3 walks into plain `solidtrans` squares were blocked (`st_plain`), and the 2 walks that crossed an edge that itself collides (the target square's own
  fence piece or window frame, query true) were blocked by the edge. Ours blocked all 17 (difference, below). The same exception exists in the engine's code for the south and east neighbours' window flags and for the square's own
  window and hop flags; the `solid` (not `solidtrans`) square has no exception (source; the control `solid_south_hop` found no square).
- **Edge fences (OB3).** 43 walks into fence, gate and road-block pieces: all blocked at the edge, walking, from both sides; low, tall, metal, wood, barbed, can't-climb and gate pieces alike. The run gait vaulted the low pieces
  (HOP: low wood n and w, low metal n and w, barbed, road block n and w, gate, and the hedge row's fence beyond: 9 of 9 first runs) and was blocked by the tall pieces (4 of 4, stop 0.44): the climb is [player-traversal](player-traversal.md) TV2, ours does not climb yet (that task's gate).
- **Trees (OB5).** The ordinary tree tiles of the map are not what the stock shows at those squares: its erosion replaces them (the three `tree_solid` squares held a jumbo tree of size 5, a stretch of grass and a bush), so batch a
  tested no solid tree, only tiles without the flag (they passed, as the data says). Batch b tested the real ones: jumbo trunk tiles of size 7 and 8 (`e_*JUMBOXL_1_x`, `e_*JUMBOXXL_1_x`) with `solid` blocked (5 of 5), the
  size 5 and 6 tiles without it did not (3 of 3). One trunk square (10682, 9327) held a boulder tile of the erosion instead of the lot's trunk in the stock (PASS) where ours still has the trunk (QUESTIONS).
- **Not found / not measured.** No clean square for a parking meter (`street_decoration_01_4` to `_7`), a propane tank, a tall hedge (`f_bushes_2_0` to `_3`) or an ornamental bush with a clean lane in the scanned cells; the tiles'
  flags say none carries a collision flag. A generator the player places is an object of its own (OB7), not measured. Hydrants: the install has no tile for one.

**The table of kinds** (`python3 tests/oracle/object_collision/kind_table.py --check-stock .local/golden/player_motion/objcol-all.json`; tiles listed by `tests/oracle/object_collision/kinds.py`;
"data verdict" is the grid rule of OB1 to OB3 from the flags; "stock" and "ours" count the walking runs, `(run)` the run gait):

| kind | what | tiles (n) | collision tile flags | other properties | data verdict | stock | ours |
|---|---|---|---|---|---|---|---|
| pole_street | street light pole base | 3 | none | BlocksPlacement, HitByCar, StopCar, PhysicsShape | free | PASS 3 | PASS 3 |
| pole_pylon | electricity pylon foot | 4 | none | BlocksPlacement, HitByCar, StopCar, PhysicsShape | free | PASS 3 | PASS 3 |
| pole_pylon_metal | pylon part, metal, no vehicle flag | 2 | none | BlocksPlacement | free | PASS 3 | PASS 3 |
| sign_stop | stop sign | 4 | none | BlocksPlacement, HitByCar, StopCar, IsMoveAble | free | PASS 3 | PASS 3 |
| sign_streetname | street name sign | 1 | none | BlocksPlacement, HitByCar, StopCar, IsMoveAble | free | PASS 3 | PASS 3 |
| parking_meter | parking meter | 4 | none | BlocksPlacement, HitByCar, StopCar, IsMoveAble | free |  |  |
| mailbox_small | small mailbox on a post (container, no collision flag) | 4 | none | BlocksPlacement, HitByCar, IsMoveAble, container, IsLow | free | PASS 3 | PASS 3 |
| mailbox_large | large public mailbox (solidtrans) | 3 | solidtrans 3/3 | BlocksPlacement, HitByCar, StopCar, IsMoveAble, container | block | BLOCK 3 | BLOCK 3 |
| standpipe | standpipe | 1 | none | BlocksPlacement, StopCar, IsMoveAble | free | PASS 3 | PASS 3 |
| flagpole | flag pole | 2 | none | BlocksPlacement, StopCar, IsMoveAble | free | PASS 3 | PASS 3 |
| road_cone | road cone | 2 | none | BlocksPlacement, HitByCar, IsMoveAble, IsLow | free | PASS 3 PASS(run) 1 | PASS 3 PASS(run) 1 |
| gas_pump | fuel pump | 2 | solid 2/2 | BlocksPlacement | block | BLOCK 3 | BLOCK 3 |
| newspaper_box | newspaper box (solidtrans) | 4 | solidtrans 4/4 | BlocksPlacement, IsMoveAble, container, IsLow | block | BLOCK 3 | BLOCK 3 |
| barrier_post | barrier post (solidtrans) | 2 | solidtrans 2/2 | BlocksPlacement, IsMoveAble, IsLow | block | BLOCK 3 | BLOCK 3 |
| road_block_n | concrete road block, north edge, low | 1 | collideN 1/1, HoppableN 1/1 | BlocksPlacement, StopCar, IsMoveAble, IsLow | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| road_block_w | concrete road block, west edge, low | 1 | collideW 1/1, HoppableW 1/1 | BlocksPlacement, StopCar, IsMoveAble, IsLow | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| bin_wheelie | wheelie bin (container, HitByCar, no solid) | 4 | none | BlocksPlacement, HitByCar, IsMoveAble, container | free | PASS 3 | PASS 3 |
| bin_round | round or recycle bin (container, no solid) | 2 | none | BlocksPlacement, HitByCar, IsMoveAble, container, IsLow | free | PASS 3 | PASS 3 |
| bin_garbage | garbage bin (solidtrans) | 4 | solidtrans 4/4 | BlocksPlacement, IsMoveAble, container, IsLow | block | BLOCK 1 PASS 2 | BLOCK 3 |
| dumpster | dumpster (solid) | 8 | solid 8/8 | BlocksPlacement, IsMoveAble, container | block | BLOCK 3 | BLOCK 3 |
| bin_box | cardboard box (container, no solid) | 4 | none | BlocksPlacement, HitByCar, IsMoveAble, container, IsLow | free | PASS 3 | PASS 3 |
| bench_park | park bench (solidtrans) | 6 | solidtrans 6/6 | BlocksPlacement, IsMoveAble, IsLow | block | BLOCK 3 | BLOCK 3 |
| bench_oak | oakwood bench (bed flag only) | 4 | none | BlocksPlacement, IsMoveAble, IsLow | free | PASS 3 | PASS 3 |
| chair_plastic | plastic chair (bed flag only) | 4 | none | BlocksPlacement, IsMoveAble, IsLow | free | PASS 3 | PASS 3 |
| barrel | barrel (solidtrans) | 4 | solidtrans 4/4 | BlocksPlacement, IsMoveAble, IsLow | block | BLOCK 3 | BLOCK 3 |
| crate | wooden crate (solidtrans) | 3 | solidtrans 3/3 | BlocksPlacement, IsMoveAble, container, IsLow | block | BLOCK 3 | BLOCK 3 |
| boulder | boulder (solidtrans) | 4 | solidtrans 4/4 | BlocksPlacement, IsLow | block | BLOCK 3 | BLOCK 3 |
| stump | tree stump | 3 | solidtrans 2/3 | BlocksPlacement, IsMoveAble, IsLow | mixed | BLOCK 3 | BLOCK 3 |
| log_stack | stack of logs (solid or solidtrans) | 3 | solid 1/3, solidtrans 2/3 | BlocksPlacement, IsLow | block | BLOCK 3 | BLOCK 3 |
| propane_tank | propane tank | 2 | none | BlocksPlacement, IsMoveAble, IsLow | free |  |  |
| generator | placed generator sprite | 4 | none | BlocksPlacement | free | PASS 2 | PASS 2 |
| hedge_low | low hedge | 6 | none | BlocksPlacement, IsMoveAble, IsLow | free | HOP(run) 1 PASS 3 | PASS 3 PASS(run) 1 |
| hedge_tall | tall hedge | 3 | none | BlocksPlacement, IsMoveAble | free |  |  |
| shrub_ornamental | ornamental bush | 3 | none | BlocksPlacement, IsMoveAble, IsLow | free |  |  |
| bush_berry | berry or generic bush | 5 | none | BlocksPlacement, IsMoveAble, container, IsLow | free | PASS 3 PASS(run) 1 | PASS 3 PASS(run) 1 |
| tree_solid | tree with solid (trunk) | 6 | solid 6/6 | BlocksPlacement | block | PASS 3 | PASS 3 |
| tree_nosolid | tree without solid | 3 | none | BlocksPlacement | free | PASS 3 PASS(run) 1 | PASS 3 PASS(run) 1 |
| fence_low_wood_n | low wooden fence, north edge | 4 | collideN 4/4, HoppableN 4/4 | HitByCar | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_low_wood_w | low wooden fence, west edge | 4 | collideW 4/4, HoppableW 4/4 | HitByCar | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_low_metal_n | low metal fence, north edge | 2 | collideN 2/2, HoppableN 2/2 | HitByCar | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_low_metal_w | low metal fence, west edge | 2 | collideW 2/2, HoppableW 2/2 | HitByCar | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_low_barb_n | low barbed-wire fence, north edge | 2 | collideN 2/2, HoppableN 2/2 | HitByCar | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_tall_wood_n | tall wooden fence, north edge | 3 | collideN 3/3, TallHoppableN 3/3 | HitByCar | block | BLOCK 3 BLOCK(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_tall_wood_w | tall wooden fence, west edge | 3 | collideW 3/3, TallHoppableW 3/3 | HitByCar | block | BLOCK 3 BLOCK(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_tall_metal_n | tall metal fence (chain link), north edge | 2 | collideN 2/2, TallHoppableN 2/2 | HitByCar | block | BLOCK 3 BLOCK(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_tall_metal_w | tall metal fence (chain link), west edge | 2 | collideW 2/2, TallHoppableW 2/2 | HitByCar | block | BLOCK 3 BLOCK(run) 1 | BLOCK 3 BLOCK(run) 1 |
| fence_nocross_n | tall metal fence that cannot be climbed, north edge | 2 | collideN 2/2, CantClimb 2/2 | none | block | BLOCK 3 | BLOCK 3 |
| fence_post | fence post alone | 4 | none | HitByCar | free | PASS 3 | PASS 3 |
| gate_n | fence gate, north edge | 3 | collideN 3/3, HoppableN 3/3 | none | block | BLOCK 3 HOP(run) 1 | BLOCK 3 BLOCK(run) 1 |
| control_fridge | furniture, control (solid or solidtrans) | 3 | solid 1/3, solidtrans 2/3 | BlocksPlacement, IsMoveAble, container | block | BLOCK 1 | BLOCK 1 |
| tree_xxl_trunk | extra-large jumbo tree trunk tile (solid) | 6 | solid 6/6 | BlocksPlacement, HitByCar, StopCar | block | BLOCK 2 PASS 1 | BLOCK 3 |
| tree_xl_trunk | large jumbo tree trunk tile (solid) | 6 | solid 6/6 | BlocksPlacement, HitByCar, StopCar | block | BLOCK 3 | BLOCK 3 |
| tree_jumbo_trunk | jumbo tree tile without solid (size 5 and 6) | 6 | none | none | free | PASS 3 | PASS 3 |
| st_plain | see-through solid square, nothing hoppable or windowed near | any | solidtrans | none | block | BLOCK 3 | BLOCK 3 |
| st_south_hop | see-through solid square, hoppable fence piece on the square to its south | any | solidtrans | none | free (OB2 exception) | PASS 3 | BLOCK 3 |
| st_east_hop | see-through solid square, hoppable fence piece on the square to its east | any | solidtrans | none | free (OB2 exception) | PASS 3 | BLOCK 3 |
| st_own_hop | see-through solid square with a hoppable fence piece on it | any | solidtrans | none | free (OB2 exception) | BLOCK 1 PASS 2 | BLOCK 3 |
| st_own_window | see-through solid square with a window on it | any | solidtrans | none | free (OB2 exception) | BLOCK 1 PASS 2 | BLOCK 3 |
| st_south_window | see-through solid square, window on the north edge of the square to its south | any | solidtrans | none | free (OB2 exception) | PASS 2 | BLOCK 2 |
| st_east_window | see-through solid square, window on the west edge of the square to its east | any | solidtrans | none | free (OB2 exception) | PASS 3 | BLOCK 3 |
| solid_south_hop | fully solid square, hoppable fence piece on the square to its south (control: still blocks) | any | solid | none | block |  |  |

### Furniture (measured 2026-11-12, task FU1)

**The owner's report.** In a shop (the Gas2Go petrol station near 10670, 10620: glass-door coolers, white wall shelves with wooden brackets, beige racks with hooks) a solid strip of about 0.75 tile
beside a cooler and a shelf cannot be walked into, and the owner suspects that many furniture hit boxes are wrong. **Result: the stock's rule is the same and the strip is the stock's.** Every furniture tile is stopped by its
flags at the whole square (OB11); ours equals the stock in 254 of 255 walks.

**Method.** `tests/oracle/object_collision/furniture_squares.py` takes every furniture piece of the tile definitions (`furniture_families.py`: 2,285 items, 3,596 pieces; block 2,126 = `solidtrans` 1,968 + `solid` 146 + 12
with a collide flag, edge 2, free 1,468) and picks, in the start map, squares with a clean lane: one walk per kind (170 kinds), one per tile of the cooler, fridge, shop shelf and rack sheets (52 tiles, 53 walks, the large coolers from all four sides), 24 walks at
four offsets along the side of a fridge, a shelf, a counter, a cooler, a wardrobe and a table, 12 walks into furniture with a window or a hoppable piece beside it (OB2), 35 walks into every tile of an item whose pieces or facings differ (OB12, OB14),
16 walks in the owner's shop (every furniture square of the Gas2Go with a lane of one square). Same walk and checker as above (`objcol` method, lane 1 or 2 squares: `furn_*`, `furn2_*`, `furn3_*`). Stock runs `furn-20261113T004457Z-7f70b2` (239 scenarios, 372 runs with the retries of the hitch check, 0 Lua errors, 0 audio streams);
converted `.local/golden/player_motion/furn-stock`; ours `.local/golden/player_motion/furn-ours-b` (release build of 2026-11-12 20:00, `-nosound`). What else was happening (checked): zombies cleared; the clean-run retries of the hitch check (up to four);
and `furnpics-20261113T013843Z-145907` (the 16 walks of the owner's shop, `furn3_*`, all equal to ours, and the pictures below; 45 runs).

| group | walks | data (OB1 to OB3) | stock | ours |
|---|---|---|---|---|
| cooler, fridge and freezer tiles (`appliances_refrigeration_01_16` to `_47`, 2-tile large coolers both pieces) | 20 | block 19, pass 1 | BLOCK 19, PASS 1 | equal |
| shop shelf, rack, counter and display tiles (`location_shop_generic_01`, zippee) | 33 | block 26, free 7 | BLOCK 26, PASS 7 | equal |
| the owner's shop (`furn3_*`: beige racks, Large Shop shelves, counters, magazine stand, seat) | 16 | block 15, free 1 | BLOCK 15, PASS 1 | equal |
| tents, loom, rack ends, fitness machines (items whose pieces or facings differ) | 35 | block 22, free 12, pass 1 | BLOCK 22, PASS 13 | equal |
| offsets 0.1, 0.3, 0.7, 0.9 along the side of six kinds | 24 | block 24 | BLOCK 24, stop 0.47 to 0.492 | BLOCK 24 |
| window or hoppable piece beside a `solidtrans` piece (OB2) | 12 | pass 12 | PASS 12 | equal |
| other furniture kinds (ovens, washers, dryers, wardrobes, cabinets, lockers, machines, tables, couches, beds, desks, drawers, piano, microwave and others) | 115 | block 72, free 35, pass 8 | BLOCK 73, PASS 42 (the extra BLOCK is the chair below) | BLOCK 72, PASS 43 |

Stop distances: stock 0.468 to 0.498 short of the square's edge (mean 0.489, 164 blocked walks), ours 0.482 in all 163 blocked walks (the build of 20:00; 0.468 to 0.487 in the build of 19:26): the PK3 feeler. The stop does not depend on where along the side the character meets the piece (stock 0.492 at four offsets of six
kinds; 0.47 at the offset 0.1 where a wall lies beside the path). Whole-square rule, no smaller box.

The one walk where ours and the stock differ: `furn_chairs_nocont_TnL_1_walk` (a medical waiting-room chair with `solidtrans`, `collideN` and its own `HoppableN`, a wall piece on the same square, walked into from the south): stock BLOCK at the square's south edge (the engine's own query true),
ours PASS into the square. The data rule OB2 says pass, and 2 of the 3 measured walks into a square with a hoppable piece of its own passed; this square differs by being one object that is both solid and hoppable, and by the wall piece. Question `sim.player.collide.furniture.chair.001`.
A first run of ours (release build of 19:26) also differed at `furn_off0_fridge_fridge_T_1_walk`: the client then started a walk with the body still facing south-east and drifted 0.08 to 0.2 tile sideways in the first updates (the stock's lateral coordinate stays the same to 1e-6); the build of 20:00 starts the body facing the walk and equals the stock there (rerun of all 255 scenarios: 254 equal).

**Pictures of the gap** (`.local/rackbody/stop_pairs.png`: stock left, ours right; the same script, the player stopped at update 100): beside the single cooler (`refrigeration_01_22`, stop 0.49 stock, 0.47 ours), the double cooler (`_18`/`_19`, 0.49 and 0.49)
and a shop rack (`location_shop_generic_01_9`, 0.50 and 0.49) the character stands in the same place relative to the drawn furniture in both, with the same bare floor between the character and the piece (the drawing does not fill its square: the front of the square is blocked and bare, and with the 0.47 to 0.50 tile of the stop that is the wide strip the owner sees; its width in tiles was not measured from the pictures). The stock's own character is clothed differently, the picture is otherwise the same.

## Differences from the stock (ours)

- **D-OB1 The see-through-solid exception is missing (17 of 17 walks differ).** Ours refuses every square whose object has `solid` or `solidtrans`; the stock does not refuse a `solidtrans` square that has a hoppable
  fence piece or a window on it or on the south or east neighbour's matching edge (OB2). A player of ours cannot walk into a counter under a window, a bin beside a fence, or a bench against a low fence, where the
  stock's can. The rule is already in player-collision PK2 ("unless a hoppable piece or window is adjacent"); the code (`TerrainCollision::square_blocked`) tests the flags only. Task OB-IMPL-1.
- **D-OB2 Run into a low hoppable edge does not vault in ours** (9 of 9 first runs): the task is TRV (TV2), not this file.
- **D-OB3 One tree trunk square differs in the world, not in the rule** (the erosion's boulder in the stock): QUESTIONS `sim.player.collide.objects.trunk.001`.
- **D-OB4 (furniture) A medical chair with its own `HoppableN` and `solidtrans` was entered by ours and refused by the stock: closed 2026-11-17** by OB16 (the wall on the chair's edge takes the low-fence flag from the square); the table batch found the same difference at four more squares (a low house wall or service-counter wall with its rail), all closed.
- **No difference for poles, signs, mailboxes, bins, benches, barrels, crates, boulders, stumps, log stacks, hedges, bushes, fences, gates, fence posts, jumbo trunks, fridges**: ours matches the stock in 146 of the 164
  walking walks; the 18 others are the 17 of D-OB1 and the one tree square of D-OB3. If the owner sees a pole or a trash can block in the stock, it is one of the tiles that carries `solid` or `solidtrans`
  (garbage bins and dumpsters, public and large mailboxes, newspaper boxes, park benches, barrels, crates) which ours blocks too, or a vehicle.

## Window shutters and porch posts (measured 2026-11-15)

Origin: owner report of 2026-11-15 (two pictures of the played game: the character stands against a grey-sided house with a window and two dark blue shutters, the
shutter drawn over its head; "whatever part this is of a window we can phase through; pretty sure that is not stock"), and the owner's addition: the posts and pillars
that hold a porch up can be walked through.

**What the objects are.** A shutter is an attached sprite of the wall (the tile set `fixtures_windows_detailing_01`, tiles 16 to 35: five colours, each with a west and a north
pair; dark blue is 28 to 31): it carries the properties `WallOverlay` and `attachedN` (or `attachedW`) and no collision flag, so it never changes a walk. The window itself is two
objects on one square, a wall piece with a window opening (flag `WindowN`/`WindowW`, which gives it `collideN`/`collideW` as the tile files are read) and the window object
(`windowN`/`windowW`); the shutters sit on the squares of the window and on the ones beside it (in the start map's shuttered fronts the window square carries both blue shutter tiles and
each neighbour one). A porch post is a tall thin tile with no collision flag: the thick cream post and the thin one of `fixtures_railings_01` (tiles 78, 79 and 33, 73: `BlocksPlacement`
only), the stair post (`fixtures_stairs_01_14`), the grey columns (`walls_detailing_02_0` to `_3`: no property at all), the large wooden post (`carpentry_03_0` to `_12`), the corner posts
of railings and walls (`WallSE`: cut flag only).

- **SH1 A wall, a window and a door stop the walking player at their edge whatever is attached to them.** Walking at the north (or west) edge of a shuttered window square, a shuttered
  wall square, a plain window square or a door square, from either side, stops the player 0.47 to 0.50 tile short of the edge: 27 of 27 walks (17 at squares chosen by the map scan,
  10 along the front of the one house below), the stock's and ours equal. A shutter, grime or a post on the same square changes nothing. **Measured** (`porch_win_*`, `porch_wall_shutter_a/b_*`, `porch_site_n_*`).
- **SH2 A walk along the wall passes.** The squares in front of the wall can be walked along end to end, past the squares that hold a shutter, a post or a window: 20 of 20 walks passed in the
  stock and in ours (`porch_site_e_*`, `porch_site_w_*`, `porch_wall_shutter_along_2/3`; `_along_1` stopped at the same place in both). **Measured.**
- **SH3 A porch post, a pillar and a corner post are walked through.** 15 of 15 walks into squares whose only collision-relevant object is one of the post tiles above passed in the stock and in ours
  (thin railing posts, stair posts, grey columns, wooden posts, corner posts), and the two thick cream posts of the measured house stand on wall squares of the front and were walked past along the wall
  (4 of 4 passed, inside the 20 of SH2). This is OB4 for the porch family: a post stops a character only when its tile carries `solid`, `solidtrans` or a collide flag, and these carry none.
  The owner's belief that the posts hold the walker is not what the stock does. **Measured.**
- **SH4 The state of the window does not let the walking player through.** With the window put into a state before the walk, every walk at its edge was stopped 0.47 to 0.50 short: 24 of 24 stock
  walks (`porchwin_*`: opened 8, smashed 8, smashed with the glass taken out 8; at the six windows chosen by the scan the stock reported the state it was put in, at the two windows of the measured
  house the smashing took and the opening did not: those two are shut in the walk, so "opened" is measured at 6 windows). The wall piece with the opening collides whatever the window object shows, and
  the walking player does not pass a window frame (the climb is the way through, [player-traversal](player-traversal.md) TV10 to TV12). Ours: `crates/plugins/simulation/player/tests/open_window_front.rs` (open,
  smashed, glass out at both windows of the real front: still stopped on the front and from inside).
- **SH5 Sliding along the wall, running and sprinting at it.** From two squares in front of the window and of the square beside it (`shutdiag_*`, 18 scenarios: walk, run and sprint with the north key
  alone, the west key alone and both together): 12 of 18 final places of the stock and of ours agree within 0.1 tile; the walk straight at the wall stops 0.43 to 0.48 tile short; the north key alone
  slides the character east along the wall, round the house corner and on, in both; the sprints swing round the corner in both (3 of the 6 sprints differ by 0.2 to 0.7 tile, the stock's spread of a
  sprint's curve). The 3 that differ by 1 to 5 tiles (`shutdiag_walk_nw_win`, `shutdiag_run_nw_win`, `shutdiag_run_nw_right`) are the west key alone: in the stock the character slides west along the wall
  and goes in at x = 10764, the front door of the house (crossing the wall line there); ours keeps sliding along the wall to its end. The stock opens house doors at random at world start; this one stood
  open in the run. Not a window or shutter difference. **Measured.**
- **SH6 Where the character stands and how it is drawn.** The walk stops 0.47 to 0.50 tile short of the wall's edge (PK3), so a character stopped at a wall stands about half a tile in front of the
  wall line, with the dark skirting band under its feet. At the one place compared at the same coordinates and facing (10768.348, 9490.481, facing north: where our window client's character came to rest
  with the north keys held against the wall beside a shutter) the stock's head and ours are both in front of the shutter's lower end, and our live window picture equals our scripted one there (the
  head over the shutter, pixel for pixel within the sprite's edge). On the grid of places (`shutbody_grid_*`, six places 0.4 tile apart, three depths 0.2, 0.5, 0.9 tile south of the wall line) the stock's
  pictures show the body in front of the wall and its shutters at the places looked at (columns 14, 18 and 22 at depths 0.2 and 0.5 and the two measured places of `shutbody_win_*`/`shutbody_right_*`); the stock run was in fog, so the pixel counts of the check script (`tests/oracle/object_collision/shutter_body_check.py`) are
  not a gate (the check reads 0.65 to 1.03 of the clear-air count in the stock and 0.97 to 1.09 in ours; fog washes body pixels towards the background); the pictures are. **The owner's pictures (shutter
  over the character's head) were not reproduced**: neither the stock nor ours draws the shutter over the head at a place the walk allows. The character in those pictures stands closer to the wall than the
  walk's stop (the shutter's lower end is about 15 percent of the body's height lower against the head than at the stop), about on the wall line itself, so it got there by a way these walks did not take
  (a climb through the opened window, a spawn, a push). Question `sim.player.collide.shutter.front.001`.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:isSolid/isSolidTrans/isFree/isBlockedTo/testCollideAdjacent/getProperties/has`, `IsoMovingObject:isCollidedN/S/E/W/isCollidedThisFrame/getCollidedObject`,
`IsoThumpable:setBlockAllTheSquare/isBlockAllTheSquare/setCanPassThrough/isCorner/isStairs/isDoor`, `PropertyContainer:Is/has/getPropertyNames`, `IsoFlagType.solid/solidtrans/collideN/collideW`.

## Harness

`tests/oracle/object_collision/` (`kinds.py`, `find_squares.py`, `check_object_collision.py`, `kind_table.py`); scenarios `objcol_<kind>_<n>_<gait>` of `tools/parity/player_motion/scripts.py` (group `objcol`, not
in `all`); the stock side is `tools/oracle/player_motion_stock.py --scenarios objcol --label objcol` with `tests/oracle/player_motion/replay.lua` (rows `pmo`, `pmv`, flags `isCollidedN/S/E/W`); ours is
`tools/parity/player_motion/probe.py --no-build --scenarios objcol`. Commands in "Results".
