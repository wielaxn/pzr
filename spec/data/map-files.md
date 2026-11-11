# Map files: cells, squares, rooms and buildings

Ledger ids: data.maps.folders.001, data.maps.lotheader.001, data.maps.lotpack.001, data.maps.rooms.001,
data.maps.objects.001, data.maps.intensity.001, data.maps.chunkdata.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The world is built from map folders under `media/maps/`. A map folder holds one pair of files per cell of 256 by 256
squares: a cell header (`X_Y.lotheader`: the tile names the cell uses, its levels, its rooms and buildings, and a
zombie intensity per chunk) and the cell's squares (`world_X_Y.lotpack`: for each square, the tiles placed on it),
plus a collision summary per cell (`chunkdata_X_Y.bin`) and the folder's description (`map.info`). When the world
starts, the game reads every cell header of the folders the `Map` setting names and builds the meta grid: cells,
rooms, buildings and per-chunk intensity, all readable from Lua without loading any square. When a chunk of 8 by 8
squares is first created, its squares get objects made from the tile names of the cell's squares file, and each
square gets its room.

This spec covers the coordinate system, how folders are found and combined, the two cell files and the collision
summary byte for byte, the rooms and buildings the headers make (ids, bounds, the room of a square), the zombie
intensity table, and how the tile names of a square become the objects a Lua script sees. It is confirmed by the
golden `map_dump` runs (every cell, building and room of the stock map and every square of 2701 sampled chunks,
reproduced exactly by the reference reader `tools/oracle/pzmap.py`). The other files of a map folder (zones,
spawn points, basements, the world map) are in [map-extras](map-extras.md). Provenance: `spec/PROVENANCE.md`,
entry `spec/data/map-files.md`.

## Inputs

- `media/maps/<folder>/` of the install and of enabled mods (a mod's `media/maps/<folder>` is found by the same
  path; source only). Stock folders: `Muldraugh, KY` (4065 cells, the only folder with cell files), eleven town
  folders that only describe spawn choices (`Brandenburg`, `Echo Creek`, `Ekron`, `Fallas Lake`, `Irvington`,
  `March Ridge`, `Riverside`, `Rosewood`, `Valley Station`, `West Point`, each `, KY`: `map.info`,
  `spawnpoints.lua`, `thumb.png`), and `challengemaps/Tutorial` (4 cells; the tutorial only).
- The server setting `Map` (default `Muldraugh, KY`).
- The sprites of the tile definitions ([tile-definitions](tile-definitions.md)): every rule in "From tiles to
  objects" reads a sprite's object type, flags and properties as that spec gives them.
- The sandbox setting `ZombieVoronoiNoise` and the server option `Seed` (rule Z3).

## Coordinates and sizes

C1. A square is addressed by integer world coordinates (x, y, z); x grows east, y grows south, z is the level
    (0 is the ground, negative levels are below ground). A chunk is 8 by 8 squares: chunk (wx, wy) holds the squares
    with floor(x / 8) = wx and floor(y / 8) = wy. A cell is 32 by 32 chunks, 256 by 256 squares: cell (cx, cy) holds
    the chunks with floor(wx / 32) = cx and floor(wy / 32) = cy. Inside a cell, chunk (lx, ly) = (wx - 32 cx,
    wy - 32 cy) and a square's cell position is (x - 256 cx, y - 256 cy). Source: golden (Lua `getCellSizeInSquares()`
    256, `getChunkSizeInSquares()` 8, `getCellSizeInChunks()` 32; every square line lies in its chunk).
C2. A chunk holds levels -32 to 31; tiles on other levels are not placed (source only; the stock levels run from -17
    to 29, rule H5).
C3. The legacy cell is 300 by 300 squares (the cell size of older builds): legacy cell (ax, ay) holds the squares
    with floor(x / 300) = ax, floor(y / 300) = ay. It appears only in the folder priority rules (W2, Z2) and in the
    world map's XML (map-extras). Source: golden (W2 and Z2 reproduce every building and every intensity).
C4. World bounds: the meta grid spans cells -250 to 250 in x and y on the dedicated server (`getCellMinX()` ..
    `getCellMaxY()` and the meta grid's `getMinX()` .. `getMaxY()` all give -250 and 250, grid size 501 by 501), which
    is the extent of procedural world generation; it is the union of that extent and the cells of the map files.
    Map cells of the stock folder: x 0 to 77, y 0 to 62 (4065 of the 78 by 63 cells exist). Only cells with a header
    file exist in the meta grid (4065 cells in the golden). Source: golden meta line.
C5. File names: `X_Y.lotheader`, `world_X_Y.lotpack` and `chunkdata_X_Y.bin` with X, Y the cell coordinates in
    decimal, a minus sign allowed. A folder's cells are the header files it holds; a squares file without a header
    is not a cell. Source: data (every stock header has its squares and collision file), source only for the rest.

## Map folders

I1. `map.info` is a text file of `key=value` lines; each line is trimmed and its key is the text before the first
    `=`. Keys: `title`, `lots` (may repeat; each value trimmed), `description` (repeated lines are joined without a
    separator), `fixed2x` (`true` in any letter case, else false), `zoomX`, `zoomY`, `zoomS` (decimal numbers, the
    spawn screen's view), `demoVideo`, `only_for_game_mode` (a game mode id, an optional `GameMode.` prefix removed).
    Other lines are ignored. A folder without `map.info` is not a map folder. Source: data (every stock `map.info`
    reads this way: the eleven town folders have `lots=Muldraugh, KY`, `Muldraugh, KY` has none; all have
    `fixed2x=true`), source only for the parsing details.
D1. The `Map` setting names the folders to load, in priority order (first is highest). A setting that contains `;`
    is a list: each part trimmed, empty parts and repeats dropped, and nothing else is added. Otherwise the named
    folder is taken, then, depth first in file order, each folder its `map.info` names with `lots=`, skipping folders
    already taken and folders without `map.info`. Source: golden (`getLotDirectories()` lists `Muldraugh, KY` for the
    stock setting); the list form is source only.
D2. A folder in the list that does not exist is skipped (its priority number is still used up; source only).
D3. The setting value `DEFAULT` means the only map group of the installed and enabled map folders; with more than
    one group the world does not start (source only; map groups are not specified here).
D4. A world with no cell header at all does not start (source only).
D5. Mods add map folders by shipping `media/maps/<folder>/`; they take effect only through the `Map` setting (for
    example `Map=MyMod;Muldraugh, KY`). Source only.

## Cell header (`X_Y.lotheader`)

Little-endian. A number is a 32-bit signed integer. A text is the bytes up to the next line feed (10), read as
UTF-8, with one carriage return (13) before the line feed dropped.

| Field | Type | Meaning |
|---|---|---|
| magic | 4 bytes `LOTH` | optional (H1) |
| version | number | 0 or 1 |
| tile count n | number | |
| tile names | n texts | the cell's tile table, indexed 0 to n-1 |
| (version 0 only) | 1 byte | skipped |
| width, height | 2 numbers | squares per chunk side, must be 8 and 8 |
| levels | version 0: 1 number L (levels 0 to L-1); version 1: 2 numbers, lowest and highest level | |
| room count r | number | |
| rooms | r room records | below |
| building count b | number | |
| buildings | b building records | below |
| intensity | 1024 bytes | zombie intensity per chunk (Z1) |

A room record: name (text), level (number), rectangle count k, k rectangles of four numbers (x, y, width, height;
x and y in squares from the cell's corner), meta object count m, m meta objects of three numbers (type, x, y; x and y
in squares from the cell's corner). A building record: room count j, then j room numbers (0-based positions in the
room list).

H1. When the first four bytes are not `LOTH` the file has no magic and the version is its first number (source
    only; every stock header has the magic and version 1, no stock header is version 0).
H2. A version other than 0 or 1, or a chunk size other than 8 by 8, makes the cell's header unreadable: the cell
    keeps no rooms or buildings from this file and the error is logged (source only).
H3. Tile names are trimmed of surrounding white space. Room names are not trimmed. Source: data (no stock name has
    surrounding white space), source only for the difference.
H4. Room rectangles and meta object positions become world squares by adding (256 cx, 256 cy). The stored meta
    object position is kept relative to the room's bounds: its x minus the room's lowest x, its y minus the room's
    lowest y (what Lua's `getX()`, `getY()` of a meta object return). Source: golden (all 90867 rooms, all meta
    objects).
H5. Stock counts: 4065 headers, all version 1 with magic, 0 trailing bytes after the intensity table; 929097 tile
    table entries in all (each cell has its own table); 90867 rooms (5263 named `emptyoutside`), 152362 rectangles,
    15708 meta objects (types 1: 3016, 2: 616, 3: 3076, 4: 1013, 7: 7987), 9545 buildings; every room belongs to
    exactly one building; level ranges from -17..8 to 0..29, 3068 cells with only level 0. Source:
    `tools/oracle/pzmap.py survey`.
H6. A room named `emptyoutside` in any letter case is an outside area of its building (a yard or roof part), not a
    room (R3, R5). Source: golden.
H7. The meaning of the meta object types (spawn markers used by other systems) is outside this spec.

## Cell squares (`world_X_Y.lotpack`)

Little-endian, numbers as in the header.

| Field | Type | Meaning |
|---|---|---|
| magic | 4 bytes `LOTP` | optional (P1) |
| version | number | 0 or 1; present only with the magic |
| chunk count | number | 1024 in every stock file; not used |
| chunk table | 1024 entries of 8 bytes | entry (32 lx + ly): the low 4 bytes are the file offset of that chunk's data, the high 4 bytes are 0 |
| chunk data | | at the offsets |

P1. A file without the magic is version 0 and its chunk table starts at byte 4 (after the chunk count) instead of
    byte 12 (source only; every stock file has the magic and version 1). Another version is an error (P7).
P2. The chunk table is chunk-x major: the entry of chunk (lx, ly) is number 32 lx + ly. Source: golden.
P3. A chunk's data lists the squares of its cell's levels (rule H5 range, clamped to -32 .. 31), level by level from
    the lowest, inside a level x from 0 to 7 and inside x, y from 0 to 7 (y changes fastest). Each square starts
    with a number c:
    - c = -1: a run of empty squares follows; the next number s is the run length, counting this square. A run may
      cross from one level to the next. s of 0 or less counts as a single empty square that ends no run (source
      only; no stock run has it).
    - c = 0 or 1: the square is empty.
    - c > 1: a room number (one number) and then c - 1 tile numbers follow; each tile number indexes the header's
      tile table, and the square's tiles are those names in file order.
    Source: golden (every square of 2701 chunks), `pzmap.py survey` (all 4,162,560 chunks of the stock map end exactly
    where the next chunk or the file begins).
P4. The room number of a square is not used: rooms of squares come from the header (R4). Stock: -1 on every square
    except 333767, which carry the square's room position. Source: golden (R4 reproduces every square's room).
P5. Stock counts: 258,842,036 squares hold tiles, 470,852,184 tile references, at most 15 tiles on one square, 0
    trailing bytes. Source: `pzmap.py survey`.
P6. A tile name that names no sprite places nothing and is logged ("Missing tile definition"); the square's other
    tiles are placed. Source: E21 (an invented name before a floor: the floor alone); every stock name is a sprite.
P7. A chunk whose data cannot be read places nothing; the error is logged (source only).
P8. Maps whose `map.info` lacks `fixed2x=true` are old-format maps: their tile names are renamed through a fixed
    table of old to new names before use. Every stock folder has `fixed2x=true`; the table is not specified (source
    only; a question for mod maps, `spec/QUESTIONS.md`).

## Rooms and buildings

R1. Each header's rooms get, in file order, room ids `((cy * 65536 + cx) * 2^32) + n` where n is the room's position
    in the cell's room list: the rooms of the first folder that has the cell come first, the next folder's rooms are
    appended (E21: the test folder's 4 rooms take positions 0 to 3 of cell 4,28, the stock map's 39 follow). Lua reads the exact id as text with `getIDString()`; `getID()`
    returns it as a number and loses precision above 2^53. Source: golden (all 90867 room ids).
R2. Building n of a header (0-based, file order) gets the id `((cy * 65536 + cx) * 2^32) + n`. A building's rooms
    are listed in its record order, split into rooms (`getRooms()`) and outside areas (`getEmptyOutside()`, rule H6),
    each in record order. Source: golden (all 9545 buildings).
R3. Bounds: a room's x, y (`getX()`, `getY()`) are the lowest corner over its rectangles; x2, y2 (`getX2()`,
    `getY2()`) the highest x + width and y + height; `getW()`, `getH()` are x2 - x and y2 - y; `getArea()` is the sum
    of rectangle areas (overlaps counted twice); `getZ()` is the level. A building's bounds are the same over all
    rectangles of its rooms and outside areas; `getMinLevel()` and `getMaxLevel()` are the lowest and highest level
    of its rooms (outside areas not counted; 100 and -100 when it has no rooms). `isBasement()` is true when its
    first room is below level 0 (113 stock buildings). Source: golden.
R4. The room of a square (x, y, z) (Lua: the meta grid's `getRoomAt(x, y, z)`, a square's room id) is found in the
    list of rooms of its chunk: the last room in that list, not an outside area, on level z, with a rectangle
    holding the square (rectangles are half open: rx <= x < rx + w, ry <= y < ry + h). None: -1. Source: golden
    (every square of the sample).
R5. A chunk's room list: every room and outside area of each kept building (W2) whose bounds overlap the chunk,
    entered building by building in the game's list order (R6) and room by room in the building's order (rooms
    first, then outside areas). A room is entered in the chunks of its own building's cell first; a building whose
    bounds cover more than one cell is then entered in the chunks of the other cells it covers. The bounds test
    uses the chunk range floor(x / 8) .. floor((x2 - 1) / 8) (likewise in y). The outside area of a square
    (`getEmptyOutsideAt`) is the first outside area in the list on level z holding the square. No two stock rooms on
    the same level overlap, so the order only matters for user-defined rooms and mods (source only for the order).
R6. The meta grid's building list (`getBuildings()`) holds every kept building once when one folder has each cell
    (W5 for several). Its order follows the game's internal cell table and is not specified; it is informative only
    (`order` in the dump). Source: golden.
R7. A cell's `getRoomCount()` and `getBuildingCount()` are the number of rooms and of kept buildings of the cell.
    Source: golden (all 4065 cells).
R8. Random values given when the headers are read, not in the dump: each room's lights are on with probability 1/4;
    a building with more than two rooms may be alarmed (sandbox `Alarm`, power grid), and every building gets a
    random key id. Their distributions belong to later specs (source only).

## Combining folders

W1. Folders are read in priority order. A cell may be in several folders; the meta grid has one cell, which gets the
    rooms of every folder that has it (R1).
W2. (quirk Q057) A folder "has" legacy cell (ax, ay) when it holds both cell (floor(300 ax / 256), floor(300 ay / 256)) and the
    cell one further in x and y. A building of a folder is dropped when a folder of higher priority has the legacy
    cell (floor(x / 300), floor(y / 300)) of the building's lowest corner; its rooms stay in the cell's room list and
    count (R7) but belong to no kept building, so no square finds them (R4). Source: golden (single folder: all 9545
    kept); E21 (the stock buildings of cells 4,28 and 5,28 under legacy cell 4,24 are gone, their rooms still
    counted: 43 and 19 rooms, 2 and 0 buildings).
W3. The squares of a chunk: the highest-priority folder whose squares file holds the cell places its tiles first;
    every column (x, y) that got at least one tile from it is done, at every level. Then each lower folder that has
    the cell, in priority order, places its tiles on the columns not yet done, until all 64 columns are done.
    Source: E21 (chunk 153,908: the test folder's 32 columns, including a level-1 square, and the stock map's other
    32 columns).
W4. Before a folder places its first tile on a square that already holds objects, those objects are removed (the
    square is replaced, not merged). Source only.
W5. The meta grid's building list is made folder by folder (priority order), cell by cell of that folder: every
    building kept in the cell (W2, any folder's) that no folder before the current one covers with a legacy cell is
    listed. So a building of a cell held by several folders can be listed more than once (and its rooms are entered
    more than once in the chunk lists, which does not change R4). Source: E21 (the test map's building at 1034,7178
    is listed twice; 9542 entries in all).

## Zombie intensity

Z1. The header's 1024 intensity bytes are unsigned, chunk-x major: byte 32 lx + ly is chunk (lx, ly). Stock values: 0
    to 10, non-zero in 867 cells. Source: golden.
Z2. The intensity of a chunk (Lua: the meta grid's chunk data `getUnadjustedZombieIntensity()`) comes from the
    first folder, starting with the highest-priority folder that has the cell, that has the legacy cell of the
    chunk's corner square (floor((256 cx + 8 lx) / 300), floor((256 cy + 8 ly) / 300); W2); 0 when no folder has
    it. So in the stock map the chunks along the map's edge where the legacy cell is not complete read 0 whatever
    the file says. Source: golden (all 4,162,560 chunks of the 4065 cells); E21 (cell 4,28: the test folder's values
    where its legacy cell 4,24 holds the chunk corner, the stock values elsewhere; cell 4,29, not in the test
    folder, keeps the stock values).
Z3. With the sandbox setting `ZombieVoronoiNoise` on (the default) the stored value of every chunk of every cell
    read from the files is multiplied, when the cell is read at world start, by 1 or 0 from a noise mask. The
    stored values of Z1, Z2 are the file values; the golden runs of `map_dump` turn the setting off. The mask is
    exact, a function of the world seed text, the chunk's position and the layer table; the sub-rules give it.
    Zero stored values stay zero whatever the mask says. Lua reads the result with
    `getUnadjustedZombieIntensity()`. (The same rule gives a chunk's value in every folder that has the cell: the mask
    depends on the cell's position only.)
Z3a. The layer table is the shipped Lua global `zombie_voronoi` (`media/lua/server/Zombies/VoronoiNoise.lua`, run
     unmodified by the Lua runtime): a list of layers, each a table with optional keys `points` (whole number,
     default 1), `closest` (`FIRST`, `SECOND` or `SECOND_MINUS_FIRST`, default `SECOND_MINUS_FIRST`), `scale`
     (default 16.0) and `cutoff` (default 0.2). Stock: two layers, (`points` 1, `SECOND_MINUS_FIRST`, `scale` 12.0,
     `cutoff` 0.15) and (1, `SECOND_MINUS_FIRST`, 55.0, 0.08). Source: data (the file); the defaults and the other
     two `closest` values: source only (no stock use).
Z3b. The seed number n is the 32-bit signed number that Java's `String.hashCode` gives the world seed text (31 h + c
     over the UTF-16 code units; [public documentation](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/String.html#hashCode())).
     Layer number i (0 for the first) uses the 64-bit number n + i. The seed text is the server option `Seed` (the
     command line `-seed=` of the oracle server).
Z3c. A layer gives a chunk its value from the chunk's world position (cx, cy) = (32 times the cell's x plus the
     chunk's x in the cell, likewise y): u = cx / scale and v = cy / scale as 64-bit floating point numbers. For each
     of the nine unit squares (a, b) with a from floor(u) - 1 to floor(u) + 1 and b from floor(v) - 1 to floor(v) + 1
     the layer has `points` points. The points of the square (a, b) are drawn from the generator of Java's
     `java.util.Random` ([public documentation](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Random.html))
     seeded with H(a, b), taking for each point two `nextDouble()` values d1, d2 in turn: the point is (a + d1,
     b + d2). H is the signed 32-bit number made like this, with 64-bit wrapping arithmetic: h = s XOR (1619 a) XOR
     (31337 b), where s is the layer's 64-bit number; then h = h x h x h x 60493; then H = the low 32 bits of
     ((h shifted right by 13, keeping the sign) XOR h). The seed passed to the generator is H sign-extended to 64
     bits. The squared distances from (u, v) to all the points of the nine squares are sorted ascending (d0, d1,
     ...); the layer's value is d1 - d0 for `SECOND_MINUS_FIRST`, d0 for `FIRST`, d1 for `SECOND`.
Z3d. A chunk is cut (mask 0) by a layer when the layer's value is below the layer's `cutoff`; the chunk's mask is
     1 only when no layer cuts it. New value = old value x mask (0 or the old value). Source: E50 (below): the
     constants 1619, 31337, 60493, 13 and the draw order are not guessable, and the stored values agree exactly.
     With the setting off every cutoff is 0 and nothing is cut.
Z3e. Evidence, experiment E50: `tests/oracle/maps/z3_intensity_probe.lua` writes the stored value of all 1024 chunks
     of all 4065 cells with the setting on for the seeds `pzr` (run `20261104T040314Z-a06f8a`), `z3alpha`
     (`20261104T040512Z-6cb4d2`) and `Wq9` (`20261104T040538Z-42d603`); with the setting off (`map_dump` golden
     `20261103T153734Z-99fbfd`) 143,061 values are non-zero; the mask of Z3c to Z3d predicts every one of the
     4,162,560 values of each seed exactly (63,461, 65,758 and 65,840 non-zero values cut), 0 differences
     (`tests/oracle/maps/check_z3.py`, reference `tools/oracle/pzmap_noise.py`). A run that names a second seed on the
     command line after the scenario's fixed one keeps the first, so seeds are passed with `run.py --seed`. Not
     measured: seed texts with characters outside the Basic Latin block (the hash rule is the documented one), a mod
     that changes `zombie_voronoi` (the keys of Z3a), and worlds loaded from a save (the saved meta cell files).
     Cost note for the implementer: a layer touches nine squares per chunk; the points of a unit square are drawn
     once and can be kept (the 4065 stock cells touch 29,668 unit squares for layer 0 and 1,605 for layer 1).
Z4. How intensity becomes zombie counts (sandbox population settings) is population behaviour, not part of this
    spec.

## From tiles to objects

When a chunk is first created (not loaded from a save), each square that holds tiles gets a square object, and so
does every square next to it inside the same chunk on the same level (those stay empty). Each tile name of the
square, in file order, then adds to the square's object list by these rules. "The sprite" is the sprite of the tile
name (tile-definitions); "type" is its object type; flags and properties are the sprite's.

O1. The square's room is set by R4 before its tiles are placed.
O2. Window variants: a sprite that is the smashed or the glass-removed version of a window (a sprite with flag
    `windowN` or `windowW` that has the property `SmashedTileOffset` or `GlassRemovedOffset` = k, not 0, names the
    sprite whose name has its tile index plus k) is placed as that window: the rules below use the intact window's
    sprite, and the window shows the placed sprite (`getSprite()` names the placed tile). A sprite that is both
    counts as glass removed. Source: golden (`walls_commercial_01_44`, `_45` windows).
O3. Floors: a sprite with flags `solidfloor` and `diamondFloor` and without `transparentFloor`, placed on a square
    whose floor (the first object with `solidfloor`) has `diamondFloor`, replaces that floor's sprite and clears its
    attached sprites, and adds no object; when that floor's sprite has the flag `EntityScript` the old floor is
    removed instead and the new floor is added as a new object (R10). Source: golden.
O4. Object kinds, first match wins (Lua `getObjectName()` in brackets): type `doorW` or `doorN` (`Door`); type
    `lightswitch` (`LightSwitch`); type `curtainN`, `curtainS`, `curtainE`, `curtainW` (`Curtain`); flag `windowW` or
    `windowN` (`Window`); flag `WindowW` or `WindowN`: a window frame (O7); flag `container` with the property
    `container` = `barbecue` or `barbecuepropane` (`Barbecue`), = `fireplace` (`Fireplace`), = `campfire` except
    the sprites `camping_01_04` to `camping_01_06` (`Fireplace`); property `container` = `brazier` (`Fireplace`);
    property `IsoType` = `IsoCombinationWasherDryer` (`CombinationWasherDryer`); `container` = `clothingdryer`
    (`ClothingDryer`), `clothingwasher` (`ClothingWasher`), `woodstove` (`Fireplace`); `container` = `stove`,
    `toaster`, `coffeemaker` or `microwave` (`Stove`); type `jukebox` (`Jukebox`); type `radio` (`Radio`); property
    `signal` = `radio` (`Radio`) or `tv` (`Television`), any other `signal` value adds nothing; property
    `Countertop` (O8; the property is spelt with a small t, as in the tile definitions); flag `WallOverlay` (O10); flag `FloorOverlay` (O11); property `CustomName` = `Mannequin`
    (`Mannequin`); type `tree` (O12); otherwise a plain object (`IsoObject`). Source: golden for `Door`,
    `LightSwitch`, `Curtain`, `Window`, `IsoWindowFrame`, `Fireplace`, `Stove`, `ClothingWasher`, `ClothingDryer`,
    `Radio`, `Television`, `Tree`, `IsoObject`; the rest source only (no sampled square has them).
O5. Making a window changes the sprite definitions for the rest of the run: the window sprite loses the flags `cutN`
    and `cutW` and gets `cutN` and `windowN` (north window, flag `windowN`) or `cutW` and `windowW`; and the sprites at
    its `OpenTileOffset`, `SmashedTileOffset` and `GlassRemovedOffset` (the smashed one when there is no
    `GlassRemovedOffset`) get every property, flag and the object type of the window sprite. Later rules (O6, O7,
    O10) see the changed sprites. Source: golden (wall overlays attach to windows by their new `cutN`).
O6. (quirk Q068) Position: an object whose sprite has `cutW` or `cutN` **as written in the tile definitions**, or whose type is
    `doorFrN` or `doorFrW`, or that has the property `TreatAsWallOrder`, and is not a door, goes just before the last
    door already on the square; any other object goes at the end. The flags that making a window adds to a sprite (O5)
    do not count here: a window placed after a door on the same square stays after it (found by experiment E51, two
    chunks of the basement run, `20261104T035616Z-d8d6c8`; the base golden has no such square). Doors, windows and
    curtains placed at the end also enter the square's special list (`getSpecialObjects()`); placed before a door
    they do not. Source: golden (special flags of every sampled object) and E51 (the window-after-door case); the
    before-a-door case for walls and door frames: source only.
O7. Window frame: when an object of type `wall` with `cutW` (frame flag `WindowW`) or `cutN` (frame flag `WindowN`)
    is already on the square (the last such), the frame sprite is attached to it; otherwise a window frame object is
    added (`IsoWindowFrame`). Source: golden.
O8. Countertop: a sprite with the property `Countertop` (56 stock sprites, all spelt so) is attached to the last
    object on the square that has the property `CountertopAttach`; with no such object it becomes a plain object.
    Source: E51 (chunk 851,650 of the basement run: `fixtures_counters_01_125` attached to
    `location_hospitality_sunstarmotel_02_42`, which holds a `counter` container). An earlier version of this spec
    and of the reference reader spelt the property `CounterTop`, which matches no sprite; the base golden has no square
    where the difference shows.
O9. Curtains start open: a curtain tile whose tile index modulo 8 is 0 to 3 is a closed curtain and shows the
    sprite four indices later; others show their own sprite (the tile name stays the placed one, `getTile()`).
    Source: golden (`fixtures_windows_curtains_01_90` shows `_94`).
O10. Wall overlay (flag `WallOverlay`) attaches to: with flag `attachedSE`, the first object with `WallSE`; with
     `attachedW`, the first object with `cutW` and without `WallSE`, else the first special window whose sprite has
     `WindowW` and is not north, else the first west door with a `GarageDoor` value 1 to 6 that is closed (or open
     with value 4 or more); with `attachedN` the same with `cutN`, `WindowN`, north; with none of the three, the last
     object with `cutW` or `cutN`. Without a host the overlay becomes a plain object. Source: golden.
O11. Floor overlay (flag `FloorOverlay`): attached to the square's floor; dropped when there is none. Source: golden.
O12. Tree (type `tree`): a sprite whose name starts with `vegetation_trees` is dropped unless the square's floor
     sprite name starts with `blends_natural`; a tree replaces an earlier tree on the square (the earlier one is
     removed, the new one added at the end). Source: golden for the kept trees, source only for the drop.
O13. Containers: an object made from a sprite with the flag `container` gets a container of the type given by the
     property `container`, except the types `fruitbusha` to `fruitbushe` and `corn`; a sprite with the property
     `Freezer` adds a second container of type `freezer` (or the first when there is no other). Lua: the object's
     `getContainerCount()`, `getContainerByIndex(i):getType()`. Source: golden. Container capacity and position
     (properties `ContainerCapacity`, `ContainerPosition`, `FreezerCapacity` (default 15), `FreezerPosition`) and the
     loot that fills containers later are not in the dump.
O14. After all tiles of a square: an object whose sprite has `StackReplaceTileOffset` = k (not 0) takes the sprite
     whose id is its sprite's id plus k (when that id exists). Source: golden (no differences), source only for the
     render offsets of stacked tables.
O15. Each object made remembers the placed tile name (`getTile()`), also when its sprite differs (O2, O9). Objects
     that become attached sprites are listed by the host's `getAttachedAnimSprite()` in attach order. Source: golden.
O16. On a client a sprite without a texture shows a stand-in image and a plain object is dropped when even that is
     missing; the server keeps it (source only).
O17. Random values given here, not in the dump: plant tints (flag `vegitation`), window locks (sandbox locked houses),
     door locks, light switch state. Their distributions belong to later specs.
O18. Floors on roof levels are not placed when a chunk is created: a roof-level square over a room whose tiles are sloped roof pieces has no floor until a player stands over the room, then the game adds one (the rule, its trigger, the squares and the sprites are in `spec/render/cutaway.md` C31). Source: the golden listings with and without the player at the roof level.

## Collision summary (`chunkdata_X_Y.bin`)

K1. A 16-bit big-endian version (1 in every stock file), then 1024 chunk records, chunk-y major (record 32 ly + lx).
    A record is one byte, the chunk's kind; kind 2 is followed by 64 bytes, one per square (index x + 8 y). Kinds 0,
    1, 3, 4, 5 have no square bytes. Stock: 4065 files, 0 trailing bytes, kinds 0: 3,744,045, 1: 1, 2: 113,239,
    3: 139,106, 4: 453, 5: 165,716. Source: data (the reader in `tools/oracle/pzmap_chunkdata.py`).
K2. Square bits (source only): 1 solid, 2 wall on the north edge, 4 wall on the west edge, 8 water, 16 inside a room;
    kinds 0 to 4 mean empty, all solid, mixed, all water, all room. Bit 32 and kind 5 occur only outside the old map
    extent (squares x >= 19800 or y >= 15900, and y < 4800 at the west edge), apparently "no map" (data, meaning
    unconfirmed).
K3. The file is handed whole to the game's closed native collision and population library at world start; no Lua
    can read it. Its use is specified with the native subsystems (phase 5); this spec gives the format only.

## Ranges and edge cases

- Empty cell: a header with no rooms and buildings still makes a meta grid cell (cells with all-zero intensity
  exist; 3198 stock cells have no non-zero intensity).
- A square with tiles on a level outside -32 .. 31 is not placed (C2).
- A chunk loaded from a save is not built from the map files again; saves are a later step (9.1).
- Basements and their access stamps (map-extras B rules) add buildings, rooms and tiles after these rules; the
  golden runs place none (empty placement file), so every value here is the map files' own.
- Two goldens on the same jar give identical lines (determinism check of the oracle runner).

## Randomness

None in the compared values (R8 and O17 list the random values that are not compared). Procedural world generation,
foraging and attachment passes on new chunks are off in the golden runs (server options `-no-worldgen`,
`-no-foraging`, `-no-attachment`); what they add to squares belongs to later specs.

## Lua-visible API

Globals: `getWorld()`, `getCell()`, `getLotDirectories()`, `getCellMinX()`, `getCellMaxX()`, `getCellMinY()`,
`getCellMaxY()`, `getCellSizeInSquares()`, `getChunkSizeInSquares()`, `getCellSizeInChunks()`, `getMapInfo(name)`.
World: `getMetaGrid()`. Meta grid: `getMinX()`, `getMaxX()`, `getMinY()`, `getMaxY()`, `getWidth()`, `getHeight()`,
`getCellData(cx, cy)`, `getChunkData(wx, wy)`, `getChunkDataFromTile(x, y)`, `getBuildings()`, `getRoomAt(x, y, z)`,
`getEmptyOutsideAt(x, y, z)`, `getBuildingAt(x, y)`, `getRoomDefByID(id)`. Meta cell: `getX()`, `getY()`,
`getChunk(i)` (i = lx + 32 ly), `getChunk(lx, ly)`, `hasChunk(i)`, `getRoomCount()`, `getBuildingCount()`. Meta
chunk: `getUnadjustedZombieIntensity()`, `getZombieIntensity(random)`, `getRoomsSize()`. Building: `getID()`,
`getIDString()`, `getX()`, `getY()`, `getX2()`, `getY2()`, `getW()`, `getH()`, `getMinLevel()`, `getMaxLevel()`,
`getRooms()`, `getEmptyOutside()`, `getRoomsNumber()`, `getArea()`, `getCellX()`, `getCellY()`, `getCellX2()`,
`getCellY2()`, `getChunkX()`, `getChunkY()`, `isBasement()`, `isAlarmed()`, `getKeyId()`. Room: `getID()`,
`getIDString()`, `getName()`, `getZ()`, `getRects()` (rectangle: `getX()`, `getY()`, `getW()`, `getH()`, `getX2()`,
`getY2()`), `getX()`, `getY()`, `getX2()`, `getY2()`, `getW()`, `getH()`, `getArea()`, `isEmptyOutside()`,
`getBuilding()`, `getObjects()` and `getMetaObjects()` (meta object: `getType()`, `getX()`, `getY()`, `getRoom()`).
Chunk (the dump creates one with `IsoChunk.new(cell)`, `assignLoadID()`, `LoadChunk(wx, wy, nil)`): `getMinLevel()`,
`getMaxLevel()`, `getGridSquare(lx, ly, z)`. Square: `getX()`, `getY()`, `getZ()`, `getObjects()`,
`getSpecialObjects()`, `getRoomID()`, `getRoom()`, `getBuilding()`, `getFloor()`. Object: `getSprite()`,
`getObjectName()`, `getTile()`, `getAttachedAnimSprite()` (each: `getParentSprite()`), `getContainerCount()`,
`getContainerByIndex(i)`, `getContainer()`.

## Harness

`tools/parity/map_files` (exact) against golden `map_dump` runs `20261103T153349Z-c6102e` and `20261103T153734Z-99fbfd`
(identical body lines, 430,501 lines). Folder combination (D1, R1, R4, R7, W1 to W5, Z2 with two folders, P6):
experiment E21 (`tests/oracle/maps/`, run `20261103T154456Z-b5ff00`, 284 of 284 lines equal to `check_e21.py`). The scenario (`tools/oracle_mod/media/lua/server/PzrMapDump.lua`) writes every meta grid cell
(counts, all 1024 intensities), every building and room, and every square of the sampled chunks: sample rule S1 (one
chunk per cell with cx + cy even, chunk (lx, ly) = ((7 cx + 13 cy) mod 32, (11 cx + 3 cy) mod 32)) and S2 (every
chunk overlapping a building that is not a basement and whose bounds start in a chunk with wx and wy divisible by 16,
or that has a level of 8 or more or of -2 or less); 2701 chunks, 323,323 squares with objects. Spec evidence: the
reference reader `python3 tools/oracle/pzmap.py dump` writes the dump from the install's files and the `tiles_dump`
golden by these rules; `tools/parity/map_files/compare.py --engine .local/engine/map_dump_reference.jsonl` gives 0
differences on both goldens.
