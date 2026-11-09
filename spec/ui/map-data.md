# World map data: files, features, stacking of map folders, streets, annotations files

Ledger ids: map.data.files.001, map.data.features.001, map.data.stack.001, map.data.bounds.001, map.data.streets.001, map.data.annotations.001,
map.data.pyramids.001, map.data.style.001, map.data.symboldefs.001
Tier: exact (data formats, which file wins), see the rows for the rest
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

Each map folder under `media/maps/<folder>` of the install and of every enabled mod may carry the vector data of its part of the world map. The world map and the minimap read these files
through calls the shipped Lua makes (`spec/ui/map-api.md`). The binary and XML forms of the vector files, the image pyramids and the annotations file are already specified as files in
`spec/data/map-extras.md` (rules V1 to V5; read that first); this spec adds what the **map** does with them: the order, the priority between folders, the bounds, what the stock features look like (their
properties), and the street and annotation files. The stock map has a single folder with map data, `Muldraugh, KY`, that holds the whole world (the other stock folders only hold `map.info`, spawn points and a thumbnail). Provenance:
`spec/PROVENANCE.md`, entry `spec/ui/map-data.md`.

## Inputs

- The list of map folders in priority order: `getLotDirectories()` (the server's `Map` setting, mods first: `spec/data/map-files.md` D1 to D5).
- Per folder the files: `worldmap-forest.xml[.bin]`, `worldmap.xml[.bin]`, `forest.pyramid.zip`, `pyramid.zip`, `streets.xml`, `worldmap-annotations.lua`.
- The world's meta grid (cells that have lot headers) for the bounds.

## Rules

**D1. What the world map reads, per folder, highest priority first** (the shipped Lua `MapUtils.initDefaultMapData`): `worldmap-forest.xml`, then `worldmap.xml` (each only if the `.xml` file exists in the file
system; the engine then loads `<name>.xml.bin` instead if it exists, else the XML; `map-extras.md` V3), then the folder's image pyramids `pyramid.zip` and `forest.pyramid.zip` (each only if the file exists), then
the folder's `streets.xml`; then the default annotations of the folder's `worldmap-annotations.lua`. The **minimap** reads only `worldmap.xml` (no forest file, no streets, no image pyramid use) of every folder. A file that does not parse reads as no
data (the XML root must be `world`). Source: class E read, Lua (class A); oracle `inventory` (data file list, counts).

**D2. Features.** Each file holds features in 256-square cells: a feature is a geometry (Polygon: one outer ring and optional hole rings; LineString; Point) with integer points relative to the cell corner and a property map of strings.
Equal property maps of different features are shared (an optimisation, not visible). The stock `worldmap.xml.bin` has 18,189 features: 18,145 polygons, with these property sets (&
counts of the building values over all polygons) `building` (values `Residential` 6,450, `Industrial` 1,324,
`yes` 1,119, `RetailAndCommercial` 779, `RestaurantsAndEntertainment` 366, `CommunityServices` 334, `Medical` 28, `Hospitality` 20; many also have `RoomTone` with 222 values and a few `MISSING_TILESETS`), `highway` (`secondary` 2,690, `tertiary`
1,706, `trail` 900, `primary` 661; 4 with `width` 8), `water` = `river` (1,287), `railway` = `*` (495), `natural` = `wood` (8), `driveway` = `gravel` (9), 9 polygons without properties; 40 LineStrings with `highway`; 4 Points with `place` = `town`
and `name_en`. `worldmap-forest.xml.bin` has 123,404 polygons, all `natural` = `forest`. Only the properties named by a style filter or read by the engine matter to the picture: the stock style uses `natural=forest`, `water=river`, `highway` (4 values), `railway`,
`building` (8 values); the property `width` of a line layer's feature (G3) and `highway` for thickening (`map-render.md` G1). Source: data (`tools/oracle/pzmap_worldmap.py`, `tests/oracle/map/mapdata.py`); oracle none needed.

**D3. Priority between folders.** The folders' data files are added to the pane in priority order (highest first). A feature file is attributed to the folder whose directory its path starts with; that folder's index in the current map list is the
cell's **priority** (0 is the highest). Features of all files are drawn (all files' features of a cell go into one list, forest file's first, then main file's, folder by folder); lower-priority polygons are cut away inside every 300-square legacy cell where a higher-priority folder has lot
data (`map-render.md` G2). The `endDirectoryData` call that the Lua makes after each folder is recorded by the pane but has no effect on the picture in this build. Streets from a lower-priority folder are cut away in the same 300-square blocks. Source: class E read; oracle none
(needs a second map folder; `source-only`).

**D4. Bounds.** `setBoundsFromWorld()` takes the minimum and maximum **cell** of the world's meta grid and makes the bounds `[minCell * 256, maxCell * 256 + 255]` squares. In 42.22 the meta grid of the stock world is far larger than the cells that hold map data: it spans cells -250 to 250 on both
axes (501 by 501 cells, squares -64,000 to 64,255), measured in the oracle's world of the stock `Muldraugh, KY` map; the 78 by 63 cells of the map files (squares 0 to 19,967 by 0 to 16,127) are a corner of it. Everything outside the data is background (no features, and the
pyramids end at their own bounds). `setBoundsFromData()` takes the cells that hold data in the loaded vector files. Source: class E read; oracle `inventory` (client: cells -250,-250,250,250; the dedicated server's meta grid reads the same).

**D5. Streets file `streets.xml`.** XML, root `streets` with attribute `version="1"` (any other version is an error and the file is skipped), children `street` (anything else is an error), each with attributes `name` (required, non-blank: an untranslated key or plain text, translated for display),
`width` (whole number of squares, default 5) and a child `points` of `point` elements with float attributes `x`, `y` in **world squares** (default 0). A street needs a name and at least one point. Stock: 1,098 streets in `Muldraugh, KY/streets.xml`, widths 8 for roads. The pane
combines the streets of all folders (priority order), splits each street where higher-priority folders hide its 300-square blocks, and computes crossings between streets (for label placement and the connected-street highlight). Source: class E read, data; oracle `inventory` (street count); the Nav zones
the same file makes on the server are `map-extras.md` N1, N2.

**D6. Annotations file `worldmap-annotations.lua`.** A Lua chunk returning `function(mapUI)`; it receives the pane's Lua object and adds default annotations through the V3 symbols API (`mapUI.javaObject:getAPIv3():getSymbolsAPIv2()`:
`addUntranslatedText(textKey, layerId, x, y)` then `setRGBA`, `setScale`, `setAnchor`, `setRotation`, `setMatchPerspective`, `setApplyZoom`, `setMinZoom`, `setMaxZoom`, `setUserDefined(false)`). The stock file has 64 text annotations (water bodies, towns, forests, etc.) with keys `MapLabel_*`
translated through `Translate/<lang>/MapLabel.json` (`spec/data/translations.md`). The engine calls the function for every folder on each `initDefaultAnnotations()` when the list of annotations is empty or after `reinitDefaultAnnotations`, in priority order (highest first), and the pane's symbol list
holds the result; a symbol keeps its own flag `userDefined = false`, so it is not saved and not editable. Source: class E read, Lua, data; oracle `inventory` (the annotation list read back: positions, layers, scales, rotations).

**D7. Image pyramids.** Format and sizes: `map-extras.md` V5, with one correction found here: the `bounds` line of `pyramid.txt` is in **world squares**, not image pixels (`resolution` = `(maxX - minX) / imageWidth` squares per level-0 pixel; for the stock pyramids 1.0; for
`spawnSelectImagePyramid.zip` 1.93). Level choice and drawing: `map-render.md` T2. The stock world map uses only `forest.pyramid.zip` (the layer `pyramid-forest`); `pyramid.zip` (the aerial picture) is used only by the debug "terrain image" mode and the main-menu spawn map uses
`spawnSelectImagePyramid.zip`. Source: class E read; data; oracle none for the correction beyond `inventory` (`getImagePyramidMaxX(...)` equals `bounds`).

**D8. Style.** The look of the map is data in shipped Lua (`MapUtils.initDefaultStyleV1`, `initDefaultStyleV3`, `initDefaultTextLayersV3`, `overlayPaper`, and ~140 loot-map definitions `LootMaps.Init.*`): the engine only needs the style API of `map-api.md` and the evaluation of `map-render.md`. The stock world-map style (V3) has these polygon layers in
order: `forest` (minimum zoom 13.5, filter `natural=forest`), then the pyramid layer `pyramid-forest` (moved to follow `forest`), `water` (`water=river`, 0), `road-trail` (`highway=trail`, 12), `road-tertiary` (11), `road-secondary` (11), `road-primary` (11), `railway` (`railway=*`, 14), and the nine
building layers from 13 (`building` for `yes` and the unnamed, then `-Residential`, `-CommunityServices`, `-Hospitality`, `-Industrial`, `-Medical`, `-RestaurantsAndEntertainment`, `-RetailAndCommercial`), the `paper` texture layer; text layers `text-note`, `text-street`, `text-building`, `text-place`, `text-town`, `text-forest`, `text-water-small`, `-medium`, `-nofade`. The stock colours
are listed by the oracle's `inventory` run (golden `layers` rows) and used by the checkers; they are not copied into the specification. The minimap uses the V1 style: the polygon layers only (no pyramid, no text layers, no paper). Source: class E read, Lua (class A); oracle `inventory`.

**D9. Symbol definitions** (`MapSymbolDefinitions.lua`): `map-knowledge.md` A5.

**D10. Thumbnails.** `thumb.png` (256 by 256) of a map folder is its picture in the map picker (`ChooseGameInfo` of the new-game screens); `worldmap.png` is not read by the game build. Source: class E read; data.

## Ranges and edge cases

- A folder with a `worldmap.xml` but no bounds in the world (not in `Map`) is not read at all: only folders of the current `Map` list are asked.
- A data file without any cell does not extend the data bounds.
- Cells with features outside the pane's bounds are not drawn.
- The XML forms use 300-square cells, converted when loaded (`map-extras.md` V3); the stock binary files are already in 256-square cells.

## Randomness

None.

## Lua-visible API

`spec/ui/map-api.md`.

## Harness

`tests/oracle/map/mapdata.py` and `check_data.py` (counts above, properties, bounds from the `inventory` rows) against the engine's loaders; `tools/parity/map_data` (proposed).
