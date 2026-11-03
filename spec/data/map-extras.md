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

Confirmation: zone counts and zone lookups by oracle experiment E23; basement placement by the `map_dump_basements`
run (E22); file formats by the reference readers `tools/oracle/pzmap_zones.py`, `pzmap_pzby.py`,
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
Z5. A plain zone is refused (logged `not adding suspicious zone` with name, type, position and size) unless x and y
    are at least 100 squares inside the lot cells' lowest corner minus 100, x + width and y + height at most the
    highest corner plus 100, z from -32 to 31, and width and height at most 1202. Lot cells are the cells of the
    map files (stock 0..77 x 0..62). Source only for the limits; the golden server logs one refused street zone
    (`"" "Nav" 8343,12316,0 2244x18`), which is too long.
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
    `spawnpoints.lua`. Regions without points are dropped. The server setting `SpawnPoint=x,y,z` (not 0,0,0)
    overrides all. A player's point is drawn uniformly from the region's list for the profession (else
    `unemployed`). Source only (needs a client to observe).
S3. `SpawnPoint` zones of `objects.lua` (332) are plain zones only; no spawn rule reads them. Source only.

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
B4. `basements.lua` (stock: only `Muldraugh, KY`) registers three tables with the map id: access definitions
    (147), basement definitions (276; each `name = {width, height, stairx, stairy, stairDir}`, the name being the
    stamp file stem) and spawn locations (empty in stock; 57 entries are commented out). Its basement width and
    height are not used: a basement's size is its single building's bounds (a file without exactly one building is
    dropped). `stairDir` `N` is north; any other value is west. Source: data for the counts, source only for the rest.
B5. Spawn locations are the 455 `Basement` zones of `objects.lua` (all on level 0), with properties `StairX`,
    `StairY`, `StairDirection` and optional `Access` (391) naming an access stamp. Source: data.
B6. Placement (once, when a world is created): for each location in registration order, the basement definitions
    with the same stair direction that fit inside the zone rectangle (origin = location stair square minus the
    definition's stair offset, lowest level = location level minus the basement's level count), whose cell belongs
    to the map, and whose box and level range do not overlap a basement placed before, are the choices (only those
    the location names, if it names some); one is drawn uniformly with a generator seeded from the world's `Seed`
    server option. The access stamp, when named, is placed with its stair square on the basement's, at the location
    level. Source only (the draw order also depends on the game's internal table order, not specified).
B7. Each placement becomes a building (rooms at lowest level plus file level, rectangles moved to the origin) added
    to the cell of its corner. A stamp building whose lowest level is 0 or more (the access stamps) merges into the
    one existing building at level 0 or more whose rooms touch it within one square: when that building is in
    another cell it moves to the lower cell of the two, and both cells' room and building ids are renumbered in list
    order. Basements never merge. Source: E22 (`map_dump_basements` run `20261103T154611Z-6f263d`, compared with the
    basement-free goldens: 9976 buildings instead of 9545 (431 more), 91694 rooms (827 more net), building and room
    counts differ in 164 and 166 cells, 240 kept buildings change their room lists and bounds, and room ids of 3
    cells are renumbered; the sampled squares differ in 26 squares and 2 chunks' lowest level).
B8. Stamping: when a chunk is first created, after the cell squares (map-files) and world generation, every placement
    whose rectangle, widened by one square east and south, overlaps the chunk writes its tiles: a square with tiles
    is created if missing, gets its room, loses all objects when its mask is 0 or else the kinds whose keep bit is
    off, then gets the tiles in order (map-files O rules). Then on the level just above the basement the first floor
    of a column is removed when the square below has stairs or a slope. Source only.
B9. Placements are stored in the save as `map_basements.bin` (big-endian: magic `BSMT`, two numbers 251 and 1,
    placement count and placements (x, y, z numbers, w, h 16-bit, name as a 16-bit length and UTF-8 text), building
    count and buildings). A world whose save already holds this file uses it and draws nothing. Source: the
    `map_dump` goldens (a file with zero placements and zero buildings gives a world with no placed basement or
    access stamp: the building list equals the map files' 9545 buildings), source only for the other fields.
B10. The sandbox setting `Basement.SpawnFrequency` is shown but changes nothing in this build (source only).

## Streets (`streets.xml`)

N1. `streets.xml`: root element `streets` with `version="1"` (another version is an error), holding `street` elements
    (`name`, `width`, default 5) each with `points` of `point x= y=` (decimal world squares). An element other than
    `street`, an empty name or a street without points is an error. Source only (data: the stock file reads so).
N2. At server start the shipped zone Lua asks the world to turn streets into `Nav` zones (`registerNavZones()`):
    straight east-west or north-south runs become rectangles one width across, cut into pieces of at most 512
    squares; other runs become polylines with that width; streets whose name contains `Railroad` or `Branch Line`
    are skipped. Source only (E23 lists the server's Nav zones).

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
V3. The game reads `<name>.xml.bin` when it exists and the XML otherwise. The stock XML files hold the same
    features in legacy 300-square cells (points 0 to 300), so they would be misplaced if read as 256-square cells;
    the binary holds each XML feature, moved to world squares, once in every 256-square cell its bounding box
    touches. Source: data (both forms agree feature for feature).
V4. Folders combine in the `Map` order (forest file first, then the main file, per folder); a lower folder's
    features are hidden where a higher folder has a legacy cell. Source only (client).
V5. Image pyramids (`pyramid.zip`, `forest.pyramid.zip`, `spawnSelectImagePyramid.zip`) are zip archives with
    `pyramid.txt` (`key=value` lines: VERSION, bounds, imageSize, ...) and folders `0/` to `4/` of 256 by 256 PNG
    tiles `tile<col>x<row>.png`, level z being the image scaled by 1/2^z. `worldmap-annotations.lua` returns a
    function that adds text symbols through the map UI's symbol functions. `thumb.png` (256 by 256) is the folder's
    picture in map selection. Source: data for the layouts, source only for the use.

## Biome images and world generation

G1. `maps/biomemap_X_Y.png` (4914 stock files, one per 256-square cell of the 78 by 63 grid, 256 by 256 pixels, one
    pixel per square): the red value is a biome code and the green value a zone code, looked up by pixel value in the
    shipped table `biome_map_config` (`media/lua/server/metazones/BiomeMapConfig.lua`); a missing file reads as zone
    255. They drive world generation and the foraging zones of new chunks. Source: data for the files, source only
    for the use.
G2. `WorldGenOverride.lua` sets `worldgen["static_modules"]` to a list of `{position = {xmin, xmax, ymin, ymax},
    biome = .. | prefab = ..}` entries (4 stock). World generation is a later spec. Source: data.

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

Basement placement (B6) is a uniform draw per location from a generator seeded by the world seed; it is fixed for
the life of a save (B9). Not measured as a distribution (one placement set per seed).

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

None yet for zones (a `zones_dump` harness is proposed: every zone of the server's list with bounds and geometry,
and the zones at a square grid; needs the shipped zone Lua running in our runtime, phase 6, or an engine-side port
of the routing). Evidence runs: E23 explore `tests/oracle/maps/e23_zones_probe.lua` (zone list and lookups), E22
`map_dump_basements` (the stock map with its basements placed). Basement formats: `pzmap_pzby.py`; world map:
`pzmap_worldmap.py` (binary and XML agree).
