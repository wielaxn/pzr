# World map and minimap: completeness argument and ledger of what was examined

Ledger ids: all `map.*` rows of `spec/ledger/map.tsv`
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

This file is the audit trail of the map research (session 2026-11-08): which sources were searched for which row, what was observed with the oracle,
what was not covered and why. The specifications are `map-view.md`, `map-render.md`, `map-knowledge.md`, `map-data.md`, `map-api.md`; the
class E reads are listed by file in the gitignored `.local/class-e-reads/map-2026-11-08.txt` (the name check forbids the original's file names here).

## What was searched, by area

| Area | Searches over the source (class E) | Searches over the shipped Lua and data (class A) | Oracle (class B) |
|---|---|---|---|
| Pane, view, zoom, pan (map-view) | the whole map package of the decompiled tree (about 18,000 lines in 90 files) read for the element, the renderer's view code, the projection helper, the settings; `grep` for the zoom, transition and centring callers | all 51 Lua files that call the map (a search for the names of the map element, its API accessors, the minimap and world-map panels, the knowledge grid, the symbol classes, the map item and the map utilities); the minimap, world map, loot-map and spawn-select Lua read in full for what they call | experiments `proj`, `basezoom`, `clamp`, `zoomanim`, `transition`, `inventory`, `settings` |
| Drawing (map-render) | the renderer file read in full (3,421 lines); the style layer classes; the symbol, street and marker classes | style Lua (`ISMapDefinitions.lua`, 1,544 lines); shaders `worldMapVisited`, `worldMapGrid`, `vboRenderer_SDF`; the map textures folder | screenshot batteries `colors` (c0, c1), `roads` (rd), `paper` (pp), `edges` (ed, edi), `text` (tn, st, sti, hv), `panes` (us, usi, sm, big), `fog`, `minimap`, brightness (br) |
| Knowledge (map-knowledge) | the grid class and its server twin read in full; `grep` for every caller (`WorldMapVisited`, `WorldMapVisitedServer`, `setKnownInSquares`, save hooks in the game loop, the server loop, chunk save worker, death and whitelist code) | `grep` for `setKnownInSquares`, `revealKnownArea`, the `map` client commands, print-media and book reading Lua | experiments `visited`, `walk`, the server zip of the run (`files/`), golden server save s6 |
| Annotations | the symbol classes (base, text, texture, layout, collisions, save data), the network info, the server-side symbol store | `MapSymbolDefinitions.lua` (91 definitions), the editing panel `ISWorldMapSymbols.lua`, `worldmap-annotations.lua` (64 calls) | experiments `symbols`, `inventory` (default annotations read back), `panes` with `usersyms`, golden s6 server symbol file |
| Data (map-data) | the data, cell, feature, binary and XML readers; the image pyramid class; the street classes | `worldmap*.xml(.bin)` surveyed (`tests/oracle/map/mapdata.py`: 18,189 + 123,404 features, all property sets), `streets.xml` (1,098), annotations, pyramid zips (tile content), `map.info` | `inventory` (files, bounds, layers, options, annotations, street count) |
| Lua API (map-api) | the exposed-class registration list | `.local/lua-api/surface.txt` (40 map classes, 1,192 method names), the static call census (`spec/ui/map-lua-census.tsv`) | experiment `trace` (runtime call counts per phase of the stock screens) |

## Searches and what they found, by row group

- `map.projection.*`, `map.zoom.*`, `map.pan.*`, `map.transition.*`, `map.basezoom.*`: all arithmetic is in the renderer's view code and the 30-line projection helper; no other file computes a world-to-pane position (checked by searching the tree for callers of the view matrices: only the pane element, the symbol layout and the street layout use them, all through the pane API).
- `map.render.*`: `grep` of every draw call in the map package; the debug-only overlays were listed from the option table, not drawn; the 3D player model at zoom 20 is the only code path that renders outside the 2D batch.
- `map.knowledge.*`: eleven call sites of the grid class outside its package (game window save-all, the in-game frame, chunk saving, the server loop, server unload and save, user deletion in the whitelist command, in the death code and in a Lua global, the join data request, the atom map element); each is cited in the rules.
- `map.symbols.*`: the network class and the world-map packet handler (sub-commands 1 to 7) read in full; the Lua panel is cited only for its gating (pens, eraser, illiterate).
- `map.data.*`: the single map folder with data is `Muldraugh, KY`; the other stock folders were listed and hold no map files.
- `map.api.*`: every Lua file was searched for receiver names of the map objects (the census regular expression is in `tests/oracle/map/census.py`); names counted only where the receiver is a map object.

## Not covered, and why

- The map editor (`showWorldMapEditor`, `WorldMapEditorState`, `ISUI/Maps/Editor/*`, 3,200 lines of Lua): a developer tool opened only in debug mode; its calls are in the census but its behaviour is unspecified.
- The administrator zone editors that embed a pane (`ISMultiplayerZoneEditor` and modes): they use only the pane API (view, projection, markers); their own drawing is Lua UI (UI specs).
- The debug-only pane overlays (zones, zombie density, biomes, water flow, animals, virtual vehicles, hit test, buildings without features, basements, wireframe, tile and cell grids except `CellGrid`): option names accepted (`map-api.md` API3), pictures unspecified.
- The old overhead debug map (`drawOverheadMap` and the `translatePoint...` globals, the "stream map" window): debug tool.
- Items: paper maps as inventory objects (their definitions, stash chances and the stash system that creates annotated maps) belong to the item and loot specs; the map specs state only what the item carries (map id and symbols) and what reading it does to the map.
- Rows marked `source-only` in the ledger (second map folder, remote players, shared symbols, MapAllKnown, the single-player knowledge file, item and stash annotations, joypad scrolling, the 3D player model): each names the harness extension that would observe it (`spec/QUESTIONS.md`, `docs/plans/agent-queue.md`).
- Text pixel parity: the label and annotation text is verified for presence, extent and fade, not glyph pixels (the SDF font renderer belongs to the UI plugin).
- Timing of asynchronous loading (pyramid tiles, polygon triangulation, vector file loading): not observable as a rule; recorded as behaviour (fallback to coarser tiles, a cap of 500 triangulations per frame).

## Oracle runs (local goldens, not committed)

| Run | What | Checker |
|---|---|---|
| `.local/golden/maps/mapData` (valid) | client: `inventory`, `basezoom`, `clamp`, `proj`, `visited`, `walk`, `zoomanim`, `transition`, `symbols`, `settings`, `trace`; files saved by the game (`files/`) | `check_view.py`, `check_visited.py`, `check_data.py`, `check_files.py` |
| `.local/golden/maps/discarded/mapShots` (kept: the run was discarded only for 196 Lua errors the mod's own option read-out caused in its logs; every shot and row is intact) | colour probes (c0, c1: 15 classes, 5 to 7 zooms), roads (rd), fog (fogp, fogf), panes and sizes (sm, big, hv), minimap (mini), brightness (br) | `check_render.py colors`, `roads`, `check_fog.py`, `check_minimap.py` |
| `.local/golden/maps/mapRedo` (valid) | paper (pp), place names (tn), street names (st, sti), user annotations (us, usi) on a freshly reset stock panel | `check_text.py` (extents), by eye, `check_render.py paper` |
| `.local/golden/maps/mapEdge` (valid) | border and shadow at the world's corners (ed, edi) | measured by hand in the spec |
| `.local/golden/sim/map_knowledge`, `map_knowledge2`, `map_knowledge_allknown`, `map_view_server` (valid) | server-side probes without a client: grid rounding and the quirk, save file, settings, symbol definitions, view calls | `check_visited.py`, `check_kf1.py`, `check_view.py` |

Lessons recorded for the next run: the stock world-map panel is reused by every experiment, so an experiment must reset the style and every option it changes (the first colour run's edge, paper and text batteries had inherited leftovers and were redone); the multiplayer chat window covers a 500 by 200 pixel rectangle of the stock window at its left (pixels there are skipped by the checkers); the stock world's bounds are the meta grid, not the map data's corner.
