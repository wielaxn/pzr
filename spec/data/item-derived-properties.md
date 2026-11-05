# Item properties that no single key sets: derived values, registration, display names, components

Ledger ids: data.items.derived.001, data.items.registry.001, data.items.display.001, data.items.components.001
(stock component kinds), plus corrections to data.items.properties.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Companion of [item-scripts](item-scripts.md), which covers the file format, item blocks and the values that one key
sets. This file covers every item property in the golden dump that is computed from several keys, from other blocks,
from other data files, or at registration. Examples are invented.

Written by a spec writer who read the decompiled source (class E) to find the rules; every rule below was then
reproduced with the oracle (golden dump over all 5092 stock items, and experiments E12 to E15 with invented scripts),
except where a rule says "source only". Provenance entry: `spec/PROVENANCE.md`. Nothing here describes how the
original is written; the implementer needs only this file, the golden outputs and the install's data files.

Evidence used throughout:

- golden `items_dump` runs `20261103T095124Z-4ac2cd` and `20261103T095403Z-572501` (stock, 5092 items);
- E12 explore run `20261103T115954Z-3005de` (scripts `tests/oracle/item_scripts/scripts/e12_*`, probe
  `probes/derived.lua`, mod `T20`);
- E13 run `20261103T120236Z-c22a3f` (mods `T21`, `T22`: base-file replacement, `common/` layout, moveable weight);
- E14 run `20261103T120315Z-b4709d` (mods `T24`, `T23`: unterminated file across mods);
- E15 run `20261103T120624Z-1aa2bf` (mod `T25`: enabled flags, components, duplicate model across files).

## Behaviour

When all script files are read, every item gets values that depend on its item type, its display category, its tags
and other keys together; some refer to other blocks (model blocks), to other data files (translations, the clothing
file table) or to registration order. Lua reads them through the same getters as the key-set values.

## Inputs

- The merged keys of each item (item-scripts.md: Merging), in the order the entries were applied.
- The `model` blocks of all modules (names only, and whether a name is defined more than once in a module).
- `media/lua/shared/Translate/EN/ItemName.json` of the install (display names).
- `media/fileGuidTable.xml` of the install (clothing assets).
- The file load order and the definitions seen in it (registry ids, script versions).
- The world's sandbox option `DiscomfortFactor` (the oracle server uses 0.8, the value in its generated
  `Server/pzr_oracle_SandboxVars.lua`; range 0 to 10).

## Rules

Display categories, tags and item types below are compared exactly as stored: categories case-sensitively as written
in the script (`tool` is not `Tool`, E12 L15), tags and types in their stored lowercase `base:` form.

### Loot flags and loot type

D1. `isMementoLoot`: tag `base:ismemento`, or display category `Memento`.
D2. `isCookwareLoot`: display category `CookingWeapon` or `Cooking`.
D3. `isMaterialLoot`: display category `MaterialWeapon` or `Material`.
D4. `isFarmingLoot`: display category `GardeningWeapon` or `Gardening`, or tag `base:farmingloot`.
D5. `isToolLoot`: display category `ToolWeapon` or `Tool`.
D6. `isSurvivalGearLoot`: key `SurvivalGear` is true, or display category `FishingWeapon`, `Fishing`, `Trapping`,
    `Camping` or `FireSource`.
D7. `isMedicalLoot`: key `Medical` is true, or display category `FirstAid` or `FirstAidWeapon`.
D8. `isMechanicsLoot`: key `MechanicsItem` is true, or display category `VehicleMaintenance` or
    `VehicleMaintenanceWeapon`.
    The keys `SurvivalGear`, `Medical`, `MechanicsItem` are booleans by rule I2 and have no getter of their own.
D9. `getLootType` is the first that applies:
    1. `Generator` when the item's name (without module) is `Generator`, or it has tag `base:generator`;
    2. `Memento` (D1), `Medical` (D7), `Mechanics` (D8), `Material` (D3), `Farming` (D4), `Tool` (D5),
       `Cookware` (D2), `SurvivalGears` (D6), in this order;
    3. item type food, or display category `Food`: `Food` when the item type is food, key `CannedFood` is not true
       and `getDaysFresh` is not 1000000000 (its default); otherwise `CannedFood`;
    4. `Ammo` when display category `Ammo`, or tag `base:ammocase`, or item type normal with an `AmmoType`;
    5. `Weapon` for item type weapon that is not ranged (`isRanged` false);
    6. `RangedWeapon` for item type weaponpart, or weapon that is ranged, or tag `base:firearmloot`;
    7. `Key` for item type key or keyring, or tag `base:keyring`;
    8. `Container` when the item's capacity (rule D10) is above 0, or item type container, or display category `Bag`;
    9. `SkillBook` for display category `SkillBook`; `RecipeResource` for display category `RecipeResource`;
    10. `Literature` for item type literature; `Clothing` for item type clothing;
    11. `Media` when `MediaCategory` is set (`getRecordedMediaCat` has a value), else `Other`.
D10. Capacity (no item getter; used by D9.8): the integer key `Capacity`, limited when it is read to at most
    the integer part of (50 minus the weight the item has at that moment). The weight is the `Weight` value applied so
    far (default 1), so entry order matters: `Weight = 60, Capacity = 5` gives capacity -10 (not a container),
    `Capacity = 5, Weight = 60` gives 5 (container). Source: E12 T10 to T12.

D11. `ignoreZombieDensity`: item type food, or tag `base:ignorezombiedensity`, or D1.
D12. `isSpice`: true for every item of type food (whatever `Spice` says), and for type drainable when key `Spice` is
     true; false otherwise (`Spice = true` on a normal item gives false).
D13. `isDisappearOnUse` and `isKeepOnDeplete` are one setting seen from two sides: `isKeepOnDeplete` is always the
     opposite of `isDisappearOnUse`. Default: disappears (true). `DisappearOnUse = v` sets it to (v is true), and
     `KeepOnDeplete = v` sets it to (v is not true), both by rule I2; the entry applied last wins, also between the
     two keys (`DisappearOnUse = false, KeepOnDeplete = false` gives true). Source: golden (30 + 18 items), E12 D01
     to D04.

Sources D1 to D12: rules reproduce all 5092 stock items for each of the 13 properties (golden), and E12 items L01
to L15, T01 to T20, F01 to F06, `T20.Generator` confirm every branch and the order of D9 (`Medical` before `Tool`,
`Memento` before `Medical`, food rule, keyring).

### Skill levels, discomfort

D14. `getLevelSkillTrained` is the integer key `LvlSkillTrained` (default -1). `getMaxLevelTrained` is -1 when that
     is -1, else `LvlSkillTrained + NumLevelsTrained` (`NumLevelsTrained` default 1). Source: golden (all items), E12
     S01 to S03.
D15. `getDiscomfortModifier` is the float key `DiscomfortModifier` (default 0) times the sandbox `DiscomfortFactor`,
     the product rounded to a 32-bit float; 0 when the factor is 0 or less. With factor 0.8: `0.1` gives
     0.07999999821186066, `0.5` gives 0.4000000059604645. Source: golden (all items), E12 S04.

### Model names (answers I9 and the `Base.null` case)

D16. `StaticModel` and `WorldStaticModel` hold a model name. When all scripts are read, each is resolved:
     1. empty or whitespace-only: no value (the property is absent; E12 M09);
     2. contains a `.`: kept as written (`Other.Thing`, even if no such model exists; E12 M03);
     3. a `model` block of that name exists in the item's own module: `<that module>.<model name>` (E12 M01);
     4. otherwise the first other module, in the order modules were first met while reading files, that has a model
        block of that name: `<that module>.<name>` (E12 M05 gives `T20b.TModelOther`; M06 resolves to `Base.`);
     5. otherwise `???.<name>` (E12 M04).
     Names compare exactly (case-sensitive).
D17. A model block whose name is defined more than once in the same module (in one file or across files and mods)
     loses its name: every item resolving to it shows `<module>.null`. Stock: model
     `NecklaceLongSilverSapphire_Ground` is defined twice in one file, so `Base.NecklaceLong_SilverSapphire` shows
     `Base.null`. A mod that defines a model already defined in `Base` turns the stock items that use it into
     `Base.null` (E15: `Base.NecklaceLong_Silver`). Source: golden, E12 M02, E15 M10.
D18. `getStaticModelException`: the resolved `WorldStaticModel` when the item has tag `base:useworldstaticmodel`,
     otherwise the resolved `StaticModel`; absent when the chosen one is absent. Source: golden (all items), E12 M07,
     M08.

### Clothing asset, vehicle part models, sound parameters

D19. `getClothingItemAsset`: present when key `ClothingItem` is not blank and the install's file table
     (`media/fileGuidTable.xml`, pairs of `path` and `guid`) lists `media/clothing/clothingItems/<ClothingItem>.xml`;
     the path compares ignoring case (`necklacelong_silversapphire` finds the file, E12 K02). Its text is
     `ClothingItem{ Name:<N>, GUID:game-<guid>}` (encoded `o:` in the dump), where `<N>` is the file name without
     `.xml` as the table spells it, and `game-` is prefixed to every guid of the base game's table. Absent otherwise
     (E12 K03). Mods' own file tables are merged with the prefix `<mod id>-` (source only, not tested). Source:
     golden (1580 items, all match), E12 K01 to K03.
D20. `VehiclePartModel = <part> <part model> <model>`: three words separated by whitespace add one element to
     `getVehiclePartModels`; another word count adds nothing (no error). The list exists, possibly empty, as soon as
     the key appears once; repeated entries and later definitions append. Each element is a nested object with no
     readable values; its class text is the one the golden shows for `Base.HoodOrnament_Badger`. Source: golden (3
     items), E12 V01, V02, H01.
D21. `SoundParameter = <name> <value>` (answers the SoundParameter question): the value is split at runs of
     whitespace; the first word is a parameter name, the second its value, further words are ignored. Fewer than two
     words (including an empty value) removes the item. Each entry adds or replaces one name (case-sensitive), and
     names accumulate across entries and definitions. Lua reads them with `getSoundParameter(name)` (text, or nil);
     there is no zero-argument getter, so the dump shows nothing. Source: E12 P01 to P04, H01 (`Foo` gives `3`,
     `foo` gives nil). The key kind in `item-key-kinds.tsv` is corrected to `other` (the E11 probe misread it).

### Moveable weight after the first instance

D22. (quirk Q060) Creating a runtime item from a script item of type moveable (`instanceItem`, or the game doing it) replaces the
     script item's `getActualWeight` with the runtime item's weight: 0 when the item has no display name of its own
     (display name equal to the full type, rule N3); otherwise the `PickUpWeight` property of the sprite named by
     `WorldObjectSprite` divided by 10 when that sprite is a known movable sprite (1 when it has no `PickUpWeight`;
     source only), and 1 when the sprite is unknown. Other item types keep their weight. Source: E12 W01, W02 (7 becomes 0), E13
     W03 (7 becomes 0.5 with sprite `constructedobjects_signs_01_96`), W04 (7 becomes 1), W05 (normal item, stays 7).
     Sprite properties come from the tile definitions ([tile-definitions](tile-definitions.md), "Moveable items";
     a known movable sprite is one with the property `IsMoveAble`).
D23. On the stock server the shipped foraging Lua instances each forageable item during start-up, so the golden
     dump shows the replaced weight for those that are moveable: `Base.Antlers_Wall` (`Weight = 0.56`, shown 0.5) is
     the only stock item where this changes the value. This is a side effect of shipped Lua, not of the scripts
     (see Deferred).

### Registry id (answers Q-registry, first part)

R1. On a new world every item full type that the script reader saw gets a registry id, numbered 0, 1, 2, ... in the
    following order. Let N be the number of distinct full types seen while reading the files, counting every
    definition that was read, including items later removed for a bad value, items with `Obsolete = true`,
    `Enabled = false` or `DebugOnly = true` (they get an id but are absent from the catalog; E12, E15 found 9 and 4
    unused ids exactly matching those items). Let T be the smallest power of two that is at least 16 and with
    N <= 0.75 T (T = 8192 for the stock build and the experiments).
    For each full type compute the 32-bit hash h = sum over its UTF-16 code units c[i] of c[i] * 31^(n-1-i), modulo
    2^32 (the usual Java string hash), then s = h XOR (h >> 16) (unsigned shift), bucket = s AND (T - 1). Ids follow
    ascending bucket; within a bucket, the order in which the full types were first seen in file load order.
    Source: reproduces all 5092 stock ids (golden) and all 5186 ids of E12 (stock plus mod items, removed and obsolete
    ones counted), and E15. Buckets held at most 6 full types in these runs; the order inside a bucket of 8 or more
    is not specified.
R2. An existing world keeps the ids stored in its save (the save format is out of scope here). Entity scripts that
    are not items are numbered after all items in the same way (source only, not observed).

### Script version (answers Q-registry, second part)

R3. `getScriptVersion` is MurmurHash64A (public algorithm: https://github.com/aappleby/smhasher, `MurmurHash64A`,
    multiplier 0xc6a4a7935bd1e995, shift 47, little-endian 8-byte blocks) with seed 0xE17A1465 (a 32-bit value,
    zero-extended), over the UTF-8 bytes of: the item's full type, followed by, for each loaded definition in load
    order, its source id (`pz-vanilla` or the mod id) and its body text. The 64-bit result is read as a signed
    integer and shown to Lua as the nearest double (so `n:4.709663820062639E18`). Source: reproduces all 5092 stock
    values and all 94 E12 items, including two-definition items.
R4. The body text of a definition is exactly the text the dump's `bodies` field holds: the block from the `item` word
    of its header to its closing brace inclusive, after comment removal (item-scripts rule 2), with every line end
    turned into one LF, without leading or trailing whitespace. The same list, alternating source id and body, is
    what `getLoadedScriptBodyCount` counts (twice the number of definitions, rule M7).

### Display names (answers Q-display)

N1. `getDisplayName` on the oracle server: the value for the item's full type in the base game's English item name
    table `media/lua/shared/Translate/EN/ItemName.json` (a JSON object from full type to text); when the table has
    no entry, the item's `DisplayName` key; when that is unset or empty, the full type. Source: golden (4887 items
    from the table, 205 full types, all match), E12 G02 and G03 (key used), G01 and G05 (no entry: full type).
N2. Mod translation files do not change item display names on the dedicated server: an `ItemName.json` in a mod's
    version folder (E12) or `common` folder (E13) was ignored, including an entry for `Base.Axe`. A client with
    mods was not tested.
N3. A display name that is empty gives the full type (source only; no stock entry is empty). In the table's text,
    `%1` to `%9` become `%1$s` to `%9$s` (source only; no stock item name contains `%`).
N4. The server's language is `EN` (scratch `options.ini`, `language=EN`); other languages are layered over English
    for the same keys (source only, not used by the harness).
N5. `getDisplayNameDebug` is the text `EC_Entity_DisplayName_Default` for every item that has no user-interface
    component (all 5092 stock items, all experiment items).

### Components (answers Q-comp for the four kinds that stock items use)

C1. `getComponentScripts` is an ordered list, present on every item (empty when none); `hasComponents` is true when
    it is not empty. A component is added the first time its kind is met while the item's entries are applied in
    order: a `component <Kind> { ... }` block at its place among the entries, an attribute key (C4) at its place. A
    later block of the same kind, in the same or a later definition, merges into the existing component and keeps
    its position. Source: golden (284 items), E12 C02 (durability, attributes, fluid container in entry order).
C2. `<Kind>` is the second word of the block header, compared case-sensitively with the kind names; stock items use
    `FluidContainer`, `Durability`, `ContextMenuConfig` (and `Attributes` through keys). An unknown or wrongly cased
    kind (`NoSuchComponent`, `fluidcontainer`) is ignored and the item loads (E12 C03, C04). Other kinds used by
    entity scripts are not specified here.
C3. Every component is a nested object whose class text is fixed per kind (copy it from the golden: `Base.Axe`
    attributes, `Base.Bag_HydrationBackpack` fluid container, `Base.BeerBottle` durability,
    `Base.CarBatteryCharger` context menu) with these common values: `getLoadedScriptBodyCount` 0, `getName` and
    `getScriptObjectName` the item's name, `getScriptObjectFullType` the item's full type, `getScriptObjectType`
    `o:EntityComponent`, `getScriptVersion` -1, `getObsolete` false, `isDebugOnly` false, `isEnabled` true,
    `isoMasterOnly` true.
C4. Attributes. The item keys `Sharpness`, `HeadCondition`, `HeadConditionMax`, `TimesHeadRepaired`, `Quality`,
    `OriginX`, `OriginY`, `OriginZ` (case-insensitive) are attributes: they create the attributes component and set
    no item property. `HeadCondition` also sets `TimesHeadRepaired` (to 0). The component shows `getTemplateContainer`
    as `o:AttributeContainer [owner = null, iso = false, attributes = <names>]`, `<names>` being each attribute's
    canonical name (spelled as in the list above) followed by `;`. The names are ordered like a hash table keyed by
    the key text as written in the script (case kept, `TimesHeadRepaired` spelled so when added by `HeadCondition`):
    string hash as in R1, table size 16 (doubling while more than 0.75 full), ascending bucket, ties in insertion
    order. A value that does not parse still lists the attribute (E15 A03). Source: golden (150 items, all match),
    E12 A01, A02, E15 A04 (`HeadConditionMax;Quality;OriginZ;OriginY;`). The same names prefixed `Test` (source only)
    are not used by any data and are not specified.
C5. Fluid container (`component FluidContainer`). Keys (case-insensitive) and getters: `Capacity` float, shown as
    `getCapacity` = max(value, 0.05) (default 1; `0.01` gives 0.05000000074505806); `ContainerName` text with all
    whitespace removed, `getContainerName` (default `FluidContainer`; `a b` gives `ab`); `Opened` boolean,
    `getCanEmpty` (default true); `InputLocked`, `getInputLocked` (false); `HiddenAmount`, `isHiddenAmount` (false);
    `FillsWithCleanWater`, `isFilledWithCleanWater` (false); `PickRandomFluid`, `isInitialFluidsIsRandom` (false);
    `RainFactor` float, `getRainCatcher` (0); `TransferRate` float, `getTransferRate` (1); `CustomDrinkSound` text,
    `getCustomDrinkSound` (`DrinkingFromGeneric`). Booleans follow rule I2, floats rule I4 (a bad float removes the
    item, E12 C05). `InitialPercent`, `InitialPercentMin`, `InitialPercentMax` set the random initial amount, which
    the dump leaves out. A nested `Fluids { fluid = <Name>:<amount>, ... }` block adds one element per `fluid` entry
    to `getInitialFluids` (absent when there is none); a later `Fluids` block appends (E15 C08: 2 then 1 gives 3).
    Each element is an opaque value whose text is the same for all (copy from the golden). Inside the component an
    entry without `=` is ignored. Source: golden (133 components: every getter of every one matches these rules),
    E12 C01, C02, E15 C08.
C5a. (quirk Q035) Fluid container filters (answers Q-comp, container part). A `whitelist { ... }` or `blacklist { ... }` block
     inside `component FluidContainer` makes a fluid filter with the contents rules of a fluid blend list
     ([fluids](fluids.md) F9: `fluids { ... }` and `categories { ... }` bare words, `fluid = a/b`, `category = a/b`).
     The item then shows `getWhitelistCopy` or `getBlacklistCopy` with the filter text of fluids.md "Values"
     (absent without the block). A later block of the same kind, in the same or a later definition, adds to the
     same filter (E19: whitelist {Water, Beer, Fuel} then {Wine} in a later file gives
     `{<cats=[Fuel]><fluids=[Water, Beer, Wine]><strings=3>}`; blacklist `fluid = Bleach/Acid` gives
     `{<cats=[]><fluids=[Bleach, Acid]><strings=2>}`). No stock item has either block. Source: E19
     `20261103T135848Z-bf2c3c`; a fluid or category name that does not exist stops the world from loading (source
     only, as fluids.md F9).
C5b. Initial amount (answers Q-comp, initial amount). The keys give fractions of the capacity: `InitialPercent = p`
     sets both bounds to p; `InitialPercentMin` and `InitialPercentMax` set one bound each (an unset minimum is 0, an unset
     maximum 1); bounds in the wrong order are swapped and each is limited to 0..1 before it is multiplied by the
     capacity (swap and limits source only); with none of the three keys the amount is the capacity. Each read of the component's initial amount (`getInitialAmount`, which the
     dump leaves out) and each new item instance with initial fluids draws a value uniform between min x capacity
     and max x capacity; equal bounds give exactly p x capacity. Statistical tier. Source: E19, 4000 reads each:
     `ZzBoxMin` (capacity 4, 0.25 to 0.75): all in [1, 3), mean 1.984, Kolmogorov-Smirnov statistic sqrt(n) D =
     1.21; stock `Base.Cologne` (0.1, 0.1 to 1.0): [0.01, 0.1), 1.01; `Base.WineOpen` (1.0, 0.05 to 0.85): 0.63;
     `Base.Canteen` (0.9, 0 to 1): 1.40 (5 percent critical value 1.36; one of five tests over it, as expected by
     chance); 300 new instances of each stock item: fluid amounts in the same range, statistics 0.61, 0.48, 0.88.
     `ZzBoxOne` (InitialPercent 0.5, capacity 4) gave 2.0 every time, `ZzBoxNone` (no key) 4.0. Instances of items
     without a `Fluids` block have no amount to read (not measured).
C6. Durability (`component Durability`): `MaxHitPoints` float, `Material` must be one of these names, compared
    exactly (case-sensitive): Default, Flesh, Flesh_Hollow, Concrete, Plaster, Stone, Wood, Wood_Solid, Brick, Metal,
    Metal_Large, Metal_Light, Metal_Solid, Glass, Glass_Light, Glass_Solid, Cinderblock, Plastic, Ceramic, Rubber,
    Fabric, Carpet, Dirt, Grass, Gravel, Sand, Snow (27 names, identifiers from class E). Any other text, including a
    known name in another case, removes the item with a logged error. No getter beyond C3. Source: golden (5 items),
    E15 C06 (unknown name removed), E19 (`Wood_Solid` and `Snow` load, `wood_solid` removes the item; answers the
    implementer's C6 question); the other 24 names are source only.
C7. Context menu (`component ContextMenuConfig`): each nested `contextEntry { ... }` block adds one element to
    `getEntries` (opaque, fixed text; copy from the golden); other nested blocks are ignored. Source: golden (1
    item), E15 C07 (two entries). The entry keys (`menu`, `icon`, `customSubmenu`, `customFunction`, `openWindow`,
    `timedAction`, `extraParam`, `allowDistance`, `time`) are not visible to the dump.

## Ranges and edge cases

- Category comparisons are case-sensitive; tag comparisons use the stored lowercase tag.
- A capacity above 0 makes any item a container in D9 even when it has another type that D9 tests later.
- An item with several definitions: every rule uses the merged values, in entry order across definitions (D10, D13).
- A model defined twice anywhere in its module turns all its users into `<module>.null` (D17).
- Registry ids change for every item when an item is added, because N may change T and new full types join buckets.

## Randomness

None in these values. The random initial fluid amount is excluded (item-scripts P4).

## Lua-visible API (class D; names only)

Getters named above; `getSoundParameter(name)`; `instanceItem(fullType)`. Values set by shipped Lua at start-up
(Deferred) use `setCanBeForaged`, `addForageFocusCategory`, `clearForageFocusCategories`, `setCanSpawnAsLoot` on the
item object (names from the shipped Lua call sites).

## Deferred: values the item parser cannot produce

These are in the golden but come from systems after the parser. Proposed for the harness's deferred list (owner
decides; `tools/parity/data_items/README.md`):

| Property | Comes from | Belongs to |
|---|---|---|
| `canBeForaged`, `getForageFocusCategories` | the shipped foraging Lua sets them on each forageable item at start-up | phase 6 (shipped Lua on our runtime), with the setters above |
| `canSpawnAsLoot` | the loot distribution tables (shipped Lua) mark every item they name; an item also counts when one of its `ClothingItemExtra` items or its `ItemAfterCleaning` item is marked (source only) | phase 6 (Lua) plus the loot table reader |
| `getActualWeight` of `Base.Antlers_Wall` only | D22/D23: the foraging Lua instances it at start-up; needs sprite properties | step 4.1 (tile definitions) and phase 6 |
| `getUsedInRecipes`, `isUsedInRecipes`, `isUsedInBuildRecipes`, `isCraftRecipeProduct`, `getResearchableRecipes`, `hasResearchableRecipes` | `craftRecipe` blocks and entity recipes: specified in [craft-recipes](craft-recipes.md) U1 to U7 (2026-11-03). Correction: the key's names are all kept as written; the 341 stock items that differ from their key have recipe names appended (U5), none dropped | step 4.1 (craft recipe scripts), harness `data_recipes` |

Until then the parser produces the key part of `getResearchableRecipes` (names split at `;`, trimmed, duplicates
dropped, accumulating across definitions: E12 H01) and `hasResearchableRecipes` from it; 4751 of 5092 stock items
already match that.

## Harness

`tools/parity/data_items` against golden `items_dump`. With these rules every property except the deferred ones is
reproducible from the install's scripts, `ItemName.json` and `fileGuidTable.xml`. Registry id, script version and
display names (the pending list) become comparable.
