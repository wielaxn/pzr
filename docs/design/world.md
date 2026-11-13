# The world: `pz-world`, the `WorldView` trait and how a world is built for a seed

Status: design, written 2026-11-04 by a designer session (Track C, docs only; inputs: the repository docs and specs named in the
text, the crates as they stand, the spike numbers; no decompiled source and no shipped Lua read; no `crates/` file edited).
Nothing in this page is built yet except where it says "today". Owner decisions this page implements (2026-11-04):

1. `pz-world` builds the world for a seed from `pz-data`, `pz-data-maps`, `pz-data-tiles` and `pz-save`: map files, basement placement and access stamps,
   erosion, later saves.
2. Render and sim read the world through a `WorldView` trait.
3. `pz-render-shared` stops loading map files itself (roadmap step 4.4).
4. One shared vision crate in the sim layer reads the world through the same view (a vision spec writer works on its spec now).
5. First proof: the basement stairs row of house_a (`world_missing_back_wall_row_r_cut_a_1_10696_9378.png`, squares y 9378,
   x 10694 to 10698) appears for the golden seed `pzr` and does not appear for other seeds.

Related: [architecture](architecture.md) (crate graph, "Simulation storage"), [time and determinism](time-and-determinism.md),
[entity-store spike](../plans/spikes/entity-store.md) ("Packed-store edit rate"), `spec/data/map-files.md`,
`spec/data/map-extras.md` (B1 to B10), `spec/data/erosion.md`, `spec/save/`, `spec/render/vision.md`, `spec/render/cutaway.md`.

## Implementation status (updated 2026-11-04, implementer session)

| Step | State | Where |
|---|---|---|
| W0 world gate | DONE | `tools/parity/render_scene/world_gate.py` (`capture`, `compare`, `twice`, `--self-test`); baseline `.local/engine/world_gate/baseline-a` and `baseline-b` (174 shots, identical) |
| W1 vocabulary | DONE | `WorldSeed` in `pz-core` (`seed.rs`); `pz-world`: `view/` (ids, positions, `WorldView`, `WorldLoad`, refs), `tiles/` (`TileCatalog`, `SpriteFacts`), `terrain/` (`SquareFlags`, simple chunk storage), `fake.rs` (`FlatWorld`, feature `testing`); `pz-save` without `pz-sim`; allowed rows edited |
| W2 build | DONE | `pz-world`: `build/` (`WorldBuilder`, `WorldRecipe`, `ChunkSource`), `map.rs` (`WorldMap`), `erosion.rs`, `terrain/exterior.rs`, `rooms/`; differential test `world/tests/world_parity.rs`; probe `world/examples/world_probe/` |
| W6 world part | DONE 2026-11-04 (implementer; the frame checks of W6, `seed.stairs_row` and `render_scene_seed_b`, wait for W3 to W5 and the harness author) | `pz-world`: `build/basements.rs` (`BasementSource`, `BasementPlan`, `PlacedBasements`), `build/builder.rs`, `build/create.rs`; `pz-data-maps` `StampTiles` owns its stamp; tests `world/tests/{basements,basements_dump}.rs` |
| W3 render reads the view, W4 loading leaves render, W4b fixed chunk order, W5 seed plumbing | DONE 2026-11-05 (implementer; one change for W3 and W4, see deviation 13) | `pz-render-shared`: `world/render_world.rs` (`RenderWorld`, `RenderTables`), `world/contents.rs`, `world/open.rs` (`open_world`), `frame/load_area.rs` (`areas_to_load`); harness `render-vanilla/examples/offscreen`; `tools/parity/render_scene/{compare.py,scenario.toml,world_gate.py}`. Gate: W3 and W4 with placement switched off byte-equal to the capture before (174 of 174), W4b differences only `d_plants` picture numbers (131 squares in the April and October shots), the world with placement differs only at the stairs rows, the house_a building rectangle and shadows of the new walls (below) |
| W9 cleanup, first half | DONE 2026-11-05 | `WorldSource` and render's copies of erosion and exterior code deleted; `pz-render-shared` has no `pz_data_maps` import (then `pz_data::maps`) and no `pz-erosion` dependency (`tree_picture_prefixes()` in `pz-world`); its could-see and can-see come from `pz-vision` (`world/player_sight.rs`); allowed row and architecture row edited. Left of W9: the render-local cone of `world/vision.rs` (lamps and square light) until the vision frame feeds them |
| W7 chunk arena | DONE 2026-11-05 (implementer; deviation 14, measurements in section 8) | `pz-world`: `terrain/{chunk,slab,arena,element,edit,flags,objects}.rs`, model check `terrain/model_tests.rs`, `view/refs.rs` reads slabs; `pz-render-shared`: `world/cutaway_facts.rs` reads `SquareFlags`. Gate: `world_gate.py compare pre-w7 w7` 176 shots, 0 differ (squares files and cut flags included); content hash of the 205 gate chunks and the 1,553 placement chunks equal before and after |
| W8 rules move | DONE 2026-11-05 (implementer; deviation 15) | `pz-world`: `objects/` (was `pz-data` `maps/objects/`), `basements/{placement,merge,buildings,stamping}.rs` (was `maps/basements/{placement,merge,world,chunk}.rs`); probe `examples/world_map_probe` (`maps`, `map-basements`, `map-extras-basements`). `pz-data-maps` (then `pz-data`) keeps the readers and the `testing` feature (`pz_data_maps::testing`, invented map files). Gate: `world_gate.py compare pre-w8 w8` 176 shots, 0 differ; the three map harnesses' engine dumps byte-equal |
| W10 world edits | DONE 2026-11-05 (implementer; deviation 16 and the W10 measurements in section 8) | `pz-world`: `edit/{editor,commands,changes,entity,editable,error}.rs`, chunk side `terrain/{edit,promotion}.rs`, model check and determinism tests in `edit/tests.rs`; `pz-sim`: `PhaseContext::{world_view, world_commands}`, `World::terrain`, determinism test `sim/tests/world_edits.rs`. Gate: `world_gate.py compare pre-w10 post-w10` 342 shots, 0 differ; content hashes of the 205 and 1,553 chunk samples equal before and after |
| W11 saves read-only | DONE 2026-11-05 (implementer; deviation 17 and the W11 measurements in section 8) | `pz-world`: `build/overlay.rs` (`SaveOverlay`, `chunk_from_file`), `WorldRecipe::save`, `ChunkSource::chunk`, `WorldMap::save`; `TileCatalog` facts cache (`tiles/catalog.rs`); tests `world/tests/saved_chunks.rs`. Gate: 1,344 golden chunk files (95,344 squares) load and read back equal, the loaded content hash equals the hash of the decoded files, the 61 saved placement files give the codec's placements, `world_gate.py compare pre-w11 post-w11` 342 shots, 0 differ; content hashes of the 205 and 1,553 chunk samples equal before and after |

Deviations from the text of this page, each decided while implementing (the owner's brief or a constraint of the graph), all small:

1. **The seed number** is the hash of the seed text that the original's generator starts from (`pz_core::seed::text_hash`, moved from `pz-data`), not the first 8 bytes of a SHA-256 as section 3.8 first said. One derivation serves placement and `WorldRng::for_stream`; it has 32 bits of entropy, which is enough for a stream key.
2. **Erosion and exterior code are copied into `pz-world`, not moved**, because render files were not editable during W2. `pz-render-shared` still has its own copies of `erosion.rs` and `exterior.rs`; step W3 deletes them and re-exports the `pz-world` types. Until then there are two copies of about 230 lines.
3. **The differential test lives in `pz-world`** (`tests/world_parity.rs`) and does not link the render crates: `pz-world` may not depend on `pz-render-shared` (that would be a cycle in the allowed table). It reads the object lists, room ids and building rectangles that `WorldSource::square_at` wrote into the gate's `*.squares.json` files (88,886 squares, 135,636 objects of the baseline capture, 0 differences). The tile overlay sprite that render puts in front of an object's attached sprites (overlays.md V3 to V6) is allowed and counted (1,919). The plant pictures of the April and October worlds are not compared (quirk Q065: they follow the order chunks are made in).
4. **`ChunkRef::erosion()`, `ChunkRef::is_dirty()`, `SquareRef::floor()`, `ObjectRef::entity()` and `inert()`** are not there yet: erosion state of a chunk and dirtiness belong to W10/W11, entities to the entity store, and `floor()` needs the tile catalog (a reader calls `tiles().facts(sprite)`; the square's `SOLID_FLOOR` flag answers the common question). `STAIRS` and `SLOPED_SURFACE` flag bits wait for the vision spec writer.
5. **`listed_buildings()` yields `BuildingId`s** and `rooms_of_building(id)` was added, so a reader can get from a building to its rooms without the meta grid's slot numbers.
6. **The first storage is an ordered map** per chunk (`BTreeMap` keyed level, row, column; a `Vec` of objects per square; a boxed slice of attached sprites per object), the chunk table a `BTreeMap` keyed (chunk y, chunk x) so every walk has the one fixed order. Step W7 replaced it behind the same calls (deviation 14).
7. **The software adapter is not available on this machine** (only a 32-bit lavapipe is installed), so the gate falls back to the automatic adapter (the NVIDIA GPU) and records its name; two captures on it were identical for all 174 shots. `compare` reports captures from different adapters as different.
8. **`pz-vision` is not in the allowed table yet.** The three rows that may use it (`pz-zombies`, `pz-sim`, `pz-lua-api`) name it, but `cargo xtask check-deps` fails on a table row with no crate in the workspace, so the `pz-vision` row (core, world, probe-kit dev) is added by the task that creates the crate.
9. **`release_unreferenced`** drops chunks outside the kept areas, in ascending (y, x) order, only down to `max_loaded_chunks` (recipe field, default none); nothing is dirty yet. A dropped chunk is made again from scratch when asked for: erosion's plant picture cycle (Q065) then sees a new order, so nothing in the pipeline calls it yet.

10. **W6 (placement and stamps), 2026-11-04.** (a) The recipe has a field `basements: BasementSource` with `FromSeed` (the default: drawn from the seed text, B6), `SavedFile(path)` (a save's `map_basements.bin`, nothing drawn, B9) and `Off` (no basement and no access stamp, the world before placement; the tests of map-file facts and the W2 differential test against the seedless gate use it). (b) `BasementPlan` (definitions, locations, stamps, the cells of the chosen map folder) is built once and gives `place(seed_text)`; the builder uses it, and a test can try seeds without reading anything again. `PlacedBasements` (placements, `PlacedBuildings`, the stamps ready for chunk writing) is held by `ChunkSource`; `WorldMap::basements()` shows it. (c) Only the first map folder that has a `basements.lua` is placed; any other such folder is reported in `problems()` (several map ids go in a hash-map order, B6b, source only). (d) Stamps are written before erosion's visit (question 10 stays open); `CreatedChunk.problems` of stamping (a tile name the table lacks) reach `problems()`. (e) `pz_data_maps::basements::StampTiles` now owns or borrows its stamp (`StampTiles::owned`), because the world keeps the stamps for as long as it makes chunks. (f) `WorldMap::outside_areas_of_building` was added (the view's `rooms_of_building` leaves outside areas out); the trait is unchanged.
11. **The stairs row is in every seed.** The design (sections 1, 6 and the W6 test) and the owner brief assumed that another seed need not have the basement of house_a. It does have it: the one Basement zone at house_a offers a single stamp (`lot_basement_house_40`, origin (10691, 9378), level -1, with the access stamp `ba_exterior_west_northside_02` at (10694, 9378), 5 by 1), so the draw has nothing to choose. Evidence: all 55 saved worlds of the original (55 different seed texts, `.local/golden/basement_saves`) hold that placement (checked by python and by the test `every_saved_world_of_the_original_equals_the_draw_from_its_seed_text`); 300 seed texts `s0` to `s299` all place both stamps. About half of the placements are the same in every world: 375 of the 785 placements of seed `pzr` are in all 55 saved worlds (7,966 distinct placements over the 55 worlds). So "the stairs appear for `pzr` and not for another seed" cannot be tested at house_a, and the W6 frame test 3 (`r_cut_a_1` with a seed that places nothing there) and the negative golden (test 4) need a different scene: one next to a location with several choices, where two seeds place different stamps (the plan can list them: the first placement of `pzr` that seed `other` does not place is used by the world test, and the squares around it differ between the two seeds). What the world tests assert instead: the row equals the oracle's squares for `pzr`, differs from the world without placement, and the seeds `pzr` and `other` differ elsewhere, always only inside stamp boxes.
12. **House_a's building changes shape.** With the access stamp joined (B7), the building of the living room square (10692, 9383, 0) has the rectangle x 10692, y 9378, 8 wide, 9 high, not the (10692, 9379, 8, 8) that the render world gave: the stock client's cut-away listing (`cut-g5a`, `r_cut_a_1`) has (10692, 9378, 8, 9) too. The gate's `*.squares.json` files of `cuts` rows therefore differ from the pre-W6 captures for every square of that house when render reads `pz-world` with placement (W3 to W5); the differential test in `world_parity.rs` builds with `BasementSource::Off` because the gate was captured before placement.

13. **W3 to W5 and W9 (first half), 2026-11-05.** (a) W3 and W4 are one change: `RenderWorld` is not a type that owns a `WorldMap` but a set of borrows made for one picture (`&dyn WorldView`, the client-file tables `RenderTables`, the doors drawn open), because step W4 (builders take `&dyn WorldView`, nobody loads inside render) fixes that end state and an owning intermediate would have been thrown away. The owner of the world (offscreen harness, window client) loads with `WorldLoad::ensure_area`; `frame::areas_to_load(shot, camera)` and `ViewDescription::areas_needed()` say what a picture reads. W4 first reproduced the old order in which the three builders asked for chunks (gate 174 of 174 equal with placement off), W4b then made it ascending (chunk y, chunk x): the only differences are the plant picture numbers `d_plants_1_N` of the April and October scenes (131 squares in 4 shots), erosion survey squares that differ only in a plant picture 42, 30, 36 and 30 (limit 45). (b) The render harness and the window client reach the world through `pz_render_shared::world` (`open_world`, `open_recipe`, re-exports of `WorldMap`, `WorldView`, `WorldLoad`, `WorldRecipe`, `BasementSource`, `WorldSeed`, `SquareArea`, the erosion setup types), so `pz-render-vanilla` and `pz-client` need no `pz-world` row. `pz-world` re-exports `WorldSeed` for that. (c) The differential test `world/tests/world_parity.rs` stays: it compares the world with the object lists the render recorded before W3 (baseline `baseline-a`, placement off); it is no longer a test of a thing with itself, because render no longer has a loader of its own. (d) `lit_lamp_overlay` and `TreeSprites` read the world's catalog (`TileCatalog`, `tree_picture_prefixes()`): render has no `pz_data_maps` import and no `pz-erosion` dependency. (e) W6 on screen: with placement the gate differs from the capture before only in squares of the two access stamps the scenes reach (the hall of house_a at x 10693 to 10698, y 9378, and the one of house_b2 at x 10693 and 10694, y 9351: 18 squares and 12 lift rows), in the building rectangle of house_a (y 9379, height 8 became y 9378, height 9: 3,346 rows of the squares files, counted over all shots), in the room and building of the new row (111 rows) and in the could-see flag of squares behind the new walls (273 rows with nothing else changed, x 10685 to 10718, y 9368 to 9389); the cut flags change only on y 9378, x 10694 to 10698. The check `cutaway outside` goes from 514 of 540 flags the stock has to 539 of 540 (the 25 flags of the row came back; one is still missing, as in the vision crate's own measurement) and the pictures agree better with the stock (changed share of `r_sprites` 6.21 to 4.63 percent at most, `r_light_E` SSIM 0.663 to 0.674).

14. **W7, the chunk arena (2026-11-05, implementer).** (a) `Chunk` holds one `LevelSlab` per level (`exists` mask, flag word, room slot and list range per square, 904 bytes, index `y * 8 + x`), one `ObjectArena` of 12-byte `Element`s, one attached-sprite table and a room table; `ChunkRef`, `SquareRef`, `ObjectRef` read them with the same calls as before (`SquaresOnLevel` walks the set bits of `exists`, so a level still comes row by row). The ordered map, `SquareData` and the boxed attached slice per object are gone; `ObjectData` stays as the owned form for building a chunk and for tests. (b) A chunk is bulk loaded with every list sized exactly; the room sizes (4, 6, 9, 14, ... about 1.5 times each) are used only when a list grows, and a room that is left goes to an intrusive free list of its size class. The design text said "rooms starting at 4, trimmed after the bulk load"; with 1.42 objects per square a room of four is 48 bytes for 17 bytes of objects, so the exact bulk layout was chosen. The list range is start `u32`, length `u16`, capacity `u16` (8 bytes, as designed), the capacity replacing the design's room-class byte so an exact list needs no class. (c) The element is sprite `u32`, flags `u16` (special, from erosion, has attached, object kind in 5 bits), 6 state bytes; with attached sprites the state bytes hold start `u32` and length `u16` of the run in the chunk's attached table. Two flag bits (entity id, default state) are kept free for W10. Nothing is promoted to an entity yet because no inert state exists; the rule "an object that needs attached sprites and inert state becomes an entity" is W10's. (d) The room slot is a `u16` place in a per-chunk room table (0 = none), filled at chunk creation from the meta grid after placement; a test compares every square's room with `room_at`. (e) The building reverse index (room id to building, first building that lists it) has been `RoomIndex` since W3; render's linear scans over buildings were already gone; nothing is added for W7. (f) `SquareFlags` were already worked out once at chunk creation; W7 moves them into the slab and `Chunk::insert_square` and the chunk's edit calls (`insert_object`, `remove_object`, `set_object_sprite`) work them out again, so there is one place that does it. Render's `cutaway_facts` no longer lists sprites: the cut-away wall terms, the object count and the room come from the flag word, the count and the slab's room. The combining rules are recorded in `terrain/flags.rs`: the edge-block bits are per object (the question `render.vision.los.walls.001` stays open and the world keeps its rule), the wall-like terms per square. (g) The chunk table stays a `BTreeMap` (ascending chunk y, x is the contract of `loaded_chunks`): lookups through `&dyn WorldView` cost 10 to 16 ns per square (section 8), so no flat array. (h) Chunk edits raise `ChunkRef::revision()`; building a chunk does not. The column's sky-open bit on an edit of a floor at level 1 or above, the dirty bit, the change log and the world revision are W10's. (i) `ChunkRef::table_bytes()` reports a chunk's table bytes for memory figures.
15. **W8, the rules move (2026-11-05, implementer).** (a) Moved from `pz-data` to `pz-world` without a change of behaviour: `maps/objects/` is `pz_world::objects` (`TileSprites`, `create_chunk`, `ObjectKind`, the object rules O1 to O17); the basement rules are `pz_world::basements` with `placement` (B6, `Catalog`, `place_world`), `merge` (the building of one placement), `buildings` (B7, was `world.rs`, `place_buildings`) and `stamping` (B8, was `chunk.rs`, `StampTiles`, `stamp_chunk`). `pz_world::build::basements` stays the glue that runs them for a seed. (b) `pz-data-maps` (then `pz-data`) keeps the readers: stamp files, `basements.lua`, locations, the saved placement codec. The `Placement` record is what that file stores, so it moved into `maps/basements/save.rs` (still `pz_data_maps::basements::Placement`, re-exported by `pz-world`); the placement rules produce it. (c) The test helpers that build invented map files (`header_bytes`, `squares_bytes`, `folder`, `two_folders`) are `pz_data_maps::testing` behind the feature `testing`, which `pz-world` enables as a dev-dependency, so the tests of the building rules read the same helpers as the data tests. `MetaGrid::enter_room_in_chunks` became public because the building merge, now outside the crate, calls it. (d) The probes follow: `world/examples/world_map_probe` has `maps` (harness `map_files`), `map-basements` (`map_basements`) and `map-extras-basements` (the basement lines of `map_extras`); `data_probe -- map-extras` writes the other lines, and `tools/parity/map_extras/compare.py --engine` takes both files. The three scenarios list `pz-world` among their crates. (e) Evidence: engine dumps of the three harnesses byte-equal before and after (`map_dump`, the three `map_basements_*`; `map_extras` equal as a set of lines), gate 176 of 176 shots equal.

16. **W10, world edits (2026-11-05, implementer).** (a) `WorldEditor` is `pz_world::edit::WorldEditor`, made by `WorldMap::editor(&mut Entities)` (and `FlatWorld::editor`, so rules that read a hand-built world can be tested with changes); the world's revision and its log of changes are one value, `EditTrail`, held by both. The edit calls: `create_square`, `place_object(pos, ListPlace::{End, Index}, &ObjectData) -> index`, `remove_object -> RemovedObject`, `replace_sprite`, `attach_sprite`, `promote -> Handle`, `set_object_state`. `ListPlace::BeforeLastDoor` of the design text is not built: where a new object goes is a placement rule (map-files O-rules, which `create_chunk` already applies), not edit machinery. (b) Deferred edits are `WorldEdit` values in `WorldCommands` (`record`, `merge_workers`, `edits`); `EditableWorld::apply(&mut commands, &mut Entities) -> AppliedEdits` applies them in the order recorded, a refused edit is reported with its place and reason (`RefusedEdit`) and the rest carry on; `EditableWorld: WorldView + Sync` is implemented by `WorldMap` and `FlatWorld`, and `take_changes()` hands over the `ChangeLog`. Edits address objects by index, so two workers that edit the same square see the order the join gives, which is worker by worker: a parallel phase must split its work by a rule that does not depend on the worker count (consecutive pieces of a list sorted by chunk), and then the applied order does not either. (c) Every edit that succeeds changes the list, works the square's flags out again, keeps the column's sky-open fact right, sets the chunk's dirty bit, raises the chunk's revision by one and the world's by one, and logs `(revision, pos, kind)`; `ChangeKind` is `SquareMade`, `ObjectsChanged`, `ObjectPromoted`, `StateChanged`. A refused edit changes nothing (tested). An edit never makes a chunk: `NotLoaded` (and `LevelOutOfRange` outside -32 to 31). (d) Sky-open: the chunk now keeps two masks, `outdoors` (columns in no room, set from the map when the chunk is made) and `floor_above` (columns with a solid floor on some square at level 1 or above, kept by the chunk whenever a square at those levels is built or edited); `ChunkRef::sky_open` is `outdoors and not floor_above`. The content hash of the gate and placement samples (it includes the sky-open mask) is equal before and after. `Chunk::set_sky_open_mask` became `set_outdoor_columns`, and `FlatWorld` lost its own mask code. (e) Promotion: no change to `pz-entities` was needed (`spawn::<WorldObjectKind, _>`, `despawn_handle`, `get_by_handle`, `get_mut_by_handle` exist). A promoted object is an entity of kind `WorldObject` with `PlacedAt(SquarePos)` and `CurrentState(ObjectState)` (the kind's default at first); the object keeps its place in the list. The 12-byte element keeps sprite, kind and flags and gets flag bit 3 `HAS_ENTITY`; its six state bytes hold the place of a record in a per-chunk promoted table (handle, and the run of attached sprites that used to be in the element), freed when the object leaves the list and used again by the next promotion. The design text had the entity id in the element in place of the sprite; the handle (slot, generation, kind) is what Lua and the network hold and it does not fit beside a sprite in the six bytes, so the table carries it, and readers still get sprite, kind and attached sprites without asking the entity store. `ObjectRef::entity() -> Option<Handle>`; `promote` is idempotent; `set_object_state` promotes first (open question 5: promote on first touch). The inert state (health, material, owner for packed player-built pieces, `ObjectRef::inert`) is not built: no rule needs it yet and nothing could set it. (f) `release_unreferenced` never drops a chunk that is dirty or holds a promoted object (`Chunk::can_be_released`); `WorldMap::mark_chunk_saved(pos)` clears the dirty bit for the save layer (W11). (g) Doors from entities: `edit::object_state_of(&Entities, ObjectRef) -> ObjectState` reads the entity's state, else the kind's default. `WorldView::object_state(&self, ObjectRef)` itself still returns the kind's default, because a `WorldMap` does not own the entity store; making the trait answer needs the `WorldReader { map, entities }` bundle of section 2.2 passed as the `&dyn WorldView`, and `pz-vision`'s `SightBlock::read` takes a position-less `ObjectRef`. That change touches every reader and `pz-vision`, so it was left; deviation 20 does it without the bundle. (h) `pz-sim`: `PhaseContext` has `world_view: &(dyn WorldView + Sync)` and `world_commands: &mut WorldCommands`; the world the sim owns is a `Box<dyn EditableWorld>` given in `WorldSetup::terrain` (an empty `FlatWorld` when none is given, which is why `pz-sim` enables the `testing` feature of `pz-world`); the phase boundary applies the entity commands, then the world commands; edits refused there are kept for `World::take_refused_terrain_edits`. `ChunkRef::is_dirty` and `ObjectRef::entity` (deviation 4) now exist; `ChunkRef::erosion` and `ObjectRef::inert` do not. Lua hooks, which see their own writes at once, will use `WorldEditor` through the sim's terrain: not built here (no Lua yet).

17. **W11, saves read only (2026-11-05, implementer).** (a) A world is built over a save with `WorldRecipe::save: Option<PathBuf>` (the folder that holds `map/`, `WorldDictionary.bin` and `map_basements.bin`). `SaveOverlay::open(folder, install, &mut problems)` reads the dictionary and works out the item kind of every registry id from the dictionary's full type and the install's item scripts (`ItemKind::from_script_type` on the script's type; a script without a type key is a plain item; a type the codec does not know and an id with no script leave those item records as bytes). The kinds equal the oracle's item dump on all 1,344 files (the test decodes each file with both tables and compares the whole decoded value). Opening costs 52 ms (release: the dictionary and the item scripts). (b) `ChunkSource::chunk` replaces making a chunk with the save's file when the save has one: `build/overlay.rs` `chunk_from_file` inserts every square through `Chunk::insert_square`, which is the rule the edit calls use, so the square flags are worked out by the same code (tested: take each object out and put it back through `WorldEditor` and compare the flags). The room of each square and the outdoor columns come from the map files and the placed buildings exactly as for a made chunk (the file stores neither). The chunk is `ChunkOrigin::FromSave`, its dirty bit is clear, its revision 0 and the world's revision is not touched. A chunk the save lacks is made as before, with stamping and erosion; the plant picture cycle of erosion therefore skips the saved chunks (the design text: "creation, stamping and erosion run only for chunks the save lacks"). A file that fails its length or checksum, or does not decode, is reported in `problems()` (`save: ...; the chunk is made from the map`) and the chunk is made from the map; the original refuses such a file. (c) `map_basements.bin`: when the recipe's `basements` is `FromSeed` (the default) and the save has the file, `BasementSource::SavedFile` is used and nothing is drawn; a recipe that names a file or `Off` keeps its choice. The codec for that file is `pz_data_maps::basements::read_saved_basements`, not `pz-save` (it has lived in `pz-data-maps`, then `pz-data`, since W6, next to the placement rules' other readers; moving it is not needed); the world built from any of the 61 saved files has the codec's placements; a world built over a golden world folder has the placements of the folder's file (tested with the three worlds). `map_worldgen.bin` (the seed text that should win over the recipe) is not read: `pz-save` has no codec for it. (d) What an object keeps: picture (the saved sprite id found in the tile table by id, spec tile-definitions F5), kind, place in the special list, attached sprites in order. A saved sprite id of -1 (floor items and barricades have no picture of their own) is the empty picture `""`, as erosion's empty plant picture; an id no tile defines (none in the golden worlds) keeps its place under the name `unknown_saved_sprite_<id>` and is reported once per chunk. An object that does not serialise (O4) is skipped. Kind: door, window, window frame, curtain, light switch, tree, stove, barbecue, fireplace, dryer, washer, both washer-dryer classes, radio, television, jukebox and mannequin have their kind; **player-built pieces (including thumpable doors and windows), traps, broken glass, chargers, generators, compost bins, fires, troughs, hutches, animal tracks, butcher hooks, floor items and barricades are `Plain`**. (e) **What a loaded chunk does not hold, and the write step must carry:** containers and the items in them (and the item records the codec keeps as bytes: maps and animals as items, items of an unknown kind), mod data of squares and objects, object names, the state of doors, windows, machines, curtains and the rest of the extras, floor items' items, barricade planks, dead bodies, hutch and nest-box animals (and a hutch animal block the codec keeps as bytes), entity block payloads (bytes in the codec), the natural-ground (erosion) state of each square, the roof, overlay-done, seen and burnt-out marks, trap positions, sheet ropes, blending and attachment state, floor blood, generators, the loot respawn hour and the spawned room list. Recommendation for the write step: a dirty chunk is saved by reading the file again, replacing each square's object list from the world and keeping every other field from the file for the objects that are still there; moving or creating objects needs the records in the world (promotion to entities carrying the record). (f) Not done: window sprite changes (map-files O5) are not applied for the windows of a saved chunk (the question in section 7, 4, stays open); the tile overlay sprites that the shipped Lua puts on wall and floor objects at load are part of a saved object's attached sprites, so a picture of a saved chunk would draw them twice through render's own overlay pass (render tables, deviation 6 of section 7) until the Lua hook exists; no render scene or window client option loads a save yet. (g) **The facts cache** (the W10 flag): `TileCatalog` keeps `Vec<SpriteFacts>` by sprite id, worked out when the catalog is made (60,779 sprites; the cost of working them out once was not separated from the noise of a build that takes 0.6 s). Invalidation decision: the definitions change in one place, `TileSprites::make_window` (map-files O5), which now logs the sprite keys it changes; `TileCatalog::table_mut()` returns a guard (`TableEdit`) that works the facts of the logged sprites out again when it is dropped, so no code path can change a definition without the cache following, and a fact is never older than the definition it came from at the moment a square is built. A name added by `intern` has no definition and no facts (ids past the table). Tested by a window made through the guard.
18. **The wall rule of a square (2026-11-05, implementer; spec `render/vision.md` V31 to V33, `render/cutaway.md` C26).** (a) `SquareFlags::of_objects` joins the `SpriteFacts` of all the objects first and decides the edge bits from the joined facts, so the order of the objects never matters. `SpriteFacts` now carries, per edge (`SpriteFacts::NORTH_EDGE`, `WEST_EDGE`, each an `EdgeFacts`), the tile's collide, transparent and door flags, `cut_piece` (cut flag, not the corner post), `opaque_cut_piece` (a cut piece that is not itself transparent) and `wall_like` (a wall-like property); the facts word is a `u32` (18 bits used). The catalog's facts cache needed no change: the facts are still a function of the sprite definition alone, and `table_mut` still recomputes the sprites it changed. (b) The cut-away test is per square from the same joined facts: a cut piece of the edge (not the corner post) and a wall-like property; a window property without a cut piece on the square no longer counts (C26; the old test took the window property as the piece). (c) Tests: `terrain/flags.rs` (V31 and C26 cases), `tiles/facts.rs`, the model check of W7 (`terrain/model_tests.rs`) now also compares the four wall bits of every square with a plain restatement of the rule from the tile flags by name, and `tests/wall_cases.rs` runs all 58 cases of `tests/oracle/vision/walls_cases.tsv` in every rotation of the object order. (d) Effect on the loaded world: see the log entry of 2026-11-05 in `docs/plans/roadmap.md` (content hashes and the squares that changed).

19. **Walking facts of a tile (2026-11-06, implementer; for the path finder, [nav](nav.md) section 4).** (a) `TileCatalog::walk_facts(SpriteId) -> WalkFacts` (`tiles/walk_facts.rs`) is a second cache next to the sight facts, a plain struct of yes/no facts worked out once per sprite from its flags and properties: per edge `EdgeWalk { collides, low_fence, tall_fence, door, window, door_gap }`, and for the square `solid`, `solid_trans`, `bush` (`vegitation` with `canBeCut`), `outdoor` (property `SnowTile`), `moveable` (`IsMoveAble`) and the `stairs` part (`StairsTile { part, facing }` from the object type). It is refreshed by the same `TableEdit` guard as `SpriteFacts` when a window is made (test in `catalog.rs`). `SpriteFacts`, `SquareFlags` and every consumer of them are untouched: the world gate `pre-nav-view` against `post-nav-view` is the proof (342 shots, 0 differ). (b) Why a second struct and not more bits in `SpriteFacts`: the sight facts are joined by OR over the objects of a square and compared as a word; the walking facts are read per object with the object's kind (a window object and the hole it sits in are told apart by kind), and need the stairs part, which does not fit the remaining bits. (c) `fake::flat_catalog_with_types` makes tiles with an object type (a stairs tile) for the tests of the rules that read the world. (d) What the view of the world still does not show for walking: the state of a window (open, smashed) and of a door (deviation 16g), vehicles, and the objects players build.

20. **Object state: doors, windows, curtains, light switches and barricades (2026-11-06, implementer; spec `sim/doors-windows.md`; this closes 16g).** (a) **The state.** `pz_world::object_state` (the old `view::ObjectState` is re-exported from it) holds `ObjectState = Plain | Door(DoorState) | Window(WindowState) | Curtain { open } | LightSwitch { on }`; `DoorState { open, lock (Unlocked, Locked, LockedByKey), key_number, barricade }`, `WindowState { open, smashed, glass_removed, locked, permanently_locked, barricade }`, `Barricade` (up to four plank healths, sheet, bars, health: B1 to B4 as methods, `blocks_sight`, `light_passed`, `max_health`) and the builder numbers `plank_health(condition, carpentry)` and `metal_health(carpentry, welding)` (the K1 table). The rules about state are pure: `DoorState::blocks_walking` (shut, or any barricade: D1, D1b), `WindowState::is_passable` (an opening and no barricade: W1, B6), `ObjectState::initial_of(tiles, kind, sprite)`, `ObjectState::after(&StateChange, barricade_allowed) -> Result<ObjectState, ChangeRefused>` and `barricade_is_allowed(tiles, sprite)` (D2: no garage or double door leaf). (b) **An untouched object** reads the state of its picture: a door is open exactly when its sprite has the flag `open`, a curtain is drawn exactly when its sprite has `IsClosedState`, a window is shut and whole, a light switch is on exactly when it is an outdoor lamp that is not a street light (render's rule Li7 moved here, so the renderer, the light code and the sim read one value), every lock is off (the map files do not say; a saved chunk does not carry door or window states yet, deviation 17e). (c) **Where the state of a changed object lives, and why there is no `WorldReader { map, entities }`.** The design text asked for a bundle borrowing the entity store and passed as `&dyn WorldView`. The crate graph allows it (`pz-world` already depends on `pz-entities`); the borrow does not: `PhaseContext` hands a phase `&mut Entities` and `&(dyn WorldView + Sync)` at the same time (the zombies phase moves zombies while the follower reads doors), and a view that borrows the entities cannot coexist with the mutable borrow. So the state is kept by the chunk: the promoted record (deviation 14, 16e) gained `state: ObjectState`, `ObjectRef::state(tiles)` reads it and falls back to `initial_of`, and `WorldView::object_state` (default method) is that call, so **every** `&dyn WorldView` (the map, `FlatWorld`, a reader in a phase) answers it with no new type and no new edge. The entity keeps a copy (`CurrentState`) for the code that reaches an object by handle (Lua, the network); `WorldEditor::set_object_state` is the only writer of both, `entity_state_of(&Entities, ObjectRef)` reads the copy back and a model test checks that the two agree after random edits. `WorldEdit::SetObjectState` and `set_object_state` keep their meaning. (d) **Changes.** `StateChange` is a value (`Open { keys }`, `Close`, `Lock`, `LockWithKey`, `Unlock`, `SmashGlass`, `RemoveGlass`, `SetCurtain`, `SwitchLight`, `StartBarricade`, `AddPlank { health }`, `AddMetalSheet`, `AddMetalBars`, `RemovePlank`); `WorldEdit::ChangeObject { pos, index, change }` records it and `WorldEditor::change_object` applies it: the new state comes from `ObjectState::after` applied to the kept state or `initial_of`, a refusal (`WorldEditError::StateRefused { pos, index, reason }`: `Locked` for a locked door without a key of its number (D4), `BarricadeNotAllowed` (D2), `WrongKind`) changes nothing and promotes nothing, a change that leaves the state as it was (a fifth plank, a sheet after planks: B1, B3, "ignored, no error") succeeds without an edit, and a real change promotes the object on first touch, raises the chunk's revision by one and the world's by one and logs `StateChanged`. The caller passes what only it knows: the key numbers a character carries, the plank's health (`plank_health`), power for a switch. Not decided by the spec, so not refused: opening a locked window, shutting a door that has a barricade, `RemovePlank` on a sheet. (e) **Readers.** Revisions: a state change raises the chunk's revision, so `NavCache`, the sight cache, the cut-away facts and the square contents of the renderer (all keyed by it) follow with no change. `pz-vision`: `SightSquare::of_square` reads `object_state` for doors (open flag from the state, the sprite flag no longer ORed in), curtains (closed from the state) and windows, and a door or window whose barricade stops sight (3 planks or a sheet) gets a second edge object, `EdgeObjectKind::Barricade`, on its edge (D1b, W1: it blocks with doors honoured or ignored). `pz-nav`: a door is a `Door` in every state except an open garage door (tile property `GarageDoor`, `WalkFacts::garage_door`), which is no piece (the oracle sets no crossing flag on one: closes sim.nav.opengarage.001 as a fit to the 6 doors); a window object is `Window { open: true }` only when open with no barricade, smashed or barricaded counts as shut (N12). `pz_nav::door_is_open_between(world, from, to)` answers the follower's `RouteDesk::door_is_open` in `pz-sim`'s `ZombieDesk`. `pz-sim`: `EdgeContents` gained `window_passable` and `blocks_walking` is wall piece, or a window nobody can pass, or a door that is shut or barricaded; `can_climb_through` (W1) is new, `can_hop` keeps "a window edge is always hoppable". `pz-render-shared`: a door whose state is open and whose picture is not the open one shows the open picture of its sheet (D4, the `OpenDoors` listing still works), and a light switch draws its lit picture when the state says on (default state: pixels identical, the world gate 342 of 342). (f) **Not built.** Door and window health and what a hit takes (the combat step), the removal of a door at 0 health, the sounds, hanging a sheet (curtain creation), the contents of containers (no reader needs them), player-built doors and windows (still `Plain` objects), saved door states (W11 write step), and the `Plain` kinds of deviation 17d. Tests: `object_state/*` (17), `edit/state_tests.rs` (7), the model check of `edit/tests.rs` (state and entity copy), `pz-vision/tests/door_states.rs`, `pz-nav/tests/world_view.rs`, `pz-sim/tests/door_states.rs` (a zombie stands at a shut door and walks through one the game opened), `pz-render-shared/tests/object_states.rs`; the harness `world_doors` (`tools/parity/world_doors`, 956 comparisons) and `nav_map_paths` (corner lists 142 to 154 of 168).

21. **The stored zombie intensity (2026-11-06, implementer; for the zombie population, [zombies](zombies.md) section 7).** `pz_world::zombie_map` (new file) holds the trait `ZombieIntensity { fn zombie_intensity(&self, ChunkPos) -> u8 }` that the population asks, `IntensityMask` (the stock noise layers of the seed text with the sandbox option `ZombieVoronoiNoise`; `read(&MetaGrid, ChunkPos)` is the stored value kept or cut, map-files Z1 to Z3) and `MapIntensity` (a built `WorldMap` read through a mask). `WorldMap::meta_grid()` is the one new accessor (the rooms index already held the grid). It also re-exports `CHUNK_SQUARES`, `CELL_CHUNKS` and `cell_of_chunk` of the map grid for consumers that cannot name `pz-data-maps`. Nothing that a frame reads changed: the world gate `pre-reader` against `post-population` is the proof (342 shots). Harness check: all 19,200 listed chunks of 50 golden population censuses read the same intensity as the oracle's (`zombie_population`, section 9).

## 0a. One world per game (W-ONE, 2026-11-12)

**The rule.** One `WorldMap` per process and game. The simulation holds it, the renderer's scene thread reads the same map, and the Lua loading flow built it and handed it over: there is no copy. The stock has one world per game (client and server alike); the owner decided on 2026-11-12 that we do too.

**How it is held.** `pz_world::SharedTerrain` (`ecs/resources/shared_terrain.rs`) is the one world behind a reader-writer lock, two handles to the same lock: a `dyn TerrainWorld` one for the simulation and a `dyn WorldView + Send + Sync` one (`reader()`) that is the renderer's `SharedWorld`. The `Terrain` resource is a `SharedTerrain`: `Terrain::view()` takes the read lock and returns a `TerrainView` (derefs to `&(dyn WorldView + Sync)`, valid while it lives); `ensure_area`, `release_unreferenced`, `apply`, `take_changes` and `mark_chunk_saved` take the write lock. `Terrain::shared()` clones the handle (never the map). Readers share the lock; the simulation takes it exclusively only for the World stage's edits and chunk making, and a call that has nothing to change (every chunk of the area loaded, a world with no chunk limit) only reads (D292). Holding a `TerrainView` while asking the same terrain for a change would deadlock, and `&mut self` on the changing calls makes the compiler refuse it.

**Who builds and who holds.** The Lua loading flow builds the world on a worker (`WorldBuilder::build`, once) and keeps it in `StartedWorld`; `take_started_world` MOVES it into `pz-session`'s `Session::start`, whose `WorldPlugin::with_terrain(Terrain::new(map))` is the simulation's terrain. The window layer asks the game for `Play::scene_world()` (a `SharedTerrain`), hands it to the scene thread (`SceneStart::world`, `ClientWorld::of_game`), and keeps it as the `GameWorld` resource: the window compares its `revision()` each pass and asks the scene thread for the picture again when a simulation edit (an opened door) changed the world under an unmoved camera. The scene thread makes the chunks its pictures need through `SharedTerrain::ensure_area`, which is a read when the simulation's chunk window already loaded them. `WorldPlugin` never builds a world (its `from_recipe` is gone): the host builds once before the app is made.

**Measured** (2026-11-12, release, this machine): one world is 137 MB of heap with no chunk made (`world_cost`: tile table, meta grid, basements, erosion tables) plus 0.7 MB for a window of 13 by 13 chunks, and 0.68 s to build. After Play a game held two worlds (the Lua flow's, moved into the simulation, and the scene thread's own); now one. The scene thread's answer time with the lock: mean 16.06 ms against 16.03 ms, p50 12.34 against 12.37, p90 24.57 against 24.57 over a walk of about 550 answers (`live_game.py --timing`); its world step 632 ms against 0.

**Windows that keep their own world** (D291). `pzr view`, and the temporary dev starts `pzr play`, `pzr script` and `pzr connect`, start the scene thread before any game exists and build the install's default world for it; the offscreen examples, the probe hosts, `pz-sim-determinism` and the server build their own single world and run alone. The server is not on `pz-session` yet; it keeps one world through the same plugin.

**Checked by** `crates/apps/client/tests/one_world.rs` (one `WorldBuilder::build` in a menu-to-Play game with the scene thread started on the game's world, behind the `build-counter` feature of `pz-world`; the doors the simulation opens are open for the scene thread's handle), `crates/plugins/simulation/world/tests/shared_terrain.rs`, and the window run `tools/parity/client_window/live_game.py` (`door_drawn_open`: the doors near the player opened by the simulation change the next picture).

## 1. Summary of the decisions

| Question | Decision |
|---|---|
| Who builds the world | `pz-world`, type `WorldMap`, made by `WorldBuilder::build(WorldRecipe)`. The recipe holds the install, the map setting, the `WorldSeed` (text), the erosion setup and optionally a save folder |
| Who reads it | Render, vision, zombies, light, nav, Lua API: through `&dyn WorldView` (read-only) and, for hot loops, the concrete `ChunkRef` it hands out |
| Who writes it | The sim, through `WorldEditor` (immediate: Lua sync points, loaders, tests) or `WorldCommands` (deferred: update phases, applied at the phase boundary like entity commands). Every edit marks the chunk dirty and bumps its revision |
| Loading | Separate from reading. `WorldView` never loads. `WorldLoad::ensure_area` creates missing chunks. A render harness loads the shot's area first and then draws from `&dyn WorldView` |
| What a square holds | The terrain-grid tier of [architecture](architecture.md): per-chunk arrays (flags, room slot, list range) and one chunk arena of 12-byte list elements. An element is a packed record or an entity id (flag bit). No new tiers |
| What is derived once | Per-square `SquareFlags` (sight, walls, solid, floor), the chunk's sky-open mask, the room slot, and a building reverse index. Consumers stop re-deriving them from sprite names |
| Seed | `WorldSeed` (text plus a derived number) in `pz-core`. The text feeds basement placement exactly (B6). Erosion does not use the seed (it uses its own seeds, `erosion.ini`); so far the seed changes the world only through placement |
| Saves | A saved chunk file replaces creation for that chunk. A save's `map_basements.bin` replaces drawing the placement. Creation, stamping and erosion run only for chunks the save lacks |
| Render rules | Stacking, passes, roles, tile overlays, lamp glow, door skins and the tile geometry file stay in `pz-render-shared`, computed from view data. They are presentation, not world state |
| Crates | `pz-world` gains `pz-erosion` and `pz-save`; `pz-save` loses `pz-sim` (it never used it); `pz-render-shared` loses `pz-erosion`; a vision crate gets its own row (section 4) |
| Migration | Twelve steps (section 5), each keeps `render_scene` byte-identical (pictures and `*.squares.json`) except the one step that is meant to add the stairs |

Why a trait when there is one implementation today: (a) test doubles (vision and cut-away rules are tested on a hand-built
`FlatWorld`, not on the install); (b) a multiplayer client's world is filled from chunk packets, not from map files, and
render must draw both; (c) a recorded world (the stock-sight scenes) can stand in for the model; (d) the dependency rule
(render depends on `pz-world` only for reading) is then visible in the types.

## 2. The `WorldView` trait

### 2.1 What the consumers read today and will read

Derived from `render-shared/src/world/` (source.rs, tile_facts.rs, stacking.rs, overlays.rs, passes.rs, exterior.rs,
erosion.rs, levels.rs, cutaway_facts.rs, cutaway_map.rs), `sidecar/squares.rs`, `frame/build.rs`, the offscreen example, and the
specs the vision, cut-away and zombie work will use.

| Need | Consumer | Read today in | New call |
|---|---|---|---|
| A square by (x, y, z); `None` when its chunk is not made or it does not exist | render `build.rs`, `squares.rs`, cut-away map | `WorldSource::square_at` (clones every sprite name into a `Vec<String>` on each call) | `view.square(pos)` returning a borrowed `SquareRef` |
| Objects of a square in list order: shown sprite, attached sprites, kind, special flag, erosion origin | render | `SquareContents.objects` | `square.objects()` yields `ObjectRef` |
| Tile facts: flags and properties of a sprite, by name or id | stacking (`IsTable`, `IsTableTop`, `Surface`...), roles, near-fade, cut-away walls, sight | `sprite_named(name)` then `Sprite::property`/`has_flag` string compares per object per call | `view.tiles()` gives `TileCatalog`: `SpriteId`, `SpriteFacts` bitset, `sprite(id)` for the full record |
| Sight blockers of a square: wall piece on the north or west edge, solid or blocks sight, `trans` | render `sight.rs`, vision crate, nav | `cutaway_facts::sight_blockers`, recomputed from sprites per square | `square.flags()` (`SquareFlags`), computed once when the list changes |
| Wall pieces of a square (north-wall-like, west-wall-like, corner post), object count | cut-away map | `cutaway_facts::wall_pieces` | `square.flags()` and `square.object_count()` |
| Room of a square, room's building, building rectangle | cut-away, levels (collapse), vision | `grid.room_at` then a linear scan over every building (`buildings.iter().find`) per square | `view.room_at(pos)`, `view.building_of_room(id)`, `view.building(id)`: a reverse index built once |
| Does a building cover a square (its grown bounds or any room) | levels | `building_covers` | `view.building(id).bounds` and `rooms` (plain records); the rule stays in render |
| Outdoors and open to the sky (level 0) | erosion at chunk creation | `exterior.rs` | `chunk.sky_open(local)`; computed at chunk build |
| Erosion results on level 0 | render | `WorldSource.eroded` map | already merged into the object lists; erosion objects carry `FROM_EROSION` |
| Erosion status, problems | sidecar `unsupported`, manifest | `erosion_unsupported`, `problems` | `view.erosion()`, `view.problems()` |
| Chunk and cell queries | vision margin loops, light, nav, zombie population | `ensure_chunk_of` | `view.chunk(pos)`, `view.cell(pos)`, `view.map_bounds()`, `WorldLoad` |
| The seed | sidecar, harness check, placement | none | `view.seed()` |
| Door open or closed, curtain, window state | vision V2, nav, cut-away | not modelled (doors and windows let sight through) | `view.object_state(obj)` |
| Changed squares since the last frame | render caches, replication | none | `chunk.revision()`, `WorldMap::take_changes()` |
| Collision summary of a cell | nav, zombie population | `pz_data_maps::read_collision_summary` (probe only) | later: `view.cell(pos).collision()`, lazy |

Not in the view, on purpose: lighting values (`pz-light` owns them), who stands where (entities, read through `pz-entities`),
the sight rules themselves (V1 to V3 live in the vision crate; the world gives facts), render passes and lifts.

### 2.2 Types

All types are ours. Positions are plain structs; sprite ids index the tile catalog and are not stable between installs or mod
sets (a save stores names through the world dictionary, section 3.7).

```rust
pub struct SquarePos { pub x: i32, pub y: i32, pub z: i32 }      // From<(i32, i32, i32)>
pub struct SquareArea { pub low: (i32, i32), pub high: (i32, i32) } // x, y from low up to but not including high; same as render's Area
pub use pz_data_maps::grid::{ChunkPos, CellPos};                // tuple aliases today; newtypes later (open question 13)
pub struct LocalPos { pub x: u8, pub y: u8 }                      // 0..8 inside a chunk
pub struct SpriteId(pub u32);                                     // index in the TileCatalog (pz_data SpriteKey)
pub struct RoomId(pub i64);                                       // the cell-based id of the map files (map-files R1)
pub struct BuildingId(pub u32);                                   // index in the world's building table
pub struct WorldRevision(pub u64);                                // bumps on every edit anywhere

/// Facts derived from the objects of one square, recomputed whenever its list changes (section 3.3).
pub struct SquareFlags(u32);  // bits below
```

`SquareFlags` bits for the first slice (gameplay names; the exact derivation of each is the rule cited, written down in
`terrain/flags.rs` with the rule id next to it):

| Bit | Meaning | Rule |
|---|---|---|
| `NORTH_WALL`, `WEST_WALL` | the edge blocks sight: the joined tile flags of all the objects of the square collide on that edge and are neither transparent nor a door piece, after the joined transparent flag is dropped when some object is a cut piece of that edge that is not transparent itself and not the corner post (changed 2026-11-05; before, each object was decided alone) | vision.md V1, V31 |
| `NORTH_WALL_LIKE`, `WEST_WALL_LIKE`, `CORNER_POST` | the cut-away wall terms: a cut piece of the edge (not the corner post) and a wall-like property, possibly from two objects; a window property alone is not enough | cutaway.md Terms, C26, vision.md V33 |
| `SOLID`, `BLOCKS_SIGHT`, `TRANS` | solid object, object that blocks sight, any object marked `trans` | vision.md V1 |
| `SOLID_FLOOR`, `TRANSPARENT_FLOOR` | a floor object; a floor you can see through | vision.md V1, map-extras.md B8 |
| `STAIRS`, `SLOPED_SURFACE` | an object of a stair type or a sloped surface | map-extras.md B8e |
| `HAS_DOOR`, `HAS_WINDOW`, `HAS_CURTAIN` | special objects of those kinds (their state is read through `object_state`) | vision.md V2 |

The set grows by adding bits; no consumer matches on all of them. The vision spec writer may rename or split bits; the
requirement is only that the bits are pure functions of the object list and the tile catalog.

```rust
pub trait WorldView {
    // Identity
    fn seed(&self) -> &WorldSeed;
    fn setup(&self) -> &WorldSetup;               // map setting, mods, erosion start, switches: what the sidecar and a save record
    fn revision(&self) -> WorldRevision;
    fn tiles(&self) -> &TileCatalog;

    // Squares and chunks. None means "not loaded" for chunk(), "not loaded or no such square" for square().
    fn chunk(&self, pos: ChunkPos) -> Option<ChunkRef<'_>>;
    fn square(&self, pos: SquarePos) -> Option<SquareRef<'_>>;       // provided: chunk(chunk_of(pos)) then square
    fn is_loaded(&self, pos: ChunkPos) -> bool;
    fn loaded_chunks(&self) -> ChunkIter<'_>;                        // concrete iterator, ascending (y, x)

    // Rooms and buildings (after basement placement)
    fn room_at(&self, pos: SquarePos) -> Option<&Room>;              // the last room added to the chunk wins (map-extras.md B7e)
    fn outside_area_at(&self, pos: SquarePos) -> Option<&Room>;
    fn room(&self, id: RoomId) -> Option<&Room>;
    fn building_of_room(&self, id: RoomId) -> Option<BuildingId>;
    fn building_at(&self, pos: SquarePos) -> Option<BuildingId>;     // the building of the room at pos, any level
    fn building(&self, id: BuildingId) -> &Building;                 // pz_data records: rooms, bounds, levels
    fn listed_buildings(&self) -> BuildingIter<'_>;

    // Cells
    fn cell(&self, pos: CellPos) -> Option<CellRef<'_>>;             // room count, building count, folder that owns it
    fn map_bounds(&self) -> CellRect;

    // Objects with state: kind defaults for packed objects, components for entities
    fn object_state(&self, object: ObjectRef<'_>) -> ObjectState;

    // Erosion and diagnostics
    fn erosion(&self) -> &ErosionStatus;                             // Active { clock, date, switches } or Unavailable { reason }
    fn problems(&self) -> &[String];                                 // the game logs and carries on; so do we
}
```

Object safety: every method returns concrete types with a lifetime, so `&dyn WorldView` works. Hot loops (the vision line walk,
the cut-away area scan, a render pass over a chunk) fetch a `ChunkRef` once and read squares from it without further virtual
calls.

```rust
impl<'a> ChunkRef<'a> {
    pub fn pos(&self) -> ChunkPos;
    pub fn levels(&self) -> RangeInclusive<i32>;                      // lowest to highest level that has a square
    pub fn revision(&self) -> u32;                                    // bumps on every edit of this chunk: the cache key for anything built from it
    pub fn origin(&self) -> ChunkOrigin;                              // Created or FromSave
    pub fn square(&self, local: LocalPos, z: i32) -> Option<SquareRef<'a>>;
    pub fn squares(&self, z: i32) -> SquaresOnLevel<'a>;              // existing squares, row by row (y outer, x inner): the late pass order
    pub fn sky_open(&self, local: LocalPos) -> bool;                  // erosion.md R11: in no room and no floor above in the column
    pub fn erosion(&self) -> Option<&'a ChunkErosionState>;           // the saved or computed natural-ground state, for the growth phase
    pub fn is_dirty(&self) -> bool;                                   // changed since the last save
}

impl<'a> SquareRef<'a> {
    pub fn pos(&self) -> SquarePos;
    pub fn flags(&self) -> SquareFlags;
    pub fn room(&self) -> Option<RoomId>;
    pub fn object_count(&self) -> usize;
    pub fn objects(&self) -> ObjectIter<'a>;                          // list order: the order is behaviour (spec/render/draw-order.md)
    pub fn object(&self, index: usize) -> Option<ObjectRef<'a>>;
    pub fn special_objects(&self) -> impl Iterator<Item = ObjectRef<'a>>;  // SPECIAL-flagged elements, list order (to verify, section 7)
    pub fn floor(&self) -> Option<ObjectRef<'a>>;                     // the first object with a solid floor
}

impl<'a> ObjectRef<'a> {
    pub fn sprite(&self) -> SpriteId;                                 // the shown sprite
    pub fn kind(&self) -> ObjectKind;                                 // 17 kinds today (pz_world::objects::ObjectKind)
    pub fn attached(&self) -> &'a [SpriteId];                         // borrowed from the chunk's attached-sprite table
    pub fn flags(&self) -> ObjectFlags;                               // SPECIAL, FROM_EROSION, HAS_ENTITY, DEFAULT_STATE
    pub fn entity(&self) -> Option<EntityId>;                         // set once promoted (architecture: promotion keeps the list place)
    pub fn inert(&self) -> InertState;                                // health, material, owner for packed player-built pieces
}
```

Zero-copy rules: no query returns a `String` or a `Vec` of sprite data; names come from `tiles().name(id)` when something
must be printed or drawn; lists are borrowed slices or concrete iterators; `SquareFlags` is a `Copy` word. The
render's `SquareContents` (owned, cloned) stays as render's own type, built by mapping `ObjectRef` through the render rules.

`ObjectState` is a plain enum value (`Door { open, locked }`, `Window { open, smashed }`, `Curtain { open }`, `Plain`),
read by the vision crate (V2) and nav. For a packed object it is the kind's default (a door closed, a curtain open: map-files
O9). For an object with an entity it is read from that entity's components. The implementation type that answers it is a
small bundle `WorldReader<'a> { map: &'a WorldMap, entities: &'a Entities }`, made by `WorldMap::view(&entities)`; that is
the value passed as `&dyn WorldView`. In the first slices no entity exists for map objects and the reader needs no `Entities`. **Built differently (deviation 20):** the state of a changed object is kept by its chunk, so `WorldMap` and `FlatWorld` answer `object_state` themselves and no `WorldReader` type exists.

### 2.3 Loading is not reading

```rust
pub trait WorldLoad {
    /// Makes every chunk that touches `area` and is not loaded, in ascending (chunk y, chunk x) order. Returns what it made.
    fn ensure_area(&mut self, area: SquareArea) -> LoadReport;
    /// Drops loaded chunks that are not in `keep`, are not dirty, and are over the budget (section 3.6).
    fn release_unreferenced(&mut self, keep: &[SquareArea]) -> ReleaseReport;
}
```

`WorldMap` implements `WorldView` (through `WorldReader`) and `WorldLoad`. Today's render calls `ensure_chunk_of` inside
every frame builder (three places: `frame/build.rs`, `sidecar/squares.rs`, `world/cutaway_map.rs`); after migration step 4 the
harness calls `ensure_area` once per shot for the union of what the frame, the cut-away margin (4 squares) and the squares
sidecar need, and the builders take `&dyn WorldView`. In the running game the server loads chunks around players; a client
world is filled by chunk packets; render never loads.

### 2.4 Mutation

Two surfaces over the same functions:

```rust
pub struct WorldEditor<'a> { /* &'a mut WorldMap + the entity commands */ }   // immediate, sim thread only
impl WorldEditor<'_> {
    pub fn place_object(&mut self, pos: SquarePos, at: ListPlace, object: NewObject) -> ObjectSlot;  // ListPlace: End, Index(n), BeforeLastDoor
    pub fn remove_object(&mut self, pos: SquarePos, index: usize) -> Option<RemovedObject>;
    pub fn replace_sprite(&mut self, pos: SquarePos, index: usize, sprite: SpriteId);
    pub fn attach_sprite(&mut self, pos: SquarePos, index: usize, sprite: SpriteId);
    pub fn promote(&mut self, pos: SquarePos, index: usize) -> EntityId;          // packed to entity in place; place and handle stay
    pub fn create_square(&mut self, pos: SquarePos);                               // an existing but empty square
}

pub struct WorldCommands { /* Vec<WorldEdit>, one buffer per worker, merged by (phase, worker, sequence) */ }
impl WorldMap { pub fn apply(&mut self, commands: &mut WorldCommands) -> AppliedEdits; }  // called by pz-sim at the phase boundary
```

- Update phases receive `&dyn WorldView` plus `&mut WorldCommands` (through `PhaseContext`, which `pz-sim` owns). They never
  hold `&mut WorldMap`. This matches [architecture](architecture.md): structural changes are deferred and applied at phase
  boundaries.
- Lua callbacks are sync points and see their own writes at once, so the Lua API uses `WorldEditor` directly
  ([architecture](architecture.md), "Threading and the Lua boundary").
- Every edit: edits the square's list in the chunk arena (a short-list edit; measured 10 to 65 ns, promotion about 100 ns in
  the entity-store spike), recomputes that square's `SquareFlags`, updates the column's sky-open bit when a floor at level 1 or
  above changed, sets the chunk's dirty bit, bumps the chunk revision and the world revision, and appends the square to the
  change log.
- `WorldMap::take_changes() -> ChangeLog` drains the changed squares (replication, light, sound propagation); render needs only
  `chunk.revision()`.
- Edits to a chunk that is not loaded are refused with an error (`WorldEditError::NotLoaded`), never made silently.
- As built in W10 (names and deviations from the sketch above in deviation 16): `pz_world::edit::{WorldEditor, WorldCommands, WorldEdit, ListPlace, ChangeLog, EditableWorld, WorldEditError}`; the sim holds the world as `Box<dyn EditableWorld>`.

## 3. `pz-world` inside

### 3.1 Module layout

```
world/src/
  lib.rs
  view/        trait.rs (WorldView, WorldLoad), refs.rs (ChunkRef, SquareRef, ObjectRef, iterators), area.rs, reader.rs (WorldReader)
  tiles/       catalog.rs (TileCatalog: names <-> SpriteId, SpriteFacts bitsets, the pz_data Sprite records)
  terrain/     chunk.rs (Chunk, LevelSlab), arena.rs (ObjectArena), attached.rs, flags.rs (SquareFlags and its derivation), sky.rs
  rooms/       index.rs (RoomIndex: the MetaGrid after placement plus the reverse indexes)
  build/       builder.rs (WorldBuilder, WorldRecipe), create.rs (the chunk pipeline), stamps.rs, erosion.rs, overlay.rs (saves)
  objects/     the object rules moved here from pz-data in step W8 (roadmap 4.4 "map chunk objects"): `TileSprites`, `create_chunk`
  basements/   the basement rules moved here in step W8: placement for a seed, the buildings placed stamps make, stamping into new chunks
  edit/        editor.rs (WorldEditor), commands.rs (WorldCommands), changes.rs (ChangeLog)
  loader.rs    ChunkTable, ensure_area, release_unreferenced, budget
  fake.rs      FlatWorld, the hand-built test double (cfg(test) and a `testing` feature)
```

Files stay under about 500 lines ([conventions](../dev/conventions.md)).

### 3.2 The storage tiers (decided, restated for this crate)

From [architecture](architecture.md), "Simulation storage", and the layout decision of the packed-store spike:

- **Terrain grid**: per chunk, one `LevelSlab` for each level from its lowest to its highest level that holds a square
  (the saved chunk files record the lowest and highest level, `spec/save/chunk-files.md` C1; levels run -32 to 31, map-files C2).
  A slab covers 64 squares, indexed `y * 8 + x` (row-major, so a row walk is a memory walk; the save writer walks x outer and
  converts):

  ```rust
  struct LevelSlab {
      exists: u64,               // bit per square: squares that exist, including empty neighbours (map-files "squares next to a tile square")
      flags: [SquareFlags; 64],  // 4 bytes each
      room: [u16; 64],           // slot in the chunk's room table, 0 = none
      range: [ListRange; 64],    // start u32, len u16, room u8 = 8 bytes: the square's span in the chunk arena
  }
  ```

  By arithmetic from these types a slab is 64 x (4 + 2 + 8) + 8 = 904 bytes (not measured; the byte counts are the layout's, not
  a benchmark).
- **Chunk arena**: one allocation per chunk holds the ordered object lists of all its squares and levels: 12-byte elements
  (sprite id `u32`, flags `u16`, 6 bytes of inert state), list rooms starting at 4 elements, intrusive free lists per room size,
  growth 64 slots at a time, trimmed after the bulk load (the decided "arena, rooms from 4" layout). An entity is an element
  with the `HAS_ENTITY` flag whose sprite and state bytes hold the 64-bit entity id. Measured in the spike: 22.9 bytes resident
  per object after the build and 36.6 after a churn run (1.49 million objects), 0.003 allocations per steady edit, walks 19.5 ns
  per walk operation against 25.9 for a `Vec` per square at the large size.
- **Object flags** (16 bits): `HAS_ENTITY`, `HAS_ATTACHED`, `SPECIAL`, `FROM_EROSION`, `DEFAULT_STATE`, the `ObjectKind` in 5 bits
  (17 kinds today), 6 bits free.
- **Attached sprites** (window frames, wall and floor overlays, countertops, erosion's plant pictures, lit-lamp second sprites
  come from the catalog, not from here) do not fit in 12 bytes. They live in a per-chunk side table, an append-only run of
  `SpriteId`s per object; the element's 6 state bytes then hold the run's start (`u32`) and length (`u16`) and `HAS_ATTACHED` is
  set. A packed object that needs both attached sprites and inert state (health, material, owner) is promoted to an entity. How
  many map objects carry attached sprites is not yet counted (open question 3); the first step counts it with a probe before the
  layout is frozen.
- **Entities**: stateful objects (doors, windows, curtains, containers, lights with power, plants, generators) are entities in
  `pz-entities`; their id sits in the same list. The view's `object_state` hides the difference. Whether map doors are spawned at
  chunk creation or on first touch is an optimisation behind the same interface (open question 5; recommendation: on first touch).
- **No other index.** The square list is the spatial index ([architecture](architecture.md)).

### 3.3 Derived data and when it is recomputed

| Derived | Stored in | Recomputed when |
|---|---|---|
| `SquareFlags` | slab | the square's list changes (create, edit, promotion, erosion revisit), by one pass over its few objects and the catalog's `SpriteFacts` bitsets |
| room slot | slab | at chunk creation (from the meta grid's chunk room list, last added wins); never edited in the first slices |
| sky-open mask (64 bits, level 0 columns) | chunk | at creation; when a floor object at level 1 or above is placed or removed in the column |
| building reverse index (room id to building, square to building) | `RoomIndex` | once after placement (B7); rooms never change afterwards in the first slices |
| `SpriteFacts` | catalog | when the sprite table changes (map-files O5 window changes, section 3.8) |

### 3.4 The loading pipeline

`WorldBuilder::build(recipe)` does the eager, world-wide work once; `ChunkSource::make_chunk(pos)` does the per-chunk work on demand.

World-wide, in this order (each step names the function that exists today in `pz-data-maps` or `pz-erosion`):

1. Find the map folders for the setting (`open_map_folders`, D1 to D5) and read every cell header into the meta grid
   (`MetaGrid::load`). A save, when given, may supply the map folder list (`map.bin`, unspecified: question 9).
2. Read the entity sprites and the tile definitions into the tile catalog (`read_entity_sprites`, `load_sprite_table`).
3. Basements and access stamps, B4 to B7: read `basements.lua` definitions and the `Basement` zones, read the stamps the
   definitions name (`Catalog::build`), then take the placements from the save's `map_basements.bin` if there is one (B9,
   `read_saved_basements`), else draw them from the seed text (`place_world`, exact, B6); then make the buildings and merge or add
   them into the meta grid (`place_buildings`, B7). After this step the grid contains the basement rooms and the merged access
   buildings, and `RoomIndex` is built over it.
4. Start erosion (`Erosion::start`: the draw table, which must exist or erosion is off and says so; the calendar and the season on
   the start date). A save's `erosion.ini` seeds and date win over the setup (erosion.md R54).
5. Return the `WorldMap` with an empty chunk table and the chunk source.

Per chunk (`make_chunk`), only for chunks the save does not hold:

1. **Squares and objects from the map files**: `create_chunk(grid, sprites, pos)` (map-files W3, O1 to O15): the highest-priority
   folder's tiles first, objects placed tile by tile with the placement rules.
2. **Basement stamps** (B8): `stamp_chunk` for every placement whose box, one square wider east and south, reaches the chunk, in
   file order. Runs here because B8 stamps "after the cell squares and world generation"; whether it also runs before erosion's
   exterior test is a spec question (section 7, Q-order).
3. **Exterior flags and erosion** (level 0 only, once, erosion.md R10): the sky-open mask from the floors of levels 1 and up,
   then `visit_chunk` with the squares in the order the plant picture cycle needs (rows y outer, columns x inner, R38), then the
   result merged into the level 0 lists: map objects that stayed keep their place, objects erosion made are inserted where erosion
   put them and flagged `FROM_EROSION`. (This is `WorldSource::dress_chunk` and `eroded_objects`, moved.)
4. **Pack**: objects into the arena, `SquareFlags` and room slots into the slabs, chunk marked `Created`.

Per chunk when the save holds the chunk file (`map/<cx>/<cy>.bin`):

1. Decode with `pz_save::chunk::ChunkFile::decode` (plain data, no engine state).
2. Map sprite names (through the world dictionary) to catalog ids; objects with only packed-record content become elements,
   records with more state become entities or keep their bytes attached unparsed (nothing is dropped:
   [architecture](architecture.md), "Saves must round-trip").
3. Restore the saved natural-ground state per square (chunk-files C14); do not run creation, stamping or the first erosion visit.
   When the erosion clock or date moved since the save, `revisit_chunk` applies it (R50).
4. Pack as above; the chunk is `FromSave` and not dirty.

### 3.5 Caching

- The chunk table is the cache: `HashMap<ChunkPos, Chunk>` first; a flat `[Option<Chunk>; 1024]` per cell (index `32 ly + lx`,
  the layout of `chunkdata` and `lotpack` indexes) if the lookup shows in a profile. Not decided by guess: step W7 recorded the
  lookup cost: 10 to 16 ns per square through the trait object with the ordered map (section 8), so the map stays.
- What is built once and shared by every chunk: the tile catalog, the stamp tiles (`StampTiles`), the draw table, the room index.
- No on-disk cache of created chunks yet. The `pz-prepare` cache (architecture, "Local prepare step") may hold parsed headers and
  the meta grid; chunk creation cost is not measured, so a chunk cache is added only if the first probe (W2) shows creation
  dominating a scene start.
- Render caches built from a chunk are keyed by `ChunkRef::revision()`.

### 3.6 Memory bounds

- `WorldMap` holds at most `max_loaded_chunks` chunks (a world setting; the default comes from the area the first player load
  needs, measured in step W7; no number is claimed here). `release_unreferenced` drops chunks outside the requested areas, oldest
  first, never a dirty chunk and never a chunk with a promoted entity that something still holds; dirty chunks are saved first
  by the save layer when one is present.
- Cost model from measured figures: 50,000 squares with 150,035 objects (the spike's loaded area) is about 3.4 MB in the arena at
  22.9 bytes per object (arithmetic from the measured per-object figure), plus 904 bytes per level slab. Entities cost about 53
  bytes each (measured); the architecture keeps inert objects packed for that reason.
- Attached sprites and the erosion state add per-chunk tables; they are counted by the W2 probe before a budget is set.

### 3.6a Roof floors (2026-11-11)

The roof floors of `spec/render/cutaway.md` C31 are a plan over a read-only view (`pz_world::roof_floors::plan_roof_floors`): given the square
a player stands on it names the room below, finds for each existing square of the room the square of the column above that gets a floor, and
returns the edits (`CreateSquare`, `RemoveObject`, `PlaceObject`) and the mark `WorldEdit::FixRoofRoom`, which `WorldView::is_roof_fixed`
reads back. The floor sprites come from the install's tile data (the first flat floor tile of each roof group). The player plugin's system
`add_roof_floors_over_players` records the plan of each local player in the World stage; a host that holds the world (the offscreen renderer)
calls `add_roof_floors`. The squares of a chunk are read afresh when the chunk's revision rises, so the roof room of C28 forms on the new floors.
Saving: the floors are objects of their chunks, saved with them; the room's mark lives in the world's edit trail and is **not** written to any
file yet (the save writer is step 9.1: the mark must be saved with the room's other per-room marks, or a loaded world adds the floors again).

### 3.7 Saves overlay the world

A save is not a diff against the generated world; it is a set of complete records that take the place of generation:

| Save content | Effect on the build |
|---|---|
| `map/<cx>/<cy>.bin` | that chunk is loaded from the file (3.4); every edit since generation is already in it |
| `map_basements.bin` | the placements and created buildings are read instead of drawn; world-wide steps 3 of 3.4 run from the file |
| `map_worldgen.bin` | the seed text (`pzr` in the golden worlds): wins over the command line and the recipe |
| `erosion.ini` | erosion seeds, season settings and the date (R54) |
| `WorldDictionary.bin` | item, object-name and sprite-name ids to names, for the chunk decoder |
| `map_meta.bin`, `metagrid/`, `map_zone.bin` | not read: the world is a function of the folder (save layout L4); written again on save once specified |
| a missing chunk file | generate the chunk from the map (layout L3) |

Writing is the step 9.1 job and not designed here beyond the constraints already decided: the dirty chunks are the unit, an
element turns back into the original's object record, the order of each list is kept, and a save we write must load and write
back unchanged. The chunk arena maps onto chunk files directly; the spike measured a 256-dirty-chunk save pass at 0.3 ms with a
fake 16-byte record.

### 3.8 Determinism with the seed

The world is a function of: the install's map files and scripts, the map setting and mods, the seed text, the erosion setup
(start date, clock, switches), and the save overlay. It does not depend on the thread count, on wall-clock time or on which chunks
happen to be loaded, with two documented exceptions, both original behaviours:

1. **Window sprite changes (map-files O5)**: making a window changes the sprite definitions for the rest of the run, and later
   rules (wall overlays attaching to windows) see them. A chunk's content can then depend on whether a window sprite was made
   earlier. Recommendation (open question 4): apply the changes for every window sprite once when the catalog is built, so chunk
   content is independent of creation order, and keep that only if the `map_files` and `map_basements` harnesses (9,545 buildings,
   2,217 chunks of E51) are unchanged; otherwise keep creation-order behaviour with the fixed order below.
2. **The plant picture cycle (quirk Q065)**: in spring and autumn the picture of a plant depends on placement order. It stays behind
   its switch (`quirk-erosion-plant-picture-cycle`); the faithful profile keeps it; the clean profile picks by position.

For both, creation order is fixed so a run is reproducible: `ensure_area` makes chunks in ascending (chunk y, chunk x). Migration
step W4 keeps today's callers' order so the pictures do not change, and the switch to the fixed order is its own step (W4b) with
a measured, explained difference.

Seeds: `WorldSeed { text }` in `pz-core`, with `number()` = the first 8 bytes of the SHA-256 of the text (the helper exists in
`pz_core::hash`). Placement uses the text in the exact form B6a requires (the original's text hash and generator, already in
`pz_core::rng::SeedRandom`); every other random stream of our own sim derives from `number()` through `WorldRng::for_stream`. The
`u64 seed` of `pz_sim::WorldConfig` becomes a `WorldSeed` in the step that wires `pz-sim` to `WorldMap`. Placement is a pure
function of the text, so two builds of the same recipe produce identical placements; a test pins that.

## 4. Crates and the allowed table

`xtask/src/allowed.rs` is not edited by this page; the implementer of each step edits it and
[architecture](architecture.md) together, in the same change as the `Cargo.toml` edit (the check fails otherwise).

| Crate | Row today | Proposed row | When | Reason |
|---|---|---|---|---|
| `pz-world` | core, entities, data, items | core, entities, data, items, **erosion, save**, probe-kit (dev) | W1 | Chunk pipeline calls erosion; save overlay calls the codecs; probes follow the rules that move in (W8) |
| `pz-save` | **sim**, data, probe-kit | core, data, probe-kit | W1 (before `pz-world` depends on it) | Required: `pz-world -> pz-save -> pz-sim -> pz-world` would be a cycle. The crate is codecs "with no engine state" (its own lib doc); `grep` finds no `pz_sim` or `pz_data` use in `crates/libs/save/src` today, so only `Cargo.toml` and the row change. Applying a save to the engine (session, players, vehicles, global files) belongs to the domain crate that owns the state and to `pz-server` |
| `pz-erosion` | core, data, probe-kit | unchanged | | Needs only numbers and sprite names |
| `pz-render-shared` | assets, data-tiles, **erosion**, items, world, climate, light, nav, actors, zombies, animals, vehicles | the same without `pz-erosion`, plus **`pz-vision`** | W9 for erosion; with the vision crate for the other | Erosion runs in the world builder from W3. The tile readers stay (since 2026-11-05, step C9 of [data-split](data-split.md), the crate `pz-data-tiles`, not `pz-data`): tile `Sprite` records, the tile geometry file, door skins and overlay tables are client files read through plain readers |
| `pz-vision` (new, name to confirm in the vision task) | | core, world, probe-kit (dev) | the vision implementation task | The shared line-of-sight and could-see rules over `WorldView`. One crate, three users |
| `pz-zombies`, `pz-lua-api`, `pz-sim` | | add `pz-vision` | the vision task | Zombie senses, `isCanSee` and friends, the player's flags each tick |
| `pz-light` | core, world, climate | unchanged | | Reads `WorldView` squares; no vision dependency until the light spec needs "seen" |
| `pz-render-vanilla` | render-shared | unchanged | | Its offscreen example builds the world through a thin `pz_render_shared::world::open_world(recipe)` wrapper that returns a `WorldMap`; vanilla keeps depending on `pz-render-shared` only |
| `pz-core` | nothing | nothing (new type `WorldSeed`) | W1 | |

The crate count in [CLAUDE.md](../../CLAUDE.md) and architecture ("30 crates") becomes 31 with `pz-vision`; the vision task updates
the counts. No third-party crate is needed by `pz-world` (the arena is hand-written; `smallvec` was measured and brings nothing).
Check each cycle on the proposed rows: `world -> save -> {core, data}`; `vision -> world`; `sim -> vision`; `render-shared -> vision,
world`; none points back.

Moves out of `pz-data` into `pz-world` (roadmap 4.4, "map chunk objects" and the basement rules), in step W8 (done 2026-11-05, deviation 15): the
placement rules (B6), the building merge (B7), the stamping (B8) and the object rules (`maps/objects/`). `pz-data` kept the
readers (since 2026-11-05, step C10 of [data-split](data-split.md), they are the crate `pz-data-maps`): folders, headers, squares files, rooms, stamp files (B1, B2), `basements.lua` definitions, the saved placement file
codec (B9) and the meta grid assembly. The probes of the `map_files` and `map_basements` harnesses follow the rules to
`pz-world` (a harness names the crate its probe lives in).

## 5. Migration from the render-shared loader to `WorldView`

Rule for every step: small enough for one change, `cargo test --workspace`, `clippy -D warnings`, `cargo xtask check-deps` and
`check-tree` pass, and the **world gate** below is byte-equal to the baseline, except W6 where the difference is the point.

**The world gate** (built in W0, `tools/parity/render_scene/world_gate.py`): runs the probes of `scenario.toml` that render
`scenes.txt` and `scenes_cut.txt` plus the four `r_ero_*` probes (April, October, January, clock 90) with `--software` (so the
adapter is the same), then records for every shot the PNG's `screenshot_sha256` from the sidecar and the whole
`<stem>.squares.json` (the object lists of the squares around the player, with lifts and cut flags), under
`.local/engine/world_gate/<name>/`. `world_gate.py compare BASELINE NEW` lists every differing shot and, for `squares.json`, every
differing square. W0 first captures the baseline twice on the unchanged tree and requires the two to be identical; if the
adapter is not deterministic, the gate falls back to `squares.json` plus an `imgdiff` limit of zero changed pixels from
`tools/imgdiff.py`. The existing `compare.py` limits (the scores in `tools/parity/render_scene/README.md`) are a second gate and
must not move.

| Step | Change | Crates and tools touched | Test |
|---|---|---|---|
| **W0** gate | `world_gate.py` with `capture` and `compare`; baseline captured on the tree before any step | `tools/parity/render_scene/` only | Two captures of the same tree compare identical; deliberately changing one sprite makes `compare` fail |
| **W1** vocabulary | `WorldSeed` in `pz-core`; in `pz-world`: positions, ids, `SquareFlags`, `ObjectKind` re-export, `TileCatalog`, the `WorldView` and `WorldLoad` traits, the ref types, `FlatWorld` (hand-built, in memory). `pz-save` drops `pz-sim`; allowed rows edited (section 4) | `crates/libs/core`, `world`, `crates/libs/save/Cargo.toml`, `xtask/src/allowed.rs`, architecture rows | Unit tests on `FlatWorld`: list order preserved, `square()` agrees with `chunk().square()`, flags for a hand-made wall and door square equal the V1 and cut-away Terms cases from the specs; `check-deps` passes with the cycle removed. Gate: nothing consumes it yet, byte-equal by construction |
| **W2** build | `WorldBuilder`, `WorldRecipe`, `ChunkSource`, `WorldMap` with simple chunk storage (the `CreatedChunk` map plus the erosion lists, wrapped behind the view); `Erosion`, `ErosionSetup`, `StartDate` and `exterior.rs` move from render-shared (render re-exports them from `pz-world` so its callers do not change). The attached-sprite count probe. Still no placement | `world`; render-shared `world/erosion.rs`, `exterior.rs` become re-exports (small) | Differential test `render-shared/tests/world_parity.rs` (ignored without the install, like the data tests): for the squares of every shot of the gate's scenes, `WorldMap` view lists equal `WorldSource::square_at` lists (shown, attached, kind, erosion origin) |
| **W3** render reads the view | `WorldSource` becomes `RenderWorld`: owns a `WorldMap` and the render-only tables (tile geometry, door skins, overlay tables). `square_at` maps `ObjectRef` to `SquareContents` with the render rules unchanged (stacking, passes, roles, overlays, lamp glow). `levels.rs` and `cutaway_facts.rs` call `view.room_at`, `view.building_of_room` (reverse index replaces the linear scans) | `render-shared/src/world/*` | Gate byte-equal. The differential test from W2 is deleted in the same change (it compares a thing with itself now) |
| **W4** loading leaves render | `ensure_chunk_of` calls removed from the three builders; the offscreen example (`shot_run.rs`) calls `WorldLoad::ensure_area` for the shot's area first; builders take `&dyn WorldView`. The callers' chunk order is reproduced exactly (the area loop order of `build.rs`, then `squares.rs`, then `cutaway_map.rs`) | `render-shared/src/frame`, `sidecar`, `world/cutaway_map.rs`, `render-vanilla/examples/offscreen` | Gate byte-equal (the April and October probes prove the order is kept: the plant cycle depends on it). New test: drawing an unloaded area draws nothing and does not panic |
| **W4b** fixed order | `ensure_area` makes chunks in ascending (y, x) | `world` | Gate: the only allowed differences are the plant pictures of the April and October probes and the sidecar squares of those; every other probe byte-equal. The roadmap entry lists the changed squares. Skip if the owner prefers the old order (question 4) |
| **W5** seed plumbed | `--seed TEXT` (default `pzr`, as `tools/oracle/screens.py --seed` has) and the recipe's `WorldSeed`; the sidecar records `seed`; `compare.py` reads the golden run's `meta.json` seed and fails a shot whose seed differs from the run's (reported as "wrong comparison", not as a pixel miss); `scenario.toml` probes pass `--seed pzr` explicitly | offscreen `options.rs`, sidecar writer, `compare.py`, `scenario.toml` | Gate byte-equal; `compare.py --self-test` covers the seed mismatch case |
| **W6** the first proof | `WorldBuilder` runs steps 3 of 3.4 (placement from the seed text, or from `map_basements.bin` when a save is given, then `place_buildings`); `make_chunk` runs `stamp_chunk` | `world` only (the calls exist in `pz-data-maps`) | See below. Gate: differences only inside the placement boxes of the scenes' areas |
| **W7** arena | The chunk storage becomes `Chunk` with `LevelSlab`s, the `ObjectArena`, attached-sprite table, `SquareFlags` and room slots; the BTreeMap storage goes. `cutaway_facts` and `sight` read `SquareFlags` | `world`, `render-shared/src/world/{cutaway_facts,sight}.rs` | Model check in `pz-world`: the arena store equals a `Vec<Vec<Object>>` model after random creates and edits (as the spike's check does); flags for every square of the gate scenes equal the old per-call derivation; gate byte-equal; the roadmap entry records chunk creation time and square lookup time for the first time |
| **W8** rules move | `maps/objects/` and the basement rule modules (`placement`, `world`, `merge`, `chunk`) move from `pz-data` to `pz-world`; `pz-data` keeps readers (now `pz-data-maps`); probes follow | `crates/libs/data` (now `crates/libs/data-maps`), `world`, harness declarations | `map_files`, `map_basements`, `map_extras` harnesses unchanged in outcome; gate byte-equal. Free to run before W6 when the data crate is quiet |
| **W9** cleanup | `WorldSource` deleted; render-shared no longer imports `pz_data_maps` (then `pz_data::maps`) and drops `pz-erosion`; allowed row edited | `render-shared`, `xtask/src/allowed.rs` | `grep` shows no `pz_data_maps` and no `pz_erosion` in render-shared; gate byte-equal |
| **W10** edits | `WorldEditor`, `WorldCommands`, `ChangeLog`, revisions, dirty bits; promotion with the entity store | `world`, later `sim` (`PhaseContext` gains the view and the commands) | Model check against the `Vec<Vec<Object>>` model with random place, remove, replace, promote; an edit bumps `revision`; an edit of an unloaded chunk is refused; a determinism test applies the same commands from 1, 4 and 8 workers and gets the same lists. No render change |
| **W11** saves | `build/overlay.rs`: chunk files and `map_basements.bin` through `pz-save`; read only | `world`, `crates/libs/save` (small) | For the 1,344 golden chunk files: decode, load into a chunk, read the lists back, equal to the decoded file's objects (sprite names in order, attached sprites); the 61 golden `map_basements.bin` give the same placements as the codec reads, and the world built from one equals the world built from the same seed text |

### The W6 test (first proof)

1. Unit, `pz-world`: for the seed text `pzr` the placements contain the basement of E51 under house_a, origin (10691, 9378),
   lowest level -1, and its access placement; a seed text found by search (the test tries `a`, `b`, `c`, ... and takes the first
   whose placements have no basement at that location) does not. Expected values come from the E51 oracle result recorded in the
   roadmap (665 buildings created, 785 placements for `pzr`) and `spec/data/map-extras.md` B6, not from the code under test.
2. World: with seed `pzr`, `view.square((10694..=10698, 9378, 0))` lists the stamp's objects; `view.room_at` at (10695, 9380, -1)
   returns a basement room whose building is the one B7 added; for the other seed both are absent. Squares outside every
   placement box (widened one east and south) equal the pre-W6 lists.
3. Picture: `r_cut_a_1` with `--seed pzr` fills the row; the region of the frame around it moves toward the stock frame
   (`cut-g5a/r_cut_a_1.png`) by `imgdiff` over the region (a check in `extra_checks.py`, limit set after measuring); with another
   seed the region equals the pre-W6 frame exactly.
4. Negative golden (harness author): one oracle client run of `r_cut_a_1` on a seed whose placement does not put a basement there
   (`screens.py --seed`, chosen with `tools/oracle/pzmap_basements.py`), so "not for other seeds" is also checked against the stock,
   not only against our own earlier frame.

### Who edits what, and the conflict windows

- W0, W5 (tools part), the W6 harness checks and the negative golden: harness author. No `crates/`.
- W1, W2, W6, W7, W8, W10, W11: implementer on `world` (and `crates/libs/core`, `crates/libs/data`, `crates/libs/save` as listed). These
  do not touch `crates/render-*` (W2 adds one test file and two re-export edits).
- W3, W4, W4b, W5 (render part), W9: implementer on `render-shared` and the offscreen example. They touch the files render
  round 3 edits (`world/source.rs`, `frame/build.rs`, the cut-away files). **They must not run at the same time as render round 3.**
  Recommendation: W0, W1, W2 now (no render files); render round 3; then W3 to W5 in one short window; then the rest. If the
  owner wants the stairs first, W3 to W6 go before round 3 (question 1).
- The vision implementer starts after W1 (trait and `FlatWorld` exist) and tests against `FlatWorld`; W7's `SquareFlags` make it fast
  and W3 lets render use it.

## 6. The seed in scenes and the harness

- The seed belongs to a **run**, not to a scene file. The stock oracle takes it per run (`tools/oracle/screens.py --seed`, default
  `pzr`, recorded in the run's `meta.json` as `"seed": "pzr"`; 62 of the 63 golden screenshot runs have `pzr`, the exception is
  `ero-e4` with `other`), and one `WorldMap`
  serves a whole `vanilla_offscreen` process. A scene key would let two scenes of one run disagree.
- `vanilla_offscreen` gains `--seed TEXT` (documented in `docs/dev/tool-formats.md` section 1.2 as `[--seed N]`, which becomes
  `--seed TEXT`), default `pzr`. Every probe in `scenario.toml` passes `--seed pzr` explicitly, so the golden seed is written where
  it is used, not hidden in a default.
- The sidecar records `seed`; `compare.py` reads the golden's `meta.json` seed and refuses to score a shot whose seeds differ
  ("wrong comparison": any seed-dependent content, today the basement stairs, makes the pixel score meaningless otherwise).
- The recorded erosion setup (start date, clock) already travels the same way (`--start-date`, `--erosion-clock`); the seed joins
  them in the recipe and in the sidecar's resolved scene.
- How a different seed changes frames: erosion and the map files are seed-independent (erosion.md R45 and map-files). Only the
  basement placement depends on the seed: every seed gives 785 placements but not the same ones (map-extras B6g; 431 of 455
  locations get a basement and 354 an access stamp). A frame differs only where a placement box (widened one east and south)
  reaches the picture: the access stamp's above-ground squares (stairs, floors removed above them, walls). So a seed change
  changes frames near the 455 basement locations and nowhere else. The harness therefore has one more probe, `render_scene_seed_b`:
  `r_cut_a_1` with a seed that places nothing there; its check is the W6 test 3.
- A golden with another seed already exists: `ero-e4` (scenes `r_ero_a`, `r_ero_b`, seed `other`). W5 adds a probe that renders those
  two scenes with `--seed other` and compares them with `ero-e4` at the limits used for `ero-e0` with `pzr`; erosion does not use the
  seed (erosion.md R45), so the two comparisons must score alike. That checks that the seed plumbing changes nothing it should not.
- In the running game the seed comes from the save (`map_worldgen.bin`), or from the new-world text the player enters, or is random
  and then stored; the recipe takes it from there. Nothing in render knows it.

## 7. Open questions for the owner, each with a recommendation

| # | Question | Recommendation |
|---|---|---|
| 1 | Order against render round 3: the world seam (W3 to W5, W9) edits the same render files. Which goes first | W0 to W2 now (no render files), round 3, then W3 to W6. If the stairs are wanted before round 3, W3 to W6 first and round 3 rebased on them; never both at once |
| 2 | Is `pz-save` allowed to lose its `pz-sim` dependency (section 4)? It is the only way `pz-world` can read saves without a cycle | Yes. It never used it. Session-level save and load stays in `pz-server` and the domain crates |
| 3 | Where do attached sprites live in the 12-byte element | A per-chunk side table, with the element holding start and length, and objects needing both attached sprites and inert state promoted to entities. Count the share first (W2 probe) before freezing the layout; the spike said to revisit the element once real counts are known |
| 4 | Creation-order dependence: pre-apply the window sprite changes (O5) at catalog build, and make chunk creation order fixed (ascending y, x) | Yes to both, subject to the harness check in 3.8 and the W4b gate; the plant cycle (Q065) stays order-dependent behind its switch |
| 5 | Map doors, windows, curtains and containers: entities at chunk creation or on first touch | On first touch (a packed element with `DEFAULT_STATE` and the kind's default), because a loaded area has far more of them than anyone touches; promotion is about 100 ns and keeps place and handle. Lua `getObjects()` promotes what it returns |
| 6 | Tile overlays (the overlay tables the shipped Lua applies by a hash of the coordinates) stay in `render-shared` for now | Yes for the offscreen renderer, which runs no Lua. When the `LoadGridsquare` Lua hook exists, the same decoration runs at load (shipped Lua or its Rust port) and writes attached sprites into the chunk; then the render copy is deleted. The view needs no change |
| 7 | Render thread access: the render thread reads the live `WorldMap` between ticks, or a snapshot | Decide with the presentation-threading task. `ChunkRef::revision()` is the hook for chunk-wise copy-on-write; nothing here blocks either answer |
| 8 | Vision flags in the world: does the world store `NORTH_WALL` and friends, or only raw tile flags and the vision crate derives | Store the derived bits (they are cheap and nav needs the same wall-on-edge fact); the vision spec writer confirms the V1 definition and may split bits. The rules (V2 doors and curtains, line walk) stay in the vision crate |
| 9 | Which world-level files does a first save loader need beyond the chunk files and `map_basements.bin` (`map.bin` map folder list, `map_meta.bin`, `map_zone.bin`, `map_t.bin`) | None for the first loader (the world is a function of the folder, layout L4). Spec writer decides per file when writing is needed (step 9.1) |
| 10 | Order of stamping and erosion inside chunk creation (Q-order) | Spec question to the spec writer: does the original visit erosion on a chunk before or after the basement stamp writes into it. Until answered, stamp first, then erosion (the order the spec text gives: stamps "after the cell squares and world generation") |
| 11 | Spec question: is the special-object list order the list order of the flagged elements | Spec writer checks against the `map_files` golden (map-files O6 gives membership, not order). The `SPECIAL` flag design assumes yes |
| 12 | Name of the world type | `WorldMap` (not `World`: `pz_sim::World` exists). Cheap to change before W1 |
| 13 | `ChunkPos` and `CellPos` are tuple aliases in `pz-data-maps`; positions are tuples across render | Newtypes in `pz-core` in a later tidy; W1 keeps the aliases so nothing churns |

## 8. Facts this design relies on, with sources

| Fact | Source |
|---|---|
| Chunk 8 by 8 squares, cell 32 by 32 chunks, levels -32 to 31 | map-files C1, C2; `pz_data_maps::grid` |
| 17 object kinds today | `pz_world::objects::ObjectKind` |
| Window changes persist for the rest of a run | map-files O5 |
| Erosion is visited once per chunk on level 0, in rows y outer, depends on map objects, clock and date only | erosion.md R10, R11, R38, R45 |
| Placement is a pure function of the seed text; 785 placements for `pzr` (431 basements, 354 access stamps); the basement of house_a has origin (10691, 9378), level -1 | map-extras.md B6 (E51 run `20261104T035616Z-d8d6c8`), roadmap 2026-11-04 |
| Stamping at chunk creation, 2,217 chunks of E51 (1,268 reached by a placement) with 0 differences | map-extras.md B8 |
| 9,545 buildings in the map files; 665 buildings created by E51 | map-extras.md B7, map_dump goldens |
| Packed 10.8 bytes and 1.7 ns per object to walk, entity 53.1 bytes and 19.3 ns (loaded area of 150,035 objects); edits 10 to 65 ns; promotion 44 to 181 ns; arena rooms-from-4 22.9 bytes resident after build | entity-store spike |
| 1,344 of 1,344 chunk files round-trip in `tools/save`; chunk files record lowest and highest level | spec/save layout L1, chunk-files C1 |
| `pz-save` has no use of `pz_sim` or `pz_data` in its sources | `grep` of `crates/libs/save/src`, 2026-11-04 |
| 62 of 63 golden screenshot runs used seed `pzr` (`ero-e4` used `other`); `screens.py --seed` defaults to `pzr` | `meta.json` of the runs under `.local/golden/screens/`, `tools/oracle/screens.py` |
| Render sidecar `<stem>.squares.json` lists each square's objects in list order for scenes with `vis` | `render-shared/src/sidecar/squares.rs` |

Measured by step W2 (2026-11-04, implementer; `cargo run --release -p pz-world --example world_probe -- --gate .local/engine/world_gate/baseline-a`,
output `.local/engine/world_probe/chunks.json`). The sample is the 205 distinct chunks that the 174 gate shots touch (cut-away scenes, the main
scene list and the four erosion surveys: house interiors and streets of the towns the scenes use), made one at a time by `WorldLoad::ensure_area`
in release mode on the first, simple storage (an ordered map, a `Vec` per square). The machine was busy (load average 17 to 18 on 32 threads), so
read the times as a ceiling, not as a tuned figure.

| Measurement | Result | How |
|---|---|---|
| Chunk creation time, erosion on (map files, window changes, erosion visit, packing, flags, room lookup) | mean 0.13 to 0.15 ms, median 0.13 to 0.15 ms, p95 0.22 to 0.26 ms, max 0.28 to 0.35 ms per chunk; 26.4 to 31.2 ms for the 205 chunks (three runs) | `chunk_*_ms` of the probe summary |
| The same with erosion off (draw table absent) | mean 0.074 to 0.075 ms, median 0.059 ms, p95 0.15 ms, max 0.23 ms; 15.3 to 15.4 ms total (two runs). Erosion costs about 0.05 to 0.07 ms per chunk | probe with `--erosion off` |
| Opening the world (map folders, every cell header, tile definitions, erosion start) | 0.22 to 0.26 s | `world_open_seconds` |
| Share of objects with attached sprites | 24.4 percent of all objects (5,360 of 21,967; 7,011 attached sprites in all, 1.31 per such object); 25.4 percent of the map's own objects (4,749 of 18,715) | `objects_with_attached_share`, `map_objects_with_attached_share`. With erosion off: 21.6 percent (4,749 of 21,967) |
| Squares and objects of the sample | 15,512 squares, 21,967 objects (3,252 made by erosion, 243 in special lists), 1.42 objects per square | probe summary |
| Resident memory of the first storage | about 91 bytes per object (1.999 MB for 21,967 objects) with the counting allocator; the arena of section 3.2 is 22.9 bytes per object in the spike | `live_bytes_per_object` |
| Loaded chunks per player | not measured by this step; the oracle gives 169 (13 by 13 chunks around each connected bot, `docs/design/native-subsystems.md` thread census; `spec/sim/oracle-capabilities.md` O5), and the stock server wrote 576 chunk files for one bot (13 by 13 plus the spawn-region area, `spec/save/chunk-files.md`). At 0.14 ms a chunk, making a player's 169 chunks costs about 24 ms of creation time on this machine, so no on-disk chunk cache is needed for scene starts (section 3.5) | oracle documents cited |

Reading of the numbers. (1) Chunk creation is cheap compared with loading: making all 169 chunks of a player costs less than two frames at 60 per
second, so the design's answer to question 5 (create doors and windows as packed elements, promote on first touch) is not forced by creation
cost; it is forced by resident bytes. (2) A quarter of the objects carry attached sprites (window frames, wall and floor overlays, counter tops,
erosion plant pictures), so the per-chunk side table of section 3.2 is not a rare path; the open question 3 stays as recommended (side table,
promotion for objects that need attached sprites and inert state), and the element layout is not frozen until W7 measures the table's size
(1.31 sprites per attached object). (3) The cost of placement at world start is still unmeasured (step W6).

Not measured and therefore not claimed: the cost of placement at world start (W6), the chunk table lookup cost (W7), and the loaded-chunk count of
our own sim.

Measured by step W6 (2026-11-04, implementer; `cargo run --release -p pz-world --example world_probe -- [--gate .local/engine/world_gate/baseline-a | --sample placements] [--basements off] [--erosion off]`, output `.local/engine/world_probe/w6_*.json`). The machine was busy again (load average 15 to 17 on 32 threads): ceilings, not tuned figures. Two samples: the 205 chunks of the gate (few touch a stamp) and the 1,553 chunks that the 785 placements reach (box widened one east and south, the chunks stamping writes into).

| Measurement | Result | How |
|---|---|---|
| Placement at world start (whole map, seed `pzr`) | reading `basements.lua`, the 455 `Basement` zones of `objects.lua` and the 423 stamp files: 0.39 to 0.50 s (ten runs); of that reading `basements.lua` and the stamp files and building the catalog takes about 9 ms (one timed run) and the rest is parsing the 4 MB `objects.lua` zone file, so the zone reader is the cost; drawing the 785 placements: 13 to 22 ms | `placement_seconds` of the probe (`BasementPlan::load`, then `place`) |
| Opening the world (map folders, headers, tile definitions, erosion start) without and with placement | 0.18 to 0.28 s without, 0.60 to 0.68 s with (the build runs the plan once: the same 0.4 s; making the buildings, B7, is not visible beside it) | `world_open_seconds`, `--basements off` against default |
| Chunk creation on the gate sample, erosion on | 205 chunks: mean 0.126 ms without placement, 0.128 to 0.130 with it (26.0 ms against 26.2 to 26.6 ms in all); 227 more objects (21,967 to 22,194) | gate sample, three runs with, one without |
| Chunk creation on the chunks placements reach, erosion on | 1,553 chunks: mean 0.226 to 0.233 ms without stamps, 0.233 to 0.254 with (350 to 361 ms against 362 to 395 ms in all), median 0.216 to 0.219 against 0.225 to 0.246; 294,730 objects without, 341,105 with (46,375 more) | `--sample placements`, two runs each |
| The same with erosion off | mean 0.171 to 0.183 ms without stamps, 0.199 to 0.227 with: stamping costs about 0.03 to 0.04 ms per stamped chunk (roughly 20 percent of a chunk) | `--erosion off` |

Reading of the W6 numbers. (1) The stamping cost is small beside what a player's 169 chunks cost (a few ms), and the world open grows by about 0.4 s, nearly all of it the zone file parse in `pz-data-maps` (a candidate for the zone-registration work: the same file is read once for all zones, not once per feature, when a zones layer exists). (2) A cache of placement per seed is not needed: drawing takes 14 ms. (3) The numbers do not include the stamp indexes, which are built for the (about 200) distinct stamps the placements use, not for all 423.

Measured by step W7 (2026-11-05, implementer; `cargo run --release -p pz-world --example world_probe -- --gate .local/engine/world_gate/pre-w7` and `--sample placements`, default output `.local/engine/world_probe/chunks.json`). The probe now also times reading and hashes the content: `reading.lookup_ns_per_square` (`view.square(pos)` through `&dyn WorldView` for every square of the sample, then `object_count`), `reading.lookup_and_walk_ns_per_object` (the same plus a walk over each square's objects, per object), `chunk_table_bytes` (the chunks' own tables) and `content_sha256` (position, flags, room, and for every object sprite, kind, flags and attached sprites, in reading order, plus the sky-open mask). The machine was busy again (load average 16 to 19 on 32 threads), so the times are ceilings and vary from run to run; the first storage was measured the same way on the same tree earlier in the same session, with the same sample files (the 176-shot capture `pre-w7` of the world gate). The byte counts do not vary.

| Measurement | Before (ordered map, `Vec` per square) | After (chunk arena) | How |
|---|---|---|---|
| Content of the sample | `c286be90f638` (205 gate chunks), `fa40c5ee5a39` (1,553 placement chunks) | the same hashes | `content_sha256`, first 12 hex digits |
| Resident memory per object, gate sample (205 chunks, 22,194 objects, 15,642 squares) | 91.0 bytes (2.02 MB) | 31.1 bytes (0.689 MB); the chunks' own tables 26.4 bytes per object | counting allocator over `ensure_area`; `chunk_table_bytes` |
| Resident memory per object, placement sample (1,553 chunks, 341,105 objects, 213,302 squares) | 84.5 bytes | 29.8 bytes; tables 28.2 | same |
| Where the table bytes go (gate sample) | | 22,194 elements of 12 bytes = 266 KB; 7,127 attached sprites of 4 bytes = 28 KB (24.6 percent of objects carry some, 1.3 sprites each); the rest is the level slabs (904 bytes for each level of each chunk, however few squares it has) and the room tables | arithmetic from the counts and the figure above |
| Lookup of a square through `&dyn WorldView` (chunk table, then slab) | 29.4 to 30.2 ns per square (gate), 51.2 to 52.8 (placements) | 10.5 to 16.2 (gate, five runs), 15.1 to 17.3 (placements) | `reading.lookup_ns_per_square`, median of 9 passes over the sample |
| Lookup plus walk of the objects, per object | 25.5 to 26.3 ns (gate), 45.2 to 45.7 (placements) | 11.0 to 15.8 (gate), 14.5 to 15.6 (placements) | `reading.lookup_and_walk_ns_per_object` |
| Chunk creation, erosion on, gate sample | mean 0.130 to 0.145 ms, median 0.130 to 0.135, p95 0.22 to 0.27 | mean 0.128 to 0.205 ms (best runs 0.128 to 0.137), median 0.127 to 0.203, p95 0.22 to 0.36 | `chunk_*_ms`; within the noise of the load: the packing into the arena costs about as much as the `Vec`s it replaces |
| Chunk creation, placement sample | mean 0.230 to 0.354 ms, median 0.219 to 0.276 | mean 0.250 to 0.273, median 0.237 to 0.247 | same |

Reading of the W7 numbers. (1) The arena takes a third of the bytes per object (91 to 31, 84.5 to 29.8), where the design's arithmetic gave 22.9 at the spike's three objects per square: this world has 1.42 objects per square and a level slab is 904 bytes however empty, so the slabs, not the elements, are now the largest part. A sparse-slab layout (a smaller slab for a level with few squares) is the next step if the byte count matters; not needed yet. (2) A lookup is two to three times faster and a walk about twice, because a square is an index into an array and its objects are contiguous 12-byte records; the ordered map's pointer chasing is gone; what is left is the ordered chunk table and the trait-object call. (3) Creation time did not move beyond the noise, so chunk making stays about 0.13 ms and a player's 169 chunks stay near 24 ms (section 8, W2). (4) The attached table is 1.3 bytes per object (arithmetic), so the side table of open question 3 is cheap; the layout is frozen as built.

Measured by step W10 (2026-11-05, implementer; `cargo run --release -p pz-world --example world_probe -- --gate .local/engine/world_gate/pre-w10` three times and `--sample placements` once; the probe now ends with `editing`, which edits the loaded sample, so it runs after everything else is hashed and timed). The machine was busy (load average 17 to 18 on 32 threads): ceilings. The 2,000 squares used are the first 2,000 of the sample that hold an object.

| Measurement | Result | How |
|---|---|---|
| Content of the sample, after the change of the sky-open mask to two masks | `c286be90f638` (205 gate chunks) and `fa40c5ee5a39` (1,553 placement chunks): equal to W7's, so flags, rooms, objects, attached sprites and the sky-open mask of every square are unchanged | `content_sha256` |
| Resident memory per object | gate sample 32.0 bytes (31.1 before), placement sample 30.2 (29.8 before); the chunks' own tables are unchanged at 26.4 and 28.2; the rest is the larger `Chunk` value (two masks, the dirty bit, the promoted table's two `Vec`s: about 70 bytes a chunk) | counting allocator |
| Lookup through `&dyn WorldView` | 10.2 to 15.7 ns per square (gate), unchanged within the noise | `reading.lookup_ns_per_square` |
| Chunk creation | mean 0.129 to 0.199 ms (gate sample), unchanged within the noise | `chunk_mean_ms` |
| Place an object at the end of a square, or take it out again (per edit, `WorldEditor`) | 377 to 488 ns steady (the first pass, which moves each list out of its exact bulk room, 388 to 579) | `editing.place_or_remove_*_ns` |
| The same placement recorded in a `WorldCommands` and applied | 454 to 925 ns per edit | `editing.place_through_commands_ns` |
| Promote the first object of a square (spawns an entity) | 56 to 89 ns | `editing.promote_ns` |
| Set the state of an already promoted object | 35 to 50 ns | `editing.set_state_ns` |
| `TileCatalog::facts(sprite)` | 144 ns a call (a temporary loop in the probe, removed): it recomputes the facts from the sprite definition each time | explains the edit figures |

Reading of the W10 numbers. (1) Promotion and state changes are cheap (tens of nanoseconds), as the entity-store spike measured. (2) A list edit costs 380 to 490 ns, not the spike's 10 to 65, because every edit works the square's flags out again from the whole list and each object costs one `TileCatalog::facts` call of 144 ns (two or three objects per square). The fix is a cache of facts by sprite id that the map rules' window changes (map-files O5, `TileCatalog::table_mut`) invalidate; it was left for W11 and is done there (deviation 17 g, measurements below: 28 ns an edit). At 400 ns an edit, 10,000 edits in a tick would cost 4 ms. (3) The sky-open update costs nothing on level 0 and one scan of the column's higher levels on an edit at level 1 or above. (4) `place_object` leaves the removed object's attached run in the chunk's append-only table when an object that had attached sprites is removed; the table is not compacted (a long game that places and removes decorated objects in one chunk grows it; the save layer's chunk rebuild is the place to compact).

### W11 measurements (2026-11-05, release build, load average about 20)

| Quantity | Measured | Source |
|---|---|---|
| Golden chunk files loaded | 1,344 of 1,344 (s1 576, s2 384, s2a 384), 95,344 squares; each file decoded with the oracle's item kinds equals the decode with the script-derived kinds | `tests/saved_chunks.rs` |
| Loaded world against the decoded files | content hashes equal in all three worlds (SHA-256 over chunk, level span, square place, object count and for each object picture name, special flag and attached names; first 16 hex digits 38a840e6944b7745, 3947969308a95baf, 173652cd87167d24); object kinds by class equal | same |
| Rooms and flags | room of every square of s1 (40,659 squares) equals the map's; flags equal after each square's last object is taken out and put back through `WorldEditor` | same |
| Saved placement files | 61 of 61 worlds built from `BasementSource::SavedFile` have the codec's placements | same |
| Opening a save (dictionary, item scripts, kind table) | 52 ms | test timing |
| World build over a save (map folders, tiles, placement file, kind table) | 246 to 265 ms | test timing |
| Loading saved chunks | 576 chunks 18.6 ms, 384 chunks 13.8 and 11.6 ms: 30 to 36 microseconds a chunk, about 0.5 microseconds a square | test timing |
| Edit cost with the facts cache | place or remove an object 28 ns steady (35 ns first touch), through `WorldCommands` 28 ns; was 377 to 488 ns (a factor of 13 to 17); promote 54 ns and set state 35 ns unchanged | `world_probe` `editing.*` |
| Content hashes of the samples | `c286be90f638` (205 gate chunks) and `fa40c5ee5a39` (1,553 placement chunks), equal to W7 and W10 | `content_sha256` |
| Chunk creation | mean 0.108 ms (gate sample; 0.129 to 0.199 before, noise) | `chunk_mean_ms` |
| Gate | `world_gate.py compare pre-w11 post-w11` 342 shots, 0 differ | gate |

### Wall rule measurements (2026-11-05, implementer, step "wall bits per square")

| Quantity | Measured | Source |
|---|---|---|
| Content hashes of the samples | gate sample `c286be90f638` to `b885c91c4194` (8 of 15,642 squares changed), placement sample `fa40c5ee5a39` to `a4e6f347699e` (43 of 213,302 squares changed); only the `NORTH_WALL` and `WEST_WALL` bits changed, no `*_WALL_LIKE` bit in either sample | `world_probe --gate` and `--sample placements`, `content_sha256` |
| Gate sample, the 8 squares | all now block the north edge (were open): x 10627 and 10628 at y 9307, 9312, 9316, 9321: `construction_01_46`/`_47` (collide, transparent and cut north) beside `industry_railroad_05_30`/`_31` (a bare cut piece with the door property); the case `n_CU` of `walls_cases.tsv` | per-square old-rule comparison, temporary code in the probe, removed |
| Placement sample, the 43 squares | 27 north and 16 west edges that blocked now pass: stair towers (basement and upper-floor stair stamps) whose two or three `fixtures_railings_01_*` tiles on one square the old rule closed (one collide-only railing plus one collide-and-transparent railing); the cases `n_KC`, `n_KT`, `w_KC`, `w_R` | same |
| World gate | `world_gate.py compare pre-walls post-walls2`: 342 shots, 0 differ (pictures and squares files); render_scene, render_projection and client_window pass at unchanged limits | gate |
| Vision harness | levels family could-see 98.59 to 98.99 percent of 1,281 squares (can-see 99.33 unchanged); other families unchanged (old36 98.20/97.82, doors 97.89/97.87, fences 99.26/99.87, state 99.41/99.83, diag 96.45/98.41, server 27) | `python3 tools/parity.py run vision --fresh` |

