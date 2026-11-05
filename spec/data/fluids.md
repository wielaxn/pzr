# Fluid and energy definition scripts

Ledger ids: data.fluids.parse.001, data.energy.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `fluids_dump` runs over all 61 stock fluids and 7 energies, the rule checker
`tests/oracle/fluids/check_rules.py` (recomputes the values below from the install's scripts and translation files;
0 differences), and experiment E18 with invented fluids (`tests/oracle/fluids/`). Rules that rest on the source
alone say "source only". Provenance entry: `spec/PROVENANCE.md`. Examples are invented.

File format and file order: [item-scripts](item-scripts.md). Block structure (entries up to a comma, nested blocks,
bare words): the generic block rules of [craft-recipes](craft-recipes.md) "Grammar of a recipe block". Survey:
[script-kinds](script-kinds.md).

Evidence: golden `fluids_dump` `20261103T132507Z-3a2afb` and `20261103T132528Z-4e5285` (identical); E18 explore
run `20261103T132648Z-f24a62` (mod `T28`, scripts `scripts/e18a_fluids.txt`, `e18b_fluids.txt`, probe
`probes/fluids.lua`).

## Behaviour

A `fluid <Name>` block defines a fluid that containers can hold and recipes can take or make: its categories, colour,
display name, the effects of drinking it, poison, and which fluids it may blend with. An `energy <Name>` block defines
an energy kind (electric, thermal, ...). When the scripts are read, each fluid definition becomes a fluid object that
Lua and the rest of the game use; recipes and containers name fluids by their block name.

## Inputs

- `fluid` and `energy` blocks of all script files.
- The install's `media/lua/shared/Translate/EN/Fluids.json` (fluid display names) and `Entity.json` (energy display
  names).
- The colour names of `spec/data/fluid-colors.tsv` (measured colours for the 33 names stock fluids use).

## Outputs

- `getScriptManager():getAllFluidDefinitionScripts()`: the fluid definitions; `Fluid.getAllFluids()`: the fluid
  objects, one per definition, in the same order; `getScriptManager():getAllEnergyDefinitionScripts()`: the energy
  definitions. Their values are listed under "Values".

## Rules

### Fluid block

F1. Grammar:
    ```
    fluid <Name>
    {
        <key> = <value>,
        Categories { <Category>, <Category>, }
        Properties { <property> = <number>, }
        Poison { maxEffect = <Effect>, minAmount = <number>, diluteRatio = <number>, }
        BlendWhiteList { whitelist = <bool>, fluids { <Fluid>, } categories { <Category>, } }
        BlendBlackList { ... same as BlendWhiteList ... }
    }
    ```
    Keys and block kinds compare ignoring case. A key entry is split at its first `=` (key before, value after, both
    trimmed); an entry with an empty key or value is ignored. Source: golden (61 fluids), E18.
F2. Fluid type. When the block name, ignoring case, is one of the 31 built-in fluid names (Water, Petrol,
    RubbingAlcohol, TaintedWater, Beer, Whiskey, SodaPop, Coffee, Tea, Wine, Bleach, Blood, Honey, Mead, Acid,
    SpiffoJuice, SecretFlavoring, CarbonatedWater, CowMilk, SheepMilk, CleaningLiquid, AnimalBlood, AnimalGrease,
    Dye, HairDye, Paint, PoisonWeak, PoisonNormal, PoisonStrong, PoisonPotent, AnimalMilk), the fluid has that
    built-in type; otherwise its type is `Modded` and its type text is the block name as written. Stock: 27
    built-in, 34 modded; the built-in names without a stock block are `Paint`, `PoisonWeak`, `PoisonNormal`, `PoisonStrong`. Source: golden; E18 (all
    invented names modded). The names are identifiers from class E; the 27 with a stock block are reproduced.
F3. Keys: `DisplayName` (text; the display name is the value of that text in `Fluids.json`, else the text itself;
    default `Fluid` when the key is absent; E18 `Fluid_Name_Water` gives the stock water name, `ZzFluidNameB` stays),
    `ColorReference` (a colour name, F4), `color` (`<r>:<g>:<b>`, three floats; another number of parts is ignored),
    `r`, `g`, `b` (one float each); an unknown key logs an error and is ignored (E18). A float that does not read
    removes the fluid (source only for these keys).
F4. (quirk Q035) Colour: a `ColorReference` name is looked up in the game's colour table (the names stock fluids use and their
    colours are in `spec/data/fluid-colors.tsv`; a name used twice gives the same colour). Without it the colour is
    built from `color`, `r`, `g`, `b` over the default (0, 0, 1) (E18 `ZzFluidRGB`, `ZzFluidKeys`, `ZzFluidNoColour`).
    A reference to an unknown colour name fails when the fluid list is built (source only; expected to stop the world
    from loading). The alpha is always 1.
F5. `Categories` holds bare words (entries without `=`), each one of: Beverage, Alcoholic, Hazardous, Medical,
    Industrial, Colors, Dyes, HairDyes, Paint, Fuel, Poisons, Water (this order is the fixed category order, used
    whenever a set of categories is shown). Names compare exactly (case-sensitive; source only); an unknown name
    removes the fluid (E18 `ZzFluidBadCat`). The fluid's categories are a set (repeats collapse).
F6. `Properties`: keys `fatigueChange`, `hungerChange`, `stressChange`, `thirstChange`, `unhappyChange`, `calories`,
    `carbohydrates`, `lipids`, `proteins`, `alcohol`, `fluReduction`, `painReduction`, `enduranceChange`,
    `foodSicknessChange` (ignoring case), each a 32-bit float (default 0); a value that does not read removes the fluid
    (E18 `ZzFluidBadNum`); an unknown key logs an error and is ignored. The shown values: `fatigueChange`,
    `hungerChange`, `stressChange`, `thirstChange` divided by 100 (as 32-bit floats: `-20` shows
    -0.20000000298023224); `foodSicknessChange` its integer part (E18: 3.7 gives 3); the others as read. Source:
    golden, E18.
F7. "Has properties": at least one property differs from 0. Only then the fluid object has a properties object
    (F11).
F8. (quirk Q035) `Poison`: `maxEffect` one of None, Mild, Medium, Severe, Extreme, Deadly (exact case; another removes the fluid,
    source only), `minAmount` float (default 1), `diluteRatio` float (default 0). A `Poison` block with at least one
    non-empty entry whose effect stays None stops the world from loading (source only). The effect levels are None 0,
    Mild 1, Medium 2, Severe 3, Extreme 4, Deadly 100; the poison value the properties object shows is 7 times the
    level (golden: Medium 14, Deadly 700; E18 Mild 7; Severe and Extreme source only).
F9. (quirk Q035) Blend lists: `BlendWhiteList` and `BlendBlackList` each make a filter. Inside: `whitelist = <bool>` or
    `blacklist = <bool>` or `filterType = whitelist|blacklist` set the filter's kind (not visible to the dump);
    `fluid = <a/b/...>` and `category = <a/b/...>` add names split at `/`; nested `fluids { ... }` and
    `categories { ... }` blocks add their bare words (each also split at `/`), repeats dropped. Each fluid name must
    name a fluid and each category must be a category name when the fluid list is built (source only: otherwise the
    world does not load). Source: golden (56 stock whitelists, no blacklist), E18.
F10. Repeated definitions of one fluid (same module and name) apply onto one fluid in file order: keys replace,
     categories accumulate, properties and poison keys replace one by one, a later blend list block replaces the
     earlier one (source only for the last). E18 `ZzFluidA`: categories {Water, Beverage} then {Fuel} give
     Beverage, Fuel, Water; DisplayName replaced; `Lipids` added while `Calories` kept; body count 4.

### Order and identity

F11. Fluid order: the fluid list and the definition list are in hash order of the block names (craft-recipes O1; all
     61 stock and the E18 positions reproduced); energies the same (7 stock).
F12. Identity values as for craft recipes (craft-recipes M3): module and name, source id of the last definition,
     loaded definition count (twice the definitions), script version (item-derived-properties R3 and R4 over the full
     name and the definitions; all 61 fluids and 7 energies reproduced).

### Energy block

E1. `energy <Name> { DisplayName = <text>, Color = <r>:<g>:<b>, iconTexture = <path>, horizontalBarTexture = <path>,
    verticalBarTexture = <path>, }`. The display name is the value of the text in `Entity.json`, else the text. The
    colour starts as white (1, 1, 1); `Color = <r>:<g>:<b>` with exactly three parts sets all three, a `Color` with
    another number of parts changes nothing, and the keys `r`, `g`, `b` set one component each (E19
    `20261103T135848Z-bf2c3c`: no `Color` key gives `Color (1.0,1.0,1.0,1.0)`, `Color = 0.5:0.25` gives white,
    `r = 0.25` alone gives `Color (0.25,1.0,1.0,1.0)`; answers the implementer's question). The colour text shows
    the three numbers as 32-bit floats (stock texts such as `0.63` come back as `0.63`) and alpha 1. The textures are not loaded on the server (no value). The energy type is the built-in type
    when the name is a built-in energy name (stock: Electric, Mechanical, Steam, Thermal, VoidEnergy), else `Modded`
    with the name as type text (stock `Solar` and `Wind`; E18 `ZzEnergy`). Source: golden, E18.

## Values

Fluid definition (`getAllFluidDefinitionScripts`; 36 readable getters): `getFluidType` (`o:<type>` or `o:Modded`),
`getFluidTypeString` (modded fluids only), `getDisplayName`, `getColor` (`o:Color (<r>,<g>,<b>,1.0)`, each number the
shortest decimal that reads back as the same 32-bit float, with at least one digit after the point), `getCategories`
(`o:[<names in category order, separated by ", ">]`), the 14 property getters (F6), `hasPropertiesSet` (F7),
`getPoisonMaxEffect` (`o:<effect>`), `getPoisonMinAmount`, `getPoisonDiluteRatio`, `getBlendWhitelist` and
`getBlendBlackList` (absent when the block is missing; else a nested object whose `getFilter` text is the fixed prefix
in the golden followed by `{EMPTY_FILTER}` when the filter names nothing, else
`{<cats=[<categories in category order>]><fluids=[<listed built-in fluids in built-in order>]><strings=<number of
listed fluid names>>}`, and whose other values are constants copied from the golden), identity values (F12),
`getObsolete` false, `isEnabled` true, `isDebugOnly` false.

Fluid object (`Fluid.getAllFluids`; 13 readable getters): `getFluidType`, `getFluidTypeString` (the type text, also
for built-in fluids), `getDisplayName` and `getTranslatedName` (the display name), `getTranslatedNameLower` (lowercase),
`getColor`, `getCategories`, `getScript` (`o:Script:<module>.<name>`), `isVanilla`, `isPoisonous` (effect is not
None), `getPoisonInfo` (present when poisonous: a nested object whose `getFluid` names the fluid), `getProperties`
(present when F7: a nested object with the 14 property values of F6, `getPoison` (F8) and `hasProperties` true),
`getInstance` (opaque fixed text).

Energy definition (18 readable getters): `getEnergyType`, `getEnergyTypeString` (modded only), `getDisplayName`,
`getColor`, identity values (F12).

## Ranges and edge cases

- Fluid blocks only ever appear in module `Base` in the stock scripts; fluids are looked up by name without module
  (recipe lines `[Water]`).
- Built-in names match ignoring case, so a mod block `fluid water` would define the built-in Water a second time
  (not tested).
- No stock fluid uses `BlendBlackList`, `color`, `r`, `g` or `b`; six poisonous stock fluids have no properties
  (no properties object, F7).

## Randomness

None.

## Lua-visible API (class D; names only)

`getScriptManager():getAllFluidDefinitionScripts()`, `getFluidDefinitionScript(name)`,
`getAllEnergyDefinitionScripts()`; `Fluid.getAllFluids()`, `Fluid.Get(name)`; the getters listed in the golden meta
line (`classes`).

## Harness

Scenario `fluids_dump` (`tools/oracle/run.py --scenario fluids_dump`; mod file
`tools/oracle_mod/media/lua/server/PzrFluidsDump.lua`) and `tools/parity/data_fluids/` (compare script, README with
the engine-side format). Rule checker: `python3 tests/oracle/fluids/check_rules.py` (0 differences).

## Open

- Item fluid containers (their `whitelist`, `blacklist` and initial amount): now in item-derived-properties C5a, C5b.
- Fluid filter display names (`getInputFluidFilterDisplayName` of recipe lines) are not specified (deferred in
  `data_recipes`).
