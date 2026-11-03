# Tile definitions: sprites and their properties

Ledger ids: data.tiles.format.001, data.tiles.props.001, data.tiles.movables.001, data.tiles.lua.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

When the world starts, the game reads the tile definition files and builds one named sprite per tile. Each sprite
has an id, an object type, a set of named properties with text values and a set of flags. Map squares, moveable
items, doors, windows, walls, containers, lights, trees and most world rules read these. Lua sees the sprites
through the sprite manager (`getSpriteManager(name):getNamedMap()`, `getSprite(name)`) and reads each sprite's
property container (`getProperties()`): its property names and values and its flags.

This spec covers the binary files the game reads, how each tile's key and value pairs become properties, flags and
an object type, the rules applied after a tileset is read (open doors, moveable groups, sprite grids), the changes
made later during start-up (entity sprites, shipped Lua), and what Lua reads back. It is confirmed by the golden
`tiles_dump` runs, which list every sprite the server holds after start-up, and by experiment E20 (mod tile files).
Provenance: `spec/PROVENANCE.md`, entry `spec/data/tile-definitions.md`.

## Inputs

- `media/tile_definitions/*.tiles` (binary, read by the game) and their `*.tiles.txt` twins (text, not read).
- Mod tile files named by `tiledef=` lines in a mod's `mod.info`.
- The entity scripts (`entity` blocks with a `SpriteConfig` component; script-kinds S7).
- The shipped start-up Lua that edits sprite properties (rule L3).

## File format

F1. A tile definition file is little-endian binary. It starts with the four bytes `tdef`, then a 32-bit signed
    version (1 in every stock file; the game refuses any other value, source only), then a 32-bit tileset count.
    Each tileset follows in turn: a text (its name), a text (its image file name, not otherwise used by these rules),
    32-bit width and height in tiles, a 32-bit tileset number, a 32-bit tile count, then that many tiles. A tile is a
    32-bit pair count followed by that many key texts and value texts, alternating key then value. There is no data
    after the last tileset. Source: the seven stock files read with `tools/oracle/pztiles.py` (0 trailing bytes) and
    the golden runs (every sprite's name, id and properties follow from this reading).
F2. A text is the bytes up to the next line feed (byte 10), read one byte per character (Latin-1); the line feed is
    not part of the text. Keys, values and tileset names are trimmed of surrounding white space before use. A
    carriage return inside a text is an error (source only). End of file where a text starts gives no text. No stock
    text has a byte above 127 or surrounding white space.
F3. Stock files load in this fixed order with these file numbers: `newtiledefinitions.tiles` 1,
    `tiledefinitions_erosion.tiles` 2, `tiledefinitions_overlays.tiles` 4, `tiledefinitions_b42chunkcaching.tiles` 5,
    `tiledefinitions_noiseworks.patch.tiles` (a patch file, rule F7), `jumbo_trees_big.tiles` 6, `jumbo_trees.tiles` 8.
    Mod files load after them (F10). Source: oracle ids (F5) and the replacement results of F6.
F4. Tile index `m` (0-based, in file order) of a tileset named `T` is the sprite named `T_m`. The tile count is
    width times height in every stock tileset; tile `m` is at column `m mod width`, row `m div width` (the text twin's
    `xy`). Stock counts: newtiledefinitions 420 tilesets, 56158 tiles; erosion 28, 1706; overlays 32, 2256;
    b42chunkcaching 1, 256; noiseworks patch 95, 11920; jumbo_trees_big 24, 780; jumbo_trees 11, 120.
F5. Sprite id: in file 1, `(tileset number - 1) * 1024 + m`; in any other file `n`,
    `1048576 + (n - 2) * 262144 + (tileset number - 1) * 512 + m`. Source: golden ids of all 60779 file sprites; E20
    mod file 100 (`zzpzr_a_0` = 26738688).
F6. A tileset whose name was already read (in an earlier file or earlier in the same file) creates fresh sprites:
    each `T_m` it defines replaces the earlier sprite of that name entirely (the earlier properties and flags are
    gone) but keeps the earlier sprite's id. Names of the earlier tileset beyond the new tile count keep their
    earlier sprites. Stock: seven tileset names appear twice (`d_streetcracks_1`, `d_wallcracks_1`, `e_exterior_snow_1`,
    `e_newgrassbase_snow_1`, `e_roof_snow_1`, `f_bushes_2`, `floors_overlay_wood_01`). Source: golden (for example
    `d_streetcracks_1_0` has id 252928, from file 1); E20 (`advertising_01_0` keeps id 89088 and only the new
    property; `advertising_01_2` and `_3` keep their stock values).
F7. A file whose name ends in `.patch.tiles` creates no sprite. For each of its tiles whose name `T_m` already
    exists, the pairs are applied to that existing sprite on top of what it has (rules P1 to P10), and the tileset
    rules D1 to M9 run over those existing sprites; tiles whose name does not exist are skipped. Its tileset numbers
    and the patch file's own number play no part. Source: golden (the stock patch adds `SeatMaterial` and other keys),
    E20 (patch tile `advertising_01_2` gains `PzrNewKey`; `zzpzr_none_0` does not exist afterwards).
F8. A file that cannot be read (bad magic, version, counts out of range, early end) stops being read at that point;
    the tilesets read before stay (source only: the limits are 1024 tilesets per file and tiles per tileset for file 1,
    512 for other files, tileset numbers from 1 to that limit).
F9. After the stock files, the game adds the sprite `jumbo_tree_01_0` with id 1841152 (the F5 formula gives it for
    file 7, tileset 13, tile 0), object type `tree`, property `tree` = `4` and flag `blocksight`. Source: golden.
F10. Mod tile files: each `tiledef=<name> <number>` line of an enabled mod's `mod.info` names the file
     `media/<name>.tiles` in that mod and its file number. Mods are taken in load order and their lines in file
     order; a file number already used by an earlier mod line is skipped (an error is logged) and the file is not
     read. A line without exactly two words, with a number that is not an integer, or with a number outside 100 to
     8189 makes the mod itself unavailable (source only). Mod files are read after F9, with the same rules as stock
     files (F1 to F8; a name ending in `.patch` gives a patch file). Source: E20 (mods T40 with numbers 100 and 101,
     T41 reusing 100: T41's sprite is absent and the log names the reused number).
F11. The value registry (V1) also reads the mod files, in the same order.

The `.tiles.txt` twins hold the same data as text (`version = 1`; `tileset { file = .., size = w,h, id = .., tile
{ xy = x,y  key = value ... } }`, comments `//`; tiles without pairs are left out). The game does not read them. All
seven stock twins agree with their binary files (`tools/oracle/pztiles.py`: 0 differences).

## Value registry

V1. Before any sprite is made, every file (stock order, then mods) is read once and, for each trimmed key, the
    distinct trimmed values are listed in the order first seen.
V2. Every registered key can hold a property. A key that no file uses is not registered: setting it as a property
    later does nothing (E20: Lua `set("PzrUnregisteredKey", "x")` leaves no trace). Keys that name a flag (P1)
    become flags, not properties, so their registration does not matter.
V3. After reading, the game adds these values: `WindowN` to key WindowN, `WindowW` to WindowW, `DoorWallN` to
    DoorWallN, `DoorWallW` to DoorWallW, `WallSE` to WallSE; the four keys `Noffset`, `Soffset`, `Woffset`, `Eoffset`
    get exactly the values `-96` to `96` in ascending order (replacing what the files had); `tree` gets `5`, `6`, `7`,
    `8` appended; `lightR`, `lightG`, `lightB` get `0` appended; `ItemHeight` and `Surface` get each of `0` to `96`
    appended unless already present. Then the key `EntityScriptName` is registered with the names of all entity
    scripts. Source: golden (every stored value is reproduced by these lists, rule V5), E20 (an offset of 120 reads
    back as `-96`).
V4. The registry is fixed for the rest of the run.
V5. A property set to a value reads back as that value when the value is registered for its key; otherwise it
    reads back as the key's first registered value; when the key has no registered values it reads back as empty
    text. Source: E20 (a Lua set of `BedType` to an unregistered value reads `badBed`, the first value of BedType in
    the stock files; the offset 120 reads `-96`); the shipped Lua's unregistered chair values (L3) read `badBed` in
    the golden.

## Properties and flags of a tile

The flag names are the Lua-visible `IsoFlagType` names, in index order (113 names; the golden `meta` line lists
them as `flag_types`, `MAX` last). The object types are the `IsoObjectType` names (`object_types`; `MAX` means none).

P1. Storing a pair: when the key is a flag name (exact case), the sprite gets that flag and nothing is stored;
    otherwise the key's property is set to the value (V5). "Stored without flag check" below means the property is
    set even when the key is also a flag name.
P2. A key that is an object type name sets the sprite's object type and stores nothing, with one exception: `wall`
    does not change a sprite whose type is already `doorW` or `doorN`. The keys `doorW` and `doorN` also set the
    flag of the same name. Source: golden (8944 `wall` keys appear as type, never as properties); E20 (`doorW` then
    `wall` stays `doorW`; `wall` then `doorN` becomes `doorN`).
P3. The keys `firerequirement`, `fireRequirement` and `BurntTile` are kept by the sprite for fire and burning (not
    readable from Lua, not stored as properties). `FloorHeight` sets the flag `FloorHeightOneThird` for the value
    `OneThird`, `FloorHeightTwoThirds` for `TwoThirds`, nothing otherwise, and stores nothing. A `firerequirement`
    value that is not an integer stops the file (F8; source only). Source: golden (4810 `BurntTile` keys never
    stored), E20.
P4. Every other key is stored with P1. The keys `WindowN` and `WindowW` are in addition stored without flag check,
    so they are both flag and property. `WindType` must be an integer (source only, as P3).
P5. Then these keys add more, whatever their value (each list is the flags set; "wall" sets the object type to
    `wall`; "+prop" stores the key with empty text without flag check):
    `HoppableN`: collideN, canPathN, transparentN. `HoppableW`: collideW, canPathW, transparentW.
    `WallN`: collideN, cutN, wall, +prop. `WallNTrans`: collideN, cutN, transparentN, wall, +prop.
    `WallW`: collideW, cutW, wall, +prop. `WallWTrans`: collideW, transparentW, cutW, wall, +prop.
    `WallNW`: collideN, cutN, collideW, cutW, wall, +prop. `WallNWTrans`: collideN, cutN, collideW, transparentN,
    transparentW, cutW, wall, +prop. `DoorWallN`: cutN, +prop. `DoorWallNTrans`: cutN, transparentN, +prop.
    `DoorWallW`: cutW, +prop. `DoorWallWTrans`: cutW, transparentW, +prop. `cutN`: cutN. `cutW`: cutW.
    `CantClimb`: CantClimb. `NoWallLighting`: NoWallLighting. `ForceAmbient`: ForceAmbient.
    `windowN` (lower case): stores `WindowN` = `WindowN` with P1 (the flag WindowN) and without flag check, and sets
    transparentN; `windowW` likewise for W.
    `WallSE`: cutW, WallSE (and a P1 store of `WallSE`, which is a flag, so no property).
    `WindowW`: canPathW, collideW, cutW, transparentW, object type `windowFW`, and the flag `HoppableW` is removed
    (an error is logged). `WindowN` likewise with N and `windowFN`.
    `UnbreakableWindowW`: canPathW, collideW, cutW, transparentW, wall. `UnbreakableWindowN`: the same with N.
    `UnbreakableWindowNW`: cutN, transparentN, collideN, collideW, cutW, wall.
    A key spelled `container` in any letter case is also stored without flag check (so `container` is both the flag
    and a property holding the container type; E20: `Container` = `crate` is stored under `Container`).
    Source: golden for every key with stock uses; E20 for `UnbreakableWindowN`, `UnbreakableWindowW`,
    `UnbreakableWindowNW`, `HoppableW` before `WindowW`, `windowN`, `FloorHeight`, `Container`.
P6. A tile whose key `tree` is read (the object type `tree`, P2) also stores `tree` with the read value, except
    that the sprite `e_riverbirch_1_1` stores `1`; sets the flag `blocksight`; then takes the size: the value as an
    integer, or 4 when the tileset name starts with `vegetation_trees`, clamped to 1 to 4; size 1 or 2 removes the
    `blocksight` flag again; and stores `MaterialType` = `Wood_Solid`. A value that is not an integer stops the file
    (source only). Source: golden (420 tree keys), E20 (`tree` 9, 0 and 3; `vegetation_trees_zzpzr_0` with 1 keeps
    blocksight).
P7. The pair `interior` = `false` also sets the flag `exterior` (and `interior` is stored). Source: E20.
P8. The key `name` also sets the sprite's parent object name (`getParentObjectName`; it is stored as well). E20.
P9. Before its pairs, a sprite whose name contains `damaged` or `trash_` gets the flag `attachedFloor` (17 stock
    tilesets). Source: golden, E20 (`zzpzr_damaged_c_0`).
P10. After its pairs, a sprite with any of `lightR`, `lightG`, `lightB` stores `0` for each of the three it lacks.
     Source: golden (27 stock tiles), E20.

Pairs are applied in file order; a later pair of the same key replaces the stored value. No stock tile repeats a
key.

## Rules over a tileset

After all tiles of one tileset are read (for a patch file: the tiles that matched), these run over its sprites in
tile order. "Group" rules use the stored property values.

D1. A sprite whose object type is `doorN` or `doorW` and that has no flag `open`: when it has a `DoubleDoor`
    property, it gets the flag `open` if the value as an integer is 5 or more; else, when it has `GarageDoor`, it
    gets `open` if the value is 4 or more; else the sprite `T_(m+2)` of the same tileset, if it exists, takes the
    door's object type, the door flag of that type (doorN or doorW) and the flag `open`. A value that is not an
    integer counts as -1. Source: golden (112 DoubleDoor, 84 GarageDoor, 325 door tiles), E20 (`zzpzr_a_7`).
D2. Sprites are visited in tile order, so a sprite opened by an earlier door is skipped when its own turn comes.
D3. D1 runs before the moveable rules.
M1. A sprite with a `StopCar` property whose object type is not `tree` gets the object type `isMoveAbleObject`.
    Source: golden (342 keys), E20.
M2. Groups: a sprite with an `IsMoveAble` property, a non-empty `CustomName` and a `GroupName`, or a sprite without
    `IsMoveAble` that has `SpriteGridPos`, a `CustomName` that is not blank and a `GroupName`, joins the group named
    `<GroupName> <CustomName>`. Members keep tile order. Sprites outside groups take no part in M3 to M9.
M3. A group is a sprite-grid group when its first member's `SpriteGridPos` exists and is not `None`. A group is
    invalid when a member differs from the first in being a sprite-grid member, or a member lacks `Facing` or its
    `Facing` is not `N`, `E`, `S` or `W`. An invalid group changes nothing. Source: golden, E20 (`zzpzr_b_14`, `_15`).
M4. A valid group that is not a sprite grid and has more than four members, or two members with the same facing,
    changes nothing.
M5. Otherwise, each member gets, for each other facing present in the group, the property `<F>offset` (F one of N,
    E, S, W) = the other member's position minus its own position, counted in the list of sprites of this tileset
    pass (for a full file this is the tile index difference). The value is stored with V5, so a difference outside
    -96 to 96 reads `-96`. Source: golden (all stock offsets), E20 (`zzpzr_b_0` and `_120`: both read -96).
M6. A sprite-grid group is split by facing (N, E, S, W order). Every non-empty facing must have the same number of
    members, else the group changes nothing. For each facing, each member's `SpriteGridPos` is `x,y` or `x,y,z`
    (integers; other forms make the group change nothing); the level is z (0 when absent), replaced by
    `SpriteGridLevel` when that property exists (a negative level makes the group change nothing). Two members of a
    facing with the same `SpriteGridPos` text on the same level make the group change nothing.
M7. The grid of a facing has width and height = the largest x + 1 and y + 1 over its members and as many levels as
    the largest level + 1; a level with no member makes the group change nothing. Cell `(x, y, z)` holds that member;
    cells are indexed `x + y * width + z * width * height`; the sprite count is width * height * levels (empty cells
    included). The grid's anchor is the member in the first non-empty cell of level 0 in index order.
M8. Each member of a facing's grid belongs to that grid (Lua: `getSpriteGrid()`), and gets, for each other facing
    with a grid, `<F>offset` = that grid's anchor's tile index minus its own tile index (stored with V5).
M9. A sprite-grid group with all facings empty changes nothing. Source for M6 to M9: golden (2273 sprites in grids,
    every grid, anchor and offset equal), E20 (`zzpzr_b_10`/`_11`/`_12`: two levels, a three-part position).

## Later changes during start-up

E1. After all tile files, every sprite named in a `row` of a `SpriteConfig` component of an entity script (words of
    the row other than `true` and `false`, which mark empty cells) gets the property `EntityScriptName` = the entity's
    name and the flag `EntityScript`. Source: golden (all stock entity sprites). A name that is not a sprite, a sprite
    named by two entities and the single-face rule are errors of the entity scripts (not specified here).
L1. Every sprite whose name starts with `fixtures_railings_01` gets the flag `NeverCutaway`. Source: golden.
L2. The flag `HasLightOnSprite` is set on a sprite when a sprite named `<its tileset>_on_<its tile index>` exists and
    has a texture, and removed otherwise. On the dedicated server no sprite has a texture, so every sprite ends
    without it, including those whose file sets it. Source: golden (server); the client case is source only.
L3. At server start (and game start on a client) the shipped file `media/lua/shared/Util/CustomTileProps.lua` sets
    pairs (through the Lua `set(key, value)`, which is P1 with V5), removes properties and sets flags on 47 named
    sprites (its block comment holds more entries, which do not run). This is shipped Lua behaviour: the engine
    gets it by running that file (phase 6). Source: golden (the rule checker applies the file's three tables and
    reproduces all 47 sprites).
L4. Other start-up code looks up 90 sprite names that no file defines (erosion snow and roof names). Looking up a
    missing name through `getSprite(name)` adds a new sprite under that name: no properties, no flags, object type
    none, id 20000000, no name of its own (`getName()` is nil). The stock start leaves 90 such sprites; which names is
    erosion behaviour (later spec). Source: golden, E20 (`getSprite("zzpzr_missing_0")` adds it).
L5. The name table also holds a sprite under the empty name (id -1, `getName()` empty text, flag `invisible`, no
    properties) and one named `media/ui/missing-tile.png` (as L4). Source: golden.
L6. Files read during start-up that are not tile definitions (`tileGeometry.txt`, `seams.txt`, `seating.txt`,
    `spriteModels.txt`, `tileDepthTextureAssignments.txt`) do not change sprite properties or flags on the server:
    the golden is reproduced without them. Their formats are in "Companion files".

Final stock counts on the server after start-up: 60871 names in the table = 60778 from the files, the stand-in tree
(F9), 90 lookups (L4) and the two of L5.

## What Lua reads (the dump's values)

G1. `getName()` is the tile name (`T_m`); `getID()` the id (F5, F6); `getTileType()` and `getType()` the object
    type (`MAX` when none); `getParentObjectName()` P8; `isMoveWithWind()` true when the sprite has the property
    `MoveWithWind`.
G2. `getProperties():getPropertyNames()` lists the stored property names sorted by character code (upper case
    before lower case); `get(name)` gives the stored text (V5) or nil; `has(name)` is true for a stored property.
    `getFlagsList()` lists the flags in flag index order. `set(name, value)` is P1 with V5; `set(name, value, false)`
    stores without flag check; `set(flag)` and `unset(flag)` take a flag; `unset(name)` removes a property (E20).
G3. `getFacing()` is the direction named by the `Facing` property when it is `N`, `S`, `W` or `E`, else nil.
    `getFasciaEdge()` is the `FasciaEdge` property when it is one of the twelve edge names seen in the stock files
    (`West`, `North`, `East`, `South`, the four `...Corner` and four `...And...` names), else nil.
G4. Surface values: `getSurface()` and `getItemHeight()` are the `Surface` and `ItemHeight` values as integers when
    they are integers from 0 to 127, else 0; `isTable()`, `isTableTop()`, `isSurfaceOffset()` are true when the
    properties `IsTable`, `IsTableTop`, `IsSurfaceOffset` exist; `getStackReplaceTileOffset()` the integer value of
    `StackReplaceTileOffset` or 0; `getSlopedSurfaceDirection()` the direction named by `SlopedSurfaceDirection`
    (trimmed, any case) or nil; the container's `getSlopedSurfaceHeightMin()` and `...Max()` the integer value of
    `SlopedSurfaceHeightMin`/`Max` clamped to 0 to 100, or 0. Source: golden (2031 Surface, 80 sloped ramps); the
    bounds 127 and 100 are source only (no stock value reaches them).
G5. `getSheetGridIdFromName()` is the integer after the last `_` in the name, -1 when there is none (the empty name,
    `media/ui/missing-tile.png`); a name whose last part is not a number raises an error (source only). `isWallSE()` is the flag
    `WallSE`. `shouldHaveCollision()` is true when any of the flags solid, solidtrans, WallN, WallNW, WallW, collideN,
    collideW is set. `getSpriteGrid()`: M7, M8 (width, height, levels, the sprite's x, y, z, index, sprite count,
    anchor).
G6. On the dedicated server: `hasNoTextures()` true, `getFrameCount()` 1, `hasAnimation()` false, no snow sprite,
    for every sprite. Source: golden.

## Moveable items (for item-derived-properties D22, D23)

A moveable item whose `WorldObjectSprite` names a sprite with an `IsMoveAble` property takes its weight from that
sprite: the `PickUpWeight` value read as a decimal number divided by 10, or 1 when the sprite has no
`PickUpWeight`; a sprite without `IsMoveAble`, or a name not in the table, gives the weight 1. For the one stock case,
`Base.Antlers_Wall` names `constructedobjects_signs_01_96`, which has `IsMoveAble` and `PickUpWeight` = `5` in the
golden, so its weight is 0.5, the value of the items_dump golden. This needs from this spec only the stored
properties of the named sprite; the instancing that applies it at start-up is shipped Lua (D23, phase 6).

## Companion files (formats only)

These files use the generic block grammar of the scripts (item-scripts "Grammar": `name { key = value, ... }`,
`/* */` comments), each with one top-level block named like the file and a `VERSION` key. Their consumers (render
depth, seams, seating, sprite models, physics geometry) are later steps; nothing here is confirmed by an oracle.

| File | VERSION | Shape (counts in the stock file) |
|---|---|---|
| `tileGeometry.txt` | 2 | `tileset { name, tile { xy = XxY, box { translate, rotate, min, max } / cylinder { translate, rotate, radius1, radius2, height } / polygon { translate, rotate, plane, points }, properties { Surface, ItemHeight, Translucent, OpaquePixelsOnly, UseObjectDepthTexture, CurtainOffset } } }`: 357 tilesets, 22080 tiles, 9433 boxes, 1503 cylinders, 859 polygons; numbers joined by `x` |
| `tileDepthTextureAssignments.txt` | 1 | flat `<sprite> = <sprite>` entries (about 31700) |
| `seams.txt` | 1 | `tileset { name, tile { xy, east/south/belowEast/belowSouth { <sprite> =, ... }, properties } }`: 17 tilesets, 811 tiles |
| `seating.txt` | 3 | `tileset { name, tile { xy = X Y, position { id, translate = X Y Z }, properties { BlockLeft, BlockRight } } }`: 28 tilesets, 601 tiles, 752 positions |
| `spriteModels.txt` | 1 | `tileset { name, tile { xy = X Y, modelScript, translate, rotate, scale, runtime?, animation?, animationTime?, texture? } }`: 19 tilesets, 416 tiles |

## Ranges and edge cases

- Empty tileset (tile count 0): makes no sprite. Width and height do not limit the tile count (source only).
- A tile with no pairs still makes a sprite (fresh, type none), which the open door rule D1 may still change.
- Mod files may replace stock sprites by reusing a tileset name (F6) and patch them (F7).
- The registry (V1 to V3) is shared by all files, so a mod value becomes valid for stock sprites too.
- Save and load: sprites are rebuilt from the files at every start; saves refer to sprites by id (map format, later).

## Randomness

None.

## Lua-visible API

`getSpriteManager(name)` (any argument) returns the sprite manager; manager `getNamedMap()` (a Java map: `size()`,
`get(name)`, `containsKey(name)`; `transformIntoKahluaTable(map)` copies it), `getSprite(name)` (adds a sprite when
missing, L4). Sprite: `getName`, `getID`, `getTileType`, `getType`, `getParentObjectName`, `getProperties`,
`getProperty(name)`, `hasProperty(name)`, `is(flag)`, `isMoveWithWind`, `getSheetGridIdFromName`, `getFacing`,
`getFasciaEdge`, `shouldHaveCollision`, `isWallSE`, `getSurface`, `getItemHeight`, `isTable`, `isTableTop`,
`isSurfaceOffset`, `getStackReplaceTileOffset`, `getSlopedSurfaceDirection`, `getSpriteGrid`, `getSnowSprite`,
`hasNoTextures`, `getFrameCount`, `hasAnimation`. Property container: `getPropertyNames`, `get(name)`, `has(name|flag)`,
`set(name, value[, checkFlag])`, `set(flag)`, `unset(name|flag)`, `getFlagsList`, `propertyEquals(name, value)`
(case-insensitive), the surface getters of G4. Sprite grid: `getWidth`, `getHeight`, `getLevels`, `getAnchorSprite`,
`getSpriteGridPosX/Y/Z(sprite)`, `getSpriteIndex(sprite)`, `getSpriteCount`, `getSprite(x, y[, z])`. Enumerations
`IsoFlagType` and `IsoObjectType` (`values()`, `fromIndex(i)`). Event `OnLoadedTileDefinitions` (argument: the sprite
manager) fires after E1 and before L1, L2 (source only).

## Harness

`tools/parity/data_tiles` (exact) against golden `tiles_dump` `20261103T142501Z-3cfcf1` and `20261103T142537Z-8eceee`
(identical sprite lines). Rule evidence: `tests/oracle/tiles/check_rules.py` recomputes every sprite from the files
with these rules: 0 differences on all 60779 file sprites of both goldens (id, object type, properties, flags, grid,
every G1 to G6 value), and on the 142 sprites of E20 (`tests/oracle/tiles/`, run `20261103T143459Z-974af6`).
