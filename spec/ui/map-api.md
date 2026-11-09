# World map and minimap: the Lua-visible API and the census of calls

Ledger ids: map.api.surface.001, map.api.pane.001, map.api.style.001, map.api.symbols.001, map.api.streets.001, map.api.visited.001,
map.api.calls.001
Tier: exact (names and argument shapes), behaviour in the three sibling specs
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The map screens are shipped Lua; everything they need from the engine is below. The engine element is **`UIWorldMap`**: `UIWorldMap.new(luaTable)` makes
one (the table becomes its Lua owner, like every UI element: `spec/ui/` element rules), and four API objects hang off it, each a superset of the one
before: `getAPIv1()` (`UIWorldMapV1`), `getAPIv2()` (`UIWorldMapV2`), `getAPIv3()` / `getAPI()` (`UIWorldMapV3`). The stock panes use V3 (world map, minimap, annotated
loot-map overlay) and V1 (the loot-map pane). Names are the Lua-visible names; behaviour is in `map-view.md` (view), `map-render.md` (drawing), `map-knowledge.md` (grid, annotations, files). The
full class listing of the pinned build is `spec/lua-api/surface.md` (generated from the game; this build exposes 40 map classes with 1,192 distinct method names, most of them inherited item and
element methods). Provenance: `spec/PROVENANCE.md`, entry `spec/ui/map-api.md`.

## Rules

**API1. UIWorldMapV1** (55 methods; `V2` adds `getSymbolsAPIv2`, `isDimUnsharedSymbols`; `V3` adds the rest below):

| Method | Arguments | Returns / effect |
|---|---|---|
| addData | fileName | adds a vector data file (`worldmap.xml` path; the engine reads the `.xml.bin` beside it if present): `map-data.md` D2; if the pane had no data and has a size, the view is reset |
| getDataCount, getDataFileByIndex(i) | | number of files; the relative file name given |
| clearData, endDirectoryData | | remove all files; mark the end of one map folder's files (no drawing effect in this build, `map-data.md` D4) |
| addImages | directory | adds `<directory>/pyramid.zip` and `<directory>/forest.pyramid.zip` image pyramids when the files exist; resets the view if the pane had none |
| getImagesCount | | number of pyramids |
| setBoundsInCells(minX, minY, maxX, maxY) | cells (max included) | bounds in squares `[minX*256, maxX*256+255]`; resets the view when the data exists |
| setBoundsInSquares(minX, minY, maxX, maxY) | squares, max included | sets them; resets the view when data or images exist and the bounds changed |
| setBoundsFromWorld, setBoundsFromData | | bounds = the world's meta grid cells / the cells that hold data in the loaded files |
| getMinXInCells ... getHeightInCells, getMinXInSquares ... getHeightInSquares | | derived from the bounds (`width = max - min + 1`) |
| uiToWorldX/Y(uiX, uiY) | pixels in the pane | world square under the pixel (0 without data and images); 5-argument form `(uiX, uiY, zoom, cx, cy)` uses the given zoom and centre |
| worldToUIX/Y(x, y) | squares | pane pixel of the world position (0 without data/images) |
| worldOriginX/Y | | pane pixel of world (0, 0) |
| centerOn(x, y), moveView(dx, dy) | squares | `map-view.md` V1 |
| zoomAt(uiX, uiY, delta) | | `map-view.md` Z5, Z6 |
| setZoom(z), getZoomF, getBaseZoom, getWorldScale, getCenterWorldX/Y | | `map-view.md` Z1 to Z4 |
| resetView | | base zoom, centre of bounds (only when data is loaded or images exist) |
| mouseToWorldX/Y | | `uiToWorld*` of the mouse position |
| setBackgroundRGBA(r,g,b,a), setUnvisitedRGBA, setUnvisitedGridRGBA | floats 0..1 | `map-render.md` R1, F3, F6 |
| setDropShadowWidth(n) | pixels | `map-render.md` B2 |
| getOptionCount, getOptionByIndex(i), setBoolean(name, v), getBoolean(name), setDouble(name, v), getDouble(name, default) | | the pane's options (below); unknown names ignored / false / default |
| setMapItem(item) | a MapItem | sets the symbol list (`map-knowledge.md` A6) |
| getMarkersAPI, getStyleAPI, getSymbolsAPI | | the sub-APIs |

**API2. V3 additions:** `isDataLoaded`, `getDataWidthInCells/HeightInCells`, `addImagePyramid(fileName)` (a path starting `media/` is resolved through the game's file system), `clearImages`,
`getImagePyramidMinX/MinY/MaxX/MaxY/WidthInSquares/HeightInSquares(fileName)` (-1 for an unknown pyramid), `setMaxZoom`, `getMaxZoom`, `transitionTo(x, y, z)`, `setDisplayedArea(x1,y1,x2,y2)`,
`getStreetsAPI`, and a style API that also makes pyramid and text layers (`newPyramidLayer`, `newTextLayer`). The returned style API differs by object: `getAPIv1():getStyleAPI()` makes layers of kinds
line, polygon, texture only.

**API3. Pane options** (names, defaults, 49 in all; booleans unless stated). Default on: `BlurUnvisited`, `ClampBaseZoomToPoint5`, `PlaceNames`, `UnvisitedGrid`, `Features`, `HighlightStreet`, `LargeStreetLabel`, `ShowStreetNames`, `ImagePyramid`,
`Isometric`, `LineString`, `Symbols`, `RemoteSymbols`, `WorldBounds`. Default off: `AllPrintMedia`, `AllStashMaps`, `Animals`, `AnimalTracks`, `Basements`, `BuildingsWithoutFeatures`, `CellGrid`, `CellGrid300`, `ColorblindPatterns`,
`DebugInfo`, `TileGrid`, `OtherZones`, `ForagingZones`, `ZombieIntensity`, `ZombieVoronoi`, `ZombieCutoff`, `BiomeOverlay`, `HideUnvisited`, `HitTest`, `OutlineStreets`, `TerrainImage`, `Players`, `PlayerModel`, `RemotePlayers`,
`PlayerNames`, `Wireframe`, `MiniMapSymbols`, `VisibleCells`, `VisibleTiles`, `DimUnsharedSymbols`, `StoryZones`, `WGRoads`, `InfiniteZoom`, `VirtualVehicles`, `WaterFlow`. The option objects are `WorldMapBooleanOption` and
`WorldMapDoubleOption` (name, tooltip, default, current value; `setValue`, `parse(text)`); the order of `getOptionByIndex` is the order above (as constructed). Source: class E read; oracle `inventory`
(options, order and defaults as read back).

**API4. Style API** (`WorldMapStyleV1` / `WorldMapStyleV2`): `newPolygonLayer(id)`, `newLineLayer(id)`, `newTextureLayer(id)`, V2 also `newPyramidLayer(id)`, `newTextLayer(id)`, `clear`, `getLayerCount`, `getLayerByIndex`, `getLayerByName(id)`,
`indexOfLayer(id)`, `moveLayer(from, to)`, `removeLayerById`, `removeLayerByIndex`. Layer objects: all: `getID/getId`, `setId`, `getTypeString` ("Polygon", "Line", "Texture", "Pyramid", "Text"), `getMinZoom`, `setMinZoom`; polygon: `setFilter(key, value)`
(value `*` = has the key), `getFilterKey/Value`, `addFill(zoom, r, g, b, a)` (0..255 integers), `addScale(zoom, n)`, `addTexture(zoom, path [, scaling])` (`IsoGridSquare` or `ScreenPixel`; `nil` path allowed), fill/scale/texture stop
getters and setters (`getFillStops`, `getFillZoom(i)`, `getFillRed/Green/Blue/Alpha(i)`, `setFillRGBA`, `setFillZoom`, `removeFill`, `moveFill`, ...); line: `setFilter`, `addFill`, `addLineWidth(zoom, w)`; texture: `addFill`, `addTexture`,
`setBoundsInSquares`, `setTile`, `setUseWorldBounds`, `removeAllFill`, `removeAllTexture`; pyramid: `setPyramidFileName`, `addFill`; text: `setFont(UIFont)`, `setLineHeight`, `addFill`. Layers are drawn in list order. A layer id is unique; a second layer with the
same id replaces it in the by-name lookup. Source: class E read; oracle `inventory` (layers read back).

**API5. Symbols API** (`WorldMapSymbolsV1` / `V2`): `addUntranslatedText(text, layerId, x, y)`, `addTranslatedText(...)` (V2 returns symbol objects), `addTexture(symbolId, x, y)`, `getSymbolCount`, `getSymbolByIndex`, `removeSymbol(symbol)`,
`removeSymbolByIndex`, `clear`, V2: `clearUserAnnotations`, `initDefaultAnnotations` (runs every map folder's `worldmap-annotations.lua` once per change), `reinitDefaultAnnotations`, `hitTest(uiX, uiY)`, `getDisplayScale(layer, scale, applyZoom)`,
`getTextLayoutWidth/Height`, `setUserEditing`, `isUserEditing`, sharing: `sendShareSymbol`, `sendModifySymbol`, `sendRemoveSymbol`, `sendSetPrivateSymbol`, `isAuthorHidden`, `setAuthorHidden`. Symbol objects: getters and setters for every
field of `map-knowledge.md` A1 (`setPosition`, `setAnchor`, `setScale`, `setRotation`, `setRGBA`, `setCollide`, `setMatchPerspective`, `setApplyZoom`, `setMinZoom`, `setMaxZoom`, `setUserDefined`, `setVisible`, `setLayerID`, `setTranslatedText`,
`setUntranslatedText`, `setSharing`; `getDisplayX/Y/Width/Height` in pane pixels, `getWorldX/Y`, `isText`, `isTexture`, `getSymbolID`, `getAuthor`, `canClientModify`, `isShared`, `isPrivate` ...). Source: class E read, Lua.

**API6. Streets API** (`WorldMapStreetsV1`): `addStreetData(file)`, `clearStreetData`, `getStreetDataCount`, `getStreetDataByIndex`, `canPickStreet(uiX, uiY)`, `pickStreet(uiX, uiY)` (returns a street or nil; `map-render.md` N2), `setMouseOverStreet(street, worldX, worldY)`;
the street object has `getTranslatedText`. Source: class E read.

**API7. Markers API:** `getMarkersAPI():addGridSquareMarker(x, y, radius, r, g, b, a)` returns a marker with `setBlink(bool)`, `setMinScreenRadius(px)`; `removeMarker`, `clear`.

**API8. Knowledge:** `WorldMapVisited.getInstance()` with `forget`, `isVisited/isKnown` (2 or 4 integers), `setKnownInSquares/setVisitedInSquares/clear*InSquares(x1,y1,x2,y2)`, `*InCells`, `getMinX/MinY`, statics `getVisitedLength`, `Reset`,
`SaveAll`, `update`, `updatePlayer(player, bytes)`, `setKnownInSquares(x1,y1,x2,y2,bytes)`; `WorldMapVisitedServer.getInstance()` with `setKnownInSquares(player, ...)`, `forget(player)`, `update`, `save`, `loadUser`, `unloadUser`, `deleteUser(name)`;
`WorldMapSettings.getInstance()` (`map-view.md` M5); `MapSymbolDefinitions.getInstance()`; `MapItem.getSingleton()`, `getMapID`, `setMapID`, `getSymbols`, `SaveWorldMap`, `LoadWorldMap`; `WorldMapClient.getInstance()` (`isAuthorHidden`, `setAuthorHidden`,
`sendAddSymbol` ...); `WorldMapEditorState`, `EditStreetsV1`, `EditStreetV1` (map editor, debug only); global `showWorldMapEditor`. Core: `getOptionWorldMapBrightness`/`setOptionWorldMapBrightness`, `getOptionMapViewPause`/`set...`,
`getOptionAutoRevealPrintMediaMapLocations`/`set...`, `getOptionColorblindPatterns`/`set...`. Globals for the old overhead debug map: `drawOverheadMap`, `translatePointXInOverheadMapToWindow/ToWorld` (and Y) - the debug "Stream map" window, unspecified.

## Census of engine calls the stock Lua makes

Static call-site counts in the shipped Lua (pinned build, `.local/oracle-install/media/lua`), counted where the receiver is one of the map objects (`mapAPI`, `styleAPI`, `symbolsAPI`, `streetsAPI`, `markersAPI`, a layer, a symbol, `WorldMapVisited`, `WorldMapSettings`,
`MapSymbolDefinitions` ...). Method name and number of call sites per screen file. A call site runs per event or per frame; the oracle's runtime counts per screen are not recorded (the engine does not expose a call trace), so these are
source counts. Screen files: world map = `ISWorldMap.lua`, `ISWorldMapKey.lua`, `ISWorldMapSharing.lua`; minimap = `ISMiniMap.lua`; style = `ISMapDefinitions.lua` (also the loot-map definitions); map item = `ISMap.lua`, `ISTextBoxMap.lua`,
`ISMapSymbolDialog.lua`, `ISMapSymbolZoomPanel.lua`; symbols UI = `ISWorldMapSymbols.lua`.

| Screen | Sites | Names | Calls (name count) |
|---|---|---|---|
| world map | 189 | 53 | `setBoolean` 34, `getBoolean` 26, `worldToUIX` 14, `worldToUIY` 14, `getZoomF` 10, `centerOn` 6, `setZoom` 6, `zoomAt` 5, `getSymbolsAPIv2` 4, `uiToWorldX` 4, `uiToWorldY` 4, `getCenterWorldX` 3, `getCenterWorldY` 3, `getDouble` 3, `getStyleAPI` 3, `resetView` 3, `setDouble` 3, `clearData` 2, `getAuthor` 2, `getBaseZoom` 2, `getOptionByIndex` 2, `getOptionCount` 2, `getSymbolsAPI` 2, `setMapItem` 2, `setMouseOverStreet` 2, `Reset` 1, `canPickStreet` 1, `clear` 1, `getDataCount` 1, `getFileVersion` 1, `getImagesCount` 1, `getMarkersAPI` 1, `getMaxXInSquares` 1, `getMaxYInSquares` 1, `getMinXInSquares` 1, `getMinYInSquares` 1, `getStreetsAPI` 1, `getVisibleToPlayerByIndex` 1, `getVisibleToPlayerCount` 1, `getWorldScale` 1, `isAuthorLocalPlayer` 1, `isPrivate` 1, `isShared` 1, `isVisibleToEveryone` 1, `isVisibleToFaction` 1, `isVisibleToSafehouse` 1, `newPyramidLayer` 1, `pickStreet` 1, `save` 1, `setBoundsFromData` 1, `setBoundsFromWorld` 1, `setMaxZoom` 1, `transitionTo` 1 |
| minimap | 60 | 26 | `setBoolean` 16, `getBoolean` 8, `centerOn` 3, `uiToWorldX` 3, `uiToWorldY` 3, `zoomAt` 3, `getOptionByIndex` 2, `getOptionCount` 2, `getZoomF` 2, `setZoom` 2, `addData` 1, `addImages` 1, `clear` 1, `endDirectoryData` 1, `getCenterWorldX` 1, `getCenterWorldY` 1, `getDouble` 1, `getFileVersion` 1, `getStyleAPI` 1, `getSymbolsAPIv2` 1, `newPyramidLayer` 1, `save` 1, `setBoundsFromWorld` 1, `setDouble` 1, `setMapItem` 1, `setMaxZoom` 1 |
| style definitions | 378 | 38 | `setBoundsInSquares` 142, `addFill` 78, `addTexture` 19, `setMinZoom` 18, `setFilter` 16, `newPolygonLayer` 15, `addScale` 10, `getLayerByName` 9, `newTextLayer` 9, `setFont` 9, `setLineHeight` 9, `getStyleAPI` 7, `setBoolean` 3, `addData` 2, `getMapID` 2, `getMaxXInSquares` 2, `getMaxYInSquares` 2, `getMinXInSquares` 2, `getMinYInSquares` 2, `getStreetsAPI` 2, `indexOfLayer` 2, `newTextureLayer` 2, `addImages` 1, `addStreetData` 1, `clear` 1, `clearData` 1, `clearStreetData` 1, `endDirectoryData` 1, `getStashMap` 1, `moveLayer` 1, `removeAllFill` 1, `removeAllTexture` 1, `removeLayerById` 1, `setBackgroundRGBA` 1, `setTile` 1, `setUnvisitedGridRGBA` 1, `setUnvisitedRGBA` 1, `setUseWorldBounds` 1 |
| map item | 47 | 23 | `getZoomF` 8, `centerOn` 3, `uiToWorldX` 3, `uiToWorldY` 3, `zoomAt` 3, `getCenterWorldX` 2, `getCenterWorldY` 2, `getID` 2, `getMaxXInSquares` 2, `getMaxYInSquares` 2, `getMinXInSquares` 2, `getMinYInSquares` 2, `getSymbolsAPI` 2, `resetView` 2, `getLayerByIndex` 1, `getLayerCount` 1, `getStashMap` 1, `getStyleAPI` 1, `getSymbolsAPIv2` 1, `getTypeString` 1, `getWorldScale` 1, `setBoolean` 1, `setMapItem` 1 |
| symbols UI | 191 | 64 | `getSymbolByIndex` 14, `uiToWorldX` 14, `uiToWorldY` 14, `sendModifySymbol` 7, `centerOn` 6, `getWorldX` 6, `getWorldY` 6, `getWorldScale` 5, `getZoomF` 5, `getDisplayX` 4, `getDisplayY` 4, `getRotation` 4, `getScale` 4, `setVisible` 4, `getAnchorY` 3, `getDefaultTextLayerID` 3, `getDisplayHeight` 3, `getLayerID` 3, `getSymbolID` 3, `getTranslatedText` 3, `isText` 3, `isTexture` 3, `removeSymbolByIndex` 3, `setRGBA` 3, `setRotation` 3, `setZoom` 3, `worldToUIX` 3, `worldToUIY` 3, `canClientModify` 2, `getBlue` 2, `getDisplayScale` 2, `getDisplayWidth` 2, `getGreen` 2, `getLayerByName` 2, `getRed` 2, `getUntranslatedText` 2, `isMatchPerspective` 2, `removeSymbol` 2, `setBoolean` 2, `setMatchPerspective` 2, `setMaxZoom` 2, `setMinZoom` 2, `setPosition` 2, `setScale` 2, `addTexture` 1, `addTranslatedText` 1, `addUntranslatedText` 1, `getAnchorX` 1, `getDefaultLayerID` 1, `getFont` 1, `getStyleAPI` 1, `getSymbolsAPIv2` 1, `getTextLayoutHeight` 1, `hasCustomColor` 1, `hitTest` 1, `isApplyZoom` 1, `isShared` 1, `renderOutline` 1, `sendRemoveSymbol` 1, `setLayerID` 1, `setTranslatedText` 1, `setUntranslatedText` 1, `setUserEditing` 1, `syncItemFields` 1 |
| map editor (debug, `ISUI/Maps/Editor`) | 347 | 117 | `worldToUIX` 16, `worldToUIY` 16, `setBoolean` 12, `uiToWorldX` 12, `uiToWorldY` 12, `getTypeString` 10, `getMinXInSquares` 7, `getMinYInSquares` 7, `getSymbolCount` 7, `getMaxXInSquares` 6, `getMaxYInSquares` 6, `setBoundsInSquares` 6, `addTexture` 4, `getFillAlpha` 4, `getFillBlue` 4, `getFillGreen` 4, `getFillRed` 4, `getId` 4, `getNumPoints` 4, `getPointX` 4, `getPointY` 4, `getSymbolByIndex` 4, `getWorldX` 4, `getWorldY` 4, `isText` 4, `setAnchor` 4, `setBoundsFromData` 4, `setFilter` 4, `setMinZoom` 4, `setRGBA` 4, `setScale` 4, `centerOn` 3, `clear` 3, `getBlue` 3, `getFillZoom` 3, `getFilterKey` 3, `getFilterValue` 3, `getGreen` 3, `getMinZoom` 3, `getRed` 3, `getStreetsAPI` 3, `getSymbolID` 3, `getTexturePath` 3, `getTextureZoom` 3, `getTranslatedText` 3, `getUntranslatedText` 3, `getZoomF` 3, `isTexture` 3, `resetView` 3, `setMaxZoom` 3, `addData` 2, `addFill` 2, `addStreetData` 2, `addUntranslatedText` 2, `getAnchorX` 2, `getAnchorY` 2, `getBoolean` 2, `getCenterWorldX` 2, `getCenterWorldY` 2, `getDataCount` 2, `getDataFileByIndex` 2, `getFillStops` 2, `getPyramidFileName` 2, `getRotation` 2, `getStyleAPI` 2, `getSymbolsAPIv2` 2, `getTextureStops` 2, `isTile` 2, `isUseWorldBounds` 2, `moveFill` 2, `moveLayer` 2, `moveTexture` 2, `setApplyZoom` 2, `setMapID` 2, `setMatchPerspective` 2, `setPyramidFileName` 2, `setRotation` 2, `setTile` 2, `setUseWorldBounds` 2, `setUserDefined` 2, `addTranslatedText` 1, `clearData` 1, `clearStreetData` 1, `getAlpha` 1, `getDefaultLayerID` 1, `getEditorAPI` 1, `getFont` 1, `getHeightInSquares` 1, `getLayerByIndex` 1, `getLayerCount` 1, `getLayerID` 1, `getMaxZoom` 1, `getScale` 1, `getStreetDataByRelativeFileName` 1, `getTexture` 1, `getWidthInSquares` 1, `isApplyZoom` 1, `isMatchPerspective` 1, `newLineLayer` 1, `newPolygonLayer` 1, `newPyramidLayer` 1, `newTextLayer` 1, `newTextureLayer` 1, `pickPoint` 1, `reinitDefaultAnnotations` 1, `removeFill` 1, `removeLayerByIndex` 1, `removeTexture` 1, `setFillRGBA` 1, `setFillZoom` 1, `setFont` 1, `setId` 1, `setMapItem` 1, `setMouseOverStreet` 1, `setTexturePath` 1, `setTextureZoom` 1, `zoomAt` 1 |

Other Lua files that use the map: `MapSpawnSelect.lua` (the spawn-selection screen creates a pane with its own pyramid `spawnSelectImagePyramid.zip` and `transitionTo`, `addGridSquareMarker`; about 50 sites), the administrator zone editors
(`ISMultiplayerZoneEditor` and modes: 130+ sites of `worldToUI*`, `uiToWorld*`, `centerOn`, `zoomAt`), `ISPrintMediaTextPanel` / `PrintMedia` (reveal buttons), `ISEquippedItem` (the sidebar map button and popup), `ISDPadWheels`, `ISSearchManager` and
`ISZoneDisplay` (foraging zone maps), `ServerSettingsScreen` (map pickers), `StashDebug`, `ISDebugMenu`. 

## Census of calls at run time (oracle experiment `trace`)

The oracle wraps every method of the map classes with a counter (the metatables of the classes are shared by all objects, so the counts include calls the oracle's own panes make once or twice) and runs the stock screens. Counts are calls on the map objects (`V3` the pane API, `UIWorldMap` the element, `Style`, `Layer*`, `Symbols`, `Streets`, `Markers`, `Visited`, `Settings`). Frames are rendered frames of the 1280 by 720 client. Source: golden `.local/golden/maps/mapData` (`mod_output.jsonl`, kind `trace`).

**worldmap_open (152 frames; 2947 calls): opening the world map (`ShowWorldMap`: data and style set-up in the first frames, then idle frames with the minimap visible too).** `V3.getBoolean` 453, `V3.getSymbolsAPIv2` 311, `Symbols.initDefaultAnnotations` 310, `UIWorldMap.DrawTextureScaledColor` 309, `V3.centerOn` 159, `V3.getStreetsAPI` 153, `UIWorldMap.getYScroll` 152, `Streets.canPickStreet` 151, `Streets.pickStreet` 151, `Streets.setMouseOverStreet` 151, `UIWorldMap.getAbsoluteX` 151, `UIWorldMap.getAbsoluteY` 151, `UIWorldMap.getXScroll` 151, `LayerPolygon.addFill` 42, `LayerText.addFill` 24, `LayerPolygon.setFilter` 15, `LayerPolygon.setMinZoom` 15, `LayerText.setFont` 9, `LayerText.setLineHeight` 9, `Style.newTextLayer` 9, `V3.setBoolean` 8, `UIWorldMap.getAPIv3` 6, `UIWorldMap.getAPIv1` 4, `V3.getStyleAPI` 4, `LayerPyramid.addFill` 3, `LayerTexture.addFill` 3, `LayerTexture.addTexture` 3, `Settings.getDouble` 3, `UIWorldMap.AddChild` 3, `UIWorldMap.getHeight` 3, `Style.indexOfLayer` 2, `UIWorldMap.getScrollHeight` 2, `LayerPyramid.setPyramidFileName` 1, `LayerTexture.setBoundsInSquares` 1, `LayerTexture.setMinZoom` 1, `LayerTexture.setTile` 1, `LayerTexture.setUseWorldBounds` 1, `Settings.getFileVersion` 1, `Streets.addStreetData` 1, `Streets.clearStreetData` 1, `Style.moveLayer` 1, `Style.newPyramidLayer` 1, `UIWorldMap.getWidth` 1, `UIWorldMap.getX` 1, `UIWorldMap.getY` 1, `UIWorldMap.setAnchorBottom` 1, `UIWorldMap.setAnchorLeft` 1, `UIWorldMap.setAnchorRight` 1, `UIWorldMap.setAnchorTop` 1, `UIWorldMap.setHeight` 1, `UIWorldMap.setWantKeyEvents` 1, `UIWorldMap.setWidth` 1, `UIWorldMap.setX` 1, `UIWorldMap.setY` 1, `UIWorldMap.setYScroll` 1, `V3.resetView` 1, `V3.setBoundsFromWorld` 1, `V3.setMapItem` 1, `V3.setZoom` 1.

**worldmap_idle (122 frames; 2196 calls): the world map idle with the minimap visible.** `V3.getBoolean` 366, `Symbols.initDefaultAnnotations` 244, `UIWorldMap.DrawTextureScaledColor` 244, `V3.getSymbolsAPIv2` 244, `Streets.canPickStreet` 122, `Streets.pickStreet` 122, `Streets.setMouseOverStreet` 122, `UIWorldMap.getAbsoluteX` 122, `UIWorldMap.getAbsoluteY` 122, `UIWorldMap.getXScroll` 122, `UIWorldMap.getYScroll` 122, `V3.centerOn` 122, `V3.getStreetsAPI` 122.

**worldmap_zoom (62 frames; 1117 calls): one `zoomAt` call, then idle.** `V3.getBoolean` 186, `Symbols.initDefaultAnnotations` 124, `UIWorldMap.DrawTextureScaledColor` 124, `V3.getSymbolsAPIv2` 124, `Streets.canPickStreet` 62, `Streets.pickStreet` 62, `Streets.setMouseOverStreet` 62, `UIWorldMap.getAbsoluteX` 62, `UIWorldMap.getAbsoluteY` 62, `UIWorldMap.getXScroll` 62, `UIWorldMap.getYScroll` 62, `V3.centerOn` 62, `V3.getStreetsAPI` 62, `V3.zoomAt` 1.

**worldmap_close (7 frames; 53 calls): closing the world map.** `Settings.setBoolean` 9, `Symbols.initDefaultAnnotations` 7, `UIWorldMap.DrawTextureScaledColor` 7, `V3.centerOn` 7, `V3.getBoolean` 7, `V3.getSymbolsAPIv2` 7, `Settings.setDouble` 3, `Settings.save` 1, `UIWorldMap.isVisible` 1, `UIWorldMap.setVisible` 1, `V3.getCenterWorldX` 1, `V3.getCenterWorldY` 1, `V3.getZoomF` 1.

**minimap_idle (122 frames; 488 calls): the minimap alone, idle.** `Symbols.initDefaultAnnotations` 122, `UIWorldMap.DrawTextureScaledColor` 122, `V3.centerOn` 122, `V3.getSymbolsAPIv2` 122.

Per-frame rates read from the idle rows: the world map costs, every frame, 3 `getBoolean`, 1 each of `initDefaultAnnotations`, `getSymbolsAPIv2`, `getStreetsAPI`, `canPickStreet`, `pickStreet`, `setMouseOverStreet` and `centerOn` (the street pick of the panel and the minimap's follow-the-player), and the panel's `DrawTextureScaledColor` brightness overlay; the minimap costs 1 each of `initDefaultAnnotations`, `getSymbolsAPIv2`, `centerOn` and the overlay. Opening the world map in the first frame makes the style and data calls (15 `newPolygonLayer`-family `setFilter` calls, 42 polygon `addFill` stops, 9 text layers, 24 text `addFill` stops, 3 pyramid stops, 8 `setBoolean`). Closing it saves the settings (`Settings.save` once, 3 `setDouble`, 9 `setBoolean`).

## Ranges and edge cases

- Passing a nil layer id to `addUntranslatedText` uses `text-note`.
- A coordinate argument given as a Lua number is converted to float or int as the method's parameter says (truncation toward zero for int parameters such as `moveView`'s, the `zoomAt` delta and the pixel arguments of `zoomAt`).
- The object returned by a `get...API` call is created on first call and cached per pane.

## Randomness

None.

## Lua-visible API

This file.

## Harness

`tools/parity/lua_surface` (existing) covers presence of the names; behaviours by the sibling specs' harnesses.
