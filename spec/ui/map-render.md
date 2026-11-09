# World map and minimap: what the pane draws

Ledger ids: map.render.order.001, map.style.eval.001, map.style.layers.001, map.render.polygon.001, map.render.roads.001,
map.render.linestring.001, map.render.texture.001, map.render.pyramid.001, map.render.paper.001, map.render.bounds.001,
map.render.fog.001, map.render.fog.grid.001, map.render.players.001, map.render.markers.001, map.render.symbols.001,
map.render.streets.001, map.render.brightness.001, map.render.debug.001, map.minimap.render.001
Tier: exact for colours, positions and thresholds; the antialiasing of edges is free (compared by tolerance)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

A map pane draws, inside its own rectangle, a background colour, then the map's pictures in a fixed order: image pyramids, the style layers
(polygon fills and textures taken from the map's vector features), street names, the default annotations (place names), the fog that
hides what the player does not know, grids, the world's edge, and the user's annotations; the Lua panel then draws markers, the player
dots, the hovered street's label and the brightness overlay around it. The colours, thresholds and widths of the layers are not in the
engine: the shipped Lua builds a **style** (a list of layers, each with zoom-dependent colour stops) through the style API
(`spec/ui/map-api.md`); the engine evaluates it. So this spec states (1) how a style is evaluated and drawn, (2) the engine's own
drawing (fog, bounds, players, streets, text and symbol layout), and (3) the stock style as measured. The view maths is
`spec/ui/map-view.md`; the data files are `spec/ui/map-data.md`.
Provenance: `spec/PROVENANCE.md`, entry `spec/ui/map-render.md`. Measurements: `tools/oracle/map_screens.py` (scenes of the mod
`pzr_maps`: `worldscreens`, `fogscreens`, `minimap`, ...), checkers `tests/oracle/map/check_render.py`, `check_fog.py`.

## Inputs

- The view (`spec/ui/map-view.md`): centre, displayed zoom `z`, scale `s`, tilt, pane size.
- The style layers in order (each: kind, id, minimum zoom, filter, colour stops, texture stops, scale stops, font, line height).
- The data: features per 256-square cell, image pyramids, street polylines, annotations; the knowledge grid; the options (`spec/ui/map-view.md` M5, below R30).

## Outputs

The picture of the pane (pixels), nothing else; hit tests are in `spec/ui/map-knowledge.md` (symbols) and the street API.

## Rules

### Order

**R1. Background.** The pane first fills its whole rectangle with the background colour: default (219, 215, 192) (that is 0.85882354, 0.84313726,
0.7529412, 1.0 as floats); `setBackgroundRGBA(r, g, b, a)` changes it (the stock Lua sets the same colour). The pane draws only inside its
rectangle, clipped also by its parent's rectangle (stencil). Source: class E read; oracle `worldscreens` (corner pixels).

**R2. Order of the engine's drawing**, all clipped to the pane: (1) image pyramids, when option `ImagePyramid` is on and the style has no pyramid layer
(otherwise at the pyramid layer's place in the list, T2); (2) if option `Features` is on, the style layers in list order, each skipped when its minimum zoom is above the displayed
zoom; if `Features` is off only the pyramid and texture layers; (3) street names and the highlight of the hovered street (N1, N2); (4) the **default
annotations** (symbols that are not user-defined: place names), when option `Symbols` is on; (5) debug overlays (D2); (6) the fog and its grid when a
knowledge grid is set (F1 to F6); (7) player models at zoom 20 or more (L1); (8) cell grids when on (D2); (9) the fill of the margins outside the world (B1);
(10) the world's border and shadow when `WorldBounds` is on (default) (B2); (11) the **user-defined annotations** when option `Symbols` is on (Y1); then the engine element's
own extras in this order: markers (L3), the local players' dots (L1), remote players (L2), the hovered street's label (N2), debug text; then the Lua panel's
`prerender` (L4 icons, the brightness overlay D1) and its children. Fog therefore covers the style layers, the place names, the streets and the default annotations but not the user's
annotations, markers, players or the border. Source: class E read; oracle `fogscreens` (fog over features), `panes` (user annotations over fog).

### Style evaluation

**S1. Stops.** A colour, line width, scale or texture is a list of stops, each at a zoom. For a displayed zoom `z`: before the first stop the first stop's value is
used; after the last the last; between two stops the value is interpolated linearly in `z` (colour channels and alpha separately, in 0..255 then divided by
255). A list without stops gives white (colour) or 1 (number). Two stops at the same zoom make a step (the later one wins from that zoom up). Source: class E read; oracle
`worldscreens` (colour at five zooms across a ramp).

**S2. Textures.** A texture list picks, between two stops, the earlier stop's texture when the position between them is under one half and the later stop's
otherwise; before the first stop none; a stop with no texture (nil) means "no texture". Each texture stop has a scaling, `IsoGridSquare` (default) or `ScreenPixel`.
Source: class E read.

**S3. Visibility.** A layer is skipped when its minimum zoom is above the displayed zoom, when its colour's alpha at this zoom is below 0.01 (a byte alpha of 0, 1 or 2 of 255), or when it has no matching feature in a cell. A pyramid layer is visible when its alpha is above 0. Source: class E read.

**S4. Filters.** A polygon layer takes the features whose geometry type is Polygon and whose property `key` equals the layer's `value`; with value `*` any
polygon that has the property `key`. A line layer takes features of geometry type LineString with `key == value`. Texture and pyramid layers take no
features. Matching is exact and case-sensitive. A feature matched by several layers is drawn by each, in list order (later layers on top). Source: class E read;
oracle `worldscreens` (building colours).

**S5. Fill of a polygon.** The polygon is filled with its colour at the layer's alpha, blended over what is below with ordinary alpha blending. Polygons with holes keep
their holes. With a texture, the colour multiplies the texture (texture coordinates: `IsoGridSquare` one texture pixel per world square divided by the stop's scale
(scale list value), anchored at multiples of the texture size in world squares; `ScreenPixel` one texture pixel per screen pixel divided by scale), nearest
filtering. Source: class E read; oracle none (the colour blind patterns option was not run; `source-only`).

### Geometry

**G1. Polygon outlines at low zoom.** A polygon feature that has the property `highway` is drawn **thickened** when the displayed zoom is at most 14, by an
offset on every side that depends on the zoom: zoom <= 11.5: 18 squares; <= 12: 12; <= 12.5: 8; <= 13: 4; <= 13.5: 2; <= 14: 1; above 14 none. (So a road of 8
squares at zoom 12 is drawn 32 squares wide.) Other polygons are never thickened. The offsets are the six values 1, 2, 4, 8, 12, 18 applied cumulatively to the polygon
as given. The corners of the thickened shape are not specified more closely than the oracle's measured widths. Source: class E read; oracle shots `rd_*` (run mapShots; `check_render.py roads`: the secondary road is 2, 2, 2, 2 and 4 pixels wide at zooms 12, 12.5, 13, 14 and 15, the code's widths 2.35, 2.50, 2.35, 2.94, 4.71 within 1.5; without the thickening they would be 0.59, 0.83, 1.18, 2.35, 4.71).

**G2. Overridden cells.** Where an earlier (higher-priority) map folder has a lot cell in the same 300-square legacy cell, the polygons of a later folder are cut away
inside that 300-square block (so a mod's map replaces the base map there, including its look). Features of the folder with the highest priority are not cut. The
test for "has the cell" is the folder's own lot files (the same test as map-extras V4). Source: class E read; oracle none (needs a mod map; row `source-only`).

**G3. Line strings and points.** Features of geometry type LineString and Point are **not drawn** by the style layers: the line-layer's draw call does not
produce a picture in this build (the stock style defines no line layer; the 40 stock highway LineStrings never show), and points are only used for
hit tests (quirk Q184). Source: class E read; oracle `worldscreens` at a LineString (screenshot shows nothing; row verifies if the pixel equals the background).

### Texture layers, pyramids, paper

**T1. Texture layer.** A texture layer draws one texture over the rectangle (x1, y1)-(x2, y2) in world squares (or the whole world bounds when
`setUseWorldBounds(true)`), stretched, or **tiled** when `setTile(true)`: the tile is the texture's size in squares (one texture pixel per square), anchored at
multiples of the texture size, repeating. The colour multiplies the texture. The picture is clipped to the world bounds. Stock use: `paper` (tiled over the
whole world, last layer of the world map, colour (128,128,128,0) at zoom 14 rising to alpha 32 at 15, then (255,255,255,32) with the paper texture from 15), the
loot maps' badge and legend pictures. Source: class E read; oracle shots `pp_*` (run mapRedo: at zoom 14 the pixels equal the unpapered colour, from 15 they are tinted by the paper texture, e.g. the residential building (210,158,105) becomes (200,154,108) at one place).

**T2. Pyramid layer and image pyramids.** A pyramid layer names a pyramid zip (`forest.pyramid.zip`, `pyramid.zip`); the engine picks the level by the
displayed zoom: with the pyramid's resolution `r` (squares per level-0 pixel: `(maxX - minX) / imageWidth`), `adj = z + 1 + log2(r)`; level `0` when
`adj >= 16`, `1` when `>= 15`, `2` when `>= 14`, `3` when `>= 13`, else `4`; then clamped to the levels the zip holds. Tiles are 256 by 256 pixels, level `L`
covers `256 * 2^L * r` squares per tile side (rounded: width is `ceil(imageWidth / 16) * 16 / 2^L` truncated); the image occupies the pyramid's bounds
(world squares), clipped to the map bounds. A tile not yet loaded is replaced by the nearest loaded lower-resolution tile that covers it (searching one level coarser at a time up to the coarsest level the zip holds), until it
arrives; tiles load in a background thread (never blocking a frame; a tile the zip lacks is empty and is not asked for again); decoded tiles are cached as textures, up to the larger of 100 and the number the current view needs, the least recently used tile not needed by the current frame being dropped first. The layer's colour multiplies the image (stock forest
layer: colour (189,197,163) with alpha 255 below zoom 14.999 and 0 from 15, over images that are white with an alpha coverage mask, so forests show as
(189,197,163) with the coverage as alpha). Source: class E read; data (pyramids); oracle shots `c0_*` of the forest probe (colour (189,197,163) at zooms 12 to 18; the level switches were not measured).

**T3. Terrain image.** The pyramid `pyramid.zip` holds the aerial picture; the stock Lua can show it as the base style only in debug mode (option `TerrainImage`,
world-map debug button) - the stock player build never shows it. Source: class E read, Lua.

### Bounds

**B1. Outside the world.** The map bounds are in squares (the stock world's are whole cells of 256 squares). Only cells inside the bounds are drawn, so the margins of the pane outside the world rectangle show the background colour. Where the bounds do not end on a cell edge (loot maps), four
background-coloured quads cover the strips between the bounds and the edges of the whole cells that hold them (empty strips for the stock world). Source: class E read; oracle `edges` (ed_) at the world corners.

**B2. Border and shadow.** With option `WorldBounds` on (the default) a 2-pixel outline of the world rectangle is drawn, and a shadow band of width `th = 12 * (H / 1080) * s / s(base zoom)` pixels along its east and south sides (the right and bottom sides of the flat view), fading linearly from its edge to
nothing across the band, drawn only when `th >= 2`; `setDropShadowWidth(n)` replaces the 12. The rectangle is the map's bounds (the world's meta grid, `map-data.md` D4: squares -64,000 to 64,255 for the stock world), so the line is far outside the area that holds map data. Measured (stock pane, 1280 by 720, flat, zoom 12 so `th = 8`): the outline is two pixels wide with colour (178, 175, 163) over the background (219, 215, 192),
that is 45 percent of grey (127.5) rather than the opaque grey the code names; the shadow on the east side (all of the band's pixels along a column of the picture) steps through 154 (line and shadow), 181, 187, 193, 199, 205, 210, 216 in the red channel over eight pixels, from about 0.44 to 0.03 of the grey's alpha, ending at the background. In the isometric view the band follows the two lower sides of the diamond.
Source: class E read; oracle shots `ed_*`, `edi_*` of run mapEdge at the corners (-64000, -64000) and (64256, 64256).

### Fog (the knowledge grid)

**F1. When.** The pane draws fog when a knowledge grid is set on it, which the engine does every frame when option `HideUnvisited` is on (the world map's
default in game, the minimap's always; off in the main-menu test and for loot maps). Source: class E read.

**F2. Unit.** Knowledge has a resolution of 32 by 32 squares ("unit"), 8 units per cell side, two bits per unit: *visited* and *known* (`spec/ui/map-knowledge.md`).
The fog texture has one texel per unit plus a 1-texel border; its red channel is 0 where the unit is known (else 255) and its green channel 0 where visited
(else 255).

**F3. Colour of a texel.** Unvisited and unknown: the opaque **unvisited colour** (set by Lua: the stock value is the background colour times 0.915 per channel:
(200, 197, 176) for the stock background); known but not visited: grey (127.5, 127.5, 127.5) at alpha 0.5; visited (also known): transparent. So a revealed-by-map
area shows greyed (50 percent grey over the picture) until the player has actually been near it. Source: shader of the install (class A, `worldMapVisited.frag`),
class E read; oracle `fogscreens` (pixel colours of the three states).

**F4. Edge blending.** With option `BlurUnvisited` (default on) the fog texture is sampled with linear filtering, so unit edges fade over one unit (32 squares);
off, edges are hard (nearest). The fog quad covers the world's cells. Source: class E read; oracle `fogscreens`.

**F5. Cells with nothing known are not drawn.** The vector features of a cell (and the debug zone overlays) are skipped when none of the cell's units (taken with one square of margin on each side) is visited or known (with the option on). Image pyramids and street names are not skipped by this test. It
only affects speed: the fog hides these cells anyway except through the blur margin. Source: class E read.

**F6. Fog grid.** With option `UnvisitedGrid` (default on) and zoom >= 11, thin lines (width 0.5) of the **unvisited grid colour** (Lua: background * 0.777 per
channel) are drawn at the unit boundaries over the whole fog texture (the lines are faded by the same texture rule: strongest where the unit is neither known nor
visited). Line spacing in units: 8 (one cell) below zoom 13, 4 below 14, 2 below 15, else 1. Source: class E read; shader `worldMapGrid.frag`; oracle `fogscreens`.

### Players and markers

**L1. Local player.** With option `Players` on and the displayed zoom below 20, a red (255, 0, 0) square of 6 by 6 pixels is drawn centred on the player's rounded-down
screen position (a driver's position is the vehicle's); on a server the player's user name is drawn below it on a grey (alpha 0.5) rectangle (width of the name plus 16,
height 1.25 of the font line, small font, black text) when `PlayerNames` is on. At zoom 20 or above with `PlayerModel` on the player's 3D model is drawn instead, standing on the
map at 1.5 times the map scale (1.0 for a vehicle), turned to the player's heading. The Lua minimap and world map set `Players` true. Source: class E read; oracle
`worldscreens`, `minimap` (the dot's pixels).

**L2. Remote players** (client on a server only; option `RemotePlayers`): each player the server has told this client about is drawn like L1 if the client is allowed to
see them: always for an admin whose role is at least that of the other player; never an invisible player unless the viewer can see invisible players; otherwise by the server
option `MapRemotePlayerVisibility`: 1 only players in the viewer's faction or safehouse, 2 those plus players the viewer's character can currently see, 3 every player, 4 none
(default 1). Names shown follow the server's name options (`ShowFirstAndLastName`, `DisplayUserName`, disguises). Source: class E read; oracle none (needs two clients; `source-only`).

**L3. Grid-square markers** (`getMarkersAPI():addGridSquareMarker(x, y, radius, r, g, b, a)`): a square of half-side `max(radius, minScreenRadius / s)` squares (minScreenRadius default 64
pixels) centred on (x, y), drawn as two textures (a filled disc and a ring, `media/textures/worldMap/circle_center.png` and `circle_only_highlight.png`) stretched over the
rotated square, tinted (r, g, b), alpha `a` times the game's global blink alpha when `blink` is on (default). Markers draw above the fog and symbols, below the player dots. Source: class E read;
oracle shots `us_*` (the marker's disc and ring have a diameter of about 126 pixels at zooms 15 and 16, the 64-pixel minimum radius).

### Symbols (annotations, place names)

**Y1.** Annotations are symbols laid out in the pane's pixel space (rules in `spec/ui/map-knowledge.md`, Annotations); this section is what is drawn. A symbol is drawn only if its
scaled width and height are both at least **10 pixels** (so a place name appears once zoomed in far enough), it is visible by its options (`PlaceNames` for the default ones, `Symbols`
for all, `RemoteSymbols` for other players' shared ones) and it is on the pane. Texture symbols are drawn as the texture's rectangle (width * scale by height * scale) rotated by the
symbol's rotation about its anchor, tinted by its colour, alpha = the symbol's alpha inside its zoom range `[minZoom, maxZoom]` and fading linearly to 0 over 0.5 zoom level outside it (0.25 while a user is editing annotations or in the map editor). Text symbols **ignore** `minZoom` and `maxZoom` (oracle: a text symbol limited to zoom 16 to 17 is drawn in full at zoom 15 while a texture symbol limited the same way is not); their alpha comes from the text layer's colour stops only. Text symbols are drawn
glyph by glyph with the layer's font, scaled by `lineHeight / fontHeight * symbolScale * (applyZoom ? s : 1)`, each line centred on the longest line, the colour taken from the layer's
colour stops at the displayed zoom with the symbol's own colour replacing the RGB when the symbol's alpha is above 0; lines split at newline, `<br>` and `<BR>`. Glyphs of the signed-distance-field fonts (`SdfBold`, `SdfBoldItalic`) go through the install's distance-field shader (class A, `vboRenderer_SDF`): coverage `smoothstep(0.5 - T, 0.5 + T, d)` of the sampled distance `d`, with
`T = 0.125 / g` where `g` is the glyph scale in pixels per font pixel (rotation included: the length of the rotated 10-unit vector divided by 10); a text whose colour is pure white (1, 1, 1) also gets an outline in black at the text's alpha, starting at distance 0.45
(`outline = 0.1`); other colours have none; street labels use an opaque black outline starting at 0.25; text in a bitmap font (Chinese, Japanese, Korean, Polish, Russian and Thai interface languages replace the SDF layers by the medium font) has no outline.
Symbols that collide
(their boxes overlap and `collide` is set) are replaced by a 6 by 6 pixel dot of their box centre; the first symbol of a collision keeps its place. Source: class E read; oracle `symbols`
screenshots (text size, alpha fade, collision).

**Y2. Default annotations.** The place names, forest names and water names of a map folder come from its `worldmap-annotations.lua` (shipped Lua) as text symbols with a layer id
(`text-town`, `text-place`, `text-forest`, `text-water-small`, `text-water-medium`, `text-water-nofade`, `text-building`) and zoom ranges; the stock text layers fade them in and out with
zoom (their colour stops, e.g. town names visible up to 13.5, building names from 13 to 17). Source: data (shipped Lua), oracle `inventory` (the full list), `symbols` screenshots.

### Streets

**N1. Street names.** With option `ShowStreetNames` (default on), the names of the streets in view are drawn along the street's polyline in the `text-street` layer's font (SDF bold, line
height 48, white with a black outline), at the displayed zoom: fully transparent at 13.0 and below, fully opaque from 13.5 (S1). The glyph scale is `lineHeightScale * clamp(s, 1.9805, 3.66) * 0.2`
where `lineHeightScale = 48 / fontHeight`: the text line is `9.6 * clamp(s, 1.9805, 3.66)` pixels high, 19.0 to 35.1 pixels, constant below the zoom where `s = 1.9805` (16.75 at H = 720) and above the one where `s = 3.66` (17.55 at H = 720). Streets are processed in the order of the combined street list (folders in priority order). A name
whose pixel length is longer than its street's pixel length is not drawn. A label is centred on the middle of the street (measured along the polyline in pixels); it is skipped when it is off the pane, or when its span along the street includes a crossing with another street at
which that other street has already put a label in this frame. After a label is placed the two halves of the street are tried the same way: the centre of each half's label must lie at least the text width plus 200 pixels from the label just placed (and a label that could not be
placed for the overlap reason retries its halves with the looser test of 200 pixels plus half the text width). Each glyph follows the polyline (turning at corners, with the font's kerning); the name is laid out forward unless more of its glyphs would be upside down than when laid out
backward (then it is laid out from the other end so the text reads upright; a glyph counts as upright when its baseline angle is from 270 to 90 degrees, with vertical glyphs counted separately). Street polylines are first cut where a higher-priority map folder has the 300-square block. Fog covers the names (R2). Source: class E read; oracle `streets` shots (st_, sti_; label
presence by zoom and position; tolerance 2 pixels).

**N2. Hovered street.** In the world map the Lua asks `pickStreet(mx, my)` when the pointer is over no UI child and not over a print-media icon: the street whose polyline passes within
`max(10, width/2 * s)` pixels (search window 20 pixels) of the pointer, and only where the squares under the pointer are known (when `HideUnvisited` is on). With `HighlightStreet` on the street
(and the connected streets that continue it) are filled with colour (33, 86, 162) (0.129, 0.336, 0.637) over their width; with `LargeStreetLabel` on a label is drawn above the pointer: the
street's name (SDF bold, scale 1) on a blue (50, 130, 246) plate with arrow-shaped ends, centred above the pointer position by 1.5 text heights. Source: class E read; oracle `streets` (hover screenshot).

**L4. Lua-side icons on the world map** (not engine drawing; recorded because they set the pane's feel): with the "P" toggle on, the world map draws, for every print-media item the player has read
(`character:getReadPrintMedia()`) and every stash map the player has read (`StashSystem.getAlreadyReadMap()`), an icon (`Item_Flier` for print media at each of up to five location rectangles of the media's definition, `Item_Map` for a stash map at the middle of its
bounds), square, `lerp(32, 64, (clamp(zoom, 12, 15) - 12) / 3)` pixels wide, centred on the projected point of the rectangle's centre; the pointer over one draws a white border, the rectangle's outline (white, 1 px) and, for print media, a blue (50, 130, 246) plate with the media's
name above it. A click on a print-media icon opens its reader window; a click on a stash-map icon opens that map as an overlay pane over its own rectangle (flat view, its own data and style). Options `AllPrintMedia` and `AllStashMaps` (debug) list all of them. Source: class E read, Lua; oracle none (needs read items; `source-only`).

### Brightness and debug

**D1. Brightness.** After the pane has drawn everything of R2 and its markers, dots and street label, the Lua panel's `prerender` (which the engine calls after the pane's own picture) draws a black rectangle over the whole pane with alpha `1 - lerp(0.2, 1.0, brightness)`: brightness 1 gives alpha 0 (the picture unchanged), brightness 0 alpha 0.8. The panel's other children (buttons, the legend, the markings panel, the
print-media and stash icons of L4) are drawn after, so they are not darkened (the icons are drawn before the overlay, in the same `prerender`, so they are). The option's slider shows `lerp(20, 100, value)` rounded up. Source: class E read, Lua; oracle `brightness` (pixel ratio).

**D2. Debug overlays.** Options listed in `spec/ui/map-view.md` M5/`map-api.md` (the pane's boolean options) that are not shown to players in a release build: `CellGrid` (256-square cell borders, 1 px, grey 0.25),
`CellGrid300`, `TileGrid` (pyramid tile borders, red), `VisibleCells`, `VisibleTiles`, `OtherZones`, `ForagingZones`, `ZombieIntensity`, `ZombieVoronoi`, `ZombieCutoff`, `BiomeOverlay`, `StoryZones`, `Animals`,
`AnimalTracks`, `WGRoads`, `WaterFlow`, `VirtualVehicles`, `DebugInfo`, `HitTest`, `BuildingsWithoutFeatures`, `Basements`, `Wireframe`. The world map's options panel lists all options in debug mode and for
admins on a server, so a player with admin rights can turn them on. Their pictures are tools, not game look: the engine has to accept the option names and drawing them is `unspecified`; the one
documented here is `CellGrid` (lines of width 1 and colour (64,64,64) at every cell border, over the style layers and under the fog? - over the fog, since it is drawn after it, R2 step 8). Source: class E read; oracle `cellgrid` screenshot.

**D3. Coordinates.** A player build shows no coordinates on the map. With the game in debug mode and option `DebugInfo` on, the pane draws a white 200-pixel-wide box at its top-left corner with six black text lines in the small font (line height = font height): `SQUARE = x,y` (the pointer's world square, truncated), `CELL = cx,cy` (those squares divided by 256), `CELL (300) = cx,cy` (divided by 300), `CENTER = x,y` (the view centre, truncated), `ZOOM = z` (the displayed zoom, as printed by the game's float formatting), `SCALE = s`. Source: class E read; oracle none (debug only; `source-only`).

## Quirks

- The legacy line drawing of the pane draws nothing (G3, Q184).
- `V1.uiToWorldY` passes the centre's y where the x belongs; the result is unaffected (the centre x is not used by the mapping).
- (Q187) A loot map pane's `setBoundsInCells` compares the maximum y against a wrong expression, so it always counts as "changed" and resets the view.

## Ranges and edge cases

- At zoom 12 with the stock style: no forest polygons (minimum zoom 13.5), forests from the pyramid layer, roads thickened by 12, buildings absent (alpha 0 until 13).
- A style with no layers draws only the background, fog, streets and symbols.
- Triangulation work is capped at 500 polygons per frame: a pane showing more new polygons than that fills in over several frames (not visible in a settled picture).

## Randomness

None.

## Lua-visible API

`spec/ui/map-api.md`.

## Harness

`tools/parity/map_render` (proposed): the engine pane against oracle screenshots at the zoom/place list of the checkers; the metric is the mean absolute colour difference per class region and the
count of pixels of the wrong class within the interior of the probe region; thresholds in the ledger rows.
