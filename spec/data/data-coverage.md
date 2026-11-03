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
| `AnimSets/`, `actiongroups/`, `animstates/` | 2973 + 3258 + 3 xml | XML state machines, includes/extends | engine | P1 | anim-sets: partial (inheritance rules X1 to X6 need a confirming observation; QUESTIONS) |
| `animscript/combat.xml`, `animstates/*`, `animsold/*.txt` (400), `Bob_Sprint.txt` | 1 + 3 + 400 + 1 | legacy text animation/state data | **unused** (nothing loads them) | P3 | [misc-formats](misc-formats.md): inventory only |
| `clothing/clothing.xml`, `clothing/clothingItems/*.xml`, `clothingDecals*` | 1 + 1795 + 60 + 1 | XML outfits, clothing item assets, decals | engine (outfit manager, clothing items, decals) | P1 | done: [clothing-outfits](clothing-outfits.md) (27,108 + 751 expectations, dressing distributions at 5 sigma); engine side and harness `data_appearance` done (20,177 expectations, 0 differences); zombie outfit pickers and mask folders source only |
| `hairStyles/hairStyles.xml`, `beardStyles.xml`, `voiceStyles/voiceStyles.xml` | 3 | XML | engine | P1 | done: [hair-voice](hair-voice.md) (91 hair, 10 beard, 9 voice styles reproduced); engine side and harness `data_appearance` done |
| `fileGuidTable.xml` | 1 (7182 lines) | XML path to GUID table | engine | P1 | done (item-derived-properties) |
| `lua/shared/Translate/<lang>/*.json` and `language.json`, `glossary.tbx` | 29 languages, 1279 files, 44 in EN | JSON key to text tables, per-prefix table routing | engine (translator) | P1 | done: [translations](translations.md) (98,965 lookups in 7 languages equal to a reference reader; lenient JSON forms; mod override order) |
| `radio/RadioData.xml` | 1 (15455 lines) | XML channels, broadcasts, lines | engine (radio) | P2 | done: [radio-data](radio-data.md) (18 stock channels, 12,518 lines equal to the XML; 226-channel fixture; failure and draw rules); airing and effect codes not specified |
| `maps/<map>/` (map.info, objects.lua, spawnpoints.lua, ...), `binmap/*.pzby`, `basement_access/*.pzby` | 17169 files | mixed: text, Lua tables, binary | engine + Lua | P1 | map-files, map-extras: done |
| `tile_definitions/*.tiles` + `.txt`, `texturepacks/*.pack`, `seams.txt`, `seating.txt`, `spriteModels.txt`, `tileGeometry.txt`, `tileDepthTextureAssignments.txt` | 7 + 7, 15, 4 text files | binary tile definitions, texture packs, text tables with `VERSION` | engine | P1 | tile-definitions, texture-packs: done |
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
| `ZombiesZoneDefinition`, `VehicleZoneDistribution`, `RanchZoneDefinitions`, `MigrationGroupDefinitions`, `HutchDefinitions` | shared/..., server/... (zone definitions) | zone and population code | P1 | todo (zone spec: map-extras covers the map files, not these tables) |
| `HairOutfitDefinitions`, `UnderwearDefinition`, `ClothingSelectionDefinitions`, `DefaultClothing`, `MakeUpDefinitions` | shared/Definitions | outfit code | P1 | read by the dressing rules of clothing-outfits (the engine reads `DefaultClothing`, `HairOutfitDefinitions`, `BodyLocations`; the tables themselves are Lua data run unmodified) |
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
   `pz-data`, 2026-11-03).
3. The registered kinds `itemConfig`, `spriteModel` (script) and the xui layout family: unused in stock, named only.
4. External formats: decide the importer crates (meshes `.X`/FBX/glTF, AngelCode fonts, FMOD banks, Bink video).
5. The FMOD event list inside the sound banks (no server view; needs extraction tooling).
