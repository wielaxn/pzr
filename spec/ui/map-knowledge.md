# World map and minimap: what the player knows (fog, visited grid, annotations, saved files)

Ledger ids: map.knowledge.grid.001, map.knowledge.update.001, map.knowledge.api.001, map.knowledge.query.001, map.knowledge.allknown.001,
map.knowledge.file.sp.001, map.knowledge.file.mp.001, map.knowledge.net.001, map.knowledge.entry.001, map.symbols.model.001,
map.symbols.file.001, map.symbols.item.001, map.symbols.layout.001, map.symbols.hit.001, map.symbols.net.001, map.symbols.hidden.001,
map.symbols.defs.001, map.settings.file.001, map.items.001
Tier: exact (formats, rules); free for timing
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The world map shows the player's own **knowledge**: a coarse grid of the world with two bits per 32-by-32-square unit, *visited* (the player
has been within 25 squares) and *known* (the player has learned of the place, by being there or by reading a map or print media). Units that are
neither are fogged (`spec/ui/map-render.md` F1 to F6). The grid is one per world in single player and one per user on a server, saved with the
world. On top of the map the player keeps **annotations** (text and symbols), private or shared on a server. Both are engine objects the Lua panels
edit through the Lua-visible API (`spec/ui/map-api.md`). This spec states the objects, the rules that change them, the saved files and what is sent
over the network. Provenance: `spec/PROVENANCE.md`, entry `spec/ui/map-knowledge.md`.

## Inputs

- The world's meta grid bounds in cells (min and max cell x, y; stock 78 by 63 cells; a map with more or fewer cells makes the grid of that size).
- The positions of the local players (and, on a server, of every connected player); time passing; the sandbox option `Map.MapAllKnown` (default false).
- Lua calls on `WorldMapVisited` and on the symbols API; the print-media and map-item Lua; client commands to the server (`map` module).

## Outputs

The fog on every map pane, `isKnown/isVisited` answers, the files below, and the packets of `spec/protocol` (the knowledge download at join; the `WorldMap`
packet of annotation sharing).

## Rules

### The grid

**K1. Layout.** Let `cw` and `ch` be the width and height of the world in cells. The grid has `8 * cw` units across and `8 * ch` down (a unit is 32 by 32
squares). Each unit has 2 bits: bit 0 (value 1) *visited*, bit 1 (value 2) *known*. Four units share a byte, the first unit of a group of four in the **low**
two bits (unit `i` of a row uses bits `2 * (i mod 4)` and `2 * (i mod 4) + 1` of byte `i / 4`). A row is `2 * cw` bytes; the array is `2 * cw * 8 * ch = 16 * cw * ch` bytes (the stock world's meta grid is 501 by 501 cells, `map-data.md` D4: 4,016,016 bytes; `WorldMapVisited.getVisitedLength()` returns it). Unit coordinates are relative to the world's minimum cell: square `(x, y)` is in unit
`((x - 256 * minCellX) div 32, (y - 256 * minCellY) div 32)`. Source: class E read; oracle `visited` and the golden server save s6 (`.local/golden/save/s6`: 4,016,016 bytes for a
501 by 501 cell world: 16 * 501 * 501 = 4,016,016; only bytes 0 and 240 present).

**K2. Setting a box.** `setKnownInSquares`, `setVisitedInSquares` OR the flag into the units that the box covers; the cell forms `setKnownInCells(minX, minY, maxX, maxY)` (box `[minX*256, (maxX+1)*256]`, the max cell included)
and `setVisitedInCells` (box `[minX*256, maxX*256]`, the max cell excluded; quirk Q186) do the same. The box is first made relative to the world's minimum cell and clamped to the world; a box whose min equals its max on either axis after
clamping does nothing. The unit range is `x div 32` to `xmax div 32` (and the same for y); **one more rule (quirk Q183)**: when the last unit index of a range (counted from the world's minimum cell) is a multiple of 32, that last unit is left out,
so a box whose last square lies in unit 32, 64, 96 ... of a row misses that unit (a box from 1000 to 1030 marks only unit 31, squares 992 to 1023, and leaves the unit of squares 1024 to 1055 unmarked; a box from 1000 to 1056 marks units 31 to 33). For other unit indices the last unit is kept, so a box ending on a multiple of 32 such as 1088 still marks the unit that starts there. Clearing (`clearKnownInSquares`, `clearVisitedInSquares`, and the two cell forms)
removes the flag from the same units with the same range rule, never touching the other flag. Source: class E read; oracle `visited` (probe rows after each call, including the boxes ending on squares 1024, 1030, 1056).

**K3. Reveal by walking.** Every frame (single player and every client) for each local player that is alive, the box `[x - 25, x + 25] by [y - 25, y + 25]`
(integer parts of the player's coordinates; a driver is the player's own position, not the vehicle's) is computed in units; **only when that unit range differs from the one
used the last time** are the flags *visited and known* (value 3) set on the box (K2). On a server, the server does the same for every connected player (up to four per connection) who is
alive and **not asleep**, into that user's own array; the client also does it for its own copy, asleep or not. So standing still reveals nothing new, and the unit range changes at
most once per 32 squares of walking. Source: class E read; oracle `walk` (the revealed units after moving 0, 40, 47 squares; edge cases at the 32 boundary).

**K4. Forgetting.** `forget()` clears known and visited on every cell and resets the per-player "last range" memory (so the next frame reveals again). On a server the Lua client
command `map forget` replaces the user's array by zeros (this is what the world map's "?" button sends after the player confirms). The world-map button also clears the user's annotations
(`clearUserAnnotations`). A user's server array is deleted when the user is removed from the whitelist, when an admin runs the user-delete action, and when a player dies on a server whose
option `DropOffWhiteListAfterDeath` is on and whose role cannot always join. Source: class E read, Lua; oracle `visited` (forget), the rest source only.

**K5. Queries.** `isVisited(x, y)` / `isKnown(x, y)` are true when **any** unit within one square of the point (the 3-by-3 squares around it, i.e. up to 4 units) has the flag; the four-argument forms test the
rectangle widened by one square on every side. A box that is empty after clamping is false. (This is the same margin the renderer uses to decide whether a cell has anything to draw.) Source: class E read; oracle `visited`.

**K6. Everything known.** With sandbox `Map.MapAllKnown` true, every unit is marked *known* when the grid is created (and again after the server's array has been downloaded and after loading
a file), and the fog texture starts all-known (so the whole map shows grey instead of fully hidden until visited). It never marks anything visited. Source: class E read; oracle none this build
(a second run with the sandbox option would show it; row `source-only`).

**K7. Entry points that mark units known** (all Lua): the map-item reader (`ISMap` initialisation marks the map's bounds known and, on a client, tells the server with `sendClientCommand(player, "map",
"setKnownInSquares", {x1, y1, x2, y2})`), the print-media window's "reveal on map" buttons (same two steps for each location rectangle), and the read-a-book action for print media when the client option
`autoRevealPrintMediaMapLocations` is on (client and server variants). The server command stores the rectangle in the sender's array. Source: Lua (class A) and class E read; oracle none (needs items).

### Files

**KF1. Single player: `map_visited.bin`** in the save's folder. Integers are big-endian (same buffer rule as the world files; `spec/save/primitives.md`). Header 28 bytes: int 251 (world
version), int 2 (file version), int minCellX, int minCellY, int maxCellX, int maxCellY (cells), int 8 (units per cell side); then the array of K1 in full. On load: world version below
234 means file version 1 and a 24-byte header (no file-version int); for a file of version 1, or one whose cell bounds or unit count differ from the current world's, the rest is read as rows of **one byte per unit** (row length `(maxX - minX + 1) * 8`, rows
`minY*8 .. maxY*8`), each byte being the unit's flag value, and each unit's flags are set over its 32 by 32 squares of the current world (a version 2 file with different bounds is read this way too, misreading its packed bytes: quirk Q185); otherwise the array is copied. A
missing file is an empty grid. The grid is saved with the world's chunk saves: the whole file when none exists, otherwise only the unit rows and columns changed since the last save (a rectangle of bytes) written into the file at their place; and on game exit and when the player quits to the menu. A client on a
server never writes this file. Source: class E read; oracle none for a single-player save (the harness runs dedicated servers; row `source-only` for KF1, `verified` for the array via KF2).

**KF2. Server: `map_visited_server/<name>.zip`** in the server's save folder, one zip per user name (the name sanitised as a file name), holding one entry named like the zip: int 251 (big-endian) then the
array of K1. The zip is written when the user disconnects and at each server save; an old unzipped file of the same name in that folder is moved into the zip on first load. A user without a file starts with
zeros. Source: class E read; oracle golden s6 (`simbot.zip`: entry `simbot`, 4,016,020 bytes = 4 + 4,016,016) and `.local/golden/maps/*/files/` of the map runs.

**KF3. Download at join.** The client asks for its array in the join's data request; the server answers with the array's length, then the length of its deflate (zlib) compression, then the compressed bytes (both
ints big-endian; zero lengths when the user has no data). The client inflates into its grid (stopping at the smaller length) and, with `Map.MapAllKnown`, marks everything known. Source: class E read;
`spec/protocol` (data request packet).

**KF4. `InGameMap.ini`** (settings, `spec/ui/map-view.md` M5): a text file in the save's folder: first line `Version=1`, then for each option, in this order: `WorldMap.CenterX`, `WorldMap.CenterY`, `WorldMap.HighlightStreet`, `WorldMap.Isometric`,
`WorldMap.LargeStreetLabel`, `WorldMap.PlaceNames`, `WorldMap.Players`, `WorldMap.ShowPrintMedia`, `WorldMap.ShowStreetNames`, `WorldMap.ShowSymbolsUI`, `WorldMap.Symbols`, `WorldMap.TerrainImage`, `WorldMap.Zoom`, `MiniMap.Zoom`, `MiniMap.Isometric`,
`MiniMap.ShowSymbols`, `MiniMap.StartVisible`, `MiniMap.TerrainImage`, a comment line `# <value>` (the option's text value, written as its tooltip) and the line `Name=value`, each option preceded by a blank line; values `true`/`false` or a decimal number with a fraction (`0.0`, `17.25`).
Read: lines starting with `#` and blank lines skipped; a line without `=` is reported and skipped; `Version` sets the file version; unknown names are ignored; a value that does not parse is ignored (the default stays). A numeric value outside the option's range is ignored when set
through `setDouble` (setting `WorldMap.Zoom` to 99 left 0.0). Source: class E read; oracle sim `map_knowledge` (the file the stock game wrote, `tests/oracle/map/probes/knowledge.lua`).

### Annotations (symbols)

**A1. The model.** A pane holds a list of symbols. A symbol is a *text* or a *texture* symbol with: world position (x, y); anchor (ax, ay) each clamped to 0..1 (default 0, 0 for symbols made by
`addTexture` and the add-text calls); scale (default 0.666); rotation in degrees wrapped into 0..360; colour r, g, b, a each clamped to 0..1; `collide` (default false); `matchPerspective` (default false: the
symbol stays upright and unskewed on screen; true: it lies on the ground and is drawn in the map's projection); `applyZoom` (default true: its size scales with the map zoom; false: constant on screen);
`minZoom` (default 0) and `maxZoom` (default 24); `userDefined` (default true; false for the default annotations, which the Lua adds and `clearDefaultAnnotations` removes); a visibility flag. A text symbol has the
text, `translated` (text is already translated, else it is a translation key looked up when drawn) and a layer id naming a text style layer (default `text-note`; an unknown layer id draws with the default
note layer: handwriting font, line height 40, black). A texture symbol has a symbol id naming a definition (A5); an unknown id is drawn at 18 by 18 with the error texture. Sizes: a texture symbol is
`width * scale * zoomFactor` by `height * scale * zoomFactor`, where the definition gives width and height (20 by 20 when the texture exists, else 18 by 18) and `zoomFactor` is the map scale `s` when
`applyZoom` and 1 otherwise; with the minimap's `MiniMapSymbols` option `min(s, 1)` replaces `scale * s` for symbols with `applyZoom` (so symbols never get bigger than their natural size). A text symbol's
size is its laid-out text size times `(lineHeight / fontHeight) * scale * zoomFactor`. A text symbol is not shown in the minimap's `MiniMapSymbols` mode. A player with the Illiterate trait sees every
character of every text symbol (default or not) replaced by `?` except spaces. Source: class E read; oracle `symbols` (readback of the fields, screenshot sizes).

**A2. Layout and collisions.** Symbols are laid out in pane pixels whenever the symbol list, the map scale, the tilt or the `MiniMapSymbols` option changes: the box of a symbol is at its projected position
minus `anchor * size`. In list order, a symbol with `collide` set whose box overlaps (strictly) the box of an earlier symbol that also has `collide` set is marked collided: it is drawn as a 6 by 6
pixel dot at the centre of its box, and a hit test reaches it only within that dot. Symbols are shown only if their size is at least 10 by 10 pixels. Source: class E read; oracle `symbols`.

**A3. Hit test** (`symbolsAPI:hitTest(uiX, uiY)`): among user-defined symbols (and all symbols in the map editor) that are visible, the first whose rotated rectangle contains the point wins; if none does, the collided
symbol whose dot centre is nearest within 10 pixels. Returns the index or -1. Source: class E read; oracle `symbols`.

**A4. The player's own annotations: `map_symbols.bin`** in the save's folder (the world map's private annotations). Magic `WMSY` (4 bytes), int 251, then the symbol block; written with the chunk saves and at exit; read at
world load; a missing file is an empty list. A wrong magic is an error and the list stays empty. **Symbol block** (big-endian): short 2 (block version; 1 is read too, without rotation, flags and layer ids); a
font table: byte N, then N strings (the layer ids used by the text symbols, each i16 length + UTF-8; version 2 only); int count; then per symbol that is user-defined **and private** (shared symbols are not
saved here): byte kind (0 text, 1 texture), floats x, y, anchorX, anchorY, scale, rotation (rotation present from version 2), four bytes r, g, b, a (each `trunc(value * 255)`), byte collide, byte flags
(1 matchPerspective, 2 applyZoom, 4 has minZoom, 8 has maxZoom; present from version 2; without it applyZoom stays true and matchPerspective false), then float minZoom if flag 4, float maxZoom if flag 8
(min and max are clamped to 0..24 when read), then for a text symbol: string text, byte translated, byte index into the font table (version 2); for a texture symbol: string symbol id. The
default annotations (not user-defined) are never saved. Source: class E read; oracle `symbols` (file written by the stock game).

**A5. Symbol definitions.** The list of selectable texture symbols is built by the shipped Lua file `shared/Definitions/MapSymbolDefinitions.lua` through
`MapSymbolDefinitions.getInstance():addTexture(id, path [, tab])` (91 stock calls, three tabs `Locations`, `Loot`, `Symbols`); the engine stores id, texture path, tab, and width and height (20 by 20 if the texture
loads, else 18 by 18; the five-argument form sets them explicitly). Lookups by id and by index. Source: class E read, data (Lua, class A); oracle `inventory` (count).

**A6. Map items.** The paper map items (`Base.Map` and the loot maps) are items with an optional map id (`getMapID()`) and their own symbol list: the item's save adds, after the ordinary item fields, the map id string
and one symbol block (A4's block) of its user-defined private symbols. The world map is the singleton item with id `WorldMap` (its list is the file of A4). A stash map's annotations are applied by the stash
system when the item is read. Source: class E read; oracle none (no item in the scene; row `source-only`).

**A7. Sharing on a server.** A user-defined symbol on a server can be shared: it then has a network record: an int id (assigned by the server, from 1), the author's user name (string), a flag byte (1 visible to everyone, 2
to the author's faction, 4 to the author's safehouse, 8 an explicit player list follows), the list (byte count then strings). The server keeps every shared symbol in the file `servermap_symbols.bin` of its save: magic `WMSY`, int 251,
int 2, then font table, int count, and per symbol: the network record, the kind byte and the symbol (A4's fields); on start-up it is read back and ids are reassigned from 1 in file order. All world-map
packets share one packet type with a leading byte: 1 add marker and 2 remove marker (ignored), 3 add symbol (font table, network record, kind, symbol), 4 remove symbol (id), 5 modify symbol (font table, id, symbol fields), 6 set private (id), 7 modify
sharing (id, network record). The server accepts a change only from the symbol's author (same user name) and broadcasts the accepted change to every connection; the client sends a full copy at join (request data). A shared
symbol is shown to a player when the option `RemoteSymbols` is on, the author is not in the player's hidden-authors set, and (everyone, or same faction, or same safehouse, or named); the author always sees their own. Source: class E read;
`spec/protocol` for the packet number; oracle golden s6 (`servermap_symbols.bin`, 17 bytes: magic, 251, 2, 0 fonts, 0 symbols); the rest source only.

**A8. Hidden authors.** A player may hide all the shared symbols of an author: the choice is kept per viewer in the server's save as `hidden_authors.ini`, text, UTF-8, pairs of lines: viewer's user name, then the comma-separated names of the
hidden authors; an empty file means none. Source: class E read; oracle golden s6 (empty file).

**E1. The editing panel (stock Lua, `ISWorldMapSymbols`).** The panel edits the player's private annotations through the symbols API; it is shown with the "S" key or button. Tools: add symbol (a texture symbol of the selected definition at the clicked place, in the
selected colour), add note (a text symbol: layer `text-note`, colour chosen or the layer's colour, text typed), edit (text, colour), move, rotate (drag; rotation in degrees), remove, and on a server share (`ISWorldMapSymbolTool_Sharing`: everyone, faction, safehouse, named players; private again).
Gating by the player's inventory: writing (any tool that adds or changes) needs one of the writing items in the inventory (any bag), each fixing a colour: `Pen` (0.129, 0.129, 0.129), `Pencil` (0.2, 0.2, 0.2), `RedPen` (0.65, 0.054, 0.054), `BluePen` (0.156, 0.188, 0.49), `GreenPen`
(0.06, 0.39, 0.17), with black (0, 0, 0) if none of them is selected; edit, move and rotate also need an eraser (`Base.Eraser` or an item tagged as an eraser); removing needs the eraser only; a character with the Illiterate trait cannot add or edit notes. The tools'
mouse and key rules (a click without drag places, `Esc` cancels) are the UI specs' business. While a tool is active the pane's `setUserEditing(true)` makes non-user symbols draw at alpha 0.25 when outside their zoom range and the user's at 0.25 (`map-render.md` Y1).
Source: class E read (Lua, class A); oracle none (needs items).

**A9. Stash-map annotations.** When a stash map is shown, the stash system adds its annotations to the pane's symbol list (`Stash:applyAnnotations`): each annotation of the stash definition (Lua table fields `symbol`, `text`, `x`, `y`, `r`, `g`, `b`,
optional `anchorX`, `anchorY`, `rotation`) becomes a symbol of scale 0.666, alpha 1, anchor (0.5, 0.5) unless given: a `symbol` field makes a texture symbol with that symbol id, colour (r, g, b); a `text` field makes a text symbol in the layer id `note`
(not `text-note`; the layer lookup falls back to the default note layer, which has the same look), colour (r, g, b), translated if the string is not a translation key and untranslated (a key) otherwise. Quirk Q188 (the layer id `note`). Source: class E read; oracle none (needs a stash item; `source-only`).

## Ranges and edge cases

- A grid for a world with `cw * ch` cells is allocated at first use; a zero-sized or inverted world (main-menu test) gives a 1-cell grid that is never drawn.
- A box wholly outside the world is clamped to its edge and, having zero width or height, changes nothing.
- The client's grid in a multiplayer game is empty until the download of KF3 arrives; panes opened before it show everything fogged.
- Two local players (split screen) each update their own box; the grid is shared.
- A player dying clears nothing (the grid belongs to the world/user); a new character in the same save inherits it; deleting the save deletes it.

## Randomness

None.

## Lua-visible API

`spec/ui/map-api.md`.

## Harness

`tools/parity/map_knowledge` (proposed): the checks of `tests/oracle/map/check_visited.py` and `check_files.py` (probe rows after each call; the byte layout of the server's zip and of the symbol file written by the stock game) against the engine.
