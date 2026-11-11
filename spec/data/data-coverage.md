# Data coverage: every file group the game reads at load, and what is specified

Ledger id: data.coverage.001 (a survey, not a behaviour)        Date: 2026-11-03        Pinned build: 42.22
Owner goal: `pz-data` ported fully; this table lists every group of files under the install's `media/` (and the Lua-defined
tables the engine reads) with its count, format, **who reads it** (engine = Java code; Lua = the shipped Lua, which our Lua
runtime runs unmodified; both), and the **spec status**. Counts are from the install of 2026-11-03 (class A, counts and names
only). "Spec" names the file under `spec/data/` (or `spec/protocol/`, `spec/render/`); "oracle" says how the rules are checked.
Priority: P1 needed by an early milestone or by many mods, P2 needed for a complete port, P3 inventory only or external format.

Status words: **done** = specified with oracle evidence and a harness or checker; **source** = specified from the decompiled
source only (marked in the spec); **partial** = some rules specified; **todo** = nothing yet; **external** = the format is a public
one read through a library (listed so that nobody searches for a spec).

## 1. Script blocks (`media/scripts`, 1004 files, 25 block kinds)

A fresh survey of 2026-11-03 (generic block reading of all 1004 files) gives exactly the kinds and counts of
[script-kinds](script-kinds.md): `item` 5105, `model` 3848, `sound` 3596, `craftRecipe` 965, `xuiSkin` 254, `vehicle` 241,
`entity` 219, `timedAction` 119, `character_trait_definition` 97, `physicsShape` 90, `template vehicle` 77, `animationsMesh` 75,
`ragdoll` 66, `evolvedrecipe` 63, `fluid` 61, `mannequin` 30, `fixing` 29, `character_profession_definition` 25,
`physicsHitReaction` 10, `clock` 8, `energy` 7, `soundTimeline` 5, `vehicleEngineRPM` 4, `animation` 2, `xuiConfig` 1; one module
(`Base`) in every file; no file outside `.txt`. **No kind is missing from the survey.**

| Kind | Reader | Spec | Status |
|---|---|---|---|
| item | engine | item-scripts, item-derived-properties | done |
| model, animationsMesh, physicsShape, clock, vehicleEngineRPM, animation | engine | models; small-kinds | models done; the others source |
| sound, soundTimeline | engine | sounds; small-kinds | done |
| craftRecipe, entity CraftRecipe, itemMapper | engine | craft-recipes | done |
| evolvedrecipe, fixing, timedAction | engine | evolved-recipes, fixing, timed-actions | done |
| fluid, energy | engine | fluids | done |
| vehicle, template vehicle | engine | vehicles | done |
| trait, profession, mannequin | engine | character-definitions, small-kinds | done |
| ragdoll, physicsHitReaction | engine | **ragdolls** (new) | done for registration and reading, physics source |
| xuiSkin, xuiConfig | engine | **xui-skins** (new) | done |
| entity (all components) | engine | **entity-components** (new) | done; Resources, SpriteOverlayConfig, CraftBenchSounds source |

### Registered kinds with no stock block (a mod may use them)

Registered by the game, zero stock blocks, so no oracle data other than invented scripts. Mods (especially B41 ones) use
`recipe`. Status after this session: see the last column.

| Kind | What it is | Priority | Status |
|---|---|---|---|
| `recipe` | legacy (B41) recipe blocks, still read | P1 (mod compatibility) | see data.scripts.legacy.001 in the ledger |
| `uniquerecipe` | legacy unique recipes | P3 | see ledger |
| `itemFilter`, `fluidFilter`, `stringList` | named filters/lists used by recipes and components | P2 | see ledger |
| `itemConfig` | item configurator: random generation of items per container/type | P2 | see ledger |
| `spriteModel` (script kind; not the file `spriteModels.txt`) | per sprite model | P3 | see ledger |
| `xuiLayout`, `xuiStyle`, `xuiDefaultStyle`, `xuiGlobalColors` | widget layout scripts for the client UI toolkit | P3 (client only, no stock) | named only |
| `template entity`, `entityComponent` | entity templates (E32: copy nothing), component pseudo-kind | P2 | entity-components N4 |

## 2. Other data files of `media/` (not scripts, not maps, not textures)

| Group (path under `media/`) | Count | Format | Reader | Priority | Spec / status |
|---|---|---|---|---|---|
| `AnimSets/`, `actiongroups/`, `animstates/` | 2973 + 3258 + 3 xml | XML state machines, includes/extends | engine | P1 | anim-sets: specified (2026-11-04): inheritance X1 to X4 confirmed by oracle E55 through the street file (same routine); X5, X6, file ids and the trees themselves source only (no oracle view of the trees); state evaluation is phase 5 |
| `animscript/combat.xml`, `animstates/*`, `animsold/*.txt` (400), `Bob_Sprint.txt` | 1 + 3 + 400 + 1 | legacy text animation/state data | **unused** (nothing loads them) | P3 | [misc-formats](misc-formats.md): inventory only |
| `clothing/clothing.xml`, `clothing/clothingItems/*.xml`, `clothingDecals*` | 1 + 1795 + 60 + 1 | XML outfits, clothing item assets, decals | engine (outfit manager, clothing items, decals) | P1 | done: [clothing-outfits](clothing-outfits.md) (27,108 + 751 expectations, dressing distributions at 5 sigma); engine side and harness `data_appearance` done (20,177 expectations, 0 differences); zombie outfit pickers and mask folders source only |
| `hairStyles/hairStyles.xml`, `beardStyles.xml`, `voiceStyles/voiceStyles.xml` | 3 | XML | engine | P1 | done: [hair-voice](hair-voice.md) (91 hair, 10 beard, 9 voice styles reproduced); engine side and harness `data_appearance` done |
| `fileGuidTable.xml` | 1 (7182 lines) | XML path to GUID table | engine | P1 | done (item-derived-properties) |
| `lua/shared/Translate/<lang>/*.json` and `language.json`, `glossary.tbx` | 29 languages, 1279 files, 44 in EN | JSON key to text tables, per-prefix table routing | engine (translator) | P1 | done: [translations](translations.md) (98,965 lookups in 7 languages equal to a reference reader; lenient JSON forms; mod override order) |
| `radio/RadioData.xml` | 1 (15455 lines) | XML channels, broadcasts, lines | engine (radio) | P2 | done: [radio-data](radio-data.md) (18 stock channels, 12,518 lines equal to the XML; 226-channel fixture; failure and draw rules); airing and effect codes not specified |
| `maps/<map>/` (map.info, objects.lua, spawnpoints.lua, ...), `binmap/*.pzby`, `basement_access/*.pzby` | 17169 files | mixed: text, Lua tables, binary | engine + Lua | P1 | map-files: done and verified (harness `map_files`). map-extras: engine side and harness `map_extras` done for the zone tables and the plain zone list, streets, spawn points and regions, stamps, `basements.lua`, placement rules and the saved placement file, the world map vector files and the collision summaries; 2026-11-04 spec pass: basement placement, merging and stamping (B6 to B9) are exact and oracle-confirmed (E51, E52; engine to follow the spec), the SpawnPoint option and the spawn draw (S4, E56), world map XML form, pyramids and annotations (V3 to V5) and biome images and the generation override (G1, G2) are written from source (client or later-spec items); open: zone routing into the world's other lists (Lua runtime) |
| `tile_definitions/*.tiles` + `.txt`, `texturepacks/*.pack`, `seams.txt`, `seating.txt`, `spriteModels.txt`, `tileGeometry.txt`, `tileDepthTextureAssignments.txt` | 7 + 7, 15, 4 text files | binary tile definitions, texture packs, text tables with `VERSION` | engine | P1 | tile-definitions, texture-packs: done; the five companion files: specified 2026-11-04 (tile-definitions C1 to C9; E53 compares every tile of the stock files; seating is read by the server, the other four by the client) |
| `scripts/` (all kinds) | 1004 | script blocks | engine | P1 | section 1 |
| mods: `mod.info`, `Mod.json`, `workshop.txt`, `42/` and `common/` folders, Lua file order | n/a | key=value lines (substring tests), JSON, folder layout | engine (mod manager) | P1 | done: [mods-layout](mods-layout.md) (mod.info quirks, version folder choice, require order, Lua override position; reference reader equals the game on 56 checks) |
| `effects/bullet_tracer_effect_*.txt` | 8 | `Key=Value` with `# value` comment lines, `Version=1` | engine (bullet tracer effects; server reads them while resolving item scripts) | P2 | done: [misc-formats](misc-formats.md) (24 keys; defaults for ammo without a file source only) |
| `SpritePaddingSettings.xml` | 1 | XML floats | engine (old floor renderer only; the default renderer ignores it) | P2 | done: misc-formats (stock values checked; use source only) |
| `items/items.xml` | 1 | XML (legacy item model table, 4 entries) | **unused** | P3 | misc-formats: inventory only (14 records) |
| `WorkshopTags.txt` | 1 | one tag per line | engine (Steam workshop item form; Lua-visible `getAllowedTags`) | P3 | done: misc-formats (31 tags measured) |
| `profanity/Dictionary.txt`, `replacements.txt`, `locales/` | 2 + dir | word list; `char=char` map | engine (profanity filter reads `locales/*.txt`; `Dictionary.txt` and `replacements.txt` are unused) | P3 | done: misc-formats (3,748 inputs, 0 differences; mods can replace the list) |
| `gamecontrollerdb.txt` | 1 | SDL GameControllerDB (public format) | engine (controllers) | P3 | external; cited (misc-formats) |
| `fonts/*.fnt` (185), `font/*.fnt`, `mainfont*.fnt`, `zombiefont*.fnt`, `fonts/*.txt`, `*.bmfc` | ~230 | AngelCode BMFont text/XML + PNG pages | engine (text manager; per-language `fonts/<LANG>/fonts.txt`) | P2 | done for the tables and the 198 `.fnt` files (22 stock checks); metrics and search order source only (client) |
| `models/*.txt` (46), `Bob_Sprint.txt`, `models_X/` (~7,000), `anims_X/` (2,232) | ~9,300 | legacy text meshes, DirectX `.X`, FBX, glTF, Blender | engine (model loader via a library) | P2 | external formats; which file each model script names is models.md; mesh decoding to be done by an importer crate |
| `shaders/*.vert|frag|glsl|h` | 196 | GLSL source | engine (renderer; 5 programs are never built) | P2 | misc-formats: file inventory, includes (54) and the unbuilt list; shader semantics belong to the render specs |
| `sound/*.bank`, `*.sfk`, loose `*.wav` `*.ogg`; `music/*.ogg`; `videos/*.bik` | 684 + 39 + 115 | FMOD banks, audio, Bink video | engine (FMOD / Bink) | P3 | external; names in sounds.md; the FMOD event list inside the banks is not extracted (no server view) |
| `textures/`, `ui/`, `depthmaps/`, `heightmaps/`, `lightmaps/`, `gibs/`, `inventory/`, `launcher/`, `newuitests/`, `geomTextures/` and the loose `.png` at the top | ~8,000 png | PNG | engine (render) | P3 | external; naming conventions in texture-packs and tile-definitions |
| `luaexamples/` | 13 | Lua examples | not loaded | P3 | none (not read) |
| `binary.dat` | 1 | bundle of 30 Ogg streams (u32 count, u64 offsets) | not named by the engine or Lua | P3 | misc-formats: layout only |

## 3. Lua-defined data the engine reads (shipped Lua tables)

The shipped Lua defines these tables and the Java code reads them through the Lua runtime; our Lua runtime runs the Lua
unmodified, so the *format* is the table schema each reader expects. The behaviour using the data (loot rolls, zone spawns)
belongs to gameplay specs. None is specified yet; the reader list comes from the engine's calls (names only).

| Table (global) | Source files (under `media/lua`) | Engine reader | Priority | Status |
|---|---|---|---|---|
| `SuburbsDistributions`, `ProceduralDistributions`, `VehicleDistributions`, `Distributions` | server/Items/Distribution*.lua, ProceduralDistributions.lua, SuburbsDistributions.lua, shared/Vehicles | item picker (loot) | P1 (loot) | todo (gameplay.loot spec) |
| `SandboxVars` presets, `Apocalypse` ... `SixMonthsLater` | shared/Sandbox/*.lua | sandbox options | P1 | done: [sandbox-options](sandbox-options.md) + tsv (269 options, 5 presets reproduced), data.options.sandbox.001 |
| `SpawnRegions` | shared/SpawnRegions.lua | server settings / spawn regions | P1 | done: [server-options](server-options.md) (generated spawnregions/spawnpoints files, loader result) |
| `ZombiesZoneDefinition`, `VehicleZoneDistribution`, `RanchZoneDefinitions`, `MigrationGroupDefinitions`, `HutchDefinitions` | shared/..., server/... (zone definitions) | zone and population code | P1 | waits on the Lua runtime (phase 6): the tables are Lua data run unmodified; map-extras and harness `map_extras` cover the map files and the plain zone list, not these tables or the zone routing |
| `HairOutfitDefinitions`, `UnderwearDefinition`, `ClothingSelectionDefinitions`, `DefaultClothing` | shared/Definitions | outfit code | P1 | read by the dressing rules of clothing-outfits (the engine reads `DefaultClothing`, `HairOutfitDefinitions`, `BodyLocations`; the tables themselves are Lua data run unmodified) |
| `MakeUpDefinitions` | shared/Definitions | the make-up window and the apply action (shipped Lua only) | P2 | **not read by any engine rule and not by the outfit code**: the table (4 categories, 27 make-up entries each naming a clothing item) is run unmodified and read by the interface Lua only; the engine's part of make-up is a worn clothing item with no mesh at one of four body locations (models-materials MM19 to MM30) |
| `SmashedCarDefinitions`, `StashDescriptions`, `ContainerButtonIcons`, `NoContainerFillRooms`, `WeaponUpgrades` | shared/Definitions, shared/StashDescriptions | various | P2 | todo |
| Foraging (`forageDefinitions`, categories, skills, zones), erosion (`client/erosion`), farming, fishing | shared/Foraging, client/erosion, shared/Farming, shared/Fishing | Lua only (the Java side exposes the API) | P2 | none needed for the data (Lua runs it); behaviours via the Lua API specs |
| `SoundBanks` | shared/SoundBanks/SoundBanks.lua | runs as shared Lua, defines globals nothing reads | P3 | inventory only (misc-formats) |
| Radio definitions (`RadioCom`), recorded media, print media | shared/RadioCom, shared/RecordedMedia, shared/PrintMedia | radio / media code | P2 | radio-data.md covers what the radio reader consumes; airing and effect codes live in shipped Lua (not specified) |

## 3b. Option tables (done)

| Table | Spec | Status |
|---|---|---|
| Sandbox options (269) and presets, `SandboxVars` file, `map_sand.bin`, mod `sandbox-options.txt` | sandbox-options.md, sandbox-options.tsv | done (325 + 5x269 expectations) |
| Server options (144) and `<server>.ini`, start-up flags | server-options.md, server-options.tsv | done (31 expectations) |
| Client options (157 `options.ini` keys) | client-options.md, client-options.tsv | done for ranges (55 options); graphical-client-only keys source |

## 4. Other tables

| Table | Where | Kind | Status |
|---|---|---|---|
| System colour table (`Colors`: 150-odd named colours, a colour-blind palette) | the engine | constants read by name from UI skins and Lua | oracle-measured: [system-colors.tsv](system-colors.tsv) (done); K14 of xui-skins |
| Perk list, item tags, fluid colours | the engine | measured tables | done (perks.tsv, item-tag-hashes.tsv, fluid-colors.tsv) |
| Packet type ids | the engine | protocol | done (spec/protocol) |
| Save formats (`map_*.bin`, `players.db`, `vehicles.db`, chunk data, `map_meta.bin`, `Sandbox`, `server.ini` outputs) | write by the game | formats the game also reads back | not in this track: step 5.x (saves) |

## Order of work from here

Done in this session (2026-11-03): ragdolls, physics hit reactions, UI skins, entity components, the legacy/filter kinds,
clothing, outfits, decals, hair, beard, voice styles, translations, radio data, sandbox/server/client options, mods layout,
the small formats (misc-formats), system colours. Still open, highest value first:

1. Loot distribution tables and the zone/population tables (section 3, P1): they decide what the world contains. They are
   Lua tables the engine reads; the spec is the table schema plus the loot/zone behaviour (gameplay specs).
2. Animation set confirmation (anim-sets X1 to X6, QUESTIONS). The harnesses named in the new specs are built and pass
   (`data_appearance`, `data_translations`, `data_radio`, `data_options`, `data_misc_formats`, `data_mods`; engine side in
   `pz-data` and the crates split from it, 2026-11-03).
3. The registered kinds `itemConfig`, `spriteModel` (script) and the xui layout family: unused in stock, named only.
4. External formats: decide the importer crates (meshes `.X`/FBX/glTF, AngelCode fonts, FMOD banks, Bink video).
5. The FMOD event list inside the sound banks (no server view; needs extraction tooling).

## Final inventory of the data track (2026-11-03, implementer after the map extras and the extra harness cases)

Ledger area `data`: 59 rows verified, 8 implemented, 1 specified, 8 unspecified (of 76). The engine side of every format
and table the game reads from files is done and compared by an exact harness (19 harnesses in `tools/parity`, all
passing with no deferral except the three accepted ones recorded in `spec/QUESTIONS.md`: tile properties L3 and L4, trait
and profession descriptions). What remains is listed here; nothing else in the data track is open.

### Done on the engine side, with a harness

Script kinds (`data_items`, `data_fluids`, `data_recipes`, `data_scripts`, `data_legacy_kinds`), tile definitions and
texture packs (`data_tiles`, `data_texturepacks`), maps: folders, headers, squares, rooms and buildings, objects of new
chunks (`map_files`); map extras: zone tables and the plain zone list, street zones, spawn points and regions, basement
stamps, definitions, locations, placement rules and the saved placement file, world map vector files, collision
summaries (`map_extras`); options (`data_options`), translations, radio, mods, small formats, appearance, system colours
(`data_translations`, `data_radio`, `data_mods`, `data_misc_formats`, `data_appearance`, `data_colors`).

### Rows that stay at `implemented` (engine code exists; the rest needs something else)

| Row | What is left | What it waits for |
|---|---|---|
| data.maps.zones.001 | Routing of entries into the vehicle, animal, mannequin, water, basement, world-generation and room tone lists; cutting earlier folders' zones (Z9); repeated vehicle zones (Z10); `getVehicleZoneAt` | Lua runtime (phase 6): the routing is the shipped zone Lua; the owner decided not to invent a routing table (QUESTIONS, 2026-11-03). A `zones_dump` harness over every list runs then |
| data.maps.spawnpoints.001 | Point to square forms and the `unemployed` fallback are unit-tested only; the `SpawnPoint` server option override; the random draw of a player's point | A client or a join packet capture (server-options S3) and the server crate |
| data.maps.basements.001 | Merge of access stamp buildings into the meta grid with cell renumbering (B7); stamping tiles into new chunks (B8) | A saved placement beside an E22-style dump (QUESTIONS), so the merge can be reproduced exactly; B8 needs the same plus the chunk object rules in `pz-world` |
| data.maps.worldmap.001 | Reading the XML form of the world map, folder combination (V4), image pyramids (zip with `pyramid.txt`) and annotations (V5) | The client (no oracle for the in-game map) and a zip reader |
| data.items.api.001 | Lookups by name are unit-tested only (the harness compares the whole list) | The Lua API crate (`pz-lua-api`), where the script manager functions live |
| data.scripts.misc.001 | Ragdoll and physics hit reaction values have no Lua view | Nothing to compare against; source-only values stay as specified |
| data.tiles.lua.001 | Lua-side `set`/`unset` of sprite properties and `getSprite` side effects | `pz-lua-api` |
| data.misc.formats.001 | Fonts, shaders, gamepad database, legacy text meshes, `workshop.txt` | The client crates (renderer, platform); the FMOD event list needs an FMOD view |

### Rows still `unspecified` or `specified`

`data.items.luaflags.001` (flags set by shipped Lua at start-up: Lua runtime), `data.scripts.kinds.001` (block kind
survey, specified), `data.characters.parse.001` (superseded by the verified character-definition rows),
(2026-11-04: `data.tiles.companion.001`, `data.animsets.format.001` and `data.actiongroups.format.001` are now `specified`; see the end of this file)
`gameplay.cooking.evolved.001`, `gameplay.fixing.repair.001`, `gameplay.muscle.strain.001` (gameplay specs, not data).

### Waits for the Lua runtime (phase 6)

- The Lua tables of section 3 that the engine reads: loot distributions, zone and population definitions, stash
  descriptions, smashed car definitions, weapon upgrades, the tables behind `SpawnRegions` helpers and the other shipped
  helpers (`mergeTable` is replicated from observation for the stock point files).
- Zone registration: the routing of `objects.lua`, `regions.lua` and `roomtones.lua` entries into the world's lists,
  the `OnLoadMapZones` order across folders, `registerNavZones`, `registerWorldGenZone` and the other registration
  functions (they are the shipped Lua's; the engine keeps the file readers and the plain list).
- `Basements.getAPIv1()` and its registration calls are run by the small Lua reader of `pz-data-maps` for the stock file; a
  mod's `basements.lua` that uses other shipped functions needs the runtime.
- Trait and profession `getDescription` (tracked as an accepted deferral), tile property `set`/`unset` (L3).

### Open without a runtime dependency (needs a spec or an oracle run, not code)

QUESTIONS.md lists them with the engine's choice: the street zone rules and polyline bounds fitted to E23, the Z5
limits and Z1 entry validity, basement placement rules fitted to 60 saves, the merge and stamping needing a saved
draw, the colour count of 142, old-format map tiles (P8), zombie intensity noise (Z3), animation set inheritance.

## Update 2026-11-04 (spec writer pass on the non-Lua items of the data track)

Specified, with oracle evidence (the implementer builds the engine side and the harness cases named in the specs):

- Basements (data.maps.basements.001, map-extras B4 to B9, quirks Q064 to Q066): placement is exact (a function of the seed
  text, 55 saved worlds and the synthetic run E52 reproduced), the building list and room ids after the merge
  (E51: 9976 building lines, 91,694 room lines, 4065 cell lines, 0 differences), and stamping into new chunks (2217 and
  2423 chunks, 0 differences). The earlier statistical decision can be replaced by exact placement. The engine's fitted
  rules (stair direction, offsets, level count, overlap, access placement) were all right; the level range and the
  one-square location case are now explained (Q064, Q065).
- Zombie intensity noise (data.maps.intensity.noise.001, map-files Z3): exact for three seeds; a function of the seed
  text and the chunk's position and the shipped `zombie_voronoi` table.
- Tile companion files (data.tiles.companion.001, tile-definitions C1 to C9).
- Animation sets and action groups (X1 to X6 refined; X1 to X4 confirmed through the street file by E55).
- Spawn draw and the `SpawnPoint` option (data.maps.spawnpoints.draw.001, map-extras S4; Q067).
- World map XML form, folder combination, pyramids and annotations (V3 to V5), biome images and generation override
  (G1, G2): from source, client or later-spec items; no oracle (no client was run).
- Answers to the engine's fitted street and zone rules (N1, N2, Z1a, Z5, Z7a).

Two corrections to object creation found on the way (map-files O6, O8; Q068). Open after this pass: the shipped Lua
tables and zone routing (phase 6), world generation itself, a client oracle for node selection (`getAnimationDebug()`),
old-format mod map tiles (P8), the colour count of 142.

