# Script block kinds: survey of the stock scripts

Ledger id: data.scripts.kinds.001        Tier: exact (counts)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

A survey of every block kind in the install's `media/scripts` (class A, read as data; identifiers and counts only), so
that parsers can be planned kind by kind. The file format they share is [item-scripts](item-scripts.md) "Grammar" and
"Files and order"; the `item` kind is specified there and in [item-derived-properties](item-derived-properties.md),
the `craftRecipe` kind and entity recipes in [craft-recipes](craft-recipes.md). Counts come from a generic reading of
the block structure (the generic block rules of craft-recipes "Grammar of a recipe block"), made on 2026-11-03 with
`tools/oracle/pzscript.py`; keys are case-folded. Which kinds the game registers was read from the decompiled source
(class E, names only) and the stock use of each was counted from the scripts. Provenance: `spec/PROVENANCE.md`.
Note on vehicles (2026-11-03, measured): the stock `vehicle` blocks use four keys the game does not read
(`brakingForce`, `frontEndHealth`, `rearEndHealth`, `seatNumber`), see [vehicles](vehicles.md) V8.

## Files

S1. 1004 `.txt` files: `generated/` 753 (items 15, recipes 43, entities 226 of which some hold craft recipes in
    `craftRecipes/` or `cratRecipes/` subfolders, sounds 150, vehicles 292, characters 2, physics 1, weapons 1,
    `TEMPORARY_TESTING_new_items` 1, and 22 single files at its top), `entities/` 183 (UI skin files only),
    `xui/` 64, `ragdolls/` 4. Every file holds one or more `module Base` blocks; no other module is used.
S2. No stock file fails to read with the generic rules (no unclosed block).

## Block kinds

Kinds registered by the game (first word of a block header at module level) with their stock block counts; the
distinct-name count is lower when a name is defined more than once.

| Kind | Blocks | Names | Where | Specified |
|---|---|---|---|---|
| `item` | 5105 | 5092 | generated/items | yes: item-scripts, item-derived-properties |
| `model` | 3848 | 3845 | generated/models_*.txt, vehicles, weapons | yes: [models](models.md) (names also item-derived-properties D16, D17) |
| `sound` | 3596 | 3594 | generated/sounds | yes: [sounds](sounds.md) |
| `craftRecipe` | 965 | 965 | generated/recipes (623), generated/entities (342) | yes: craft-recipes |
| `xuiSkin` | 254 | 4 | entities/ (191), xui/ (63) | yes: [xui-skins](xui-skins.md) |
| `vehicle` | 241 | 241 | generated/vehicles | yes: [vehicles](vehicles.md) |
| `entity` | 219 | 219 | generated/entities | yes: [entity-components](entity-components.md); the `CraftRecipe` component in craft-recipes N1 to N3 |
| `timedAction` | 119 | 118 | generated/timedactions.txt | yes: [timed-actions](timed-actions.md) |
| `character_trait_definition` | 97 | 97 | generated/characters | yes: [character-definitions](character-definitions.md) |
| `physicsShape` | 90 | 90 | generated/models_isoobject_physicsShape.txt | source only: [small-kinds](small-kinds.md) |
| `template` | 77 | 69 | generated/vehicles (all `template vehicle <Name>`) | yes (vehicle templates): [vehicles](vehicles.md) |
| `animationsMesh` | 75 | 75 | generated/animations_meshes.txt, models_isoobject_animationsMesh.txt | source only: small-kinds |
| `ragdoll` | 66 | 66 | ragdolls/ | yes: [ragdolls](ragdolls.md) (24 anchors are disabled and not in the table) |
| `evolvedrecipe` | 63 | 63 | generated/evolvedrecipes.txt (62), generated/recipes (1) | yes: [evolved-recipes](evolved-recipes.md) |
| `fluid` | 61 | 61 | generated/fluids*.txt | names and order only (craft-recipes O5) |
| `mannequin` | 30 | 30 | generated/mannequins.txt | yes: small-kinds |
| `fixing` | 29 | 29 | generated/fixing.txt (19), generated/vehicles (10) | yes: [fixing](fixing.md) |
| `character_profession_definition` | 25 | 25 | generated/characters | yes: character-definitions |
| `physicsHitReaction` | 10 | 10 | generated/physics | yes: [ragdolls](ragdolls.md) |
| `clock` | 8 | 8 | generated/clocks.txt | source only: small-kinds |
| `energy` | 7 | 7 | generated/energies.txt | names only (craft-recipes P6, P7) |
| `soundTimeline` | 5 | 5 | generated/sounds | yes: small-kinds |
| `vehicleEngineRPM` | 4 | 4 | generated/sounds | source only: small-kinds |
| `animation` | 2 | 2 | generated/animations.txt | source only: small-kinds |
| `xuiConfig` | 1 | 1 | xui/ | yes: [xui-skins](xui-skins.md) K13 |

S3. Registered kinds with no stock block (a mod may use them): `recipe`, `uniquerecipe`, `itemConfig`, `spriteModel`,
    `xuiLayout`, `xuiStyle`, `xuiDefaultStyle`, `xuiGlobalColors`, `itemFilter`, `fluidFilter`, `stringList`,
    `template entity <Name>` (entity templates). Source: class E (names), stock scripts (zero uses).
S4. `template` blocks have a two-word name: the template's kind (`vehicle` in all 77 stock blocks; `entity` is the
    other kind) and its name. Vehicles name templates with `template = <Name>` (2659 uses) and `template! = <Name>`
    (186 uses; the key text includes the `!`).
S5. Names repeated within one module (stock): `item` 13, `model` 3, `sound` 2, `timedAction` 1, `template` 8, and
    `xuiSkin` 250 (four skins, `default` among them, assembled from many files). How each kind merges a repeated
    name is per kind: items merge (item-scripts M1), craft recipes merge (craft-recipes M2), evolved recipes, fixings and
    timed actions merge key by key (evolved-recipes E8, fixing F9, timed-actions T6), models merge but reset their
    plain settings and lose their name (models M7), **sounds are replaced completely** (sounds S7), vehicles merge
    without any reset (vehicles R2), **vehicle templates are replaced completely** (vehicles R5), mannequins clear their
    text values and keep `female` (small-kinds M2), sound timelines clear their positions (small-kinds N2); the others
    are not specified.
S6. Names may contain spaces: all 29 `fixing` names are two or more words (the name is the header text after the
    kind word). In every kind read by the old reader (items, evolved recipes, fixings) or the block reader, the kind
    word is also removed from the name wherever it occurs inside it, and only in the exact case of the tag
    (`item`, `evolvedrecipe`, `fixing`, `timedAction`, `model`, `sound`).

## Keys and nested blocks per kind

Top-level keys of each kind with their use counts (case-folded), and the nested block shapes (`<id>` = the block has
a name after its kind word) with counts. `item` is in item-scripts.

| Kind | Keys | Nested blocks |
|---|---|---|
| `craftRecipe` | `time` 965, `tags` 965, `category` 930, `timedaction` 885, `xpaward` 560, `skillrequired` 458, `needtobelearn` 385, `autolearnall` 160, `oncreate` 147, `autolearnany` 126, `allowbatchcraft` 112, `metarecipe` 72, `tooltip` 38, `overlaystyle` 34, `ontest` 20, `recipegroup` 9, `icon` 4, `researchskilllevel` 2, `researchany` 1 | `inputs` 965; `outputs` 954; `itemMapper <id>` 227; `overlayMapper` 3 |
| `entity` | (none) | (none) |
| `fluid` | `colorreference` 61, `displayname` 61 | `Categories` 61; `BlendWhiteList` 56; `BlendWhiteList > categories` 56; `Properties` 51; `Poison` 10 |
| `energy` | `displayname` 7, `color` 7, `icontexture` 7, `horizontalbartexture` 7, `verticalbartexture` 7 | (none) |
| `fixing` | `fixer` 45, `require` 29, `conditionmodifier` 9, `globalitem` 8 | (none) |
| `evolvedrecipe` | `baseitem` 63, `maxitems` 63, `resultitem` 63, `name` 63, `template` 63, `cookable` 45, `canaddspicesempty` 43, `addingredientifcooked` 38, `minimumwater` 20, `addingredientsound` 11 | (none) |
| `model` | `mesh` 3848, `scale` 3175, `texture` 2743, `shader` 255, `static` 188, `animationsmesh` 123, `invertx` 100, `undocorescale` 81, `cullface` 18, `postprocess` 2, `boneweight` 2, `colorred` 1, `colorgreen` 1, `colorblue` 1, `specialkeyring` 1 | `attachment <id>` 2359 |
| `sound` | `category` 3596, `master` 50, `loop` 32, `maxinstancesperemitter` 22 | `clip` 3596 |
| `vehicle` | `template` 2659, `extents` 233, `centerofmassoffset` 233, `physicschassisshape` 233, `shadowextents` 224, `shadowoffset` 224, `template!` 186, `mass` 124, `zombietype` 110, `mechanictype` 104, `enginerepairlevel` 104, `playerdamageprotection` 104, `texturemask` 104, `texturelights` 104, `texturedamage1overlay` 104, `texturedamage2overlay` 104, `texturedamage1shell` 104, `texturedamage2shell` 104, `texturerust` 104, `engineforce` 104, `enginequality` 104, `engineloudness` 104, `maxspeed` 104, `rollinfluence` 104, `steeringincrement` 104, `steeringclamp` 104, `suspensionstiffness` 104, `suspensioncompression` 104, `suspensiondamping` 104, `maxsuspensiontravelcm` 104, `suspensionrestlength` 104, `wheelfriction` 104, `frontendhealth` 104, `rearendhealth` 104, `seats` 104, `brakingforce` 102, `stoppingmovementforce` 102, `enginerpmtype` 72, `extentsoffset` 67, `issmallvehicle` 67, `specialkeyring` 62, `carmechanicsoverlay` 40, `carmodelname` 31, `neverspawnkey` 23, `offroadefficiency` 14, `speciallootchance` 14, `specialkeyringchance` 8, `usechassisphysicscollision` 4, `gearratiocount` 2, `gearratior` 2, `gearratio1` 2, `gearratio2` 2, `gearratio3` 2, `gearratio4` 2, `gearratio5` 2, `animaltrailersize` 2, `seatnumber` 1 | `part <id> > table <id>` 1816; `part <id>` 1304; `area <id>` 1155; `passenger <id> > position <id>` 772; `attachment <id>` 463; `wheel <id>` 412; `passenger <id>` 380; `skin` 290; `model` 241; `part <id> > lua` 205; `part <id> > container` 96; `passenger <id> > switchSeat <id>` 88 (+6 more) |
| `template` | `template` 653, `mechanictype` 26, `enginerepairlevel` 26, `playerdamageprotection` 26, `texturemask` 26, `texturelights` 26, `texturedamage1overlay` 26, `texturedamage2overlay` 26, `texturedamage1shell` 26, `texturedamage2shell` 26, `texturerust` 26, `extents` 26, `mass` 26, `physicschassisshape` 26, `centerofmassoffset` 26, `engineforce` 26, `enginequality` 26, `engineloudness` 26, `maxspeed` 26, `brakingforce` 26, `rollinfluence` 26, `steeringincrement` 26, `steeringclamp` 26, `suspensionstiffness` 26, `suspensioncompression` 26, `suspensiondamping` 26, `maxsuspensiontravelcm` 26, `suspensionrestlength` 26, `wheelfriction` 26, `frontendhealth` 26, `rearendhealth` 26, `seats` 26, `stoppingmovementforce` 25, `usechassisphysicscollision` 16, `template!` 14, `offroadefficiency` 12, `enginerpmtype` 11, `extentsoffset` 7, `issmallvehicle` 6, `gearratiocount` 1, `gearratior` 1, `gearratio1` 1, `gearratio2` 1, `gearratio3` 1, `gearratio4` 1 | `part <id> > table <id>` 477; `part <id>` 371; `area <id>` 154; `wheel <id>` 104; `part <id> > anim <id>` 86; `part <id> > lua` 82; `physics <id>` 62; `attachment <id>` 52; `part <id> > container` 43; `part <id> > table <id> > items` 34; `part <id> > table <id> > items > 1` 34; `passenger <id> > switchSeat <id>` 30 (+10 more) |
| `timedAction` | `metabolics` 119, `actionanim` 119, `sound` 75, `prop2` 61, `prop1` 48, `musclestrainfactor` 37, `musclestrainskill` 37, `musclestrainparts` 37, `completionsound` 25, `soundtime` 9, `animvarkey` 4, `animvarval` 4 | (none) |
| `xuiSkin` | (none) | `entity <id>` 238; `entity <id> > components` 31; `entity <id> > components > CraftLogic` 31; `ISItemSlotPanel <id>` 15; `ISButton <id>` 12; `ISImage <id>` 7; `ISItemSlot <id>` 7; `ISFluidSlotPanel <id>` 6; `ISTableLayoutCell <id>` 5; `ISEnergyBar <id>` 4; `ISEnergySlotPanel <id>` 4; `ISLabel <id>` 3 (+80 more) |
| `xuiConfig` | (none) | `String` 1; `StringList` 1; `TranslateString` 1; `Double` 1; `Boolean` 1; `FontType` 1; `Color` 1; `Texture` 1 |
| `character_trait_definition` | `isprofessiontrait` 97, `disabledinmultiplayer` 97, `charactertrait` 97, `cost` 97, `uiname` 97, `uidescription` 84, `mutuallyexclusivetraits` 70, `xpboosts` 35, `grantedrecipes` 18, `grantedtraits` 2 | (none) |
| `character_profession_definition` | `characterprofession` 25, `cost` 25, `uiname` 25, `iconpathname` 24, `xpboosts` 24, `grantedrecipes` 15, `grantedtraits` 12, `uidescription` 8 | (none) |
| `animationsMesh` | `meshfile` 75, `keepmeshanimations` 52, `animationdirectory` 25, `animationprefix` 21, `postprocess` 2 | (none) |
| `animation` | (none) | `CopyFrame` 2; `CopyFrames` 1 |
| `mannequin` | `female` 30, `model` 30, `texture` 30, `animset` 30, `animstate` 30, `pose` 30, `outfit` 30 | (none) |
| `ragdoll` | `bone` 34, `bodypart` 34, `reverse` 34, `original` 34, `enabled` 34, `part` 22, `lineardamping` 11, `angulardamping` 11, `deactivationtime` 11, `linearsleepingthreshold` 11, `angularsleepingthreshold` 11, `friction` 11, `rollingfriction` 11, `calculatelength` 11, `radius` 11, `height` 11, `gap` 11, `shape` 11, `mass` 11, `offset` 11, `joint` 10, `constrainttype` 10, `constraintparta` 10, `constraintpartb` 10, `constraintaxisa` 10, `constraintaxisb` 10, `constraintpositionoffseta` 10, `constraintpositionoffsetb` 10, `constraintlimit` 10 | (none) |
| `physicsShape` | `mesh` 90, `translate` 90, `rotate` 90 | (none) |
| `physicsHitReaction` | `impulse_pelvis` 10, `impulse_spine` 10, `impulse_head` 10, `impulse_left_upper_leg` 10, `impulse_left_lower_leg` 10, `impulse_right_upper_leg` 10, `impulse_right_lower_leg` 10, `impulse_left_upper_arm` 10, `impulse_left_lower_arm` 10, `impulse_right_upper_arm` 10, `impulse_right_lower_arm` 10, `upwardimpulse_pelvis` 10, `upwardimpulse_spine` 10, `upwardimpulse_head` 10, `upwardimpulse_left_upper_leg` 10, `upwardimpulse_left_lower_leg` 10, `upwardimpulse_right_upper_leg` 10, `upwardimpulse_right_lower_leg` 10, `upwardimpulse_left_upper_arm` 10, `upwardimpulse_left_lower_arm` 10, `upwardimpulse_right_upper_arm` 10, `upwardimpulse_right_lower_arm` 10 | (none) |
| `clock` | `replacementsprite` 8, `north` 6, `handoffset` 6 | `hand <id>` 12 |
| `soundTimeline` | `idle` 4, `electricityon` 1 | (none) |
| `vehicleEngineRPM` | `version` 4 | `data` 20 |

Nested keys of the smaller kinds: `fluid > Properties`: `thirstchange` 47, `calories`, `carbohydrates`, `lipids`,
`proteins` 44 each, `hungerchange` 43, `unhappychange` 40, `fatiguechange`, `stresschange` 39 each, `alcohol`,
`flureduction`, `painreduction`, `endurancechange`, `foodsicknesschange` 31 each; `fluid > Poison`: `maxeffect`,
`minamount`, `diluteratio` 10 each; `fluid > BlendWhiteList`: `whitelist` 56, with a nested `categories` block;
`fluid > Categories` and `fluid > BlendWhiteList > categories` hold bare words (entries without `=`: category names
`beverage` 50, `alcoholic` 19, `hazardous` 9, `industrial` 9, `water`, `poisons`, `colors` 3 each, `fuel`, `medical`,
`dyes`, `hairdyes` 1 each, as case-folded); `sound > clip`: `event` 3595, `distancemax` 280, `volume` 1, `file` 1;
`model > attachment`: `rotate` 2355, `offset` 2347, `scale` 794, `bone` 178; `clock > hand`: `length`, `thickness`,
`texture`, `rgba` 12 each, `textureinfo` 4; `vehicleEngineRPM > data`: `gearchange`, `aftergearchange` 20 each;
`animation > CopyFrame`: `frame`, `source`, `sourceframe`; `animation > CopyFrames`: `frame`, `source`,
`sourceframe1`, `sourceframe2`.

### Entity components

`entity` blocks have no keys of their own; all content is in `component <Kind> { ... }` blocks (219 entities):

| Component kind | Entities | Keys (case-folded, with counts; `(line) w` = an entry without `=` starting with word w) | Nested blocks |
|---|---|---|---|
| `UiConfig` | 215 | `xuiskin` 215, `entitystyle` 215, `uienabled` 215 | (none) |
| `SpriteConfig` | 210 | `skillbasehealth` 101, `oncreate` 70, `health` 69, `corner` 40, `isthumpable` 34, `onisvalid` 24, `breaksound` 17, `canbepadlocked` 16, `logicclass` 13, `previousstage` 10, `dontneedframe` 9, `isprop` 7, `bonushealth` 6, `needtobeagainstwall` 5, `timedactiononisvalid` 3, `needwindowframe` 1, `lightradius` 1, `lightsourceitem` 1, `lightsourcefuel` 1, `debugitem` 1, `ispole` 1 | `face <id` 519; `face <id> > layer` 519 |
| `CraftRecipe` | 202 | `time` 202, `tooltip` 201, `timedaction` 201, `category` 200, `xpaward` 154, `skillrequired` 133, `onaddtomenu` 76, `tags` 75, `needtobelearn` 32 | `inputs` 202 |
| `CraftBench` | 35 | `recipes` 35 | (none) |
| `ContextMenuConfig` | 14 | (none) | `contextEntry` 14 |
| `FluidContainer` | 11 | `containername` 11, `capacity` 11, `initialpercentmin` 11, `initialpercentmax` 11, `rainfactor` 7, `inputlocked` 1, `fillswithcleanwater` 1, `hiddenamount` 1 | `Fluids` 3; `whitelist` 1 |
| `CraftBenchSounds` | 9 | `addinput` 7, `removeinput` 7, `startcraft` 7, `addfuel` 2, `lightfire` 2, `running` 2 | (none) |
| `SpriteOverlayConfig` | 8 | (none) | `style <id> > progress <id> > face <id` 266; `style <id> > progress <id> > face <id> > layer` 266; `style <id> > progress <id` 134; `style <id` 45 |
| `WallCoveringConfig` | 8 | `type` 8, `sign` 5 | (none) |
| `Resources` | 7 | (none) | `group <id` 14 |
| `DryingCraftLogic` | 7 | `recipes` 7, `startmode` 7, `inputgroup` 7, `outputgroup` 7, `actionanim` 7 | (none) |

S7. Component kinds that items use (FluidContainer, Durability, ContextMenuConfig, Attributes) are in
    item-derived-properties C1 to C7; on entities, `FluidContainer` also has `whitelist` (1) and `Fluids` (3)
    blocks and the keys `initialpercentmin`/`initialpercentmax` (11 each). `CraftRecipe` is in craft-recipes N1.
    The other nine kinds (UiConfig, SpriteConfig, CraftBench, CraftBenchSounds, SpriteOverlayConfig,
    WallCoveringConfig, Resources, DryingCraftLogic, ContextMenuConfig on entities) are specified in
    [entity-components](entity-components.md) (2026-11-03).

## Special value syntaxes

S8. Seen in the stock scripts (identifiers only), beyond item-scripts I1 to I11:

| Syntax | Kinds | Example shape |
|---|---|---|
| input and output lines (words, not `key = value`) | craftRecipe `inputs`/`outputs`, entity `CraftRecipe` | `item 1 tags[base:awl] mode:keep flags[MayDegradeLight]` (craft-recipes P5 to P8). Stock words after the amount: item lists, `tags[]` 1928, `flags[]` 1923 input and 46 output, `mode:` 1769 (`keep` 1499, `destroy` 244, fluid `mixture` 26), `mappers[]` 218, `mapper:` results 227, `variable[a:b]` amounts 33 input and 33 output, `categories[]` 25, `overlayMapper` 3; 51 input and 6 output flag names |
| attached `-` and `+` lines | craftRecipe `inputs` | `-fluid 10.0 [Water]` (56 stock lines) |
| `<perk id>:<level>` lists | craftRecipe `SkillRequired`, `xpAward`, `AutoLearnAny`, `AutoLearnAll`; trait and profession `xpboosts` | `Woodwork:3;Carving:1` |
| `<item>; <perk>=<level>` | fixing `Fixer`, `GlobalItem` | a key whose value itself holds `=` (fixing needs its own entry rule) |
| bare-word lists (entries without `=`) | fluid `Categories`, `BlendWhiteList > categories`, xuiConfig children | `Beverage,` |
| `a:b:c` colours | energy `Color` | three decimals separated by `:` |
| paths | energy textures, model `mesh`/`texture`, sound `clip > file` | `media/ui/...` |
| `template = <Name>`, `template! = <Name>` | vehicle, template | S4 |
| repeated keys that accumulate | fixing `Fixer` (45 entries in 29 blocks), vehicle `template` | per kind |
| item mappers | craftRecipe `itemMapper <Name>` | `<result> = <pattern>[;<pattern>]`, `default = <item>` (craft-recipes P9) |
| space-separated words in a value | SpriteConfig `face <dir> > layer > row` | `row = <tile> <tile> <tile>` |

## Priority for the parsers (ledger rows in `spec/ledger/data.tsv`)

1. `craftRecipe` and entity recipes: specified (craft-recipes); closes the six item deferrals.
2. `fluid` (item fluid containers, recipe fluid lines, the deferred fluid filter names), `energy`.
3. `entity` components other than CraftRecipe (item-derived-properties Q-comp rest).
4. `evolvedrecipe`, `fixing` (items name them; recipes for food and repair): specified 2026-11-03 (evolved-recipes,
   fixing).
5. `timedAction`, `model`, `sound`: specified 2026-11-03 (timed-actions, models, sounds). `xuiSkin` (entity recipe
   names) is still open.
6. `vehicle`, `template`, character traits and professions, mannequins, sound timelines: specified 2026-11-03 (vehicles,
   character-definitions, small-kinds). Animation meshes, animations, physics shapes, clocks and engine RPM tables:
   read from the source only (small-kinds). Ragdolls and physics hit reactions: specified 2026-11-03 (ragdolls).

## Which reader a kind uses (2026-11-03, measured)

S9. Keys and entries are read in three ways. Evolved recipes and fixings: case-sensitive keys, the entry cut at its
    first `=`, the last entry without a comma kept (evolved-recipes E2). Timed actions and models: case-insensitive
    keys (model attachments exact case), the generic block rules, the last entry without a comma lost. Sounds:
    case-sensitive keys, the entry cut at every `=` (sounds S2), the last entry without a comma lost. Vehicles and
    vehicle templates: case-sensitive keys (two exceptions), top level entries cut at every `=` (an entry without a
    value removes the vehicle), nested block entries cut at the first `=` (vehicles G3, G4). Mannequins, sound timelines,
    traits, professions, clocks, shapes, meshes: case-insensitive keys (sound timeline positions exact case).
S10. (quirk Q016) **The block reader skips the character right after a nested block's closing brace** (a comma there is lost, `}}`
    leaves the inner block open): every kind read with the generic block rules (vehicles G2; checked on vehicles and
    models). Not the old reader of items, evolved recipes and fixings.

## Sources

- The install's `media/scripts` (1004 files) read as data on 2026-11-03 (class A; counts, kind and key names only).
- Class E: the list of registered block kind names and of entity component kind names (names only); for the kinds
  specified on 2026-11-03 see the provenance entries of their specs.
