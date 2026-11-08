# Harness data_scripts

Exact-tier harness for script kinds read from `media/scripts` that have a Lua view of their parsed values: evolved
recipes, fixings, timed actions, models, sounds, vehicles, vehicle templates, mannequins, sound timelines, and (names,
bodies and versions only) animation meshes, physics shapes, clocks, engine RPM tables, runtime animations, ragdolls and
physics hit reactions (ledger rows `data.evolvedrecipes.parse.001`, `data.fixing.parse.001`,
`data.timedactions.parse.001`, `data.models.parse.001`, `data.sounds.parse.001`, `data.vehicles.parse.001`,
`data.vehicletemplates.parse.001`, `data.scripts.misc.001`; specs `spec/data/evolved-recipes.md`, `fixing.md`,
`timed-actions.md`, `models.md`, `sounds.md`, `vehicles.md`, `small-kinds.md`). Trait and profession lines
(`character-definitions.md`) are compared with one owner-accepted deferral: `getDescription` of the two kinds, which the
shipped Lua rewrites at boot (spec C10; `scenario.toml`, closes in phase 6). Vehicles, templates, traits, professions,
mannequins, sound timelines, animation meshes, physics shapes, clocks, engine RPM tables and runtime animations are in
`[compare] kinds`. Ragdolls and physics hit reactions (ragdolls.md; base getters only), entities (entity-components.md) and UI skins
(xui-skins.md) are in `[compare] kinds` too (2026-11-03): the engine probe writes them from the `ragdolls` of `pz-data-characters`,
the `entities` and `xui_skins` of `pz-data-entity-scripts`. `pending_kinds` is empty; the comparer treats plain JSON scalars inside extra objects
(counts, booleans, null faces) by kind and value. More kinds join
the same scenario and harness as their specs are written: add the kind to `[compare] kinds` in `scenario.toml` and to
the dump's kind list (`tools/oracle_mod/media/lua/server/PzrScriptsDump.lua`).

## What is compared

For every script object the oracle's script manager holds after boot (`getAllEvolvedRecipesList`,
`getAllFixing`, `getAllTimedActionScripts`, `getAllModelScripts`, `getAllGameSounds`, and the sound categories), the golden dump holds every value the object exposes through a
zero-argument getter (nested objects one or two levels), plus kind-specific `extra` fields. The engine side parses the
same install's `media/scripts` and must produce the same lines.

```
oracle:  python3 tools/oracle/run.py --scenario scripts_dump      (twice; the two runs must be identical)
engine:  cargo run -p pz-content --release --example content_probe -- scripts   --out {engine_out}/scripts_dump.jsonl   (the runner's {engine_out} is .local/engine/new; also reads the two rule value files from that folder;
         the Lua functions and textures a skin style names answer false: no Lua and no client here)
compare: python3 tools/parity/data_scripts/compare.py [--kinds a,b] [--show N] [--json OUT]
check:   python3 tools/parity/data_scripts/compare.py --self-test
runner:  python3 tools/parity.py run data_scripts
```

Golden runs: `.local/golden/scripts_dump/20261103T185602Z-e9aa9c` and `20261103T185641Z-7ded7f` (identical lines; 63
evolved recipes, 29 fixings, 118 timed actions, 3845 models, 3594 sounds, 10 sound categories, 241 vehicles, 69 vehicle
templates, 30 mannequins, 5 sound timelines, 75 animation meshes, 90 physics shapes, 8 clocks, 4 engine RPM tables, 2
runtime animations, 42 ragdolls, 10 physics hit reactions, 97 traits, 25 professions; the older runs
`20261103T181359Z-365855` and `20261103T181426Z-bdcb8a` hold the first six kinds, identical). Exit status 0 only when there is no difference. The rule checker
`tests/oracle/script_kinds/check_rules.py` reproduces the golden from the install's scripts with 0 differences.

## Engine output format (what the engine probe writes)

JSON lines, UTF-8. Order does not matter; other lines are ignored.

```
{"kind":"evolved_recipe"|"fixing"|"timed_action"|"model"|"sound"|"sound_category"|"vehicle"|"vehicle_template"|"mannequin"|"sound_timeline"|"animation_mesh"|"physics_shape"|"clock"|"engine_rpm"|"runtime_animation"|"ragdoll"|"physics_hit_reaction"|"entity"|"xui_skin"|"trait"|"profession","name":"<name>","order":<n>,
 "props":{"<getter name>":<encoded value>, ...},"extra":{"<field>":<value>, ...}}
```

A line is keyed by `kind` and `name` (the block name; for a fixing the name with its spaces). `order` is the position
in the game's list (specs O-E1, F11, T8), informative, not compared. `extra` fields are compared as properties named
`extra:<field>`:

| Kind | Field | Value |
|---|---|---|
| `evolved_recipe` | `items` | list of `"<item full type>\|<use>\|<c>"` texts, in the order of `getPossibleItems` (spec O-E2); `<c>` is `1` when the recipe's cooked test answers false for a fresh item of that type (the entry is marked cooked), else `0` |
| `evolved_recipe` | `lookup` | object with `base`, `base_cooked`, `result`, `result_cooked`: the recipe names (joined by `;`, list order) that `RecipeManager.getEvolvedRecipe` offers for a fresh item of the recipe's base or result item type, uncooked or cooked (spec K1) |
| `model` | `attachments` | list of `"<id>\|<bone or nil>\|<ox> <oy> <oz>\|<rx> <ry> <rz>\|<scale>"` texts, one per attachment in the model's order (spec M4, M10); numbers are the 32-bit values written with seven decimals, a negative zero without its sign |
| `sound` | `known` | `"b:true"` when the sound is in the sound table (spec S5); when false there are no other extra fields |
| `sound` | `clips` | sorted list of the distinct clips, each `"<event or nil>\|<file or nil>\|<volume>\|<pitch>\|<min distance or ->\|<max distance or ->\|<stop immediate>"` with numbers to seven decimals (spec S4, V2) |
| `sound` | `gameSound` | the sound's getters (`getCategory`, `getMasterName`, `getMaxDistanceOfClips`, `getName`, `getUserVolume`, `isLooped`) as an object of encoded values |
| `sound_category` | `sounds` | the sound names of the category in table order (spec S10); the line's `props` is only `getName` (the category) |
| `vehicle` | `extents`, `centerOfMassOffset`, `physicsChassisShape`, `shadowExtents`, `shadowOffset`, `extentsOffset`, `modelOffset` | vector texts: numbers written with seven decimals separated by one space (`1.6199820 1.1800880 4.7400079`), `nil` for `modelOffset` without a model; the values of spec V9 (after the scale) |
| `vehicle`, `vehicle_template` | `models`, `attachments`, `areas`, `wheels`, `passengers`, `physics`, `partsScript` | lists of texts in the script's order: model `<id>\|<file>\|<scale>\|<offset>\|<rotate>\|<parent>\|<self>`, attachment `<id>\|<bone>\|<offset>\|<rotate>\|<scale>\|<canAttach joined by ;>\|<zoffset>\|<updateConstraint>`, area `<id>\|x\|y\|w\|h`, wheel `<id>\|<offset>`, passenger `<id>\|<positions joined by ;>` with a position `<id>,<offset>,<rotate>,<area>`, physics shape `<box\|sphere\|mesh>\|<offset>\|<extents>\|<rotate>\|<radius>\|<script>`, script part `<id>\|<mechanicArea>\|<durability>\|<mechanicRequireKey>\|<repairMechanic>\|<model count>`; `nil` for none, numbers with seven decimals (spec V9 to V12, A1, A2, P2, T1, Y1) |
| `vehicle`, `vehicle_template` | `crawlOffsets` | list of the crawl offsets as the shortest text of each 32-bit number (spec V10); compare as numbers, an empty list for templates |
| `vehicle`, `vehicle_template` | `steeringClamp`, `flags`, `zombieType`, `specialKeyRing` | `steeringClamp`: `getSteeringClamp(speed)` for speeds 0, 10, 20, 45, 90, 200 with seven decimals (V33); `flags`: `notKillCrops=<b>`, `neverSpawnKey=<b>`, `useChassisPhysicsCollision=<b>`; the lists, `["nil"]` when none (V8, V12) |
| `vehicle` | `parts` | one object per part of a vehicle made from the script (spec T4): `id`, `area`, `category`, `mechanicArea`, `itemType` (`;` joined, `nil`), `specificItem`, `parent`, `childCount`, `setAllModelsVisible`, `wheelIndex`, `durability`, `mechanicRequireKey`, `repairMechanic`, `trunk`, `seat`, `door` (texts `true`/`false`), `window` (`nil` or the openable flag), `container` (`<capacity>\|<contentType>\|<seat number>\|<open>\|<close>\|<put>\|<take>`, absent without a container), `models` (model texts), `tables` (`<name>={<sorted entries>}` with `s:`/`n:` keys and `string:` values, nested tables in braces, spec T3), `functions` (`<name>=<function>` sorted by name), `anims` (sorted ids); a part without an id has no `id` field. The names asked for are in the runner's names file. |
| `vehicle` | `skins`, `runtimeScript` | texture of each skin by `setSkinIndex(i)`; the full name the object reports |
| `vehicle_template` | `script` | the getters of the template's own script as an object of encoded values (spec V22) |
| `sound_timeline` | `positions` | sorted `<key>=<position>` texts for the keys the scripts use (spec N1) |
| `trait`, `profession` | `xpBoosts` | sorted `<perk id>=<level>` texts (spec character-definitions C4) |
| `entity` | `components` | list in script order of objects `{"type":<Type>, "props":{encoded getters of the component script}, ...}` with the type names of entity-components C1 (`CraftRecipeComponent` for the recipe component); extra keys per type: `SpriteConfig` `faces` (6 entries, `null` or `{"name","width","height","zLayers","light":"x y z","layers":[[row texts]]}`, a row text is the tiles joined by one space with `-blocks`/`-free` for empty spaces), `ContextMenuConfig` `entries` (objects of the entry getters), `CraftBench` `fluidChannels`/`energyChannels` (printed text, not compared), `CraftRecipeComponent` `translationName` (entity-components C2/N7, xui-skins K19) |
| `xui_skin` | `entityStyles`, `colors`, `styles` | `entityStyles`: object alias (`""` for the skin's default) to `{"window","style","displayName","description","buildDescription","canOpen","open","icon","components":{<Type>:{"panel","style","enabled","order","displayName","icon"}}}` for every alias found in the skin texts and entity scripts (an alias the skin lacks reports the default style); `colors`: name to `"r g b a"` (4 decimals) or `"nil"`; `styles`: `"<Class>"` or `"<Class> <alias>"` to an object variable name to `"<Type>\|<isValueSet>\|<getValueString>"`, variables in the style's own order (xui-skins K12, K14) |
| `fixing` | `fixes` | list of `"<required item>=<names joined by ;>"`, one per entry of the fixing's required item list: the fixings `FixingManager.getFixes` returns for that item, in list order (spec F10) |

Encoded values are those of `data_items` and `data_recipes` (`b:`, `n:`, `s:`, `o:`, lists, `{"set":[..]}`,
`{"class":C,"props":{..}}`; a property whose value is null is left out). Objects that the dump expands: the item entries
of an evolved recipe (class `zombie.scripting.objects.ItemRecipe`, getters `getFullType`, `getModule`, `getName`,
`getUse`) and the fixers and skills of a fixing (classes `zombie.scripting.objects.Fixing$Fixer`,
`zombie.scripting.objects.Fixing$FixerSkill`; copy the class texts from the golden). `getItemsList` is an opaque text
of the item map with `@ADDR` in place of addresses: its key order is the item order of spec O-E2; copy the shape from
the golden. Floats (`getMinimumWater`, `getConditionModifier`) are 32-bit values written as the nearest double.

Which getters exist is in the golden `meta` line (`classes`).

## Rules that live in domain crates

Two values in the dump come from rules that moved out of `pz-data` (data-split step A3): the traits each trait excludes
once granted traits are counted (`getMutuallyExclusiveTraits`, `hasMutuallyExclusiveTraits` of trait lines; rule
`pz_actors::trait_exclusions`, spec character-definitions C7) and the crawl offsets of a vehicle (`crawlOffsets` of
vehicle lines; rule `pz_vehicles::crawl`, spec vehicles V10). The `pz-content` probe cannot call a domain crate, so
`scenario.toml` runs two probes first, `actors_probe trait-exclusions` and `vehicles_probe crawl-offsets`. Each writes a
small tab separated file (`.local/engine/scripts_trait_exclusions.tsv`, `.local/engine/scripts_crawl_offsets.tsv`; one row per
trait or vehicle, `pz_probe_kit::rule_values`), and `content_probe scripts` reads both from the folder of its dump and refuses to run if a trait or a
vehicle has no row. The dump `.local/engine/scripts_dump.jsonl` is still written by that one probe, so its bytes are the
same as before the move.

## Known weaknesses

- The golden is the stock scripts only; the rules about mods, merging and bad values are checked by experiments E24
  to E28 (`tests/oracle/script_kinds/`, checked by `check_experiments.py` against explore runs).
- Properties with no Lua getter (`AddIngredientIfCooked`, `CanAddSpicesEmpty`, `Template`, `muscleStrainParts`) are only
  seen through other values.
