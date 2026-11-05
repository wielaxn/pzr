# Map folder extras: zones, spawn points, basements, streets and the world map

Ledger ids: data.maps.zones.001, data.maps.spawnpoints.001, data.maps.basements.001, data.maps.streets.001,
data.maps.worldmap.001
Tier: exact (zones, basements formats), free (world map: client only)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

Besides its cell files ([map-files](map-files.md)) a map folder can hold zone tables (`objects.lua`, `regions.lua`,
`roomtones.lua`), spawn points (`spawnpoints.lua`), basement definitions (`basements.lua`, with the stamp files of
`media/binmap` and `media/basement_access`), streets (`streets.xml`), world generation overrides
(`WorldGenOverride.lua`), biome images (`maps/biomemap_X_Y.png`) and the in-game map's data (`worldmap*.xml`,
`*.xml.bin`, image pyramids, `worldmap-annotations.lua`, `thumb.png`, `worldmap.png`). This spec gives their formats
and what the server does with them. Most of the loading is done by shipped Lua (`media/lua/server/metazones/`), which
the engine runs unmodified (phase 6); the engine provides the Lua-visible registration functions named below.
Provenance: `spec/PROVENANCE.md`, entry `spec/data/map-extras.md`.

Confirmation: zone counts and zone lookups by oracle experiment E23; basement placement, building merging and chunk
stamping exactly by E51 and E52 (2026-11-04, B6 to B9: the saved placement file kept beside the dump); file formats
by the reference readers `tools/oracle/pzmap_zones.py`, `pzmap_pzby.py`,
`pzmap_worldmap.py` over every stock file. Rules marked "source only" are not confirmed by an oracle.

## Zones (`objects.lua`, `regions.lua`, `roomtones.lua`)

Z1. `objects.lua` is Lua source that sets the global `objects` to a list of zone entries. An entry is either a
    rectangle `{name = .., type = .., x = .., y = .., z = .., width = .., height = .. [, properties = {..}]}` or a
    geometry `{name, type, z, geometry = "polygon" | "polyline", points = {x1, y1, x2, y2, ...} [, lineWidth = n]
    [, properties]}`. Coordinates are world squares. Polygons are not closed (the first point is not repeated).
    `properties` is a flat table of text, number and boolean values. There is no version key. Source: data (stock:
    37316 entries: 32498 rectangles, 4430 polygons, 388 polylines; 2 to 112 points; 258 polylines carry
    `lineWidth` 3 to 16).
Z2. Stock entries by type (rectangle / polygon / polyline): ParkingStall 9686/0/0, Vegitation 7215/1927/0, Nav
    5116/420/265, TownZone 2607/85/0, Forest 1636/814/0, FarmLand 1062/616/0, ZombiesType 1524/28/0, DeepForest
    762/341/0, WaterFlow 840/0/0, Basement 455/0/0, WorldGen 266/131/0, Ranch 344/9/0, SpawnPoint 332/0/0, ZoneStory
    171/0/0, Farm 120/51/0, Mannequin 133/0/0, Animal 0/0/121, RoomTone 99/0/1, WaterZone 49/0/0, TrailerPark 41/7/0,
    LootZone 23/0/0, untyped 17/1/1. Source: data (`pzmap_zones.py`).
Z3. Loading is shipped Lua run on the event `OnLoadMapZones` (after the cell headers are read, before saved zones
    load; server and single player only). It walks the folder list from the lowest priority to the highest and, for
    each folder with `objects.lua`, first removes the zones earlier folders placed where this folder has legacy
    cells (Z9), then loads `objects.lua`, `regions.lua`, `roomtones.lua`, then drops repeated vehicle zones (Z10).
    Each entry is passed by type to one of the Lua-visible registration functions (Lua API section). The routing
    (which types are skipped, which become vehicle, animal, mannequin, water, basement or world-generation zones) is
    the shipped Lua's; source: the shipped Lua (read as data).
Z4. Not registered from `objects.lua` (the shipped Lua skips them): Vegitation, DeepForest, Forest, TownZone, Farm,
    FarmLand, TrailerPark, Nav (23085 stock entries). Foraging zone types come from the biome images instead (G1),
    Nav zones from `streets.xml` (N2). Source: the shipped Lua; E23: the server's plain zone list holds 5341 zones,
    none of these types except Nav (2039 rectangles and 664 polylines, all from streets); the others are
    ZombiesType 1524 rectangles and 28 polygons, Ranch 344 and 9, SpawnPoint 332, ZoneStory 171, Region 168,
    LootZone 23, BuildingName 18, untyped 17 rectangles, 1 polygon and 1 polyline, NoGas 2 (vehicle, animal,
    mannequin, water, basement, world-generation and room tone zones are kept in their own lists).
Z5. A zone is refused (logged `not adding suspicious zone` with name, type, position and size, and not added) unless
    x and y are not below the meta grid's lowest cell corner (cell number times 256) minus 100,
    x + width and y + height are at most the highest cell's far corner plus 100, z is from -32 to 31, and width and
    height are at most 1202. The meta grid's cell bounds are the lot cells' bounds widened to include the cells -250
    to 250 in both directions (golden meta line: `grid_bounds` -250, -250, 250, 250 for the stock map), so with the
    stock map and any map inside those cells only the z limits and the size limit refuse a zone. The golden server log
    has one refused street zone (`"" "Nav" 8343,12316,0 2244x18`: too long). Zones with bounds (rectangles and widened
    polylines) are checked on their bounds; polygons and polylines without width have no bounds (Z7) and are
    checked on the sentinel bounds, which pass the position limits. Source: E23 (the size limit); the position
    limits source only, read from the grid bounds, not from the lot cells as an earlier version of this rule said.
Z6. A zone belongs to every chunk it overlaps on its own level. The zones at a square (Lua `getZones(x, y, z)`,
    meta grid `getZonesAt`): a rectangle holds the squares x <= sx < x + width (likewise y) on level z; a polygon holds
    a square whose centre (sx + 0.5, sy + 0.5) is inside it; a polyline with a width holds the squares inside its
    outline (the line widened by half the width on each side, square ends, mitred corners); a polyline without width
    and a point hold none. `getZone(x, y, z)` gives the newest zone at the square of one of the types DeepForest,
    Farm, FarmLand, Forest, Vegitation, Nav, TownZone, TrailerPark, else the newest zone at the square. Source only,
    except: E23 `getZones` at (12120, 1250, 0), inside a ZombiesType polygon, gives only the Region zone holding it
    (Z7), and at three town squares the Region rectangle that holds them.
Z7. Bounds of geometry zones: a polyline with a width gets the bounds of its outline; a polygon, and a polyline
    without width, keep the bounds x = y = 2147483647 with width = height = 2, so no chunk holds them and square
    lookups never find them. Stock: 131 WorldGen polygons, 28 ZombiesType, 9 Ranch, 2 untyped polygons and the 121
    Animal polylines (animal zones are kept separately from their points). Source: E23 (all 28 ZombiesType, 9 Ranch
    and 2 untyped geometry zones of the plain list have x = y = 2147483647, width = height = 2; every rectangle and
    widened polyline has real bounds).
Z7a. The outline of a widened polyline: its points are moved by half a square on both axes when the width is odd (0 when
     even), the path is offset by half the width to each side with mitred joins and flat (butt) ends; the bounds start
     at the floor of the outline's lowest corner and have width = ceil(highest corner) - floor(lowest corner) + 1
     (likewise height). The test for the squares such a zone holds (Z6) uses the same outline, taking the square's centre
     (x + 0.5, y + 0.5) by the winding number; `objects.lua` polylines with `lineWidth` get the width through the
     property `LineWidth` and use the same rule (a width of 0 or a missing one leaves the zone without bounds). A
     saved zone keeps its width as a byte, 0 to 255. Source only (E23's 664 street polylines fit it exactly).
Z1a. An entry of `objects.lua` or `regions.lua` that lacks a number where the loader needs one (x, y, z, width or
     height of a rectangle; the point list of a geometry; an unknown geometry word) makes the shipped loader raise a Lua
     error. There is no protection around the loop, so the entries after it in that file are not registered, nor the
     files after it for that event. Source only (not measured); the engine's choice of skipping the entry is a
     deviation to record if kept.
Z8. Vehicle zones (types `Vehicle` and `ParkingStall`): their name (or type when the name is empty) keys the
    shipped vehicle zone distribution table; cars appear when a chunk is first created (vehicle behaviour, phase 5).
    `ParkingStall` properties: `Direction` (N, E, S, W), `FaceDirection`. Source: data, shipped Lua.
Z9. Several folders: before a folder's zones load, each plain zone of earlier (lower-priority) folders that overlaps
    a legacy cell this folder has (map-files W2) is cut to the part outside that 300-square cell; vehicle,
    mannequin and world-generation zones overlapping it are dropped. Source only.
Z10. After each folder, a vehicle zone with the same x, y, width and height as an earlier one is dropped (3 stock
    repeats). Source only.
Z11. `regions.lua` sets `regions` to a list of rectangles (stock: 168 Region with 9 town names, 18 BuildingName,
    11 Mannequin, 2 NoGas). `roomtones.lua` sets `objects` to 7701 one-square RoomTone rectangles with properties
    `RoomTone` (240 names) and `EntireBuilding`. Source: data.
Z12. Zones and their properties are saved with the world; a loaded world does not read the files again (save
    format, step 9.1). Source only.

## Spawn points (`spawnpoints.lua`)

S1. `spawnpoints.lua` defines a global function `SpawnPoints()` returning a table keyed by profession id, each a
    list of `{posX = x, posY = y, posZ = z}` in world squares (stock Muldraugh: 25 professions; the town folders
    have their own files). A point may also be `{worldX, worldY, posX, posY [, posZ]}` meaning x = 300 worldX + posX
    (legacy cells) or `{position = "center"}`. Source: data; the other forms source only.
S2. Spawn regions on a server: the server's `<servername>_spawnregions.lua` in its settings folder (created by
    default with four towns, each `{name = .., file = "media/maps/<folder>/spawnpoints.lua"}` or `serverfile =`);
    else the map folder's `spawnregions.lua` when `Map` names one folder; else one region per listed folder with a
    `spawnpoints.lua`. Regions without points are dropped. Source: server-options S2 and E47 (the regions the server
    sends to a joining client are the engine's concern: E56 saw the region `Muldraugh, KY` accepted).
S3. `SpawnPoint` zones of `objects.lua` (332) are plain zones only; no spawn rule reads them. Source only.
S4. A player's spawn point is chosen by the server when it handles the create-player request (packet 5; the request
    names a spawn region, a profession and the traits; the answer holds the position). In this order, the first
    that applies:
    a. Region name `WithPlayer1` to `WithPlayer4` (a text starting `WithPlayer` followed by a digit 1 to 4): when
       the server option `PlayerRespawnWithSelf` (the player's own slot) or `PlayerRespawnWithOther` (another slot)
       allows it and that player is connected, the point is that player's square (whole numbers, level included).
       Otherwise the point stays 0, 0, 0 and the fallback of d applies. Source only.
    b. The server option `SpawnPoint` is not empty and not the default `0,0,0`: it is split at commas; exactly three
       parts that read as whole numbers after trimming blanks give the point (x, y, level); anything else logs
       `SpawnPoint must be x,y,z` and leaves the point at 0, 0, 0 (then d applies). Every player gets this point, whatever
       the region, profession or traits. Source: E56 (`" 10701 , 9401 , 2"` gave the square 10701, 9401 on level 2
       to all four players, blanks trimmed; `"10700,9400"` was an error and the fallback of d applied: four players got
       four different points of different towns).
    c. Otherwise the region of the request is found by name (exact) in the server's spawn regions; its `points`
       table is keyed by profession name (`unemployed` for `base:unemployed`; the part after the colon): the list of
       the player's profession is used, or the list of `unemployed` when the region has none for it. A list with
       points gives one point: the list is numbered from 1 and a whole number is drawn uniformly from 1 to
       (length - 1), that is the last point of a list is never chosen; a list of one or two points always gives the
       first (quirk Q067). The point's square is `posX`, `posY` (`worldX`, `worldY` times 300 plus them for the
       legacy form), `posZ` or 0, all cut to whole numbers. Source: E56: 602 draws with the region `Muldraugh, KY` and
       the profession `unemployed` (10 points in stock) gave points 1 to 9 between 53 and 84 times each (expected 66.9;
       chi-square 8.7 over 8 degrees of freedom) and point 10 never; the rule for lists of one or two points is the same
       formula, source only.
    d. If the point is still 0, 0 (no region matched, no list, or an error above), one point is drawn from the
       server's list of all spawn points: the distinct points (by x, y, level) of every profession list of every
       region, in the order the regions and lists are read; the draw is uniform over indexes 0 to (length - 2), so the
       last one is never chosen (quirk Q067). Entries `{position = "center"}` give a point near the middle of the
       map (a random square in the 32 by 32 block at the centre cell). When the option of b is valid this list holds
       that single point. Source: E56 (fallback draws over the points of several towns, none at the ends tested), the
       index range source only.
    e. If the server option `SafehouseAllowRespawn` is on and the player has a safehouse that allows respawning in it,
       the point is the safehouse's corner x plus half its height and corner y plus half its width (the two halves are
       swapped) on level 0. Source only.
    f. The player is placed at the centre of that square (x + 0.5, y + 0.5) on that level, facing south-east. A server
       with `Open=false` kicks a user who is not in its accounts before this point. Source: E56 (positions ending
       in .5).
S5. The Lua-visible part: the option `SpawnPoint` (server options), `SpawnRegionMgr.getSpawnRegions()` (shipped Lua),
    the client calls `setSpawnRegion(name)` and `getServerSpawnRegions()`. The drawing code is not Lua.
S6. Harness: `tools/protocol/bot.py` against a stock server (E56: `tests/oracle/maps/e56_spawn_draw.py`; 602 bots with the
    default option, four each with the three option values), the engine's server crate repeats it against itself.

## Basements and access stamps (`.pzby`, `basements.lua`)

B1. A stamp file (`media/binmap/*.pzby`, `media/basement_access/*.pzby`) is little-endian; numbers are 32-bit signed,
    texts end at a line feed (a carriage return before it dropped): magic `PZBY`, version (0 in all 512 stock files),
    tile count and tile names (trimmed), width and height in chunks, level count, room count and room records (as
    in the cell header: name, level, rectangles, meta objects; positions from the stamp's corner), building count and
    building records, a chunk table of width * height entries of 8 bytes (row major: entry chunkY * width + chunkX;
    low 4 bytes the offset, high 4 bytes 0), then the chunk bodies. Source: data (`pzmap_pzby.py`: 503 files read with
    0 trailing bytes).
B2. A chunk body holds two planes of 8 by 8 squares per level, each walked like the cell squares (levels from the
    lowest, x outer, y inner; -1 and a run length for empty squares; c > 1 followed by c - 1 values): the first plane
    gives one value per square, a keep mask (1 keep floors, 2 keep walls, 4 keep other objects); the second gives
    the tile numbers. Unlike the cell squares, no room number is stored. Source: data (binmap files: the mask plane
    is one empty run per chunk; access files: 399 squares with masks 1 to 7).
B3. Nine stock binmap files (`basement1`, `basement2`, four `basement_10x10_*`, three `basement_7x7_*`) use an older
    layout (10-square chunks, a room number per square, no mask plane) that this build does not read correctly; no
    active definition uses them. Source: data.
B4. `basements.lua` (stock: only `Muldraugh, KY`) registers three tables with the map id (the folder name): access
    definitions (147), basement definitions (276; each `name = {width, height, stairx, stairy, stairDir}`, the name
    being the stamp file stem) and spawn locations (empty in stock; 57 entries are commented out). The definitions
    are kept in the order the table is written in the file (a table written as `{ a = .., b = .. }` is read in
    that order). A basement definition whose stamp file is missing or does not hold exactly one building is
    dropped; the written `width` and `height` of a basement definition are replaced by its building's size (the
    building's bounds, outside areas included), those of an access definition are kept as written. `stairDir` is
    north only when it is exactly `N`; every other value, `W`, `S`, `E`, an empty text or a missing key, is
    "not north". The stair numbers are whole numbers that may be negative (`basement_parking1`: -1, -1). Source:
    data for the counts; the order and the replacement of the size: E51 and E52 (the placements of 55 saved worlds
    and of the synthetic run follow from them, B6); the rest source only.
B5. Spawn locations come in two forms, in the order they are registered. (a) Zone form: the 455 `Basement` zones of
    `objects.lua` in file order (all on level 0 in stock), each with its rectangle (x, y, z, width, height) and the
    properties `StairX`, `StairY` (whole numbers, default 0), `StairDirection` (text; "north" when exactly `N`,
    and when the property is missing) and `Access` (text, optional; 391 stock zones name an access stamp). (b) Table
    form: the entries of the table given to `addSpawnLocations`: `x`, `y`, optional `z` (default 0), `stairDir`
    (north only when exactly `N`, also when missing), `choices` (a list of definition names) and `access`; these
    have size 1 by 1 and stair offset 0, 0. Source: data (the zones); E52 (the table form, 16 test locations).
B6. Placement, once, when a world is created and has no saved placement file (B9). It is a pure function of the
    world seed text, the registered definitions and the locations, so it is exact, not statistical. Source: E51 and
    E52 and 55 saved worlds of the original: the placement lists equal the rules below in every case
    (`tools/oracle/pzmap_basements.py check`, 55 of 55 worlds with different seeds; E51 run
    `20261104T035616Z-d8d6c8`, seed `pzr`: 785 placements; E52 run `20261104T041108Z-2a0b7c`: 801 placements, the 16
    added by test locations).
    a. The generator is the one of Java's `java.util.Random` ([public documentation](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Random.html)),
       seeded with the world seed text turned into a number the way Java's `String.hashCode` does (31 h + c over
       the UTF-16 code units, 32 bits, signed, then sign-extended). One generator serves all locations of all maps
       in turn; a location whose choice list is empty draws nothing.
    b. Locations are visited in registration order (B5): per map id the table-form locations of the map's
       `basements.lua` and the zone-form locations as the shipped zone Lua registers them. Several map ids: each in
       its turn in the iteration order of a Java hash map keyed by the id text (source only; stock has one id).
    c. The choice list of a location is built from the definitions in definition order (B4) or, when the location
       names `choices`, from those names in the order written (a name that is not a known definition is skipped; a
       name written twice counts twice). A definition is a choice when all of these hold: (1) its stair direction
       is north exactly when the location's is; (2) with S = the location's corner plus its stair offset, the
       basement's origin is S minus the definition's stair numbers, and its lowest level is the location's level
       minus the stamp's level count; (3) when the location is larger than 1 in both width and height, the box
       from the origin with the basement's size lies wholly inside the location's rectangle; (4) the location's
       corner square lies in a cell whose files belong to this map folder; (5) the box does not overlap an
       earlier placed basement (B6f). Only basements count for (5), not access stamps.
    d. (quirk Q065) With a non-empty list the generator draws one whole number below the list length, uniformly, and the
       definition at that position is placed. The origin is S minus the stair numbers when the location is larger
       than 1 in both directions, otherwise the location's own corner minus the stair numbers, whatever the stair
       offset says (a one-square-wide location ignores `StairX` and `StairY` for the origin but not for the checks in c). The placement stores the origin, the lowest level, the basement's size (building bounds)
       and the name.
    e. When the location names an access stamp that is a known access definition, an access placement follows at
       once: origin = the basement's origin plus the basement definition's stair numbers minus the access
       definition's stair numbers, level = the location's level (not lowered), size as written in `basements.lua`.
       It is made only when the basement was placed. An unknown access name makes nothing.
    f. (quirk Q064) Two basements overlap when their boxes (origin, building width and height) overlap and their
       level ranges overlap, the range of a basement being its lowest level to its lowest level plus the highest
       room level of its building, both ends included. The overlap of their rooms is not looked at, so two
       basements whose rooms do not touch are still refused. In stock all but three stamps have one level. E52
       confirmed it with a 6-level stamp (range -6 to -1): single-level stamps at levels -5, -2 refused, at levels
       0 and 1 placed.
    g. Stock result: 431 of the 455 zone locations get a basement and 354 of those an access stamp; the other 24 have no
       fitting stamp in any seed (no definition of the right stair direction fits their rectangle). Every seed gives
       785 placements, but not the same ones.
B7. Buildings and the meta grid. After B6 (or after a saved file is read, B9) each placement whose stamp holds a
    building, and whose origin lies in an existing meta cell (cell = origin divided by 256, truncated), becomes a
    building: a room for each room record of the stamp (name, level plus the placement's level, rectangles moved to
    the origin; a room named `emptyoutside` is an outside area), no meta objects. The buildings are handled in
    placement order:
    a. A building whose lowest room level is below 0 (every basement) is added: it becomes the next building of its
       corner cell (id from the cell and the position), its rooms (not its outside areas) become the next rooms of
       the cell's room list, and it is appended to the grid's building list. Basements never merge.
    b. Any other building (access stamps) looks for a building to join. Candidates are the buildings of the map
       files that own a room, not an outside area, touching the box of the stamp's building widened by one square
       on every side (outside areas count only for a building that has no other room); a candidate must have its
       lowest room level at 0 or more and a room on a level where one of the stamp's rooms is, with a rectangle
       within one square (touching or overlapping). Exactly one such candidate: the stamp merges into it. None or
       two or more: the stamp is added like a basement (a). The adjacency test sees the rooms already merged from
       earlier stamps; the search for candidates does not (source only; no stock case differs).
    c. Merging: the stamp's rooms and outside areas become the last rooms and outside areas of the candidate, which
       keeps its place in the grid's list; its bounds and levels are recomputed. The target cell is the cell with the
       smaller cell x and the smaller cell y of the stamp's corner cell and the candidate's corner cell, taken
       separately. If that is not the candidate's cell, the candidate moves: it leaves its cell (its rooms leave
       that cell's room list, the cell's remaining rooms and buildings are renumbered by position), and joins the
       target cell as its last building with its rooms at the end of that cell's room list, renumbering the target
       cell by position. The stamp's rooms then take the next positions of the target cell's room list. If the target
       cell does not exist, nothing happens and the stamp's building is lost.
    d. Ids: a room's id is made from its cell and its position in the cell's room list, a building's from its cell
       and its position in the cell's building list (map-files R). A cell's reported room count is the length of its
       room list, its building count the length of its building list; rooms of buildings that are not on any list
       (Q057) still count.
    e. Stamp rooms never carry meta objects; `getRoomAt` for a square finds the last room added to the chunk's list,
       so a stamp's rooms win over older rooms, and merged rooms come after the added buildings' rooms.
    Source: E51 (seed `pzr`, run `20261104T035616Z-d8d6c8`, compared with the basement-free golden
    `20261103T153734Z-99fbfd`): 665 buildings created; 431 basements added; 234 access buildings merged (232 inside the
    candidate's cell, 2 across cells, 1 of them moving the candidate to the lower cell); 9976 building lines, 91,694
    room lines and 4065 cell lines equal the prediction of `tools/oracle/pzmap_basement_world.py`, 0 differences. E51b
    (the same file given to a new world, run `20261104T040143Z-d27917`, other seed text): every line of the dump
    identical to the first run, the file unchanged. E52 (run `20261104T041108Z-2a0b7c`): an access stamp touching no
    building and one touching two are added (not merged); 9991 buildings, 0 differences. Source only: outside areas
    of added buildings (the one stamp that has them, `lot_basement_house_69`, is placed in none of the 61 saved
    worlds): their rooms get no room-list entry and keep the small ids they were created with.
B8. Stamping, when a chunk is created for the first time (also when the chunk is built by a dump, as in E51): after
    the cell squares (map-files) and world generation, every placement, in file order, whose box widened by one
    square east and south overlaps the chunk (origin x + width + 1 > chunk x and origin x < chunk x + 8, likewise y;
    width and height as stored, so an access stamp is gated by its written size) writes the part of its stamp that
    lies in the chunk. Of the stamp file, every 8 by 8 stamp chunk that meets the chunk is used (the file's own
    extent, not the stored size). For each square of the chunk covered by a stamp chunk and each file level z
    (square level = placement level plus z):
    a. A square with no tiles in the file is not touched (not even created).
    b. Otherwise the square is created if missing, and its room is the room the meta grid finds at the square (B7e).
    c. The square's kept objects follow the square's keep mask (B2): 0 removes every object and clears the
       special-object list; otherwise an object is kept when its kind is kept: bit 1 keeps floors (sprite flag
       `solidfloor`), bit 2 keeps walls (flags `WallW`, `WallN`, `WallNW` or `WallSE`), bit 4 keeps every other
       object (not a floor and not a wall); the removed objects also leave the special list.
    d. The file's tiles are then added in order with the object rules of map-files O1 to O14, and the stackable fix
       (O13) runs.
    e. For every square column the stamp covers in the chunk, the square on the level just above the stamp's top
       level (placement level plus level count), if it exists in the chunk: when the square below it has stairs
       (object types `stairsTN`, `stairsMN`, `stairsBN`, `stairsTW`, `stairsMW`, `stairsBW`) or a sloped surface
       (sprite property `SlopedSurfaceDirection`), its first floor object (flag `solidfloor`) is removed.
    The chunk line's lowest and highest level and its count of existing but empty squares include the squares the
    stamp created. Source: E51: 2217 chunks of the run (1268 overlapped by a placement), chunk lines and square
    lines equal the prediction of `tools/oracle/pzmap_basement_chunk.py`, 0 differences; masks 0 (24,984 squares),
    1, 2, 4, 5, 6, 7 occur (3 does not); floors removed above stairs: 1290; E52: 2423 chunks, 0 differences. Two
    corrections of the object rules came out of E51 and are in map-files O6 and O8.
B9. (quirk Q066) The placement file `map_basements.bin` of the save (big-endian): magic `BSMT`, the numbers 251 and 1, the
    placement count and the placements (x, y, z as 32-bit numbers, width and height as 16-bit numbers, name as a
    16-bit length and UTF-8 text), then the building count and the buildings created in B7 before any merge or
    renumbering (a 16-bit room count; per room: name as in the placements, level as 1 byte, a 16-bit rectangle
    count, per rectangle x, y, width, height as 16-bit numbers in world squares). Outside areas are not written (source only). A world whose save already holds the file reads it and draws nothing: B7 and B8 then
    run from the file. A file with zero placements and zero buildings gives a world with no placed basement or access
    stamp (the `map_dump` goldens: the building list equals the map files' 9545 buildings). Source: E51 (the file of
    a 785-placement world equals B6's prediction and its 665 buildings equal B7's creation; the file given to
    another world gave the same dump), the `map_dump` goldens.
B10. (quirk Q058) The sandbox setting `Basement.SpawnFrequency` is shown but changes nothing in this build (source
     only).

## Streets (`streets.xml`)

N1. `streets.xml`: root element `streets` with `version="1"` (another version is an error), holding `street` elements
    (`name`, `width` default 5 when missing or unreadable) each with a `points` element of `point x= y=` (decimal world
    squares; a missing coordinate is 0). The file goes through the XML inheritance of anim-sets X1 to X6 first. An
    element other than `street` under the root, a street with a blank name or no points, a wrong version, is an error
    that stops the reading at that element: the streets read before it are kept in the file's list, the registration
    of Nav zones (N2) raises an error for this file, and the files of later folders are not registered (source only).
    The root element not being `streets` reads as nothing. Source: the stock file reads so (1098 streets); E55 (with
    inheritance); errors source only.
N2. At server start the shipped zone Lua asks the world to turn streets into `Nav` zones (`registerNavZones()`), one
    folder after another in the order of the folder list, each street in file order, skipping a street whose name
    contains `Railroad` or `Branch Line` (compared ignoring case). Every coordinate is first cut to a whole number
    toward zero. For each segment from point i to point i+1: a segment with equal x ends or equal y ends is straight:
    the crooked run collected so far is first closed (below), then the segment becomes a rectangle: for equal y the
    rectangle starts at x = the smaller x, y = y minus width / 2 (whole-number division), is |dx| long and one
    width high; for equal x it starts at x minus width / 2 and the smaller y, is one width wide and |dy| high; a
    rectangle longer than 512 squares in either direction is cut from its low end into pieces of at most 512
    (the first piece 512, the rest again); a zero-length segment gives a zone of size 0 by 0 (registration may drop
    it). A segment that is not straight is added to the crooked run (both its ends, four numbers, so n points give
    4 (n - 1) numbers); before adding it, if the run is not empty and the new segment's end differs from the run's
    first point by more than 512 squares in x or in y, the run so far is closed and the segment starts a new run. A
    closed run becomes one `Nav` zone of geometry polyline with the street's width (Z6, Z7a); a street with one point
    makes nothing. All zones are on level 0 and have an empty name. Source: E23 (all 2703 stock zones: type, bounds,
    point count) and E55 (the rectangle rule for straight segments after inheritance); the rest source only, and the
    implementer's fit of 2026-11-03 (coordinates cut, straight test, the 512 cuts, the run restart, four numbers per
    segment, the two name words) is exactly this rule.

## World map (in-game map) files

V1. The dedicated server does not read any world map file, image pyramid, `worldmap.png`, `thumb.png` or the
    annotations. They are client data. No client may run here, so V2 to V5 are confirmed by reading the files only
    (`pzmap_worldmap.py`).
V2. `<name>.xml.bin` (`worldmap.xml.bin`, `worldmap-forest.xml.bin`) is little-endian: magic `IGMB`, version 2,
    cell size 256, grid width and height in cells, a string table (count, then each a 16-bit length and UTF-8 bytes),
    then width * height cell slots (y outer): a slot is -1 (empty) or cell x, cell y, feature count and features. A
    feature: 16-bit string index of its geometry type (`Polygon`, `LineString`, `Point`), 8-bit point list count,
    each list a 16-bit count and that many 16-bit x, y pairs relative to the cell's corner (not clipped to the
    cell), 8-bit property count and that many pairs of 16-bit key and value string indexes. Stock `worldmap`: 1622
    cells, 18189 features, 160440 points, 268 strings, 11 property keys; `worldmap-forest`: 3691 cells, 123404
    features. 0 trailing bytes. Source: data.
V3. The game reads `<name>.xml.bin` when it exists and the XML otherwise (client only). The XML form: root element
    `world` (any other root is ignored: the file reads as no data), children `cell` with attributes `x` and `y`
    (whole numbers, 0 when unreadable), each holding `feature` elements; a feature holds one `geometry` element
    (attribute `type`: `Polygon`, `LineString` or `Point`; a second geometry in one feature is an error that is logged
    and skipped) with `coordinates` children, each a list of `point` elements with attributes `x` and `y`
    (whole numbers); and one `properties` element with `property` children (attributes `name` and `value`). Element
    names are matched ignoring case, except `world` and `cell`. Other elements are skipped with a warning; an
    error in a child is logged and that child is skipped. Identical property sets of different features are shared.
    The stock XML files hold the same features in legacy 300-square cells (points 0 to 300), so they would be
    misplaced if read as 256-square cells; the binary holds each XML feature, moved to world squares, once in every
    256-square cell its bounding box touches. Source: data (both forms agree feature for feature,
    `pzmap_worldmap.py`); the element rules source only.
V4. Several folders: the `Map` setting lists folders from highest priority first; each folder adds its data files in
    the order forest file, then main file (the files `worldmap-forest.xml(.bin)` and `worldmap.xml(.bin)`), and the
    last file added by a folder is marked as its last; a lower folder's features are hidden where a higher folder has
    a legacy cell. The map's bounds come from the data files (cells) or the world's lot cells. Source only (client).
V5. Image pyramids (`pyramid.zip`, `forest.pyramid.zip`, `spawnSelectImagePyramid.zip`) are zip archives with
    `pyramid.txt` and folders `0/` to `4/` of PNG tiles `tile<col>x<row>.png`; the stock archives hold 6588, 6588
    and 1790 entries. `pyramid.txt` lines `key=value`: `VERSION` (1), `bounds` (four whole numbers separated by a
    blank: minimum x, minimum y, maximum x, maximum y, in image pixels; stock `0 0 19968 16128`, `0 0 19800
    15900`, `0 0 19800 16085`), `imageSize` (two numbers: width and height of the level 0 image; stock 19968 by
    16128, 19800 by 15900 and 10234 by 8314), and optional `clampS`, `clampT` (`clamp_to_edge` or `repeat`),
    `minFilter`, `magFilter` (`linear` or `nearest`; stock: `linear` for both in the spawn select pyramid only) and
    `resolution` (decimal number, default 1). Level z is the image scaled by 1/2^z; a missing tile is an empty
    square. A pyramid is used by the in-game map for the background picture; `worldmap-annotations.lua` returns a
    function of the map UI that adds text symbols with the map symbol API (`addUntranslatedText(key, layer, x, y)`,
    `setRGBA`, `setScale`, `setAnchor`, `setRotation`, `setMatchPerspective`, `setApplyZoom`, `setMinZoom`,
    `setMaxZoom`, `setUserDefined`; shipped Lua, run by the Lua runtime when the map UI opens). `thumb.png` (256 by
    256) is the folder's picture in map selection. All client only: the dedicated server reads none of them (V1).
    Source: data for the layouts (zip survey above), source only for the use; no client oracle.

## Biome images and world generation

G1. `maps/biomemap_X_Y.png` (4914 stock files, one per 256-square cell of the 78 by 63 grid, 256 by 256 pixels, one
    pixel per square): the red value (band 0) is a biome code and the green value (band 1) a zone code; the other
    channels are ignored. A code is looked up by pixel value in the shipped table `biome_map_config`
    (`media/lua/server/metazones/BiomeMapConfig.lua`: 18 entries `{pixel, biome, ore, zone}`, `biome` and `ore` optional;
    stock zone names `Water`, `Forest`, `ForagingNav`, `DeepForest`, `TrailerPark`, `TownZone`, `Farm`, `FarmLand`,
    `PHForest`, `PRForest`, `FarmMixForest`, `FarmForest`, `BirchForest`, `BirchMixForest`, `OrganicForest`; the pixel
    `0` is `Water`, `255` is `DeepForest`). The map image is looked up in the folders named by the `Map` setting
    in order, the first folder that has the file for the cell; a cell without a file has no data (all pixels read as
    unknown). A chunk's 8 by 8 pixels are read at (chunk x modulo 32) * 8. The list of foraging zones is the zone names
    of all entries of the table (repeats kept). They drive world generation (which biome a chunk is made of) and the
    foraging zones of new chunks. Source: data for the files and the table, source only for the use. The image decoding
    is a standard PNG read (8-bit channels).
G2. `WorldGenOverride.lua` sets `worldgen["static_modules"]` to a list of `{position = {xmin, xmax, ymin, ymax},
    biome = .. | prefab = ..}` entries (4 stock: two water biome rectangles and two prefab roads). Each `position`
    bound is optional; a missing minimum is unbounded below and a missing maximum unbounded above (the lowest and
    highest whole numbers); bounds are world squares and inclusive. `biome` and `prefab` name entries of the shipped
    `worldgen.biomes` and `worldgen.prefabs` tables (run by the Lua runtime); an entry with neither is an error that
    stops world generation. The file is read by the first folder of the `Map` setting that has it. World generation
    itself is a later spec. Source: data for the stock file, source only for the rest.

## What is not in the map files

- Vehicles: no vehicle is stored in a map folder; they spawn from vehicle zones (Z8).
- Zombies: the per-chunk intensity of the cell headers (map-files Z1 to Z3) and the `ZombiesType` zones (outfit
  groups) are the only zombie data.
- Loot: the room names of the cell headers (569 distinct names) key the shipped loot distribution tables; 351 of
  them are top-level keys there (81320 of 90867 rooms). Containers come from tile properties (map-files O13).

## Ranges and edge cases

- A folder without `objects.lua` only logs a warning (the eleven stock town folders).
- Zones of the save replace the files' zones on a loaded world (Z12).

## Randomness

Basement placement (B6) is a function of the world seed text: the same seed gives the same placements (E51, 55 saved
worlds of the original reproduced exactly), and a world keeps its placement for life through the saved file (B9). Over
seeds the draw is the uniform choice of B6d. A player's spawn point draw is under "Spawn points" (S4).

## Lua-visible API

Globals: `getZone(x, y, z)`, `getZones(x, y, z)`, `getVehicleZoneAt(x, y, z)`, `getLotDirectories()`. World
(`getWorld()`): `registerZone(name, type, x, y, z, w, h)`, `registerZoneNoOverlap(...)`, `registerGeometryZone(name,
type, z, geometry, points, properties)`, `registerVehiclesZone(name, type, x, y, z, w, h, properties)`,
`registerWorldGenZone(...)`, `registerAnimalZone(...)`, `registerMannequinZone(...)`, `registerRoomTone(...)`,
`registerWaterFlow(x, y, direction, speed)`, `registerWaterZone(x1, y1, x2, y2, shore, ground)`,
`registerNavZones()`, `removeZonesForLotDirectory(folder)`, `checkVehiclesZones()`, `registerSpawnOrigin(...)`.
Meta grid: `getZones()`, `getZoneAt`, `getZonesAt(x, y, z)`, `getZonesIntersecting(x, y, z, w, h)`,
`getZoneWithBoundsAndType(x, y, z, w, h, type)`. Zone: `getName()`, `getType()`, `getX()`, `getY()`, `getZ()`,
`getWidth()`, `getHeight()`, `isPolygon()`, `isPolyline()`, `isRectangle()`, `getPointsToLua()`, `getTotalArea()`.
Basements: `Basements.getAPIv1()` with `addAccessDefinitions(mapId, table)`, `addBasementDefinitions(mapId, table)`,
`addSpawnLocations(mapId, table)`, `registerBasementSpawnLocation(mapId, name, type, x, y, z, w, h, properties)`.
Spawn regions: `SpawnRegionMgr.getSpawnRegions()`, event `OnSpawnRegionsLoaded`. Event `OnLoadMapZones`. (Names as
the shipped Lua calls them; the full registration signatures are in the shipped zone Lua, class D.)

## Harness

`tools/parity/map_extras` (engine, exact, no game server) covers the zone tables, streets, spawn points and regions,
stamps, definitions, locations, the saved placement files, the world map vector files and the collision summaries.
Added by the 2026-11-04 spec pass (reference readers and checkers, to be turned into engine cases by the
implementer): B6 `tools/oracle/pzmap_basements.py check` (placement from seed text against saved files; 55 of 55);
B7 `tests/oracle/maps/check_b7.py` (buildings, rooms, cell counts of a `map_basements` run against
`pzmap_basement_world.py`); B8 `tests/oracle/maps/check_b8.py` (chunk and square lines against
`pzmap_basement_chunk.py`); E52 `tests/oracle/maps/check_e52.py` (synthetic locations). Scenario:
`python3 tools/oracle/run.py --scenario map_basements --save-file map_basements.bin --save-file map_worldgen.bin`
(keeps the saved placement file beside the dump; `--seed TEXT`, `--basements-file PATH`, `--extra-mod DIR` for
experiments; mod generator `tests/oracle/maps/make_basement_mod.py`). Goldens (local): E51 `20261104T035616Z-d8d6c8`,
E51b `20261104T040143Z-d27917`, E52 `20261104T041108Z-2a0b7c` (in `discarded/`: only its repeat check against another
chunk list failed). Zones: E23 explore `tests/oracle/maps/e23_zones_probe.lua` (zone list and lookups, run
`20261103T154816Z-9ec50b`); a `zones_dump` harness over every zone list needs the shipped zone Lua in our runtime
(phase 6). Zombie intensity noise: `tests/oracle/maps/check_z3.py` (map-files Z3). World map: `pzmap_worldmap.py`
(binary and XML agree).
