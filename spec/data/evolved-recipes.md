# Evolved recipe scripts: blocks, the items that join them, lists and orders

Ledger id: data.evolvedrecipes.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T175119Z-d73b92` and `20261103T175142Z-0ad1e0` (identical
lines, and the same lines for these kinds in the later runs `20261103T181359Z-365855` and `20261103T181426Z-bdcb8a`, which add models and sounds; 63 evolved recipes, 29 fixings, 118 timed actions), the rule checker `tests/oracle/script_kinds/check_rules.py`
(recomputes every evolved recipe value, the item lists with uses and cooked flags, and the lookup values from the
install's scripts: 0 differences), and experiment E24 with invented scripts (`tests/oracle/script_kinds/`). Rules
that rest on the source alone say "source only". Provenance entry: `spec/PROVENANCE.md`. Examples are invented.

The file format shared by all script kinds (comments, modules, blocks, file order, mod replacement) is in
[item-scripts](item-scripts.md) "Grammar" and "Files and order"; the hash order (O1) is defined in
[craft-recipes](craft-recipes.md). The survey of all block kinds is [script-kinds](script-kinds.md). Fixings are in
[fixing](fixing.md), timed actions in [timed-actions](timed-actions.md).

Evidence used throughout:

- golden `scripts_dump` runs `20261103T175119Z-d73b92` and `20261103T175142Z-0ad1e0`;
- golden `items_dump` `20261103T095403Z-572501` (the items' `EvolvedRecipe` entries);
- E24 explore run `20261103T175953Z-772523` (mod `T30`: scripts `e24a_evolved.txt`, `e24b_evolved_items.txt`,
  `e24c_evolved_second.txt`, `e24d_evolved_module.txt`; probe `probes/scripts.lua`, which also shows the stock rice,
  pasta and stir fry recipes the renames reach; 80 expectations of `tests/oracle/script_kinds/check_experiments.py`
  hold across E24 to E26), and two runs whose world did not load, which is
  the measured result: `20261103T173934Z-5a92e5` (X1: an item names a recipe that does not exist) and
  `20261103T174334Z-d412b2` (X2: an item names a disabled recipe), both under `.local/golden/explore/discarded/`.

## Behaviour

An evolved recipe says that a base food item (a pot of water, a pan, a sandwich bread) can have ingredients added one
at a time, and that the result is another item. The recipe lists no ingredients itself. Items name the recipes they can
be added to, with an amount, in their own `EvolvedRecipe` key; when the world starts, each recipe collects the items
that named it. Lua reads the recipes through the script manager and offers them in the inventory menu. This spec
covers the recipe blocks, how items join recipes, the lists Lua sees and the lookup of the recipes offered for an item.
What happens when an ingredient is actually added (hunger, nutrition and unhappiness changes, spices, rotten food,
frozen food) is not specified here (see "Not specified").

## Inputs

- All script files (item-scripts "Files and order"): `evolvedrecipe` blocks (63 in the stock scripts: 62 in
  `generated/evolvedrecipes.txt` and one in `generated/recipes`), and the `EvolvedRecipe` key of item blocks (374 stock
  items carry it; the key's repeated-definition rule is item-scripts M4).
- The install's `media/lua/shared/Translate/EN/Recipes.json` (recipe display names; E5).

## Outputs

- The list `getScriptManager():getAllEvolvedRecipesList()` (and the global `getEvolvedRecipes()`, the same recipes in the
  same order), each element a recipe object with the getters of "Recipe values".
- On each recipe, the items that joined it (`getPossibleItems`, `getItemsList`).
- `RecipeManager.getEvolvedRecipe(item, nil, nil, false)` and the other Lua-visible calls of "Lookup".
- A world that does not start when an item names a recipe that does not exist (L8).

## Grammar of an evolved recipe block (data.evolvedrecipes.parse.001)

```
evolvedrecipe <Name>
{
    <key> = <value>,            (any order; every entry ends with a comma)
}
```

E1. The block's name is the header text after the word `evolvedrecipe` with every occurrence of that exact lowercase
    text removed and the rest trimmed (E24: `Zzevolvedrecipez` is the recipe `Zzz`). Names may hold spaces (stock
    `Stir fry`, `Roasted Vegetables`). A recipe is identified by its module and name (`Base.Soup`); the name alone is
    used in the lists below.
E2. (quirk Q010, Q032) The entries are the comma-separated pieces of the text between the block's opening brace and the first following
    brace of either kind (a nested block ends the entries; no stock recipe nests a block). A piece without `=` is
    ignored. The others are cut at the first `=`: the key is the text before it, trimmed; the value is all the text
    after it, trimmed (so `Name = a=b` gives `a=b`). **Keys are case-sensitive**: `baseitem = ...`, `maxitems`, `name`,
    `template` and the other all-lowercase spellings were ignored in full (E24 `ZzEvoLowerKeys`: no base item, no result,
    max items 0, not cookable, not hidden, display name equal to the block name). An unknown key is ignored (E24
    `ZzEvoUnknownKey`). A last entry without a closing comma is still read (E24 `ZzEvoNoComma`:
    its last entry, the result item, was kept), unlike items and timed actions.
E3. The keys, exact spelling, what they set and what the Lua view shows:

| Key | Value | Effect |
|---|---|---|
| `BaseItem` | full type text | the item the recipe starts from, as written (`getBaseItem`); never checked against the items |
| `ResultItem` | full type text | the item the recipe makes, as written (`getFullResultItem`); `getResultItem` is the text without its module: the second part when the text holds a `.` (`Base.PotOfSoup` gives `PotOfSoup`, E24 `ZzMod.ZzEvoResult` gives `ZzEvoResult`), the whole text otherwise. A recipe with no `ResultItem` has neither getter value (E24 `ZzEvoNoResult`) |
| `Name` | text | the name shown: `getName` is the value of the key with this exact text in the install's English `Recipes.json`, else the text itself (E5); `getOriginalname` is the text |
| `MaxItems` | integer (signed 32-bit) | `getMaxItems`; default 0 (E24 `ZzEvoNoMax`); text that is not an integer removes the recipe (E24 `ZzEvoBadMax`) |
| `MinimumWater` | decimal (32-bit float) | `getMinimumWater`; default 0; text that is not a number removes the recipe (E24 `ZzEvoBadWater`). Stock `0.9` reads back as 0.8999999761581421 |
| `Cookable` | any value | (quirk Q014) the recipe is cookable (`isCookable` true): the value is not read, so `Cookable = false` also makes it cookable (E24 `ZzEvoFull`, `ZzEvoUnknownKey`, `ZzEvoCookableWord`, `ZzEvoMerge` second block). Without the key, false |
| `AddIngredientIfCooked`, `CanAddSpicesEmpty`, `IsHidden`, `AllowFrozenItem` | boolean | true exactly when the text equals `true` ignoring case; anything else (`yes`) is false; default false. `IsHidden` and `AllowFrozenItem` show as `isHidden` and `isAllowFrozenItem` (E24 `ZzEvoFull` true, `ZzEvoBadBool` `yes` false). The other two have no getter (E7) |
| `AddIngredientSound` | text | `getAddIngredientSound`; blank text gives none (E24 `ZzEvoSoundBlank`) |
| `Template` | text | the template name items may use (L5); without the key the template is the recipe's own block name |
| `Enabled`, `DebugOnly` | text | as for every script kind: `Enabled` is true exactly when the text equals `true` ignoring case, `DebugOnly` is true likewise (keys ignoring case, both need a non-blank value). A recipe that is not enabled, or is debug only outside debug mode, is not in the list and cannot be named by items (E24 `ZzEvoDisabled`; X2) |

E4. Defaults of a recipe that sets nothing: no base item, no result, max items 0, minimum water 0, not cookable, not
    hidden, frozen items not allowed, template equal to the block name, `getName` and `getOriginalname` equal to the
    block name unless `Recipes.json` translates it (the translation uses the block name as the key then).
E5. Display name. `getName` looks the `Name` text (or the block name) up as a whole key, spaces included, in the
    English `Recipes.json`: key `AddTimerToBomb` gives `Add Timer to Bomb` (E24 `ZzEvoFull`) while `Add Timer To Bomb`
    stays as written (E24 `ZzEvoMixedTemplate`), and the stock `Prepare Pie` stays `Prepare Pie` although the despaced
    key `PreparePie` exists with another text (golden). All 63 stock names are reproduced.
E6. Reading errors remove the recipe and loading continues (E24: `ZzEvoBadMax`, `ZzEvoBadWater` are absent from the
    list). Every other combination loads, including a recipe with no base item or result.
E7. `AddIngredientIfCooked` and `CanAddSpicesEmpty` and the template have no Lua getter; their effects are observable
    through the lookup (AddIngredientIfCooked, "Lookup" rule K2) and through the items that join a recipe (template,
    L5). `CanAddSpicesEmpty` only matters while ingredients are added (not specified).

### Merging (data.evolvedrecipes.parse.001)

E8. The same module and name defined again (same file, other files, mods; file order as for items) is applied after
    the earlier definition onto the same recipe: each key that appears sets its value, keys that do not appear keep
    the value they had, and `Cookable` can never be switched off again. E24 `ZzEvoMerge` (two blocks in `e24a`, a
    third in `e24c` in another file): max items from the second block (5), result item from the second, name from the
    last file (`Zz Second Name`), minimum water from the last (0.25), cookable from the first block although the
    second says `false`, base item from the first. A repeated key inside one block: the last one wins (E24
    `ZzEvoRepeatKey`: base item `Base.Pot`, max items 7). The number of loaded definitions
    (`getLoadedScriptBodyCount`, two entries per definition: source id and text) and the script version follow
    item-derived-properties R3 and R4 (the same hash over the full type and the bodies; reproduced for all 63 recipes,
    29 fixings and 118 timed actions of the golden by the rule checker).
E9. (quirk Q033) A recipe whose later definition fails to read is removed whole, earlier definitions included (source only; the
    same rule as for items and craft recipes).

## Items join recipes (L rules)

The item side is the item key `EvolvedRecipe` ([item-scripts](item-scripts.md) M4 for repeated definitions).

L1. The value is a `;` list of entries `<key>`, `<key>:<use>` or `<key>:<use>|Cooked`. Entries are not trimmed
    individually: a space before `;` or `:` becomes part of the key or the number (E24 `ZzFoodSpaces`:
    `ZzTpl : 8 ` removes the item because ` 8 ` is not an integer). Stock keys are written without spaces.
L2. `<use>` is the integer after the first `:` up to a `|`, a signed 32-bit integer, `-1` and other negatives kept (E24
    `ZzEvoNoTemplate|-1`); no `:` means use 0 (E24 `ZzFoodNoUse`). The entry is cooked when a part after `|` equals
    `Cooked` (case-sensitive); other parts are ignored. A use that is not an integer, a `:` with nothing after it, or
    `Cooked|5` (the part before `|` must be the number) removes the item (E24 `ZzFoodBadUse`, `ZzFoodEmptyUse`,
    `ZzFoodCookedFirst` absent). Only the text between the first and second `:` is read.
L3. Renames of the key, applied before anything else and exact (case-sensitive): `RicePot` and `RicePan` become
    `Rice`; `PastaPot` and `PastaPan` become `Pasta`; `Roasted Vegetables` becomes `Stir fry` (E24 `ZzFoodRename`
    `RicePot:2;PastaPan:3;Roasted Vegetables:4` reached the Rice recipes with use 2, the Pasta recipes with use 3 and
    the four recipes of template `Stir fry` with use 4, and not the recipes named `RicePot`, `PastaPan` or `Roasted
    Vegetables` by their names).
L4. If one item names the same (renamed) key twice, the later entry replaces the earlier one, use and cooked flag
    included (E24 `ZzFoodTail`: `ZzTpl:5|Cooked;...;ZzTpl:6` gives use 6, not cooked).
L5. An entry reaches (a) the recipe of module `Base` whose name equals the key exactly (case-sensitive), or the recipe
    named by a key that holds a module (`ZzMod.ZzModEvo`); and (b) every recipe of every module whose template equals
    the key ignoring case (a recipe without `Template` has its own name as template, so every recipe is reachable by
    its own name through (b) as well). E24: `ZzTpl` reached `ZzEvoFull` (template `ZzTpl`), `ZzEvoMixedTemplate`
    (template `zztpl`) and `ZzModEvo`-style recipes of other modules; `ZZTPL` (item `ZzFoodTemplateCase`) matched the
    same recipes; `ZzEvoNoTemplate` (no template) was reached by its name from items of module `ZzMod`; `ZzModEvo` of
    module `ZzMod` was reached by its plain name through (b).
L6. Each recipe holds, for every joined item, one entry keyed by the item's name without its module: the use, the
    cooked flag and the item's full type. Two items with the same name in different modules replace each other: the one
    put later stays (E24: `ZzMod.ZzFoodA` replaced `Base.ZzFoodA` in `ZzEvoFull`: `ZzMod.ZzFoodA|77`).
L7. When two keys of one item reach the same recipe (by name and by template) the key put later wins. Keys of one item
    are put in hash order of the key texts (O1 with N the number of keys of that item), items in all-items order
    (craft-recipes O4). E24 `ZzFoodA` with `ZzEvoMerge:2;ZzMergeTpl:9` and a later `ZzEvoMerge:12` reached `ZzEvoMerge`
    with use 12 (bucket order puts `ZzMergeTpl` before `ZzEvoMerge`).
L8. (quirk Q013) An entry whose key reaches no recipe stops the world from loading: the server logs that the evolved recipe or
    template could not be found, naming the key and the item, and does not start (E24 X1: key `ZzNoSuchRecipe`; X2: key
    of a recipe that is disabled, so it is not in the list). An engine must refuse to start the world likewise
    (as craft-recipes V7). A recipe that was removed by E6 is equally missing.
L9. Items that failed to read (L2, item-scripts rules) take no part.

## Order (data.evolvedrecipes.parse.001)

O-E1. The recipe list is in hash order (craft-recipes O1) of the recipe names, modules in the order they were first
      met, N being the number of loaded recipes of the module. Stock: all 63 positions reproduced (`order` field of
      the golden).
O-E2. Each recipe's item list (`getPossibleItems`, the key order of the text of `getItemsList`) is in hash order of
      the item names (without module) with N the number of items in that list; names in one bucket keep the order they
      were put in (L7). Stock: all 63 lists reproduced (6,881 items, uses, cooked flags and order).

## Recipe values (Lua view)

V1. Each recipe object has the zero-argument getters `getName`, `getOriginalname`, `getUntranslatedName` (the block
    name), `getBaseItem`, `getFullResultItem`, `getResultItem`, `getMaxItems`, `getMinimumWater` (float),
    `isCookable`, `isHidden`, `isAllowFrozenItem`, `getAddIngredientSound` (absent when none), `getItemsList` (the
    item map, shown by its text), `getPossibleItems` (list of item entries) and the script getters of every script kind
    (`getScriptObjectName`, `getScriptObjectFullType` = `<module>.<name>`, `getScriptObjectType` `EvolvedRecipe`,
    `getScriptVersion`, `getLoadedScriptBodyCount`, `getObsolete`, `isEnabled`, `isDebugOnly`).
V2. An item entry (element of `getPossibleItems`) has `getName` (item name), `getModule`, `getFullType`
    (`<module>.<name>`) and `getUse`. The cooked flag has no getter; it is read through `needToBeCooked(item)`, which
    answers whether the item can be added: for an item that is neither cooked nor burnt it answers true exactly when the
    entry is not marked cooked (the dump's `extra:items` writes `<full type>|<use>|<1 when the answer is false>`).
    Stock: 427 of 6,881 entries are marked cooked (golden).
V3. `isResultItem(item)` and the other calls that take an item or a character are part of adding ingredients (not
    specified).

## Lookup (K rules)

K1. `RecipeManager.getEvolvedRecipe(item, character, containers, false)` returns the recipes, in list order (O-E1),
    that can start from or continue the item: those whose base item or whose result item equals the item's full type,
    except that a cooked item is only offered recipes with `AddIngredientIfCooked`. With a nil character and nil
    containers this works for a fresh, not rotten item (the oracle dump uses it). Verified: for every stock recipe, for
    its base item and for its result item, uncooked and cooked, the lists equal the rule (`lookup` in the dump, 252
    lists, 0 differences; E24 recipes `ZzEvoFull` and `ZzEvoBadBool` with `AddIngredientIfCooked = true` were the only
    ones offered for a cooked `Base.Pot`).
K2. The same call also leaves out (source only): any recipe for rotten food unless the character's Cooking level is at
    least 7, any recipe for the item `Base.WaterPot` with under 0.75 of its water left, and, when the fourth argument
    is true, recipes for which the character has no usable ingredient. These need a character and are not specified.

## Not specified

- Adding an ingredient (`EvolvedRecipe.addItem`): the changes to hunger, thirst, calories, nutrition, unhappiness,
  boredom, poison, spices, herbal tea effects, the rotten, burnt and frozen rules, ingredient limits (`MaxItems`
  counting), the minimum water test and the sound. A gameplay rule system for the cooking step (ledger row
  `gameplay.cooking.evolved.001`).
- The list of ingredients a character can add (`getItemsCanBeUse`) and the inventory menu text.

## Randomness

None. Everything above is deterministic.

## Ranges and edge cases

- Stock extremes: a recipe with 201 items (`Stew`), one with none joined (none); `MaxItems 0` on two stock recipes.
- Two recipes with the same name in different modules are separate recipes (L5(b) reaches both by template).
- Save and load: the recipes are script data; nothing is saved.

## Lua-visible API

Names and signatures only. Script manager: `getAllEvolvedRecipesList()` and the global `getEvolvedRecipes()`
(ordered lists of recipes); `getEvolvedRecipe(name)` (by name, module `Base` for a name without a dot). Recipe:
getters of V1; `getItemRecipe(item)`, `needToBeCooked(item)`, `isResultItem(item)`, `getItemsCanBeUse(character, item,
containers)`, `isItemUsableInRecipe(character, item, id)`, `addItem(baseItem, usedItem, character)`,
`hasMinimumWater(item)`, `isSpiceAdded(baseItem, spice)`, `setIsHidden(boolean)`, `setAllowFrozenItem(boolean)`
(the last four setters and the calls from `getItemsCanBeUse` on are gameplay). `RecipeManager.getEvolvedRecipe(item,
character, containers, needOneIngredient)` and `RecipeManager.getAllEvolvedRecipes()`.

## Harness

Scenario `scripts_dump`, harness `data_scripts` (`tools/parity/data_scripts/`), kind `evolved_recipe`: every recipe's
getters (nested item entries), `extra:items` and `extra:lookup`. Stock only; the experiment rules are checked by the
E24 runs above (re-runnable with `tests/oracle/script_kinds/`).
