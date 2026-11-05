# Craft recipe scripts: blocks, input and output lines, merging, validation, and the item values they fill in

Ledger ids: data.recipes.parse.001, data.recipes.lines.001, data.recipes.merge.001, data.recipes.validate.001,
data.recipes.order.001, data.recipes.view.001, data.recipes.entity.001, data.items.recipelists.001
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `recipes_dump` runs over all 965 stock craft recipes, 202 entity recipes and 5092 items, the
rule checker `tests/oracle/craft_recipes/check_rules.py` (recomputes the item values below from the install's
scripts; 0 differences), and experiments E16 and E17 with invented recipes (`tests/oracle/craft_recipes/`). Rules
that rest on the source alone say "source only". Provenance entry: `spec/PROVENANCE.md`. Examples are invented.

The file format shared by all script kinds (comments, modules, blocks, file order, mod replacement) is in
[item-scripts](item-scripts.md) "Grammar" and "Files and order"; this spec adds what is particular to recipes. The
survey of all block kinds is [script-kinds](script-kinds.md).

Evidence used throughout:

- golden `recipes_dump` runs `20261103T140006Z-f073b0` and `20261103T140039Z-0c6855` (identical lines);
- golden `items_dump` `20261103T095403Z-572501` (the six item values agree with `recipes_dump` for all 5092 items);
- E16 explore run `20261103T125056Z-1aa3d2` (mod `T26`, scripts `scripts/e16a_recipes.txt` and `e16b_recipes.txt`,
  probe `probes/recipes.lua`);
- E17 explore runs (one fault each, mods `T27_*`): `20261103T125252Z-db8c0b` (output item missing),
  `20261103T125852Z-f567e7` (tag without items), `20261103T130452Z-bd7499` (tag in mixed case; this run loaded and
  dumped every recipe and item), `20261103T130529Z-8b5da5` (unknown timed action); the three failing runs are
  under `.local/golden/explore/discarded/` because the world did not load, which is the measured outcome;
- tag hash and perk runs `20261103T131147Z-5c2924`, `20261103T131235Z-6c8ad5` (probe `probes/tag_hashes.lua`);
- follow-up experiment E19 `20261103T135848Z-bf2c3c` and E19 X5 `20261103T140354Z-5b72ed` (world did not load), in
  `tests/oracle/followup/`.

## Behaviour

A craft recipe says which items, fluids and energy a crafting action takes and what it makes. Recipes come from two
places: `craftRecipe <Name> { ... }` blocks inside a module (965 stock blocks, in `generated/recipes/` and
`generated/entities/**/craftRecipes/`), and the `component CraftRecipe { ... }` block of an `entity` script (202
stock entities: build recipes for furniture, walls and workstations). When the world starts, every recipe's input
and output lines are linked to the items they name, and each item learns which recipes use it, whether a recipe
makes it, and which recipes it can teach when researched. Lua reads recipes through the script manager and items
through the item getters of [item-scripts](item-scripts.md).

## Inputs

- All script files (item-scripts "Files and order"), in particular `craftRecipe` blocks, `entity` blocks, `item`
  blocks (names, tags, `ResearchableRecipes`, `ClothingItemExtra`, `ItemAfterCleaning`, fluid container
  components), `fluid` and `energy` blocks (names), `timedAction` blocks (names).
- The registered item tag names (item-scripts I7) and the registered input and output flag names (below).
- The perk list (ids and display name keys, `spec/data/perks.tsv`; R7), the install's
  `media/lua/shared/Translate/EN/IG_UI.json` (perk names) and the measured tag hashes (`spec/data/item-tag-hashes.tsv`; T2).
- The install's `media/lua/shared/Translate/EN/Recipes.json` (recipe display names; R9).

## Outputs

- The recipe list `getScriptManager():getAllCraftRecipes()` (craftRecipe blocks only) and
  `getScriptManager():getAllBuildableRecipes()` (entity recipes), each element a recipe object with the getters of
  "Recipe values".
- On every item: `getUsedInRecipes`, `isUsedInRecipes`, `isUsedInBuildRecipes`, `isCraftRecipeProduct`,
  `getResearchableRecipes`, `hasResearchableRecipes` ("Item values").
- A recipe that fails to read is absent; a recipe that fails to link stops the world from loading (Validation).

## Grammar of a recipe block (data.recipes.parse.001)

The block is read with the generic block rules: an entry is the text up to a comma; text after the last comma
before a closing brace is dropped (E16 `ZzRecTrailing`: the second input line, written without a comma, is lost);
a nested block's header is the text since the previous comma or brace, its first word is the block kind and its
second word the block's name.

```
craftRecipe <Name>
{
    <key> = <value>,             (recipe keys, below; any order)
    inputs  { <input line>, ... }
    outputs { <output line>, ... }
    itemMapper <MapperName> { <ResultFullType> = <Pattern>[;<Pattern>...], default = <FullType>, }
    overlayMapper { ... }
}
```

P1. Recipe keys. An entry is split at its first `=`: the key is the text before it, trimmed; the value is all the
    text after it, trimmed (so `Tooltip = a=b` gives `a=b`, E16, unlike item entries). An entry with an empty key or
    an empty value is ignored (`time = ,` keeps the default; a word without `=` is ignored; E16
    `ZzRecUnknownKey`). Keys compare ignoring case. An unknown key is ignored (the recipe loads; E16 `ZzFoo`).
P2. The keys and what they set (stock use counts in [script-kinds](script-kinds.md)):

| Key | Value | Effect (Lua view in "Recipe values") |
|---|---|---|
| `time` | integer (signed 32-bit, as item-scripts I3) | crafting time; default 50; a value that is not an integer removes the recipe (E16 `ZzRecBadTime`) |
| `category` | text | category; blank or never set reads as `Miscellaneous` (E16) |
| `Tags` | `;` list | each element trimmed and appended to the recipe's tag list, as written (case kept, duplicates kept); repeated `Tags` entries append (E16 `ZzRecTagsMany`) |
| `timedAction` | name of a `timedAction` block | the timed action; checked after all scripts are read (V6) |
| `Tooltip` | text | tooltip text; whitespace only gives none |
| `Icon` | text | icon name; `Item_` is put in front unless the text starts with it (E16 `ZzRecIcon`) |
| `needToBeLearn` | boolean (`true` in any case is true, anything else false; E16 `TRUE`) | whether the recipe must be learned |
| `SkillRequired`, `AutoLearnAny`, `AutoLearnAll`, `xpAward` | `;` list of `<perk id>:<level>` | skill lists (P3) |
| `ResearchAll`, `ResearchAny` | `;` list of perk ids | research skill lists (R5) |
| `ResearchSkillLevel` | integer | research level (R4); not an integer removes the recipe (source only) |
| `MetaRecipe` | text | name of another recipe whose knowledge teaches this one; kept as written |
| `AllowBatchCraft`, `CanWalk` | boolean | default true and false |
| `recipeGroup` | text | one of the registered group names (stock: `OpenBox`); another text gives no group |
| `OnTest`, `OnStart`, `OnUpdate`, `OnCreate`, `OnFailed`, `OnAddToMenu` | Lua function name | kept as text; only `OnAddToMenu` has a zero-argument getter |
| `overlayStyle` | text | default overlay style (not visible to the dump) |
| `Animation` | text | animation name (no stock use) |
| `Enabled`, `DebugOnly` | boolean | `Enabled = false` or `DebugOnly = true` leaves the recipe out of the list (E16 `ZzRecDisabled`; debug only: source only) |
| `consumeOnFinish`, `requiresPlayer` | any | ignored (quirk Q036) |

P3. (quirk Q037) Skill lists. Each element of `SkillRequired`, `AutoLearnAny`, `AutoLearnAll` and `xpAward` is `<perk id>:<level>`;
    the perk id compares exactly with the perk list's ids (R7; `Woodwork`, not `Carpentry`). An unknown perk id
    skips that element (warning only). A level that is not an integer counts as 1 (`Tailoring:x` gives 1). In
    `SkillRequired` an element with level 0 or less is left out; in the other three lists it is kept (E16
    `ZzRecSkills`: `Woodwork:3;ZzNoSuchSkill:2;Cooking:0;Tailoring:x` gives Woodwork 3 and Tailoring 1;
    `AutoLearnAny = Cooking:0` keeps Cooking 0). A second entry of one of these keys replaces the list (source
    only). An element without `:` removes the recipe (source only; no stock case).
P4. Child blocks: `inputs` and `outputs` (case-insensitive kind) hold lines (next section); `itemMapper <Name>`
    adds to the output mapper of that name (P9); `overlayMapper` sets overlay styles (not visible); a `fluidMapper`
    or `energyMapper` block removes the recipe (source only); any other block is ignored with an error message.
    Several `inputs` or `outputs` blocks append their lines in order (source only).

### Input and output lines (data.recipes.lines.001)

P5. A line is the trimmed entry text. Its words are separated by runs of whitespace. Word 1 is the resource kind
    (`item`, `fluid` or `energy`, any case; another word removes the recipe, E16 `ZzRecUnknownWord`). Word 2 is the
    amount: a decimal number (read as a 32-bit float; below 0 becomes 0, E16 `item -3` gives 0) or
    `variable[<min>:<max>]` (both numbers, each at least 0; E16 `variable[1:3]` gives 1 and 3). An amount that is
    not a number removes the recipe (source only). A line of one word (no whitespace) removes the recipe.
P6. Input line words after the amount, in any order:

| Word | Meaning |
|---|---|
| `[A;B;...]` | for `item`: item names (`Module.Name`, or `Name` for module `Base`); `*` accepts any item; `<n>:<Name>` gives that item its own amount n. For `fluid`: fluid names, `*` any fluid. For `energy`: energy names, `*` any energy |
| `tags[t1;t2;...]` | item tags (item lines only; on another kind the recipe is removed); each is read as a tag name, lowercased, `base:` when it has no namespace (E17 `base:HasMetal` matched the 930 items of `base:hasmetal`) |
| `categories[c1;...]` | fluid categories (fluid lines only; otherwise the recipe is removed) |
| `flags[F1;F2;...]` | input flags; each name must be one of the registered input flag names, compared case-sensitively (E16: `flags[prop1]` and an unknown name remove the recipe) |
| `mode:<m>` | item: `use` (default), `keep`, `destroy` (any case); the old values `useprop1`, `useprop2`, `keepprop1`, `keepprop2`, `prop1`, `prop2` are accepted and change nothing; another value removes the recipe. Fluid: `exact` (default), `primary`, `mixture`, `anything`. Energy: `keep` only |
| `mappers[m1;...]` | registers this input with the named output mappers (creating them if needed) |
| `overlayMapper` | registers this input with the recipe's overlay mapper |
| `shapedIndex:<n>` | an integer kept as the line's shaped index (old) |
| `apply:<x>` | removes the recipe (on input lines) |
| anything else | removes the recipe |

    Registered input flag names (identifiers): HandcraftOnly, AutomationOnly, IsFull, NotFull, ItemIsUses,
    ItemIsFluid, ItemIsEnergy, IsEmpty, NotEmpty, Prop1, Prop2, ToolLeft, ToolRight, IsDamaged, IsUndamaged,
    IsWholeFoodItem, IsEmptyContainer, IsUncookedFoodItem, IsCookedFoodItem, IsNotDull, IsHeadPart, IsSharpenable,
    DontPutBack, InheritColor, InheritCondition, InheritEquipped, InheritSharpness, InheritHeadCondition,
    MayDegrade, MayDegradeLight, MayDegradeVeryLight, MayDegradeHeavy, SharpnessCheck, InheritUses,
    InheritUsesAndEmpty, InheritFood, InheritFoodAge, InheritCooked, InheritModelVariation, InheritWeight,
    InheritName, InheritFreezingTime, DontInheritCondition, AllowFrozenItem, AllowRottenItem, NoBrokenItems,
    AllowDestroyedItem, IsWorn, IsNotWorn, InheritAmmunition, CopyClothing, AllowFavorite, InheritFavorite,
    FakeOutput, DontReplace, CanBeDoneFromFloor, ItemCount, IsExclusive, RecordInput, DontRecordInput,
    ResearchInput, IsBlunt, HasOneUse, HasNoUses, IsSealed, IsNotSealed, Unseal, EquipSecondary, SetActivated
    (69 names; stock input lines use 51 of them; stock output lines use 6 output flag names). Source only for the full list;
    E16 confirms that an unregistered name removes the recipe.
P7. Output line: word 3 is the result. For `item` it is `mapper:<Name>` (the output mapper of that name, which must
    already exist when the line is read: created by an earlier `itemMapper` block or an earlier input's `mappers[...]`;
    otherwise the recipe is removed, E16 `ZzRecMapperLate`) or a full type (a one-entry mapper of that item). For
    `fluid` and `energy` it is the fluid or energy name. Words after it: `chance:<x>` (a float limited to 0..1, E16:
    `2` gives 1, `-1` gives 0; default 1), `mode:<m>` (fluid: `exact`, `primary`, `anything`; item: ignored),
    `flags[...]` (registered output flag names: HandcraftOnly, AutomationOnly, IsEmpty, ForceEmpty, AlwaysFill,
    RespectCapacity, IsBlunt, HasOneUse, HasNoUses, DontInheritCondition, EquipSecondary, SetActivated;
    case-sensitive, source only), `shapedIndex:<n>`, `apply:onTick` (energy outputs only; on items and fluids the
    recipe is removed, source only); any other word removes the recipe (source only).
P8. Attached lines. In `inputs`, a line starting with `-` is attached to the input line before it as the thing
    that input is consumed from (stock: `-fluid 10.0 [Water]` after a container), and a line starting with `+` is
    attached to the input before it as the thing it is filled with; in `outputs`, a `+` line is attached to the
    output before it. The rest of the line is read as an input (for `-`) or output (for `+`) line; an attached input
    line may also start with `uses`, and accepts any item. An attached line before any input, a second `-` (or `+`)
    for the same input, or a `-` line in `outputs` removes the recipe (E16 `ZzRecPlus`; others source only). An
    input line starting with `replace` is ignored (error message only). Attached lines are not counted in
    `getInputCount`/`getOutputCount` and are not in `getInputs`/`getOutputs`; they are reachable from the line
    they belong to (`getConsumeFromItemScript`, `getCreateToItemScript`).
P9. Item mappers. In an `itemMapper <Name>` block each entry is split at its first `=`; entries with an empty side are
    ignored. `default = <FullType>` sets the mapper's default result (a later one replaces it). Any other entry
    `<ResultFullType> = <P1>;<P2>;...` adds a result with its input pattern, in order; an element with `$` keeps only
    the text after the `$` (an element starting with `fluid$` or `energy$` removes the recipe; source only). A
    mapper block that ends with neither a default nor an entry removes the recipe (source only).

### Per-line amounts

P10. `[<n>:<Name>;...]` gives each listed item its own amount (and maximum, scaled by max/min of the line). When an
     item line lists more than one item, its amount is not `variable[...]`, and the per-item amounts are not all
     equal, the line's own amount and maximum become 1 (E16 `ZzRecAmount`: `item 1 [2:R;C]` and `item 1 [3:R;4:C]`
     both read 1).

## Repeated definitions and merging (data.recipes.merge.001)

M1. A recipe is identified by its module and name (`Base.MakeRope`); the same name in another module is another
    recipe (E16: `ZzMod.ZzRecBasic` and `Base.ZzRecBasic` both exist). Stock: 965 names, each defined once.
M2. Definitions of the same full name (in one file, other files or mods; file order as for items) are applied one
    after the other to one recipe: keys that set one value (time, category, needToBeLearn, ...) take the last
    definition's value; keys a later definition does not name keep their value; `Tags` append; input and output
    lines append in reading order; item mappers of the same name add to each other; skill list keys replace their
    list (E16 `ZzRecDup`: time 11 then 22 gives 22, tags `InHandCraft` then `AnySurfaceCraft` give both, the first
    definition's input, output and category are kept and the second's input is added after them).
M3. The recipe's source id is the last definition's (`getModID`, `getModName`, `isVanilla`); `getExistsAsVanilla`
    is true when any definition came from the base game. Its loaded definition count is twice the number of
    definitions, and its script version follows item-derived-properties R3 and R4 over the recipe's full name and
    its definitions (all 965 stock values reproduced; E16 `ZzRecDup` has count 4).
M4. Removed (P-rules), disabled and debug-only recipes are not in the list and link nothing; a removal by a later
    definition removes the whole recipe (as for items, source only).

## Entity recipes (data.recipes.entity.001)

N1. An `entity <Name>` block with a `component CraftRecipe { ... }` block has a recipe named like the entity, in the
    entity's module. Its body is read with the same rules as a craftRecipe block, and the tag `EntityRecipe` is
    added after the block's own tags (E16 `ZzEntA`: tags `Carpentry`, `EntityRecipe`). A later definition of the
    entity with a `CraftRecipe` component replaces the recipe (source only).
N2. Entity recipes are listed by `getAllBuildableRecipes` (not by `getAllCraftRecipes`); `getCraftRecipe(name)`
    finds a craftRecipe block first and falls back to an entity's recipe (source only).
N3. Every entity recipe shows the source id of the last script file read (base game or mod), not that of its own
    file: with one mod whose only file sorts last, all 202 stock entity recipes showed that mod's id and name and
    `isVanilla` false (E17 run `20261103T130452Z-bd7499`). `getExistsAsVanilla` follows the same file: true when
    the last file read is a base game file, false when it is a mod's (the same run: false for all 202, with
    `isVanilla`). It has no loaded definitions (count 0), script version
    -1, and an empty tag bit set (`getTagBits` shows `isEmpty` true; craftRecipe blocks show false).

## Order (data.recipes.order.001)

O1. Hash order. Several lists below are in "hash order of names": let N be the number of names, T the smallest
    power of two that is at least 16 with N <= 0.75 T; each name's bucket is computed from its Java string hash
    exactly as in item-derived-properties R1 (h XOR (h >> 16), AND (T - 1)); names follow ascending bucket, and
    within a bucket the order in which the names were first met while reading the files. (Buckets of 8 or more
    names are not specified, as in R1.)
O2. `getAllCraftRecipes` order: modules in the order they were first met while reading files; within a module, the
    module's loaded craftRecipe names (removed and disabled ones left out of N; in E16 counting them gave the same
    result) in hash order (O1). Source: all 965 stock positions reproduced (`check_rules.py`); E16: all 79 checked
    positions with 30 mod recipes, `ZzMod.ZzRecBasic` after every `Base` recipe.
O3. `getAllBuildableRecipes` order: entity names (all entities of the module, with or without a recipe, give N) in
    hash order, keeping those with a recipe. Source: all 202 stock positions reproduced.
O4. The all-items list (`getAllItems`) is in the same kind of order: modules in first-seen order, within a module
    the item names (without module) in hash order, N being the module's registered items. Source: E16 `[*]` input
    (all 5117 items in order), golden fluid-container lists (133 items).
O5. The fluid list is the `fluid` block names in hash order (all 61 stock fluids in order, golden).
O6. Recipes are linked at world start in this order: all entity recipes (O3 order), then all craftRecipe recipes
    (O2 order). Within a recipe: its input lines in order (for each line: its listed items in order, then its tags),
    then its output lines in order. This order is the order of `getUsedInRecipes` and of the recipe names added to
    `getResearchableRecipes` (golden: 2606 used items, 41 with repeated names, all reproduced).

## Validation (data.recipes.validate.001)

V1. Reading errors remove the recipe and loading continues (the world loads): every "removes the recipe" in P1 to
    P9. The removed recipe is not listed and links nothing (E16: 7 removed recipes, none listed, their only item
    `ZzPzrM` shows no recipe).
V2. (quirk Q034) Linking errors stop the world from loading (the server logs that world loading could not proceed and stops):
    an output item that does not exist (E17 `20261103T125252Z-db8c0b`), a mapper result or pattern item that does
    not exist (source only), an input tag that no item carries (E17 `20261103T125852Z-f567e7`), a fluid, fluid
    category or energy name that does not exist (source only), an input with both a `-` and a `+` line of the same
    kind, an input or output with an attached line whose own amount is not exactly 1 or that is not an item line
    (source only).
V3. Not errors: an input item name that does not exist is skipped (source only for the message; no stock case); an
    item name with an unknown module prefix finds the `Base` item of that name (E16 `ZzNope.ZzPzrO` found
    `Base.ZzPzrO`); an input that ends up accepting nothing logs an error and stays.
V4. Two inputs with flag `Prop1` (or `Prop2`, `ToolLeft`, `ToolRight`) in one recipe: an error after reading (V6;
    E19 X5 `20261103T140354Z-5b72ed` for `Prop1`; the other three flags source only).
V5. Mod replacement of a base file by path (item-scripts Files and order 4) drops that file's recipes; a recipe that
    named an item only defined there makes linking fail (V2).
V6. (quirk Q034) A `timedAction` name that names no timed action block, and the duplicate flags of V4, are found after all
    scripts are read and stop the world from loading like V2 (E17 `20261103T130529Z-8b5da5`: an unknown timed
    action; E19 X5: two `Prop1` inputs).
V7. What an engine does with V2, V4 and V6 (answers the implementer's question): it must refuse to start the world,
    as the oracle does, after reading every script and logging every such error, each naming the recipe and the
    reason; reading errors (V1) only remove the recipe. Observable in the oracle: the server log holds the error
    (the recipe name and the missing name or the duplicate flag), then a line that world loading could not proceed
    because of script load errors, then the server stops; no world exists and no server-start Lua event runs, so a
    scenario mod writes nothing. A harness can check it by starting the engine on the faulty scripts and expecting
    a refusal that names the recipe (no dump harness covers it). Runs: E17 X1, X2, X4, E19 X5.

## Item values (data.items.recipelists.001)

All six values are on the item script object. Linking (O6) fills them once at world start.

U1. `getUsedInRecipes`: a list of recipe names (without module), one entry each time a linked input line accepts
    the item: once per listed name that finds the item (so `[ZzPzrP;ZzPzrP;Base.ZzPzrP]` adds the recipe three
    times, E16) and once per listed tag the item carries (`[Base.ZzPzrA;ZzPzrC]` plus a `tags[base:thermal]` line
    that also covers A adds `ZzRecBasic` twice to A). Inputs accepting any item (`[*]`) add nothing. Fluid and
    energy lines add nothing. Attached (`-`/`+`) lines add nothing. Order: O6. Source: golden (all 5092 items), E16.
U2. `isUsedInRecipes`: the list in U1 is not empty.
U3. `isUsedInBuildRecipes`: some entity recipe (tag `EntityRecipe`) adds to the item's U1 list (golden 147 items; E16
    `ZzPzrN`, `ZzPzrC`).
U4. `isCraftRecipeProduct`: some linked output line can make the item and the recipe's category, compared ignoring
    case, is neither `Packing` nor `Ammunition` (blank category counts as `Miscellaneous`). An output can make: its
    item; for a mapper, the default result and every entry's result, but not the pattern items (E16: `Packing`,
    `PACKING`, `ammunition` give false; mapper results G and H true, pattern item I false). Also true through linked
    items (U6). Source: golden 1479 items, E16.
U5. `getResearchableRecipes` (an ordered list without repeats) is built in three steps:
    1. When the item is read: the names of its `ResearchableRecipes` key, split at `;`, trimmed, kept exactly as
       written, in order, without repeats, accumulating across definitions (item-scripts M5a). They are kept even
       when a name is a craft recipe that cannot be researched or names no recipe (E16 `ZzPzrL` keeps
       `ZzRecNotLearn`, `ZzRecLearn`, `ZzNoSuchRecipe`; golden: the key part is the start of the list for all
       stock items). (This corrects item-derived-properties "Deferred", which said such names were dropped.)
    2. At linking (O6), each output that can make the item (U4 sense, any category) appends its recipe's name when
       the recipe can be researched (R3) and the name is not yet in the list (E16 `ZzPzrJ`; `ZzRecNoRes` with
       `CannotBeResearched` adds nothing; golden 1126 items).
    3. Linked items (U6).
U6. Linked items. The items named by an item's `ClothingItemExtra` list and its `ItemAfterCleaning` key are its linked
    items (names that find no item are skipped). The first time Lua reads `getResearchableRecipes` of an item, each
    linked item's list as it stands at that moment is appended (each name not yet present, skipping a name that is a
    craft recipe which cannot be researched; other names, including unknown ones, are appended); the first time Lua
    reads `isCraftRecipeProduct`, it becomes true when it is false and a linked item's flag is true at that moment.
    Later reads do not repeat this. `hasResearchableRecipes` and the other four values do not trigger it and do not
    include it until it has happened. The result therefore depends on read order. The golden dumps read every item in
    ascending full type order, and within an item the values in name order (`getResearchableRecipes`, ...,
    `hasResearchableRecipes`, `isCraftRecipeProduct`, ...); the harness's expected values are those of that order.
    E16: `T26.LA` (linked to `T26.LB`, read before it) got nothing from LB, because LB's list at that moment held
    only a recipe that cannot be researched and LB's product flag was still false; LB then got LC's list and
    flag; `T26.MC` -> `MB` -> `MA` read in order MA, MB, MC passed MA's list to both. Golden: 42 product flags and 1
    list come only from this rule.
U7. `hasResearchableRecipes`: the list of U5 as it stands is not empty.

## Recipe values (data.recipes.view.001)

The values a recipe object shows through zero-argument getters (the golden meta line lists 67 readable recipe
getters, 61 for input lines, 28 for output lines, 3 for output mappers). "Line" below means an input or output line
object. Values not listed are constants for every recipe in this build (taken from the golden: `isShapeless` true,
`isConsumeOnFinish`, `isRequiresPlayer`, `hasOnTickInputs`, `hasOnTickOutputs`, `isCanWalk` false unless the key
says so, `getObsolete` false, `isEnabled` true, `isDebugOnly` false, `getScriptObjectType` `o:CraftRecipe`,
`getOverlayMapper` the opaque text in the golden, `getIconTexture` absent on the server).

R1. Identity: `getName` and `getScriptObjectName` the recipe's name; `getScriptObjectFullType` `<module>.<name>`;
    `getModID`, `getModName` (`Project Zomboid` for the base game, else the `name` of the mod's `mod.info`; E16
    `T26`), `isVanilla`, `getExistsAsVanilla`, `getLoadedScriptBodyCount`, `getScriptVersion`: M3 and N3.
R2. Keys: `getTime`, `getCategory`, `getTags` and `getModTags` (the same list), `getTooltip`, `getIconName`,
    `getMetaRecipe`, `getOnAddToMenu`, `getRecipeGroup` (`o:<group>`), `isAllowBatchCraft`: P2. `getTimedActionScript`:
    `o:Script:<module>.<name>` of the timed action found by the `timedAction` name (looked up like an item name;
    absent without the key).
R3. Tags and research: tag tests compare exactly with the tag text (case-sensitive): `isBuildableRecipe`
    (`EntityRecipe`), `isInHandCraftCraft` (`InHandCraft`), `isAnySurfaceCraft` (`AnySurfaceCraft`), `canBeDoneInDark`
    (`CanBeDoneInDark`), `isCanBeDoneFromFloor` (`CanBeDoneFromFloor`), `isAutoRotate` (`AutoRotate`),
    `cannotBeResearched` (`CannotBeResearched`). `canBeResearched`: `needToBeLearn` is true and the recipe lacks
    `CannotBeResearched`. `canAlwaysBeResearched`: `canBeResearched` and (tag `CanAlwaysBeResearched` or research
    level 0). Source: golden (375 and 13 recipes), E16.
R4. Research level (`getResearchSkillLevel`): `ResearchSkillLevel` when given, limited to 0..10 (E16 12 gives 10).
    Otherwise, with H the highest `SkillRequired` level: max(1, round(H * 2 / 3)) when H > 0 (round half up);
    else, with H2 the highest level among `SkillRequired`, `AutoLearnAny` and (only when the recipe also has an
    `AutoLearnAny` key) `AutoLearnAll`: max(1, round(H2 * 2 / 3)) when H2 > 0; else 0. Source: golden (all 1167
    recipes), source for the `AutoLearnAll` condition.
R5. `isResearchAll`: `ResearchAll` names at least one known perk (stock: none). `ResearchAny` has no getter.
R6. Skills: `getRequiredSkillCount`, `getXPAwardCount`, `getAutoLearnAnySkillCount`, `getAutoLearnAllSkillCount`: list
    sizes (P3). `getRequiredSkills`, `getAutoLearnAnySkills`, `getAutoLearnAllSkills`: one text per element,
    `<perk name> <level>` (perk name from R7; the two auto-learn lists are absent when their key never appeared).
    `getHighestSkillRequirement`: the highest `SkillRequired` level, 0 when none. `getHighestPerkRequirement`: the
    perk of the first element with that highest level (`o:Perk:<id>`), absent when none. `isSmithing`: a
    `SkillRequired` or `xpAward` element names perk `Blacksmith`, or the category is exactly `Blacksmithing`. The
    dump's `extra` fields `xpAward`, `skillRequired`, `autoLearnAny`, `autoLearnAll` list `<perk id>:<level>` per
    element (read through the indexed getters `getXPAward(i)`, `getRequiredSkill(i)`, ...). Source: golden, E16.
    Every element of every stock list has a perk and a level; there is no element without one. (Answers the
    `xpAward z:` question: the `z:` that earlier golden runs showed for `Base.AddCraftedTriggerToBomb` was a failed
    first read in the dump, not game behaviour: E19 `20261103T135848Z-bf2c3c` read `Electricity:6` on the first
    call, and with the read retried the golden pair `20261103T140006Z-f073b0`/`20261103T140039Z-0c6855` shows
    `Electricity:6`; no other value changed.)
R7. Perks: the 42 perk ids and their order are those of `spec/data/perks.tsv` (the perk list as Lua sees it); a
    perk's name is the English text of its key in the install's `IG_UI.json` (all 42 names equal the oracle's;
    `Woodwork` shows the text of `IGUI_perks_Carpentry`). Run `20261103T131147Z-5c2924`.
R8. Inputs and outputs: `getInputs` and `getOutputs` list the main lines in order (P8); `getInputCount`,
    `getOutputCount` their sizes; `getProp1`, `getProp2`, `getToolLeft`, `getToolRight`: the input with that flag
    (absent when none); `isUsesTools`: an input has `ToolLeft` or `ToolRight`. The dump's `extra.ioLines` lists every
    line in reading order (main and attached), as `input:<line>` or `output:<line>`.
R9. `getTranslationName`: for a craftRecipe block, the value for the recipe's name in the install's English
    `Recipes.json`, else the name (965 of 965 golden). For an entity recipe it comes from the UI skin scripts (not
    specified here; deferred in the harness).

### Input line values

L1. `getOriginalLine`: the line's trimmed text (for an attached line: without its `-` or `+`). `getResourceType`:
    `o:Item`, `o:Fluid` or `o:Energy`. `getRecipeLineIndex`: the line's 0-based position in `extra.ioLines`.
    `getShapedIndex`: -1 unless set.
L2. Amounts: `getAmount`, `getMaxAmount` (P5, P10), `getIntAmount`, `getIntMaxAmount` (the integer part),
    `isVariableAmount` (amount differs from maximum).
L3. `getItems`: the listed item names exactly as written, in order, repeats kept, without any per-item amount
    (`[2:ZzPzrR;ZzPzrC]` shows `ZzPzrR`, `ZzPzrC`; E16 `ZzRecAmount`) (empty when the line accepts any
    item). `getItemTags`: the set of the line's tags (`o:ItemTag:<namespace>:<name>`). `isAcceptsAnyItem`,
    `isAcceptsAnyFluid`, `isAcceptsAnyEnergy`: `*` was listed (attached input lines always accept any item).
L4. `getPossibleInputItems` (ordered): for a line accepting any item, every item in all-items order (O4), or, when
    the line has flag `ItemIsFluid` or an attached fluid line, only the items with a fluid container component,
    or, with `ItemIsEnergy` or an attached energy line, only the items of type drainable. Otherwise: first each
    listed name that finds an item and whose written text was not listed before (`ZzPzrP;ZzPzrP;Base.ZzPzrP` gives P
    twice: the third text differs), then for each tag, in tag order (L5), each item carrying it (in all-items order)
    whose full type is not among the written texts so far nor already added from a tag.
L5. Tag order inside one line: T2.
L6. Modes and flags: `getItemApplyMode` (`o:Normal`, `o:Keep`, `o:Destroy`; an input with an attached `+` line is
    Keep; one with an attached `-` line is Keep unless Destroy), `isKeep`, `isDestroy`, `getFluidMatchMode`
    (`o:Exact`, ...), `isFluidExact` (fluid lines only), `isFluidPrimary`, `isFluidMixture`, `isFluidAnything`. Each
    flag getter is true when its flag is listed: `isProp1`, `isProp2`, `isToolLeft`, `isToolRight`, `isTool` (either
    tool flag), `isWorn` (IsWorn), `isNotWorn`, `isFull`, `isEmpty`, `isDamaged`, `isUndamaged`, `isWholeFoodItem`,
    `isUncookedFoodItem`, `isCookedFoodItem`, `isHeadPart`, `isSharpenable`, `isNotDull`, `isEmptyContainer`,
    `isExclusive`, `isItemCount`, `isHandcraftOnly`, `isAutomationOnly`. `isCanBeDoneFromFloor`: flag
    `CanBeDoneFromFloor` or recipe tag `CanBeDoneFromFloor`. `isRecordInput`: flag `RecordInput`; else false for a
    Keep line; else false with `DontRecordInput`; else the recipe has tag `EntityRecipe`. `isApplyOnTick`,
    `isReplace` false.
L7. `hasPossibleFrozenFoodInputItems`: some possible item is of type food and not marked as unable to freeze
    (`CantBeFrozen`). `getPossibleInputFluids`: all fluids (O5) for a line accepting any fluid; else the fluids the
    line's filter allows, in fluid order: a fluid passes when (no fluid names were listed, or it is listed) and (no
    categories were listed, or it is in one of them); an item line therefore shows all 61 fluids (golden).
    `getPossibleInputEnergies`: all energies for `*`, else the listed energies without repeats.
    `getInputFluidFilterDisplayName`, `getInputFluidFilterTooltip`: translated texts (deferred).
L8. Attached lines: `hasConsumeFromItem`, `getConsumeFromItemScript` (the `-` line, nested), `hasCreateToItem`,
    `getCreateToItemScript` (the `+` line); on an attached `-` line `hasParentScript` is true (its parent is not
    dumped).

### Output line values

K1. `getOriginalLine`, `getResourceType`, `getRecipeLineIndex`, `getShapedIndex`, amounts as for inputs. `getChance`
    (P7). `getItemApplyMode` `o:Normal`. `getFluidMatchMode` and `isFluidExact`, `isFluidPrimary`, `isFluidAnything`
    (true only on fluid lines). `isCreateUses` true on item lines. `isHandcraftOnly`, `isAutomationOnly` (flags),
    `isApplyOnTick`, `isReplaceInput` false, `isVariableAmount`.
K2. `getPossibleResultItems`: for an item line, its mapper's default result (when set) followed by each entry's
    result in order, repeats kept (stock `EmptyPan` lists `Base.Pan` twice); empty for fluid and energy lines.
    `getOutputMapper` (item lines): nested object with `getResultItems` (the same list), `isEmpty` false, and
    `getEntrees` (a list of opaque elements, one per entry, text as in the golden).
K3. `getFluid`, `getPossibleResultFluids` (fluid lines), `getEnergy`, `getPossibleResultEnergies` (energy lines).
    `hasCreateToItem`, `getCreateToItemScript`: the attached `+` line.

### Order of several tags in one input line

T1. The items of a line with several tags are grouped by tag, and the groups are not in written order (of 595 stock
    multi-tag lines, 350 are in written order, 138 reversed, 107 other; the same in every run, with and without a
    mod: golden pair, E16, E17 `20261103T130452Z-bd7499`).
T2. Each registered item tag has a fixed hash value in this build, listed for all 464 registered tags in
    `spec/data/item-tag-hashes.tsv` (458 measured on tags stock items carry, identical in two boots
    `20261103T131147Z-5c2924` and `20261103T131235Z-6c8ad5`; the other 6 computed by T3 and measured in E19
    `20261103T135848Z-bf2c3c`, all equal). A line's distinct tags (after lowercasing, P6) are ordered as in O1 but
    with that hash value in place of the string hash: T is the smallest power of two that is at least 16 with
    (number of tags) <= 0.75 T, bucket = (v XOR (v >> 16)) AND (T - 1) with v the hash as an unsigned 32-bit
    number, ascending bucket, ties in written order. Source: reproduces the possible items of all 4023 stock item
    input lines (`check_rules.py`) and the E19 lines naming all six tags no stock item carries (order nodetect,
    thermal, fitsclothingrack, helditemmasktorch, 2d6, helditemmaskbag; the last two share a bucket and keep written
    order; two lines naming `2d6` and `fitsclothingrack` in both written orders gave the same order).
T3. The hash values are not computed from the tag's name: they are the next outputs of one pseudo-random generator,
    one per tag, in registration order (the `position` column of the table, which is the order the game registers
    its tag names in). The generator is Marsaglia's xorshift with 128 bits of state (public: G. Marsaglia, "Xorshift
    RNGs", Journal of Statistical Software 8(14), 2003, the variant with shifts 11, 8 and 19): with the full 32-bit
    outputs w0, w1, w2, ..., each output from the fifth on is w(n) = (w(n-1) XOR (w(n-1) >> 19)) XOR (t XOR
    (t >> 8)) with t = w(n-4) XOR (w(n-4) << 11) (32-bit arithmetic, unsigned shifts), and a tag's hash is the low 31
    bits of its output. The first four outputs are those of the tags at positions 0 to 3 with the top bit set,
    set, set, clear. Source: running this from the first four measured values reproduces all 458 measured values in
    position order without a gap, and predicted the 6 unmeasured ones exactly (E19). Every tag a script can name is
    a registered tag (an unregistered name is not a tag at all, item-scripts I7, and in an input line it makes
    linking fail, V2), so the table covers every case for this build. Tags registered by other means than the game
    itself (mods with code) are out of scope. The values belong to the pinned build's runtime: a later build needs
    a new measurement.

## Ranges and edge cases

- An empty `outputs { }` is fine (240 stock recipes have no output).
- A recipe with no `inputs` block loads and links nothing (source only).
- Recipe names may repeat across modules; the item lists hold names without module (U1), so two recipes of the same
  name both appear (E16 `ZzRecBasic` twice on `ZzPzrC`).
- Removed recipes keep no place in the order (O2 counts loaded names; the E16 check gave the same order either way).

## Randomness

None at load. `chance` is a probability used when crafting (not part of loading).

## Lua-visible API (class D; names only)

`getScriptManager():getAllCraftRecipes()`, `getAllBuildableRecipes()`, `getCraftRecipe(name)`,
`getBuildableRecipe(name)`; recipe getters listed in the golden meta line (67 readable, 20 needing arguments:
`canResearch`, `canUseItem`, `canOutputItem`, `getXPAward`, `getRequiredSkill`, `getAutoLearnAnySkill`,
`getAutoLearnAllSkill`, `hasLuaCall`, `getLuaCallString`, `hasPlayerLearned`, `isFavourite`, ...); input line
getters (61 readable; `canUseItem`, `getRelativeScale`, `hasFlag`, `isEnergyMatch`, `isFluidMatch`,
`isUsesPartialItem` need arguments); output line getters (28; `canOutputItem`, `getItem`, `hasFlag`,
`isEnergyMatch`, `isFluidMatch`); output mapper getters `getResultItems`, `getEntrees`, `isEmpty`
(`getOutputItem`, `getPatternForResult` need arguments); item getters `getUsedInRecipes`, `isUsedInRecipes`,
`isUsedInBuildRecipes`, `isCraftRecipeProduct`, `getResearchableRecipes`, `hasResearchableRecipes` and their
variants taking a character (`getUsedInRecipes(chr)`, `getResearchableRecipes(chr, bool)`, not specified here).

## Harness

Scenario `recipes_dump` (`tools/oracle/run.py --scenario recipes_dump`, mod file
`tools/oracle_mod/media/lua/server/PzrRecipesDump.lua`) and `tools/parity/data_recipes/` (`compare.py`, README with
the engine-side line format, proposed deferrals in `scenario.toml`). The item lines close the six deferred
properties of `tools/parity/data_items/scenario.toml` once the engine passes. Rule checker:
`python3 tests/oracle/craft_recipes/check_rules.py` (0 differences on the stock golden).

## Sources

- Golden runs and experiments listed at the top; scripts and probes in `tests/oracle/craft_recipes/` (README there).
- The install's `media/scripts` and `media/lua/shared/Translate/EN/Recipes.json` read as data (class A).
- Class E read for the rules; see `spec/PROVENANCE.md`.
