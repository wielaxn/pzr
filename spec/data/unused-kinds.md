# Script kinds with no stock block: string lists, item filters, fluid filters, unique recipes, legacy recipes

Ledger id: data.scripts.legacy.001        Tier: exact (reading and Lua view)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

The game registers more script block kinds than the stock scripts use ([script-kinds](script-kinds.md) S3). A mod may use
them, so their reading rules are part of the format. This file specifies the ones that have a Lua view and a small reader:
`stringList`, `itemFilter`, `fluidFilter`, `uniquerecipe` and the legacy `recipe`. Evidence: experiment E33 (invented scripts
`tests/oracle/legacy/scripts/e33_legacy_kinds.txt` as mod `T48`, probe `tests/oracle/legacy/probe_e33.lua` over the dump kinds
`string_list`, `item_filter`, `fluid_filter`, `legacy_recipe`, `unique_recipe` of `PzrScriptsDump.lua`, explore run
`20261103T204622Z-d68207`, checker `tests/oracle/legacy/check_e33.py`: 22 expectations, 0 differences); the reader details
that the experiment did not reach are marked **source only** (class E read). Provenance: `spec/PROVENANCE.md`
(`spec/data/unused-kinds.md`). The stock install holds **no block of these five kinds** (counts 0, measured by the same probe
before the invented scripts were counted). The kinds `itemConfig`, `spriteModel` (the script kind, not the file
`spriteModels.txt`), `xuiLayout`, `xuiStyle`, `xuiDefaultStyle`, `xuiGlobalColors` are also registered and unused; they are
not specified (listed in [data-coverage](data-coverage.md)).

Shared rules ([small-kinds](small-kinds.md) K1 to K3): the name is the header text after the kind word with the exact kind
word removed; the full type is `<module>.<name>`; `enabled = false`, `debugOnly = true` leave the script out of the lists
(`enabled` any value other than `true`, ignoring case, disables); a script whose reading throws is removed; a repeated
definition resets the script first (below) except where said.

## stringList

L1. `stringList <Name> { <value>, ... }`: the block's entries are the values. Each entry's text is trimmed; blank entries are
    skipped; an entry equal to an earlier one is dropped (a warning is logged); **an entry that contains `=` is kept whole**
    (`key = value` is the value `key = value`). The last entry before the closing brace is lost without its comma (the generic
    block rule). Order is the order of entries. A repeated definition **replaces** the values (E33 `ZzListRepeat`: the second
    definition's `three, one`). Lua: `getScriptManager():getStringList(name)`, `getAllStringLists()` (modules in first-seen order,
    names in hash order), `getValues()` (the list). Used by name by recipes and components that take a list of words (source
    only: none in stock).

## itemFilter

L2. `itemFilter <Name> { ... }` is a white list with an optional black list. Keys (ignoring case; non-empty key and value, else
    skipped; repeated keys accumulate): `items` (full item types), `types` (item type names such as `Food`), `tags` (item tag
    names without module, such as `hammer`); the value is cut at `/`, each piece trimmed, a piece already in the list is not
    added again. Child blocks (kind ignoring case): `items { ... }`, `types { ... }`, `tags { ... }` hold the same pieces as
    entries without `=` (each entry cut at `/` as above; an entry with `=` is ignored), and `blacklist { ... }` is read with
    the same rules into the **black list**. The black list may use the same keys and child blocks.
L3. After the Lua has run, the item names are resolved to scripts, and `allowsItem(item)` (a script item or an inventory item)
    answers: false when the black list contains the item; otherwise true when the white list has no entries at all (an empty
    filter, or a filter with only a black list, allows everything not blacklisted); otherwise true exactly when the item's full
    type is in `items`, **or** its item type is in `types`, **or** one of its tags is in `tags`. A list "contains" an item by
    the same three tests. Source: E33 (items, block form, blacklist, black list only, empty filter, tags, types, key case,
    pieces trimmed, 22 answers). Lua: `getItemFilter(name)`, `getAllItemFilters()`, `getName()`, `allowsItem(...)`.
    Source only: an unknown item type name or unknown item in a list (it matches nothing, a warning at most).

## fluidFilter

L4. `fluidFilter <Name> { ... }`: keys (ignoring case, non-empty key and value): `fluid` and `category` (`/` lists, pieces
    trimmed, duplicates dropped), `filterType` (`whitelist` in any case is a white list, any other text a black list), `whitelist`
    and `blacklist` (booleans: `true` in any case; `whitelist = false` or `blacklist = true` make it a black list). The last
    of these keys read wins; the default is a white list. Child blocks `fluids { <name>, ... }` and `categories { ... }` hold
    entries without `=` read as the `/` lists. Source: E33 (seven filters: keys form, block form, `blacklist = true`,
    `whitelist = false`).
L5. After the fluids are known the filter is built: fluid names are fluid script names and category names are fluid categories
    (exact case, the category names of [fluids](fluids.md); E33 used `Beverage`); an unknown fluid or category makes the world fail to load (source only). Lua:
    `getFluidFilter(name)`, `getAllFluidFilters()`, `isSingleFluid()` (exactly one fluid and no category, E33), `getFilter()` (the
    built filter: `getFilterType()` prints `Whitelist` or `Blacklist`, `getFilterDisplayName()`, `getFilterTooltipText()`, and
    its text lists the categories and fluids in the order given, E33 `{<cats=[Beverage]><fluids=[Water, Bleach]><strings=2>}`).
    The same script reader is used for the fluid filters written inside craft recipe input lines and components
    (craft-recipes: fluid inputs): an anonymous filter takes the same keys.

## uniquerecipe

L6. `uniquerecipe <Name> { Key:Value, ... }` is read in the old style: the block text between the braces is cut at `,`; each
    piece with a `:` is `Key:Value` (the piece cut at `:`, the first two parts trimmed; the key compared **exactly**): `BaseRecipeItem`
    (item full type), `Item` (full type, appended, repeats kept), `Hunger`, `Hapiness`, `Boredom` (integers; a bad value
    removes the script, E33 `ZzUniqueBad`). Other pieces are ignored. Lua: `getUniqueRecipe(name)`, `getAllUniqueRecipes()`
    (a stack), `getName()`, `getBaseRecipe()`, `getItems()`, `getHungerBonus()`, `getHapinessBonus()`, `getBoredomBonus()`.
    Source: E33 (`ZzUnique`: Pot, Rice, Egg, 5, 3, -1). Source only: use by the cooking code (not stock).

## recipe (legacy)

L7. `recipe <Name> { <ingredient line>, ... }` still exists as a script kind but **only its ingredient lines are read**: the
    old `Result:`, `Time:`, `Category:`, `SkillRequired:`, `NeedToBeLearn:` ... lines are not read (each logs "Could not assign [key]",
    except `Override:`, which is accepted and ignored), so a recipe written in the Build 41 style loads with sources and **no result**
    (E33 `ZzOldRecipe`: three sources, `getResults()` empty, `getRequiredSkillCount()` 0). The display name is the recipe-name
    translation of the name. An ingredient line is, in order of reading: `... = <count>` (a float; everything before the first `=`
    is the item part), a leading `keep ` (keep flag), `...;<use>` (a float use amount, cut at `;`), a leading `destroy ` (destroy flag),
    then the item part: `null` clears the source's item list, `A/B/C` is a list of full types, anything else one full type; a line
    that ends up with an empty item part adds nothing (E33: `Base.Plank=2` is count 2; `keep Base.Hammer` keep; `destroy
    Base.Nails;3` use 3 and destroy). Each source has count 1 and use 0 unless given. Lua: `getRecipe(name)`, `getAllRecipes()`,
    `getAllRecipesFor(result)`, recipe getters `getName`, `getOriginalname`, `getSource()` (list of sources with `getItems`,
    `getOriginalItems`, `getOnlyItem`, `getCount`, `getUse`, `isKeep`, `isDestroy`), `getResults()`, `getNumberOfNeededItem` (the sum of
    the counts: 4 for the example), `getRequiredSkillCount`, `getHeat` (0), `isRequiresWorkstation` (false), `getStationMultiplier`
    (0.25). A recipe with no result cannot produce anything, so a mod that still writes `recipe` blocks in the Build 41 style gets no
    working recipe from this reader (whether the shipped Lua offers the sources in a menu is not specified). Source: E33 for the Lua
    view and the line forms; source only: that a repeated definition appends more sources instead of replacing them.

## Harness

`data_scripts` kinds `string_list`, `item_filter`, `fluid_filter`, `legacy_recipe`, `unique_recipe` (dump kinds; no stock lines, so
only the invented E33 scripts exercise them): the engine's reader must reproduce the lines of `check_e33.py` for the E33
scripts. Not added to `[compare] kinds` of the stock harness (zero stock lines).
