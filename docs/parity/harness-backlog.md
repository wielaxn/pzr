# Harness backlog: parity checks and harnesses that do not exist yet

Written 2026-11-05 by a spec writer / researcher session (Track C output; read-only on `crates/`; no commit). Purpose: the owner wants
more parity and harness work available, so later agents can pick a task without more research. Every count has a source in brackets:
a file, a probe run id, or a command. The pinned build is 42.22 (Steam build in `research-lock.json`); per the research rules in
[agent-queue](../plans/agent-queue.md) counts come from the install data and the oracle, not from memory. A count marked **(E)** was
read from the decompiled source (class E) for existence only (names and numbers of things, no rule, no constant) and is
`unconfirmed` until an oracle run repeats it. Class E read: yes, for counts only (events list, exposed class list, console command
names, state and story class files, enum member counts); the provenance note is at the end of this file.

How the file is built (so a cut-off loses little): stage 1 = section 1 (inventory); stage 2 = section 2 (behaviour space with
counts); stage 3 = section 3 (candidate harnesses, with the engine-code split); stage 4 = sections 4 to 9 (cases table against
the 1,760 target, dependency graph, ledger and question changes, method notes, the top 20, provenance). A dated roadmap entry follows each stage.

Terms. **Case** = one scenario with one measured outcome set (as in [sim-coverage](sim-coverage.md)). **Entity case** = a case a
generator makes from one thing in the data (one item, one recipe, one perk). **Oracle feasibility** = what the stock dedicated server
can be made to do from Lua alone (server only), with the protocol bot (bot), needs the stock client (client), or cannot be observed.
**Effort** S = one agent run, M = two or three, L = four or more. **No-engine** = pure oracle recording plus a spec and a Python
reference check (spec-writer or harness-author work; no `crates/` change); **engine** = needs Rust code that does not exist.

## 1. Inventory of what exists (stage 1)

### 1.1 The 25 harnesses in `tools/parity/` (all passed in the runner state of 2026-11-04T21:3x; `.local/parity-runner/state.json`)

Not one of them checks simulation behaviour. All 25 are data, format, protocol-codec or render checks. That is the gap.

| Harness | Tier | What it compares (engine side against) | Size of the comparison [source] |
|---|---|---|---|
| data_items | exact | every item script's Lua-visible properties, 5,092 items [`items_dump`] | 5,092 items; 3 deferred properties, 1 known difference |
| data_recipes | exact | 965 craft recipes + 202 buildable entity recipes, inputs, outputs, mappers [`recipes_dump`] | 1,167 recipe lines + 5,092 item lines |
| data_fluids | exact | 61 fluids, fluid objects, 7 energies [`fluids_dump`] | one line per definition |
| data_scripts | exact | evolved recipes 63, fixing 29, timed actions 118, models 3,845, sounds 3,594, vehicles 241, templates 69, traits 97, professions 25, mannequins 30, ragdolls, entities 219, UI skins, others [`scripts_dump`] | about 8,600 lines; 1 deferral (trait and profession descriptions) |
| data_tiles | exact | 60,871 sprites with 151 property names [`tiles_dump`] | 2 deferrals (L3: 47 sprites edited by shipped Lua, L4: 90 erosion lookups) |
| tiles_companion | exact | `seams`, `seating`, `spriteModels`, `tileGeometry`, `tileDepthTextureAssignments` | 55,618 lines |
| data_texturepacks | exact | texture pack index (names, offsets, sizes) | per sub-texture |
| data_options | exact | 269 sandbox options + 5 presets, 144 server options, client options, save text | 57 cases (`cases.tsv`) |
| data_translations | exact | 29 languages, lookups | 27 cases, 98,965 lookups |
| data_radio | exact + 5 sigma | radio channels, lines | 7 cases, 12,518 lines |
| data_mods | exact | mod folder/`mod.info`/version/require rules on invented mod sets | 2 sets (38 and 29 mods), 56 checks |
| data_misc_formats | exact | profanity, tracer files, padding, workshop tags | 5 cases, 3,748 profanity inputs |
| data_appearance | statistical | clothing, outfits, hair, beard, voice, decals, dressing distributions | 82 cases, 20,177 expectations |
| data_colors | exact | 150-odd system colours | per colour |
| data_erosion | exact | exact erosion rules | 16 cases (square checks A to F) |
| data_legacy_kinds | exact | legacy `recipe`, unique recipes, filters | 22 expectations |
| xml_inherit | exact | animation set and action group XML inheritance | 6,231 files + 600 random chains |
| map_files | exact | map folders, headers, squares, rooms, buildings, objects of new chunks [`map_dump`] | 430,501 lines, 2,701 sampled chunks |
| map_extras | exact | zones, streets, spawn points, regions, stamps, world map, collision summaries | 2,703 street zones and more |
| map_basements | exact | basement placement, merge and stamping | 3 cases, 55 saved worlds |
| map_noise | exact | zombie intensity noise | 4,162,560 values x 3 seeds |
| spawn_draw | statistical | a new player's spawn point | 20,000 draws, 602 bot logins |
| protocol_codec | exact | RakNet layer, envelope, 62 direction/type pairs round trip | 3,727 + 1,886 datagrams |
| render_projection | exact | world-to-screen numbers | 82 points |
| render_scene | free (picture) | offscreen renderer against stock screenshots | 93 shots of 20 scenes |
| render_char_depth | free (rows of the body) | the 3D body against placed objects and real fences and walls, stock against ours | 173 places, 23 classes |

Other checkers (not in the runner): `tests/oracle/<area>/check_*.py` (spec-writer experiments E1 to E56 and the bridge probes b01 to b13),
`tools/oracle/luavm_compare.py` (Lua VM probe battery, 751 probes), `tools/bench/` (benchmarks).

Oracle tools that exist: `tools/oracle/run.py` scenarios `smoke, luavm, items_dump, items_dump_inst, recipes_dump, fluids_dump, scripts_dump,
tiles_dump, map_dump, map_dump_basements, map_basements, world_region, explore` (the `explore` scenario runs any Lua file:
`tests/oracle/bridge/make_probe.sh`); `tools/protocol/bot.py` (a protocol bot that makes the server load a world, 13x13 chunks);
`tools/oracle/screens.py` (stock client screenshots, silenced); `tools/oracle/client_rates.py` (client update and frame rates);
`tools/protocol/capture.py` (proxy capture). Built by another spec-writer session on 2026-11-05, while this file was being written (files untracked at the time):
**the sim oracle driver** `tools/oracle/sim.py` + `tools/oracle_mod/media/lua/server/PzrSim.lua`, with `spec/sim/oracle-capabilities.md` (rules O1 to O13,
limits L1 to L7), `spec/sim/scenario-format.md` (`pzr-sim-scenario/1`: one JSON line per case, steps are Lua API calls; cases in `tests/sim/cases/<area>/`,
generators `tests/sim/gen_<area>.py`), probes `tests/oracle/sim/probes/c1` to `c7`, and ledger `spec/ledger/gameplay.tsv` (4 rows). Its roadmap entry
says sub-items 2 to 4 follow: (2) items and containers (`tests/sim/gen_items.py` and `tests/sim/cases/items/` already exist), (3) body stats and skills,
(4) the scenario generator. `tools/protocol/packets_second.py` (more packet codecs) is also in progress elsewhere. This backlog does not duplicate them:
items that fall in sub-items 2 to 4 are marked **overlap** below and are the entity-case extensions to start after those specs exist.
What the driver changed in this backlog (facts from `oracle-capabilities.md`, measured there): a script-made player on a loaded square next to one bot can be
updated N times in one server update, with the multiplier, clock, day length, sandbox options and the Lua random functions set by the script, so stat, spoilage
and healing rates cost milliseconds, not game time; items and free containers need no world; Java-side rolls cannot be pinned (statistical); an actor the world
itself updates (zombie perception, vehicles, fire, outdoor weather on a character, timed actions through the action queue) is out of its reach (L3), and
timed-action durations are shipped client Lua, not an engine rule (L4).

### 1.2 Ledger by area and status (`spec/ledger/*.tsv`, 470 rows on 2026-11-05 [`awk` over the four files])

| File | Rows | verified | implemented | specified | unspecified |
|---|---|---|---|---|---|
| data.tsv (areas `data` 82, `gameplay` 3) | 85 | 69 | 9 | 2 | 5 (incl. 3 `gameplay.*`) |
| lua.tsv (`lua-api`) | 7 | 0 | 0 | 7 | 0 |
| protocol.tsv (`net` 330, `time` 2) | 332 | 60 | 4 | 11 | 257 |
| render.tsv | 46 | 5 | 16 | 22 | 3 |
| **Total** | **470** | **134** | **29** | **42** | **265** |

There is **no ledger row for any simulation rule** except
three `gameplay.*` rows (evolved-recipe results, fixing repair, muscle strain). No row exists for combat, zombies, population, body
stats, moodles, skills, climate, vehicles driving, animals, farming, loot, fire, electricity, water, navigation or the Lua API classes
(the lua.tsv rows are the bridge, not the 1,044 classes). Section 6 adds them as `unspecified`.

The 257 unspecified protocol rows are 256 `net.packet.NNN` rows (packets not in any capture) plus 1 ownership row. By the packet-id table
(`spec/protocol/packet-ids.tsv`): 303 ids; 68 have a capture basis, 235 are source only (103 handled by server and client, 63 client, 52
server, 7 neither, 10 other forms).

### 1.3 Known differences and deferrals recorded in the harnesses

- data_items: deferred `canBeForaged`, `getForageFocusCategories`, `canSpawnAsLoot` (closes with the shipped Lua on our runtime, plus the
  loot tables); known difference `Base.Antlers_Wall` `getActualWeight` (moveable weight, also closes with the Lua runtime).
- data_recipes: deferred `getInputFluidFilterDisplayName`, `getInputFluidFilterTooltip` (fluid display names), `extra:debugText` (never).
- data_scripts: trait and profession `getDescription` (Lua runtime).
- data_tiles: L3 (47 sprites edited by shipped Lua) and L4 (90 sprites added by erosion lookups).
- Ledger rows stuck at `implemented`: `data.maps.zones.001` (zone routing: needs Lua), `data.maps.spawnpoints.001`, `data.maps.worldmap.001`,
  `data.items.api.001`, `data.scripts.misc.001`, `data.tiles.lua.001`, `data.misc.formats.001`, `data.animsets.format.001` (structure only).
- Accepted quirks and fixes: `docs/parity/fixes.md` (86 `Q` references; the registry is the place to look for kept bugs).

### 1.4 Spec rules marked "source only" (rest on class E and no oracle run)

424 lines mention "source only" in 54 spec files (`grep -ci 'source only' spec/*/*.md`; a line count, an upper bound on rules). By group:
data 311 lines (map-extras 27, map-files 23, craft-recipes 22, vehicles 18, tile-definitions 17, clothing-outfits 17, mods-layout 17,
misc-formats 15, translations 14, ragdolls 12, item-derived-properties 11, sandbox-options 10, character-definitions 10, fluids 9, sounds 9,
server-options 8, anim-sets 7, others 6 or fewer), protocol 64 (login-handshake 26, packets-first-set 18, game-packet-envelope 10, simulation-ownership
5, checksum 4, raknet 1), render 45 (erosion 10, characters 7, visibility 7, cutaway 5, draw-order 5, overlays 3, others), lua-bridge 1, time 3.
Only 2 spec lines say `unconfirmed` (map-files, anim-sets); 81 distinct `Q` quirk numbers and 52 distinct `E` experiment numbers are cited.

Which of them an oracle could confirm cheaply (invented-script experiments of the E12 to E56 kind, server only, about 30 to 60 s each):
- **craft-recipes (22), fluids (9), item-derived-properties (11), vehicles (18), character-definitions (10), sounds (9), fixing/evolved/timed-actions
  (10)**: these are "what happens to a malformed or unusual script" rules (a key with a bad value removes the recipe, a missing block, an unknown
  name). Each is one invented mod script plus one listing. About 90 rules, one run can hold ten to thirty rules. Effort S per spec file.
  Backlog item HB-04.
- **sandbox-options (10), server-options (8)**: file-form rules (default server name, version upgrade on load, random start time). Server only.
- **protocol (64)**: needs a client or a bot that sends the packet; see HB-31.
- **render (45)**: need the stock client; blocked on the client lock and mostly in the render queue already.
- Not cheap: clothing-outfits zombie outfit choice (needs spawned zombies), hair growth (needs hours of play), map-extras world map XML form (client).

### 1.5 Open questions by area (`spec/QUESTIONS.md`, 437 lines; open section lines 12 to 287)

57 open bullets, by the area tag in front: data 38, render 10, protocol 8, gameplay 1 [`sed | grep | uniq -c`]. Inside data: scripts and
formats (evolved L1, fixing F4, timed T3/T4, models M4, sounds S4, vehicle sounds, trait and profession description decision) about 12;
clothing, hair and outfits about 9; maps (spawn points, zones Z1a, animsets, lotpack P8, folders D5) about 9; mods (E4 require cycle, D3/V1
duplicate ids, E2 blank dependency) 5; options, items and tiles 3 or fewer each. Render: R-translucent-chunks, R-items-order,
R-items-height, R-doormodel, R-switchpx, R-tv-overlay, R-overlay-order and three first-pass lists. Protocol: names, transport resend, saved
structures nested in packets, client authority, checksum digests, malformed values, split pieces, details download. None is a simulation
question: no sim spec exists yet (the first one is being written, see 1.1).

### 1.6 What the milestones need from parity work (roadmap, "Milestones")

M1 Look: render harnesses (exist). M2 Walk: a player entity walking on a loaded map, state snapshot diff on a region: needs `pz-world`,
`pz-sim`, and a snapshot format (tool-formats section 3 exists; oracle scenario `world_region` exists). M3 Join: protocol (68 of 303 ids
decoded). M4 Lua: shipped Lua boots: the `lua_bridge` harness is specified (7 rows) but not built. M5 Zombies: nothing exists. M6 Play:
nothing exists beyond the data harnesses.

(Stage 1 ends here. Stage 2 follows.)

## 2. The behaviour space, counted (stage 2)

Every number has its source. "probe" = the oracle counting probes of this session, run 20261105T001059Z-a0ef46 (`.local/bridge/pzr_backlog_counts.lua`,
output `.local/bridge/pzr_backlog_counts.txt`), run 20261105T001140Z-6ff1e0 (`pzr_backlog_api.lua`, per-class method-table sizes) and
20261105T001821Z-1c1cc5 (`pzr_backlog_feas.lua`, feasibility); all three ran on the stock dedicated server through the `explore` scenario
(`tests/oracle/bridge/run.sh`), private scratch dirs, one server at a time, nothing left running. "scan" = a text scan of the install's scripts or
Lua with a short script (scratchpad; method: regex over `media/scripts/generated`, so approximate where noted). "golden" = an existing golden dump.
"shipped Lua load" = the shipped Lua table files loaded in a plain LuaJIT with stub globals (counts the tables as the game defines them).

Where a rule lives matters for what a harness must test. Gameplay that the shipped Lua implements (farming, foraging, fishing, traps, camping, loot
filling, vehicle part scripts, timed action classes, crafting UI, health panel) runs unmodified on our Lua runtime, so its parity is "the Lua
runtime and the API it calls agree with the original", checked by differential runs of the same Lua (HB-40); the Java-hosted rules (stats,
moodles, body damage, combat, zombie behaviour, climate, vehicle physics, item instances, containers, XP, the craft executor) need engine code
and one harness each. The split below is from the file layout of `media/lua` (server 294 files, client 725, shared 376; scan) and is `unconfirmed`
for mixed cases.

### 2.1 Player body, character and skills

| Thing | Count | Source | Generator for cases |
|---|---|---|---|
| Perks (skills) | 42 | probe `PerkFactory.PerkList:size()`; `spec/data/perks.tsv` | one case per perk: XP needed for levels 1 to 10 (probe: `getTotalXpForLevel(5)` for Woodwork gave 2775) |
| Traits | 97 | probe; golden `scripts_dump` | one case per trait: effect on stats, XP gain, carry weight, panic, speeds (the data only gives cost, boosts and exclusions) |
| Professions | 25 | probe | one case per profession: starting skills, starting items (inventory on creation) |
| Character stats | 29 | probe `CharacterStat` table size | hunger, thirst, fatigue, boredom, stress, endurance, pain, panic and others: rate per activity and metabolic state |
| Metabolic states | 30 table entries | probe `Metabolics` (may include helper keys) | rates per state; 118 timed-action scripts carry a metabolic value (golden `scripts_dump`, `getMetabolics`) |
| Moodle types | 26 constants (29 keys in the Lua table) | class E list (E) 26; probe `MoodleType` 29 keys | one case per moodle: stat value at each threshold, level 0 to 4, with the hysteresis if any; the feasibility probe showed hunger moodle level 2 at hunger 0.3 and 3 at 0.6 through `getMoodles():Update()` on an `IsoPlayer.new` player |
| Body part types | 17 (+ MAX) | probe `BodyPartType.MAX:index()` = 17 | 17 parts x (bite, scratch, laceration, cut, deep wound, bullet, burn, fracture, glass, infection) healing, pain, bleeding, bandage use |
| Wound and bandage items | Bandage 34, FirstAid 53, Wound 60 (display categories) | scan of `DisplayCategory` | one case per treatment item on a wound |
| Clothing items | 1,395 (`Type = Clothing`); 421 with BiteDefense, 607 ScratchDefense, 101 BulletDefense, 860 Insulation, 762 WindResistance, 186 WaterResistance | scan | one entity case per item: wear it, read protection per body part, insulation, wind and water resistance, and the temperature effect (feasibility: worn `Jacket_Padded` read bite defense 10, insulation 0.95 on an `IsoPlayer.new` player) |
| Body locations | 104 distinct values in clothing items | scan | exclusion/overlap rules (data_scripts already covers the table) |
| Skill books | 144 `SkillBook` items, 120 literature items with `SkillTrained` and `NumberOfPages`; 24 entries in the `SkillBook` Lua table | scan; probe | one case per book: read time, XP multiplier by level range, pages |
| Recipe magazines/items that teach recipes | 199 `LearnedRecipes` lines | scan | one case per item: reading teaches the listed recipes |
| Foods | 722 (`Type = Food`); 608 with HungerChange, 112 ThirstChange, 412 UnhappyChange, 290 StressChange; 43 FoodType values | scan | one entity case per food: eat 1/4, 1/2, all, read the stat deltas (feasibility: apple (hunger change -0.16) took hunger 0.6 to 0.44 for a full eat, then 0.44 to 0.36 for half) |
| Food that spoils | 497 (have `DaysFresh` and `DaysTotallyRotten`) | scan | age at 0, fresh limit, between, rotten; room, fridge, freezer (sandbox food rot speed options) |
| Cookable and burnable foods | 256 cookable, 246 with MinutesToBurn | scan | cook time to cooked and to burnt |
| Evolved recipes | 63 recipes; 6,881 (recipe, addable item) entries | golden `scripts_dump` `evolved_recipe.extra.items` | one case per entry: the result item's values after adding it (row `gameplay.cooking.evolved.001`) |
| Fixing definitions | 29 (68 fixer entries) | golden `scripts_dump` | one case per fixer: condition restored, failure chance by skill, XP (row `gameplay.fixing.repair.001`) |
| Fluids and fluid containers | 61 fluids, 7 energies; 144 FluidContainer components (133 on items, 11 on entities) | probe; scan | one case per container: capacity, fill, mix with a second fluid (mix pairs sampled, not 61 x 61), drink effects per fluid |

### 2.2 Crafting, timed actions, building

| Thing | Count | Source | Generator |
|---|---|---|---|
| Craft recipes | 965 (560 award XP, 444 need a skill; 23 categories) | golden `recipes_dump`; scan of props | one entity case per recipe: do the recipe with its inputs, record consumed items, outputs, XP, time, tool wear |
| Buildable (entity) recipes | 202 (154 award XP, 133 need a skill); 219 entity scripts | golden `recipes_dump`; `scripts_dump` | one case per buildable: place, materials consumed, resulting object, XP |
| Timed action scripts | 118 names (119 blocks) | golden `scripts_dump` | metabolic value and fixed time per script |
| Timed action classes in Lua | 281 files derive from the base action (240 classes with a `perform` seen by the probe); 329 `maxTime` assignments, 44 plain numbers | scan; probe | duration at skill levels 0, 5, 10 for the classes with a skill formula; result of `perform` for the simple ones |
| Lua functions named by data scripts | 273 distinct callbacks named in `OnCreate`, `OnBreak`, `OnEat`, `OnTest`, `OnCooked`, ... (367 OnCreate lines on items); `docs/design/lua.md` says about 302 | scan | one case per callback: it resolves to a function and returns the same on both runtimes |
| Item scripts with a drainable use, containers | 150 drainable, 308 container items (439 items have Capacity, 280 WeightReduction) | scan | one case per item: capacity, effective weight with contents, use per tick |
| Weapons | 409 weapon scripts: 387 melee, 22 firearms; 9 categories (improvised 129, small blunt 98, blunt 96, small blade 59, axe 45, spear 29, long blade 14, unarmed 1, none 55); 165 two-handed; 10 ammo types; 7 with a magazine type | scan | see 2.4 |
| Tags | 458 distinct tag values in item scripts, 467 registered in the Lua `ItemTag` table | scan; probe | tag lookups are data (covered) |

### 2.3 World systems and environment

| Thing | Count | Source | Generator |
|---|---|---|---|
| Climate channels | 13 float, 2 colour, 1 boolean | probe loop (stops at the first failing index, so a minimum); class E constants (E) agree: 14 float names including the count, 3 colour, 2 boolean incl. count | per channel: value at hour x month x sandbox temperature setting, after the game's own update (feasibility: after `getClimateManager():update()` at 12:00 the temperature read 18.15 in the explore world; before the update it read 0) |
| Sandbox options | 269 (87 enum with 601 values, 45 boolean, 96 double, 39 integer, 2 string) | `spec/data/sandbox-options.tsv` | per option: effect cases (section 4, HB-28). Pages: Character 68, Zombie 47, Loot 37, World 24, Meta 24, Nature 22, Vehicle 17, Animal 13, none 12, Time 5 |
| ZombieLore sandbox keys | 29 | probe `SandboxVars.ZombieLore` | zombie speed, strength, toughness, cognition, memory, sight, hearing, transmission, armor, fence behaviours: one measured outcome per value |
| Tile container types | 63 distinct `container` values on 1,266 sprites (counter 257, shelves 192, overhead 66, desk 62, fridge 54, wardrobe 48, ...) | golden `tiles_dump` | fill rules by container type and room |
| Sprite properties | 151 names, 60,871 sprites; flags 119, object types 35 | golden `tiles_dump`; probe `IsoFlagType`, `IsoObjectType` | which flags block movement, sight, light, fire, water: one world snapshot case per flag family |
| Erosion | done | harness `data_erosion` | none |
| Rain, storms, fog, wind | covered by the 13 climate channels | probe | weather period transitions are random draws: statistical |
| Fire, electricity, generators, water | no count (engine objects; fire spread, generator fuel use, rain barrel, sinks, power grid) | scan of dirs `server/FireFighting`, `server/RainBarrel`, `server/Camping` | hand-designed rule cases: about 20 each |
| Day length and time | 5 TimeOptions + start date/time options | sandbox tsv | conversions game minutes to real time per setting |
| Helicopter, alarms, gunshots | admin commands `chopper`, `alarm`, `gunshot` exist; random world events decided by sandbox | class E (E) | rate and effect: statistical |

### 2.4 Combat, zombies, population

| Thing | Count | Source | Generator |
|---|---|---|---|
| Melee weapons / firearms | 387 / 22 | scan | damage range, crit chance, knockdown, durability per swing (numbers must come from the oracle later; data gives the script values already compared) |
| Zombie movement and AI states | 79 state files plus 12 animal and 4 player ones (E); AnimSets XML 2,973 + action groups 3,258 (data coverage) | class E list (E); `spec/data/data-coverage.md` | state transitions are driven by the XML state machines plus the engine; a trace case per state: sample, not 79 x 79 |
| Zone definitions for spawn | 75 `ZombiesZoneDefinition` entries; 5 migration groups | probe | outfit/probability tables per zone (spawn composition, statistical) |
| Randomized world stories | about 137 story classes: 36 building, 33 dead survivor, 2 ranch, 26 vehicle story, 42 zone story (E) | class E folder counts (E); unconfirmed | one case per story: what it places (statistical) |
| Rooms in loot tables | 649 room names, 2,241 room/container entries (1,327 procedural, 914 direct) | shipped Lua load of `Distributions.lua` | a loot distribution case (HB-22) |
| Procedural loot lists | 1,420 lists, 58,547 weighted entries, 3,266 distinct item names | shipped Lua load of `ProceduralDistributions.lua` | frequency per item over N fills |
| Vehicle loot | 325 entries in `VehicleDistributions`; 22 clutter tables | shipped Lua load | frequency per item |
| Zombie population options | Zombies (6 values), Distribution (2), respawn, migrate, pop/loot effect, peak/start multipliers | sandbox tsv | spawn counts per chunk by setting (statistical) |

### 2.5 Vehicles, animals, farming, foraging, fishing, trapping

| Thing | Count | Source | Generator |
|---|---|---|---|
| Vehicle scripts | 241 vehicles, 69 templates | probe; golden | one case per vehicle: spawn it, record mass, engine, parts and their condition ranges, container sizes, keys (BaseVehicle.new works in explore: probe) |
| Vehicle part ids | 69 distinct part ids over 531 part blocks in the vehicle files | scan (regex, approximate) | install/uninstall/repair per part kind |
| Vehicle Lua functions | 60 `Vehicles.*` functions (Create, Init, Update, Use hooks) | scan of `server/Vehicles/Vehicles.lua` | Lua differential (HB-40) |
| Vehicle fixing | 10 vehicle fixings (of 29) | `script-kinds.md` S1 | repair cases |
| Driving physics | native physics library; no count | `docs/design/native-subsystems.md` | fixed-input runs: needs a driver; see HB-33 |
| Animals | 10 species, 21 breeds, 30 stages, 6 genome entries; 30 animal definitions | probe `AnimalDefinitions` | stage age limits (exact data), needs, production, breeding (statistical) |
| Farming plants | 55 plant types in the farming table | probe `farming_vegetableconf.props` | growth schedule per plant (Lua: runs on our runtime) |
| Foraging | 1,678 item definitions, 27 categories, 17 zones, 22 occupation and 22 trait skill entries | probe `forageSystem` tables | search chance per item definition (Lua) |
| Fishing | 41 lures (15 insect, 9 flesh, 7 plant, 4 leech, 2 artificial, 2 minnow, 2 worm), fish config tables | probe `Fishing.lure` | catch chance (Lua) |
| Traps | 6 trap types | probe `Traps` | trap catch (Lua) |

### 2.6 Lua API, events, mods, UI, saves, protocol, server

| Thing | Count | Source | Generator |
|---|---|---|---|
| Exposed classes | 1,044 class method tables; 997 global class tables | probe `__classmetatables`; probe `_G` scan | one row per class |
| Method names in class tables (inherited included) | 89,782 over the 1,044 classes; 2 empty, 178 with 1 to 9, 564 with 10 to 49, 231 with 50 to 199, 69 with 200 or more (largest: animal 2,244; player 2,050; zombie 1,902) | probe 20261105T001140Z-6ff1e0 | one "call it and record the result" row per no-argument getter; declared (non-inherited) public methods are about 22,700 over the 851 classes resolved in the source (E, regex, a rough number) |
| Global functions | 850 function-valued globals (725 named global methods in the engine's global holder, E) | probe | one row per global function |
| Events | 267 (probe `Events`), 263 literal `AddEvent` names in the source (E); the shipped Lua subscribes to 175 of them (185 distinct names in a text scan of `Events.X.Add`, 10 are not engine events); 92 are never subscribed in stock; the 233 installed mods subscribe to 124 distinct names; 63 events are subscribed by neither | probe; scan | one row per event: name, argument count, when it fires, order within a tick |
| Lua files | 1,395 (client 725, server 294, shared 376) | scan | boot parity (6.3) |
| Lua colon-call method names | 8,608 distinct in the shipped Lua; 695 used 20 times or more | scan | prioritises the API rows |
| Workshop mods installed | 233 items, 677 `mod.info` files (453 under a `42` folder), 8,663 Lua files, 5,612 distinct colon-call names | scan of the Steam workshop folder | load each mod: pass or error count |
| Lua UI | 265 files under `client/ISUI`, 152 under `client/DebugUIs`, 286 `IS*` classes on the server side of the load | scan; probe | a screenshot catalogue of the key screens (about 60) |
| Server console commands | 76 command names (E); about 68 command files (E) | class E list (E); unconfirmed: the console `help` command lists them | one case per command: valid and invalid arguments |
| Save world folder | 30 entries (chunk dir, `map_meta.bin`, `map_t.bin`, `map_zone.bin`, `map_worldgen.bin`, `map_basements.bin`, `map_animals.bin`, `reanimated.bin`, `gos_*.bin` x5, `players.db`, `vehicles.db` and others) and 2 databases (`players.db`: localPlayers, networkPlayers; `vehicles.db`: vehicles) | `ls` of `.local/scratch/20261103T202141Z-e2fe4d/Saves/Multiplayer/pzr_oracle`; sqlite master | a read and byte-for-byte write per file kind |
| Packets | 303 ids; 68 captured; 119 packet classes (E) | `spec/protocol/packet-ids.tsv` | capture each by driving the bot |

(Stage 2 ends here. Stage 3 follows.)

## 3. Candidate harnesses (stage 3)

Scoring: **V** visible to players or mod authors (1 to 3) x **C** cheapness (3 = one agent run, 2 = two or three, 1 = four or more) x **U**
unblocks a milestone or many later cases (1 to 3). Maximum 27. Ties are broken by what blocks other items. Oracle feasibility tags:
**SERVER** = the stock dedicated server driven from Lua alone, as in the explore scenario (proved for the item named); **DRIVER** = the sim driver
`tools/oracle/sim.py` (a script-made player updated by the script on the loaded square of one bot; time, multiplier, sandbox and Lua rolls settable); **BOT** = a
protocol bot connected so the world is loaded and the server's own placement and spawning can be counted; **CLIENT** = the stock client (screenshot oracle, client mod, or
the solo mode of `client_rates.py`, where the client runs the world and zombies move); **?** = not known, a spec-writer probe decides (listed as the first step).
**Overlap** = falls in the sim series' sub-items 2 to 4 (items and containers, body stats and skills, scenario generator): start only after those specs exist.
Facts the feasibility column rests on, from probe run 20261105T001821Z-1c1cc5 (the explore scenario, no bot): `IsoPlayer.new` made a player; setting
a stat, eating (`Eat(item, fraction, false)`), wearing (`setWornItem`), reading clothing defence, setting a body part bitten, reading a moodle level
after `getMoodles():Update()`, `ItemPicker`, `CraftRecipeManager`, `BaseVehicle.new`, `IsoAnimal` and `getClimateManager():update()` all worked;
`AddXP` on the player's XP object did not change XP (the shipped server code uses the global `addXp(player, perk, amount)`); `ItemPicker.fillContainer`
on a bare container of type `counter` added no item; `addZombiesInOutfit` returned an empty list (no loaded chunk there); `getBodyDamage():getTemperature()` raised an error.

### 3.1 Summary table

| ID | Harness (folder name) | Cases (full / first wave) | Oracle | Effort | Engine mate (crate; exists?) | V x C x U |
|---|---|---|---|---|---|---|
| HB-07 | food_eat (overlap) | 722 foods x 3 fractions / 722 | SERVER | S | pz-items, pz-actors (stubs) | 3x3x3 = 27 |
| HB-13 | perk_xp (overlap) | 42 perks + 97 traits + 25 professions + 5 multiplier values / 170 | SERVER (`addXp`) | S | pz-actors (stub) | 3x3x3 = 27 |
| HB-15 | moodle_thresholds (overlap) | 26 moodles, about 200 boundary points / 20 | SERVER | S | pz-actors | 3x3x3 = 27 |
| HB-01 | api_surface_dump | 1,044 classes + 850 globals; about 22,700 declared methods / 1,894 rows | SERVER (names), debug mode (signatures) | S + M | pz-lua-api (stub) | 2x3x3 = 18 |
| HB-03 | lua_boot_globals | 2,344 globals (850 functions, 1,475 tables) + 273 data callbacks / 2,600 rows | SERVER; client context CLIENT | S | pz-lua (stub) | 2x3x3 = 18 |
| HB-06 | mods_load_baseline | 233 workshop items / 233 | SERVER (server and shared Lua only) | S | pz-lua later | 3x2x3 = 18; **oracle side DONE 2026-11-05** (harness `tools/parity/mods_load_baseline/`, spec `spec/mods/load-rules.md`; engine side blocked on step 6.4) |
| HB-09 | clothing_protection (overlap) | 1,395 clothing items x 3 conditions / 1,395 | SERVER | S | pz-items, pz-actors | 3x3x2 = 18 |
| HB-10 | craft_run | 965 craft + 202 buildable / 180 | SERVER (the executor calls of the shipped crafting action) | M | pz-items, crafting in pz-sim | 3x2x3 = 18 |
| HB-14 | profession_start (overlap) | 25 professions + 5 trait mixes / 30 | BOT (character creation) or SERVER | S | pz-actors, Lua | 3x3x2 = 18 |
| HB-16 | stat_dynamics (overlap) | 29 stats x 6 activities / 174 | DRIVER (update called N times at a set multiplier) | S | pz-actors, pz-sim | 3x3x3 = 27 |
| HB-22 | loot_distribution | 2,241 room/container + 325 vehicle + 1,420 lists / 300 | BOT + `world_region` dumps, many seeds | M | Lua runtime + containers | 3x2x3 = 18 |
| HB-25 | zombie_lore | 29 options, about 120 values / 120 | CLIENT solo (a bot-served zombie does not move: BOT.md, driver L3) | L | pz-zombies | 3x1x3 = 9 |
| HB-27 | population_spawn | 75 zone definitions + 12 option mixes x 10 chunks / 200 | BOT | M | pz-zombies, pz-world | 3x2x3 = 18 |
| HB-05 | mods_real_layout | 233 items, 677 `mod.info` / 233 | SERVER | S | pz-content (exists) | 2x3x2 = 12 |
| HB-02 | events_dump | 267 events / 267 | SERVER + BOT (client-only events: CLIENT) | M | pz-lua-api | 2x2x3 = 12 |
| HB-08 | food_spoil_cook (overlap) | 497 perishables, 256 cookables / 150 | DRIVER (world clock settable; food ages by differences of world age, O9) | S | pz-items, pz-sim | 3x3x2 = 18 |
| HB-11 | evolved_run | 63 recipes, 6,881 entries / 315 | SERVER | S | pz-items | 3x2x2 = 12 |
| HB-17 | body_wounds (overlap) | 17 parts x 8 injury kinds / 136 | DRIVER | M | pz-actors | 3x2x2 = 12 |
| HB-18 | trait_effects (overlap) | 97 traits / 97 | DRIVER | M | pz-actors | 3x2x2 = 12 |
| HB-19 | climate_channels | 16 channels x 3 settings / 48 | SERVER (determinism to confirm) | M | pz-climate | 3x2x2 = 12 |
| HB-20 | time_options | 5 time options x 8 values / 40 | SERVER | S | pz-core, pz-climate | 2x3x2 = 12 |
| HB-60 | case_runner | no cases | exists: `tools/oracle/sim.py`, `tests/oracle/sim/runner/`, `spec/sim/scenario-format.md`; sub-item 4 of the sim series adds the generator | done / in progress elsewhere | tools only | not a backlog task |
| HB-26 | combat_hit | 387 melee + 22 firearms, sampled / 250 | BOT sends the hit packets (the pin moved damage to the server) or CLIENT solo; **?** | L | pz-sim, pz-zombies | 3x1x3 = 9 |
| HB-12 | fixing_run | 68 fixers / 68 | SERVER | S | pz-items | 2x3x1 = 6 |
| HB-28 | sandbox_readers | 269 options / 269 | SERVER (hook the getters) | S | none | 1x3x2 = 6 |
| HB-23 | vehicle_static | 241 vehicles / 241 | BOT (loaded cell) | M | pz-vehicles | 2x2x2 = 8 |
| HB-24 | animals | 10 species, 21 breeds, 30 stages / 120 | DRIVER for ageing/needs (an animal object needs a loaded square); statistical for production | M | pz-animals | 2x2x1 = 4 |
| HB-21 | server_commands | 76 commands x 2 / 150 | SERVER (console on a pipe) | M | pz-server | 2x2x1 = 4 |
| HB-04 | source_only_confirm | about 90 rules in 7 specs / 90 | SERVER (invented mods) | S per spec | none (spec work) | 1x3x1 = 3 |
| HB-31 | protocol_next_wave | 235 uncaptured ids | BOT | M | pz-protocol | in progress elsewhere |
| HB-40 | lua_bridge | 7 rows, probes b01 to b13 | SERVER (done) | S once the runtime exists | pz-lua (stub) | 1x2x3 = 6 |
| HB-41 | lua_differential | shipped pure Lua functions, first 200 / 200 | both runtimes | L | pz-lua, pz-lua-api | 2x1x3 = 6 |
| HB-42 | save_roundtrip | 30 file kinds x 3 worlds + 2 databases / 90 | SERVER | L | pz-save (stub) | 2x1x2 = 4 |
| HB-43 | move_speeds | walk, run, sprint, sneak, crawl, climb x load / 40 | CLIENT (`client_rates.py`) | M | pz-sim | 3x2x3 = 18 (blocked on the client lock) |
| HB-44 | ui_screens | about 60 screens / 60 | CLIENT | L | pz-client | 3x1x2 = 6 |
| HB-45 | vehicle_physics | 20 vehicles at fixed inputs | CLIENT driver | L | native physics replacement | 3x1x1 = 3 |
| HB-46 | navigation_paths | 80 | ? | L | pz-nav | 2x1x2 = 4 |
| HB-47 | fire_electric_water | 60 | BOT or CLIENT (the world updates these, driver L3) | L | pz-world | 2x1x1 = 2 |
| HB-48 | farm_forage_fish_trap | 55 plants, 1,678 forage defs (sample), 41 lures, 6 traps / 200 | Lua differential after HB-41 | M | pz-lua | 3x2x2 = 12 |
| HB-49 | zones_dump | the 8 zone lists | SERVER | S once Lua runs | pz-lua | 1x3x1 = 3 |
| HB-50 | mod_compat_run | 233 items | engine vs HB-06 baseline | M | pz-lua | 3x2x3 = 18 (after M4) |
| HB-54 | mods_full_set | all 251 loading mods together, duplicate ids, markers in copies of real mods, client Lua of the mods | SERVER for the full set and the markers; CLIENT for the client Lua (client lock) | S + M | pz-lua | 2x2x3 = 12 (follow-up of HB-06, questions `lua.mods.fullset.001`, `lua.mods.dupid.001`, `lua.mods.luafiles.001`) |
| HB-53 | sim_determinism | tick rates 10/60, threads 1/4/8, border cases / 30 | none (engine only) | S | pz-sim | 1x3x3 = 9 |

### 3.2 No-engine work: oracle recordings and specs (can start today)

Each item below needs only the oracle, Python reference checks (the spec-writer kind in `tests/oracle/`) and a spec; the engine side comes later and
the comparing harness is then a few lines. Order inside the group: by score.

**HB-07 `food_eat`** (items and body; visible to every player). **Overlap with sim sub-item 2 (items and containers) and 3 (body)**: start after `spec/sim/items-containers.md` and the body spec exist; this is their entity-case extension (one case per food from the install data), generated by `tests/sim/gen_food.py` in the series' scenario format (`pzr-sim-scenario/1`) instead of a new Lua file.
- Compares: for each of the 722 foods, a fresh player with fixed stats eats one quarter, one half, and all; the deltas of hunger, thirst, unhappiness,
  stress, boredom, endurance, fatigue and the nutrition counters, and whether a leftover item remains. Six trait mixes on three foods.
- Oracle: SERVER; proved with Apple (hunger change -0.16 per the item; full eat took hunger 0.6 to 0.44; half 0.44 to 0.36).
- Cases: 722 (+18); data points about 2,200. Effort S. Depends on nothing. Engine mate: `pz-items` (food values) and `pz-actors` (stats).
- Next step: write `tools/oracle_mod/media/lua/server/PzrFoodEat.lua` and an `explore`-based runner `tools/oracle/food_eat.py` modelled on `PzrScriptsDump.lua`
  (iterate `getScriptManager():getAllItems()`, keep the Food ones; per item: `instanceItem`, fresh `IsoPlayer.new`, `st:set(CharacterStat.X, v)` to a fixed
  mid value, `p:Eat(item, fraction, false)`, read stats). Run twice, require identical lines (no random in the path; if there is, record it and move
  that food to a statistical list). Store `.local/golden/food_eat/`. Write `spec/sim/food-eat.md` with the rules inferred and `tests/oracle/sim/check_food.py`
  as the reference check. Ledger rows `sim.items.eat.001` and `sim.items.eat.002`.

**HB-13 `perk_xp`** (skills; every player). **Overlap with sim sub-item 3 (skills)** and open question `sim.oracle.addxp.001` (plain `AddXP` left XP at 0 in their probe C6 as in mine); lead from this session: the shipped server Lua awards XP through the global `addXp(player, perk, amount)` (server/XpSystem/XpUpdate.lua uses it), which no probe has tried yet.
- Compares: XP needed for each level of each of the 42 perks (feasibility: Woodwork level 5 = 2,775 via `PerkFactory.getPerk(...):getTotalXpForLevel`);
  the XP multiplier of each of the 97 traits and 25 professions (data gives the boost list; the oracle gives the realised gain from a fixed amount of XP); the
  sandbox XP multiplier; passive skill carry-over; level-up effects on carry weight and similar.
- Oracle: SERVER with the global `addXp(player, perk, amount)`; plain `AddXP` on the XP object did not apply in the probe.
- Cases: 170. Effort S. Next step: probe `addXp` on the `IsoPlayer.new` player; if it does not apply, find the call the server uses in a connected-player path
  (the bot session of the sim driver) and write `PzrPerkXp.lua`: for each perk, add 10,000 XP in steps and record level crossings; for each profession and trait,
  create the character with that profession/trait through the bot's character creation (`tools/protocol/charcreate.py`) and record the realised gains.
  Spec `spec/sim/skills-xp.md`; rows `sim.skills.xp.001`, `sim.skills.xp.002`.

**HB-15 `moodle_thresholds`** (visible). **Overlap with sim sub-item 3 (body)**: their probe C4 already measured hunger level 3 at hunger 0.7 through the player update; this item is the sweep over all moodles.
- Compares: for each moodle, the stat value (or condition) at which the level changes 0 to 4 and back, with hysteresis if any. Feasibility: hunger level 0, then
  2 at hunger 0.3 and 3 at 0.6 through `p:getMoodles():Update()` on an `IsoPlayer.new` player.
- Cases: 26 moodles; about 20 settable directly (stat-driven: hunger, thirst, tired, endurance, bored, unhappy, stress, panic, pain, drunk, sick, ...), the
  rest need a body state (bleeding, injured, wet, hot/cold, windchill, heavy load, noxious smell, food eaten). Effort S.
- Next step: sweep each stat 0 to 1 in 0.005 steps, call `Update()` each time, write every level change; first list which moodles respond to `st:set` (the probe
  decides). Spec `spec/sim/moodles.md`; harness folder `tools/parity/sim_moodles`.

**HB-01 `api_surface_dump`** (milestone M4, step 6.2).
- Compares: the set of exposed classes (1,044 method tables, probe 20261105T001140Z-6ff1e0), per class the method names, the global functions (850), static
  fields and enum constants, the nested-class names. Signature shapes where an instance can be had in debug mode (`getClassFunction`, debug only).
- Cases: 1,044 + 850 rows; 89,782 method-table entries (inherited included; the largest tables are animal 2,244, player 2,050, zombie 1,902).
- Next step: promote `.local/bridge/pzr_backlog_api.lua` to scenario `api_dump` (add static fields by iterating each class table, sorted; the nested name rule
  from `spec/lua-bridge/lua-java-bridge.md` M8). Validity: twice identical; counts equal 1,044 and 850. Keep the names list local (generated from the user's
  install); commit only counts. Spec `spec/lua-api/surface.md` (does not exist); closes the "surface list" in docs/design/lua.md. Ledger `lua.api.surface.001`.

**HB-03 `lua_boot_globals`** (M4, step 6.3).
- Compares: the set of global names with their type after the shipped Lua has booted in the server context (2,344 entries: 850 functions, 1,475 tables, 1
  userdata, probe 20261105T001059Z-a0ef46), the 273 callback names data scripts refer to resolve, and the per-file load order markers already in the `luavm` scenario.
  Client context needs the client (the `pzr_screens` client mod can print `_G`).
- Next step: scenario `lua_globals` writing sorted `name<TAB>type<TAB>table-size` lines; add the 273 callback lookups (scan list from `media/scripts`); store the
  golden; the engine's mate is "boot the shipped Lua with `pz-lua` and list globals" (step 6.3, compat suite steps 1 and 2).

**HB-06 `mods_load_baseline`** (mods; M4 step 6.4).
- Compares: for each of the 233 installed Workshop items, whether the dedicated server loads it (alone, with its requires), the count and first lines of Lua
  errors in the log, which of its Lua files ran. Server and shared Lua only (client Lua does not load on the dedicated server).
- Cases: 233 (677 `mod.info`, 453 of them under a `42` folder; 8,663 Lua files; 5,612 distinct colon-call names, scan of the Steam workshop folder).
- Next step: a symlink farm in a scratch dir (never copy), a run per mod with `Mods=<id>` and its requires, `explore` scenario, count error lines;
  `.local/golden/mods_load/mods.tsv` (id, loads, errors, first error). Answers "how many load" (unknown today). Spec `spec/data/mods-compat.md`.
- **Result (2026-11-05, harness author / spec writer; run as above, batches of 20 with a copy of the enabled mods because a symlinked mod folder kills the stock server):**
  288 mod folders in the 233 items, 275 found by the game; **251 enabled and loading** (242 with no Lua message, 7 with failed client `require` warnings, 2 with a
  Lua exception), **21 unavailable** (7 version window, 13 missing or unavailable dependency, listed in the spec), **1 kills the stock server** (`BB_CommonSense`,
  unknown tile property `WindowShape`), 13 folders not found (12 Build 41 layout, 1 jar only), 2 duplicate ids (each loads alone); 206 of 233 items load at least
  one mod. The Python reference of the mod rules equals the stock on all 17 finished batches (4,692 rows, 0 differences) after one correction (trailing empty list
  pieces, Q091). Spec `spec/mods/load-rules.md` (not `mods-compat.md`); golden `.local/golden/mods_load/mods.tsv`; compare `tools/parity/mods_load_baseline/compare.py`.

**HB-09 `clothing_protection`** (items and body). **Overlap with sim sub-item 3 (body, temperature and clothing)**: entity extension.
- Compares: for each of the 1,395 clothing items, worn on a fresh player at conditions 100, 50 and 0 percent and wet/dry: defence per body part (bite, scratch,
  bullet), insulation, wind and water resistance, and the effect on the player's temperature and the encumbrance. Feasibility: `Jacket_Padded` bite defence 10, insulation 0.95.
- Cases: 1,395. Effort S. Next step: `PzrClothingProtection.lua`; use `p:getBodyPartClothingDefense(index, bite, bullet)` for 17 indices; order the items by body
  location so overlapping items are not worn together; one item at a time. Rows `sim.body.clothing.001`.

**HB-10 `craft_run`** (crafting; very visible).
- Compares: for each recipe, run the recipe with exact inputs: items consumed, items created (types and counts), item values (condition, uses, fluid), XP
  awarded per perk, time, tool wear, `OnCreate` effects. 965 craft recipes (560 award XP, 444 need a skill, 23 categories) and 202 buildable entities (154 award XP).
- Oracle: SERVER; the shipped crafting action calls an executor object (`performCurrentRecipe`, `getCreatedOutputItems`, `luaCallOnCreate`; shipped Lua
  `shared/Entity/TimedActions/ISHandcraftAction.lua`), so the probe can drive the same calls. Random elements (chance outputs) go to a statistical list.
- Cases: full 1,167; first wave 180 (23 categories x 6 + 40 buildables). Effort M. Next step: spec-writer pass on the executor Lua entry points (class D names only),
  then `PzrCraftRun.lua` using the recipe lines of the golden `recipes_dump` to build inputs. Rows `sim.crafting.run.001`.

**HB-14 `profession_start`** (overlap with sub-item 3): starting items and skill levels of the 25 professions, with 5 trait mixes; character creation through the bot
(`tools/protocol/charcreate.py` supports profession and traits). Cases 30. The starting items come from shipped Lua (so this is also a Lua-runtime check).
Next step: bot session per profession, read the player inventory with the sim driver (`ctx.player()` inventory dump). Rows `sim.characters.start.001`.

**HB-16 `stat_dynamics`**: for each of 29 stats, change per game hour at rest, walking, running, sprinting, sleeping and in a vehicle, for a fixed body, with
the 5 sandbox rate options that scale them. **Overlap with sim sub-item 3 (body stats)**: the driver answers the time question (oracle-capabilities O6 to O8: call the
player's update N times at a chosen raw multiplier, 50 calls moved hunger by 50 times one step), so this is cheap: cases 174, effort S. Next step: after
`spec/sim/body-stats.md` exists, add `tests/sim/gen_body.py` cases per stat x activity x multiplier x the five sandbox rate options; compare in a checker.
Rows `sim.body.stats.001`.

**HB-22 `loot_distribution`** (visible; statistical).
- Compares: the frequency of each item in each (room, container) pair, over many chunk fills, between oracle and engine; plus vehicle trunks and glove boxes. Loot is
  placed when a chunk first loads, so one `world_region` dump of 100 chunks holds hundreds of fills; ten seeds make a distribution. 2,241 room/container pairs (1,327
  procedural, 914 direct), 325 vehicle distributions, 1,420 procedural lists with 58,547 weighted entries (shipped Lua load).
- Cases: first wave 300 = 150 pairs by volume + 50 vehicle + 100 lists reached through them, plus the 37 Loot sandbox options x 2 values on 5 containers.
- Next step: scenario `loot_fill` = `world_region` with `-seed` varied (the runner supports `--seed`), 10 seeds over the same box; reference check computing
  per-item rates per container type; spec `spec/sim/loot.md`. The Lua `ItemPicker` runs on our runtime, so the engine mate checks the primitives it calls
  (random draws, sandbox getters, container add). Row `sim.items.loot.001`.

**HB-25 `zombie_lore`**: for each of 29 `ZombieLore` options and their values (speed, strength, toughness, cognition, memory, sight, hearing, transmission, mortality, armour, fence
and door behaviour), place zombies with the bot loaded; measure speed in tiles per second, hits to kill, detection distance. Cases about 120. Statistical for detection,
exact for speed per type. Next step: bot at a fixed spot, `addZombiesInOutfit` at known offsets (needs loaded chunks; the c-series sim probes must confirm), log position per tick.

**HB-27 `population_spawn`**: zombie counts per chunk and outfit mix per zone for the 6 `Zombies` values x 2 `Distribution` values x peak/start/respawn multipliers, 75 zone
definitions; harness mate of `map_noise` (exact intensity noise exists). Cases about 200. Next step: bot loads the 13x13 chunks at 10 spawn points, count zombies by outfit.

**HB-05 `mods_real_layout`**: add a set `real` (the 233 items) to `tools/parity/data_mods/cases.tsv`: ids, availability, version folder, require chain, load order. Engine side exists
(`pz-content` mods). Effort S. Next step: `tests/oracle/misc/mods_gen.py` option `--workshop`, symlink farm, run the oracle probe, compare. Row: extend `data.mods.layout.001`.

**HB-02 `events_dump`**: the 267 events: name, argument count and types, when each fires, order inside a tick. Server side by registering a handler on all 267 during a bot session;
client-only events by the client mod. First list: the 92 events nobody in the shipped Lua subscribes to and the 63 nobody anywhere subscribes to (counted above). Cases 267.

**HB-08 `food_spoil_cook`**: age at 0, half fresh, fresh limit, between, rotten, for room, fridge and freezer, for the 497 perishables; cook and burn thresholds for 256 cookables;
all four food-rot sandbox options. **Overlap with sim sub-item 2 (items and containers)**. The world clock is writable (O9) and food ages by differences of world age, so the case sets
the clock, updates the container, and reads the state; effort S. Next step: after `spec/sim/items-containers.md`, add generator `tests/sim/gen_food.py` (497 items x 5 ages x 3 containers).

**HB-11 `evolved_run`**: 6,881 (recipe, item) entries of 63 evolved recipes: the resulting food values after adding the item (row `gameplay.cooking.evolved.001`). First wave 315 (5 per recipe).

**HB-17 `body_wounds`**: 17 body parts x bite, scratch, laceration, deep wound, bullet, burn, fracture, glass, with bandage, disinfect, suture, splint: pain, bleeding, healing time, infection
(7 mortality values). Feasibility: `SetBitten(true)` on the torso worked; healing needs game time.

**HB-18 `trait_effects`**: 97 traits, one case each, effect on the quantity the trait names (data scripts name only cost and boosts). Many depend on HB-13/15/16 results.

**HB-19 `climate_channels`**: 13 float, 2 colour, 1 boolean channel at 12 months x 4 hours x 3 sandbox temperature settings. Feasibility: after `getClimateManager():update()` the temperature read
18.15 at 12:00; need to confirm that two fresh servers with the same seed give the same value (if yes, exact; if not, statistical). Next step: two runs, same seed, compare.

**HB-20 `time_options`**: the 5 time options and the start date and time options: game minutes per real second, day/night lengths. Exact. Effort S.

**HB-12 `fixing_run`**, **HB-28 `sandbox_readers`** (which of the 269 options Java reads and which Lua reads: hook the getters during a bot session; a plain Lua text search cannot decide, because the
options UI references nearly every option: 260 of 269 names occur in Lua outside the preset files), **HB-21 `server_commands`** (76 console command names from the source (E), unconfirmed: the console
`help` lists them; run each with valid and invalid arguments, compare console text and effect; the oracle runner already feeds the console on a pipe), **HB-23 `vehicle_static`** (241 spawn properties),
**HB-24 `animals`** (stage ages exact from the Lua tables, production statistical), **HB-04 `source_only_confirm`** (see 1.4).

### 3.3 Work that needs engine code (the oracle side is above or exists)

**HB-60 `case_runner`**: not a backlog task any more. The runner exists (`tools/oracle/sim.py`, `tests/oracle/sim/runner/`, `spec/sim/scenario-format.md`) and the series' sub-item 4 adds
the generator. What is still missing, and belongs to whoever builds the first engine mate: a `tools/parity/sim_*/scenario.toml` that the parity runner can run (the series says its harness
definitions `tests/sim/harness/*.toml` wait for the engine's Lua binding), and a statistical comparator shared with `data_appearance`.

**HB-53 `sim_determinism`**: engine only. Same seed gives the same world for 1, 4 and 8 workers; tick rate 10 versus 60 gives outcomes within noise (the rule recorded in
`docs/design/time-and-determinism.md`); a border case for every sim harness. Next step: a harness folder `tools/parity/sim_determinism` driving `pz-sim` (skeleton exists).

**HB-40 `lua_bridge`**: the harness is specified (rows `lua.bridge.*.001`, probes `tests/oracle/bridge/probes/b01` to `b13`, goldens `.local/golden/bridge/`); it needs the bridge in `pz-lua` and the
stand-in object model named in the spec. **HB-41 `lua_differential`**: run the same shipped pure Lua functions (luautils, the farming, foraging and fishing calculators, the vehicle part functions)
on both runtimes with fixed inputs; first 200 functions. **HB-48** (farming 55 plants, foraging 1,678 definitions sampled, fishing 41 lures, traps 6) is HB-41 specialised: because these systems are Lua
they need no engine rule beyond the API they call. **HB-49 `zones_dump`** and the L3/L4 deferrals of `data_tiles` and the three deferred item properties close when the Lua runs.
**HB-50 `mod_compat_run`**: our runtime against the HB-06 baseline.

**HB-43 `move_speeds`**: walk, run, sprint, sneak, crawl and climbing speeds, with carry-weight and injury penalties, from the stock client (`tools/oracle/client_rates.py` and the `pzr_rates` client mod
exist); movement is client-authoritative, so the server oracle cannot see it (the bot walks at 1.6 tiles per second only because it was told to). This is the first number M2 (Walk) needs.
Blocked only by the client lock.

**HB-42 `save_roundtrip`**: read each of the 30 save entries of a world folder with our reader and write it back byte for byte; then have the stock server load a world our code wrote and compare a
`world_region` dump. 55 saved basement worlds and many scratch worlds exist under `.local/` as inputs. **HB-44 `ui_screens`**: about 60 stock screens by screenshot (needs M4). **HB-45 `vehicle_physics`**,
**HB-46 `navigation_paths`** and **HB-47 `fire_electric_water`**: not observable from the server alone (driving needs a client; a path result needs a probe that exposes the native path finder, unknown), so they
come last; each starts with a one-run feasibility probe.

**HB-26 `combat_hit`** (the largest visible area): the notes of the pinned build say damage moved to the server (`docs/versioning.md`), and packets 152 to 166 are the hit packets. If the bot can send
"player hit zombie" and the server then computes damage, combat becomes observable without a client: place a zombie, send the hit with a given weapon and skill, read health and knockdown. Cases: 387 melee
weapons by 9 categories (sample 5 per category = 45) x 3 skill levels, 22 firearms x 3 ranges, shove, stomp, bite, scratch. Next step: spec-writer probe c4 with the bot: send packet 156 once, read the zombie.
If it works: effort L; if not: client-driven only.

(Stage 3 ends here. Stage 4 follows.)

## 4. Cases available from data, against the 1,760 target (stage 4)

"Full" = one entity case per thing in the data (count and source in section 2). "First wave" = what a first campaign should record: all of them where the
generator is mechanical and the oracle run is seconds, a sample where each case costs real time or the case is statistical. "Target" = the row of
[sim-coverage](sim-coverage.md) (hand-designed rule cases). The target total is 1,760 (13 rows, sums checked: 200+250+120+200+80+150+150+100+120+60+150+80+100).

| Area (sim-coverage row) | Target | Full entity cases and source | First wave | Verdict on the target |
|---|---|---|---|---|
| Combat | 200 | 409 weapons (387 melee, 22 firearms) [scan] | 250 (45 sampled melee x 3 skills + 22 firearms x 3 + 50 rule cases) | right, if combat is observable at all (HB-26 probe decides); the sample is small because a swing costs real time |
| Zombie behaviour | 250 | 29 `ZombieLore` options (about 120 values) [probe]; 79 state classes (E) | 200 | right in size; but the oracle for it is the stock client in solo mode (driver L3: server-side zombies of a bot world stand still), so it waits for the client lock |
| Population | 120 | 75 zone definitions [probe]; 137 story classes (E); 6 x 2 spawn option mixes | 220 | too low: about double |
| Player body | 200 | 29 stats x 6 activities = 174; 26 moodles (about 200 boundary points); 17 body parts x 8 injuries = 136; 97 traits; treatments (Bandage 34, FirstAid 53, Wound 60 items); infection options 7 | 450 | too low: 2 to 3 times |
| Skills and XP | 80 | 42 perks; 97 traits + 25 professions; 144 skill books; 199 recipe-teaching items | 400 | too low: 5 times |
| Items and containers | 150 | 722 foods; 497 perishable; 256 cookable; 1,395 clothing; 308 containers; 150 drainables; 61 fluids; 144 fluid containers | 2,950 | far too low if entity cases count; keep 150 for hand-designed rules and track entity cases separately |
| Crafting and timed actions | 150 | 965 craft + 202 buildable recipes; 6,881 evolved entries; 68 fixers; 118 timed-action scripts | 681 (180 + 315 + 68 + 118) | too low: 4 times. Timed-action durations are shipped client Lua (driver L4): not an engine case |
| Farming, foraging, fishing, trapping | 100 | 55 plants; 1,678 forage definitions; 41 lures; 6 traps [probe] | 200 | about right; these run as shipped Lua, so each case is a Lua differential run (HB-41/48), cheap once the runtime exists |
| Vehicles | 120 | 241 scripts; 69 part ids; 10 vehicle fixings; driving physics needs a client driver | 340 (241 + 69 + 10 + 20 physics) | right for static rules; driving physics should be 20, not 100, until a driver exists |
| Animals | 60 | 10 species, 21 breeds, 30 stages, 6 genome entries [probe] | 120 | slightly low |
| World systems | 150 | 16 climate channels x 3 settings; 5 time options; 63 container types; fire, electricity, water by hand | 230 | about right |
| Navigation | 80 | not enumerable from data; path results may be unobservable on the server | 40 | too high until a feasibility probe (HB-46) shows what is observable |
| Sandbox options | 100 | 269 options: 87 enums with 601 values, 45 booleans, 135 numbers | 400 (each option at its default and one other value, enums at every value for the ones with an effect found by HB-28) | too low: 4 times |
| **Sum of the 13 rows** | **1,760** | | **6,481** | 3.7 times the target; about 4,700 of the 6,481 are generated entity cases |
| Not in the catalogue: loot | 0 | 2,241 room/container pairs + 325 vehicle distributions + 1,420 lists [shipped Lua load] | 300 | add an area (statistical) |
| Not in the catalogue: Lua API surface | 0 | 1,044 classes + 850 global functions + 267 events [probe] | 2,160 rows | add an area (exact, one table) |
| Not in the catalogue: mods | 0 | 233 Workshop items [scan] x (layout + load) | 466 | add an area |
| Not in the catalogue: server commands | 0 | 76 names (E) x 2 | 150 | add an area |
| Not in the catalogue: saves | 0 | 30 file kinds x 3 worlds + 2 databases | 90 | add an area |
| Not in the catalogue: movement speeds | 0 | 6 modes x load and injury states | 40 | add (client) |
| **Total with the six added areas** | | | **9,687** | |

Reading the table. (1) The 1,760 estimate was made before the data was counted; it is a good size for hand-designed rule cases (boundaries, quirks, the
ones that need thought) and far too small if each item, recipe and trait gets a case. (2) Entity cases cost one table line each once the area's generator exists
(`tests/sim/gen_<area>.py` in the series' format), so they should be budgeted by oracle run time, not by agent runs: the driver runs about 20,000 item creations in
0.4 s (oracle-capabilities O3) and a run starts in 15 s (L6). (3) The statistical areas (combat, zombies, loot, spawning, production) are the expensive ones and
the 5 sigma counts in [workflow](workflow.md) apply. (4) Realistic commitment: keep the 1,760 as the hand-designed budget, add the entity cases as their own
counter in the dashboard, and report both. Do not report a percentage as parity ([ledger](ledger.md)).

## 5. What needs no engine code, and the dependency graph

**Pure oracle and specs (start today, no `crates/` change):** HB-01, 02, 03, 04, 05, 06, 10 (recording), 11, 12, 19, 20, 21 (recording), 22 (recording), 23 (recording), 27
(recording), 28, 14 and, after the sim series' sub-items, 07, 08, 09, 13, 15, 16, 17, 18, 24. Each yields a golden, a spec, a Python reference check and a ledger row at
`specified`. That is 26 items with about 22,000 entity cases in full (HB-11 alone is 6,881, HB-22 about 4,000).

**Needs engine code** (and where it waits): HB-40 lua_bridge (`pz-lua` binding), HB-41/48/49/50 (Lua runtime), HB-42 save_roundtrip (`pz-save`), HB-44 ui_screens (M4 and the
client), HB-53 sim_determinism (`pz-sim` exists as a skeleton: can start), and the engine mate of every item above.

```
sim driver (tools/oracle/sim.py + spec/sim/*)                    [exists; sub-items 2 to 4 of that series in progress]
   |-- sub-item 2 items/containers --> HB-07 food_eat, HB-08 spoil, HB-09 clothing        (overlap: wait for the spec)
   |-- sub-item 3 body/skills      --> HB-13 xp, HB-15 moodles, HB-16 stats, HB-14, HB-17, HB-18
   `-- sub-item 4 generator        --> every gen_<area>.py

oracle only, no driver needed (explore / run.py scenarios):
   HB-01 api_surface --+--> spec/lua-api --> step 6.2 --> pz-lua-api ----+
   HB-03 lua_globals --+                                                  +--> M4 Lua (6.3) --> HB-41 --> HB-48, HB-49, HB-44
   HB-02 events -------+                                                  |         ^
   HB-40 lua_bridge (probes exist) ---------> pz-lua bridge --------------+         |
   HB-05 mods_real_layout --> pz-content (exists)                                       |
   HB-06 mods_load_baseline ---------------------------> HB-50 mod_compat_run -------+
   HB-10 craft_run, HB-11 evolved_run, HB-12 fixing --> crafting in pz-sim (M6)
   HB-19 climate, HB-20 time --> pz-climate --> farming/clothing temperature cases
   HB-22 loot (bot + world_region, many seeds) --> needs HB-41 for the Lua ItemPicker, containers in pz-world
   HB-27 population (bot) --> pz-zombies spawn, needs map_noise (done)
bot/client:
   HB-43 move_speeds (client lock) --> M2 Walk (the first sim number for the player entity)
   HB-26 combat probe (bot hit packets?) --> HB-25 zombie_lore (client solo) --> M5 Zombies
engine only:
   HB-53 sim_determinism --> every sim harness border and thread cases
```

## 6. Ledger rows, questions and document updates made with this backlog

- `spec/ledger/backlog.tsv` (new, 86 rows, all `unspecified`, origin `clean`): one row per behaviour family found in section 2 that had none, with the planned harness name and the
  count in the notes. The four rows already in `spec/ledger/gameplay.tsv` (the sim series) are not repeated. Ids start `sim.`, `lua.api.`, `lua.mods.`, `save.`, `world.`.
- `spec/QUESTIONS.md`: 7 oracle-feasibility questions added to the open list (section "Open").
- `docs/parity/sim-coverage.md`: a dated section "Counts found from the data (2026-11-05)" appended (the table of section 4, the six missing areas, the verdicts); nothing rewritten.
- `docs/plans/agent-queue.md`: new heading "Top 20 harness tasks (from the backlog, 2026-11-05)" with one-line briefs (section 8).
- `docs/plans/roadmap.md`: one dated entry per stage (4 entries).

## 7. Method notes and the things that did not work

- Plain `AddXP` on the XP object of an `IsoPlayer.new` player did nothing in two independent probes (this session and the sim series' C6). Lead: global `addXp`.
- `ItemPicker.fillContainer` on a bare container of type `counter` added no item: filling needs a room/container context (loot is placed at chunk load).
- `getBodyDamage():getTemperature()` raised an error on a script-made player; temperature goes through the thermoregulator (a spec question).
- A text search of the shipped Lua cannot tell which sandbox options Java reads: 260 of 269 option names occur in Lua code outside the presets (the options UI reads them all).
- The climate probe loop stops at the first failing index; the counts 13/2/1 are minimums, confirmed by the source constants (E): 13, 2, 1 (plus the count constant of each).
- A regex count of `vehicle` blocks in the vehicle script files gave 47, not 241: the stock scripts use header forms the regex missed; only the survey counts (241) are used here.
- The moodle table in Lua has 29 keys; the source lists 26 moodle constants (E); the other 3 keys are helpers (unconfirmed which).
- Counts marked (E) come from the decompiled source for existence only and are unconfirmed until an oracle run repeats them: 76 console command names, 137 story classes,
  79 state classes, 119 packet classes, 22,700 declared public methods, 26 moodle constants, 1,007 literal exposure calls.

## 8. The top 20 tasks

Order = score, with the gate shown. "Now" = no other work needed first. Cases are full / first wave. Each is one agent role (spec writer or harness author) unless noted;
engine work follows from the golden and the spec. Briefs are in `docs/plans/agent-queue.md`.

| # | Task | Gate | Cases (full / first wave) | Effort | Score |
|---|---|---|---|---|---|
| 1 | HB-01 api_surface_dump | now | 1,894 rows (89,782 method entries) | S (names), M (signatures) | 18 |
| 2 | HB-03 lua_boot_globals | now | 2,600 rows | S | 18 |
| 3 | HB-06 mods_load_baseline | now | 233 | S | 18 |
| 4 | HB-10 craft_run | now (spec-writer pass on the executor calls first) | 1,167 / 180 | M | 18 |
| 5 | HB-22 loot_distribution | now (bot + world dumps) | 4,000 / 300 | M | 18 |
| 6 | HB-27 population_spawn | now (bot) | 332 / 220 | M | 18 |
| 7 | HB-16 stat_dynamics | after sim body spec (sub-item 3) | 174 | S | 27 |
| 8 | HB-07 food_eat | after sim items spec (sub-item 2) | 722 foods (2,166 points) | S | 27 |
| 9 | HB-13 perk_xp | after sim skills spec and `sim.oracle.addxp.001` | 170 | S | 27 |
| 10 | HB-15 moodle_thresholds | after sim body spec | 26 moodles / 20 | S | 27 |
| 11 | HB-08 food_spoil_cook | after sim items spec | 753 / 150 | S | 18 |
| 12 | HB-09 clothing_protection | after sim body spec | 1,395 | S | 18 |
| 13 | HB-05 mods_real_layout | now | 233 | S | 12 |
| 14 | HB-02 events_dump | now | 267 | M | 12 |
| 15 | HB-11 evolved_run | now | 6,881 / 315 | S | 12 |
| 16 | HB-19 climate_channels | now (determinism check first) | 48 | M | 12 |
| 17 | HB-20 time_options | now | 40 | S | 12 |
| 18 | HB-43 move_speeds | client lock | 40 | M | 18 |
| 19 | HB-04 source_only_confirm (craft-recipes, fluids first) | now | about 90 rules | S per spec | 3 |
| 20 | HB-53 sim_determinism | now (engine only) | 30 | S | 9 |

Items 1 to 6, 13 to 17, 19 and 20 can start today without waiting for anyone; 7 to 12 are the highest-value extensions and wait only for the series' specs.

## 9. Provenance of this file

Class E read: yes, for existence and counts only (the list of event names, the exposure list of classes, console command names, state and story class files, enum member counts,
the shape of the craft executor's entry points via the shipped Lua of the crafting action); no rule, formula or constant was taken. Oracle runs: 20261105T001059Z-a0ef46,
20261105T001140Z-6ff1e0, 20261105T001821Z-1c1cc5 (stock dedicated server, explore scenario, scratch dirs, nothing left running). Data scans: the install's `media/scripts` and `media/lua`,
the golden dumps `recipes_dump` 20261103T140039Z-0c6855, `scripts_dump`, `tiles_dump`, and `spec/data/*.tsv`. Public documentation: none used. Other agents' work referenced:
`spec/sim/oracle-capabilities.md`, `spec/sim/scenario-format.md`, `spec/ledger/gameplay.tsv`.
