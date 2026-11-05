# UI skins (xuiSkin) and the UI style tables

Ledger ids: data.xui.skins.001 (also closes the deferral of data.recipes.entity.001: the display name of an entity recipe)
Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the skin script reader, the skin builder and the
style variable reader, then reproduced every rule below that has a Lua view with the oracle: the stock skins (4 skins,
239 entity styles, 127 style tables, 36 colours) are recomputed from the install's scripts by
`tests/oracle/entities/check_skins.py` and equal the golden `scripts_dump` kind `xui_skin` in **18,547 expectations, 0
differences** (entity style fields, component styles, colours, the variables and their order of every style, and the
translated name of all 202 entity recipes); the quirks of invented skins are experiment E32 (below). Provenance entry:
`spec/PROVENANCE.md` (`spec/data/xui-skins.md`). File format shared with the other scripts: [item-scripts](item-scripts.md)
"Grammar", the generic block rules of [craft-recipes](craft-recipes.md) P1, hash order O1 there. What entity scripts say
about their UI: [entity-components](entity-components.md).

## What a skin is

A skin is a named table of UI data used by the entity windows of the client (the build and craft windows for entities
such as benches and furniture): for each **entity style** (a name such as `ES_Metal_Stairs`) the window class, the text
and icon of the entity, and a style for each of its components; for each **Lua widget class** (`ISButton`, `ISLabel`, ...)
a default style and named styles, each a set of typed variables the widget reads; and a table of named **colours**. The
server loads skins too (entity recipe names depend on them). The game ships one skin that every entity uses, `default`,
and three small ones (`electric_common`, `fluid_separator`, `skin_furnace_processor`) that import it and change colours
and a few styles.

## Files and blocks

K1. Block kinds: `xuiSkin <Name>` (the skin, 254 stock blocks: 191 in `media/scripts/entities/**` where each entity script
    file has a companion skin file adding one `entity ES_<name>` block to `default`; 63 in `media/scripts/xui/**` where
    `xui_skin_default.txt` is empty and the content of `default` is split over `xui/defaultskin/*.txt`, one file per Lua
    widget class (`xs_ISButton.txt`), plus `x_colors.txt`, `x_entity.txt` and other entity-window files), and `xuiConfig
    <Name>` (one stock block, `project_zomboid`, below). The module must be `Base`: a skin in another module is read but
    ignored when the skins are built (it has no skin; a lookup of its name gives the default skin). Registered kinds without
    stock blocks (xuiLayout, xuiStyle, xuiDefaultStyle, xuiGlobalColors) describe widget layouts for the client UI toolkit
    and are not specified (K9).
K2. **Several definitions of one skin name merge by accumulation**: every definition (body) is read in file order into
    the same skin script with nothing reset between them, so lists grow (imports), maps merge key by key (entity styles by
    name, style tables by class and alias, colours by name) and a later value for the same key replaces an earlier one. A
    skin named in a mod's file extends the stock skin of that name, e.g. a mod can add `xuiSkin default { entity MyStyle { ... } }`.
    Source: stock (`default` is 250 definitions), E32 (a mod body added to `default`, and a second body of a mod skin).
K3. (quirk Q018) Reading one definition: the entries of the skin block itself are ignored (a warning is logged for each non-empty one).
    The child blocks are read in order by their kind word, **compared ignoring case** for the three kinds: `imports`,
    `entity` and `colors`; **every other child block is a style block** and its kind word, compared exactly, is the Lua
    class name. A block that makes the reading throw (K5, K6, K7, K8) removes the whole skin script, all its definitions,
    from the game (the usual load-error rule, script-kinds) and so removes the skin; **a failure in a later definition removes
    the skin even if the earlier definitions were fine**, and the world still loads. Source: E32 X4 (run
    `20261103T204253Z-3d4f70`: a bad colour piece, a component name that is not a type, `ListOrderZ = abc`, an entity named
    `default`, a style alias containing a dot, a style alias `DEFAULT`, and a bad second definition each removed their skin,
    the good skin of the same file stayed).

## imports, colours

K4. `imports { <skin name>, ... }`: each non-blank entry, trimmed, is appended to the skin's import list, in order, with
    duplicates kept; importing itself logs a warning (an error that removes the skin only in debug mode). An import of an
    unknown skin makes the skins fail to build (K11). Stock: `electric_common`, `fluid_separator`, `skin_furnace_processor`
    import `default`.
K5. `colors { <Name> = <a> : <b> : <c> [: <d>], ... }`: an entry with a non-empty key and a non-empty value adds or
    replaces the colour `<Name>` (key compared exactly). The value is cut at `:`; each piece is trimmed and read as a float
    (a piece that is not a float removes the skin). The colour starts **black and opaque** (red 0, green 0, blue 0, alpha 1) and
    pieces replace components from the left (first piece red): `0.5 : 0.25` is (0.5, 0.25, 0, 1); pieces after the fourth are
    ignored. When the first piece is `rgb` (any case) the pieces after it are red, green, blue and alpha **divided by 255**;
    components not given keep the starting value (`rgb : 255 : 128 : 64` has alpha 1); a fifth piece is ignored. A value with
    no `:` is one piece (red). Source: E32 (`C_ZzShort`, and the checker's model reproduces every colour of all skins).

## Entity styles

K6. `entity { ... }` (no name) is the skin's **default entity style**; `entity <Alias> { ... }` is the named style `<Alias>`
    (exact case; an alias of `default` in any case removes the skin). Entries (key compared ignoring case, non-empty key and
    value, else skipped; an unknown key logs a warning and is ignored):

    | Key | Value |
    |---|---|
    | `LuaWindowClass` | the Lua class of the entity's window |
    | `XuiStyle` | name of a window style |
    | `LuaCanOpenWindow`, `LuaOpenWindow` | names of Lua functions (kept as text; Lua gets the function when it asks) |
    | `DisplayName` | the entity's name: the text without its **spaces** is looked up as a recipe name in the language's `Recipes.json`; when that gives text different (ignoring case) from the spaceless text, the translation is stored, otherwise the text as written (spaces kept) is stored |
    | `Description`, `BuildDescription` | text or translation keys, stored as written |
    | `Icon` | texture name |
    | `clearComponents` | `true` in any case |

    Child block `components { ... }`: entries `<ComponentType> = <Panel>[:<Style>]` (component type name compared exactly,
    one of the names of entity-components C1; an unknown name removes the skin; the value is cut at `:` and the second piece
    is the style, a third piece is ignored) and blocks `<ComponentType> { LuaPanelClass, XuiStyle, DisplayName, Icon,
    ListOrderZ, Enabled }` (keys ignoring case; `ListOrderZ` an integer, a bad one removes the skin; `Enabled` is true
    only for `true` in any case, and counts as given even when false). Stock: the default entity style defines `CraftBench`, `CraftLogic`, `DryingCraftLogic` and `TestComponent`
    component styles; 31 of the 238 named entity blocks add a `components` block with a `CraftLogic { ... }` child.
K7. The reader stores the values given, leaving the others unset; the merging of K2 within a script and of K10 across
    imports is by *unset or set*, never by default values.

## Style tables (Lua widget classes)

K8. A style block `<Class> { ... }` or `<Class> <Alias> { ... }` (class exact case; an alias that is `default` in any case or
    contains a `.` removes the skin) sets variables of the Lua widget class `<Class>`: an entry with a non-empty key gives
    the pair (key exact case, value): the value is trimmed, a pair of double quotes around it is removed, and a value that is
    then empty or `nil` or `null` (any case) is **no value** (stored, and the variable is then explicitly empty). Without an
    alias the block is the class's default style. Later pairs for the same key replace earlier ones.

## Building a skin (what the game does after all scripts are read)

K9. Every skin script in module `Base` becomes a skin of its name. Then each skin is built once, importing skins first
    (the import is built before the skin that names it). The build uses the **scripts**, not the built skins, of the
    imports, so importing is **not transitive**: a skin that imports `A`, where `A` imports `default`, gets `A`'s own
    definitions, not those of `default` (E32 `ZzSkin2`). Steps, in order, each over the import scripts in import order and
    then the skin's own script:
      1. colours: all colours of each import script, then the skin's own, replace by name (a later one wins);
      2. default entity style: the default entity values of each import script, then the skin's own, are applied in turn
         (K10);
      3. default styles: the default style block of each class of each import, then the skin's own, is applied to the
         class's default style (K12);
      4. named entity styles: for each import script and then the skin's own, in the **hash order of the alias names** in
         that script, the named entity style of the skin (created as a copy of the skin's default entity style as it is
         now, components copied) takes the values of that script's block of the alias (K10);
      5. named styles: for each import and then the skin, for each class and each alias, the named style of the skin (created
         as a copy of the class's default style as it is now, or empty when the class has no default) takes the variables
         of the block (K12).
    So a named style or entity style created in step 4 or 5 already holds everything the default got in steps 2 and 3, from the
    imports and from the skin itself, and holds nothing of a later change to the default.
K10. Applying entity values: each value that is set replaces the style's value; `clearComponents` true first empties the
    style's component table; then for every component entry of the block the style's component is created if missing
    (panel none, style none, display name none, icon none, order 0, enabled true) and its set fields replace (`Enabled` and
    `ListOrderZ` only when given). An icon is looked up as a texture; one that is not found logs a warning and, on a style
    that had no icon, becomes the generic question mark icon (client only; the server has no textures, and an icon asked
    for on a server reads as none).
K11. A failure while building the skins (an unknown import, a style variable that is not registered K13) is raised out of the
    whole script loading step: the script manager records a load error, **the rest of that step is skipped** (kinds that
    load after the skins are never initialised: the log then also reports "Fluid not found: Water" for the first fluid
    input of the first recipe) and **the world does not load**. Source: E32 X2 and X3 (scratch runs
    `20261103T204316Z-e0c43b` and `20261103T204546Z-9a1b2b`: "Variable 'zzNotRegisteredVariable' is not registered or key
    typo", "Import skin 'ZzNoSuchSkin' not found for skin: ZzSkinX3"; the runner reports neither as a valid run, by design).
    A fault that is raised while *reading* a definition is different (K3): only that skin is removed.
K12. Applying style variables: for each pair of the block, in the **hash order of the keys** (the iteration order of a Java
    hash map filled with the block's keys: O1 of craft-recipes with N the number of pairs of that block), the variable is
    created in the style on first use (copied from the registry, appended to the style's variable list) and loaded from the
    text (K14); a pair whose value is *no value* clears the variable (set, with no value). The style's variable list
    therefore holds first the variables copied from the default (in the default's order), then new variables in the hash
    order of the block that introduced them. Source: the variable order of all 127 stock styles of 4 skins equals this
    (check_skins.py).
K13. A variable name must be in the variable registry or the build fails (K11). The registry is the `xuiConfig` script
    (`project_zomboid`, 1 stock block): children named by variable type (`String`, `StringList`, `TranslateString`,
    `Double`, `Boolean`, `FontType`, `Color`, `Texture`) whose entries are bare variable names; a name listed under two types is
    an error. Stock: String 14 names (`styleBar`, `styleButton`, ... all start `style`), StringList 1 (`animationList`),
    TranslateString 10 (`description`, `footNote`, `mouseovertext`, `name`, `title`, `tooltip`, `toolTipText`,
    `toolTipTextItem`, `toolTipTextLocked`, `translation`), and the Double, Boolean, FontType, Color and Texture lists
    (counted from the install; the types are the ones the check reproduces for every variable).
K14. Variable values by type (`getValueString` as Lua sees it):
    * Boolean: `true` in any case is true, anything else false. Shown `true`/`false`.
    * Double: a decimal float (Java double rules); a bad value logs an error and leaves the variable unset-valued. Shown with
      Java's double text (`150.0`).
    * FontType: a name of the UI font list (K15), optionally written `UIFont.<Name>`; a bad one logs an error. Shown as the bare name.
    * String, Texture: the text. TranslateString: the text; the variable's value (not its string) goes through the
      translator when read; `getValueString` shows the raw key.
    * StringList: the text cut at `:`, each piece trimmed; shown as `[a, b]`.
    * Color: the text is first looked up as a **colour name of the skin** (its own colour table K9 step 1, from imports
      and itself), then as a name of the game's system colour table ([system-colors](system-colors.tsv)), then read as
      `a : b : c [: d]` pieces like K5 (same start colour, also `rgb : r : g : b [: a]`); fewer than three pieces is an error logged; failing
      all three logs a warning and the variable keeps no value. Shown `r, g, b, a` as Java float text; a colour variable with
      no value shows `1.0, 1.0, 1.0, 1.0`.
    A variable with no value shows `null` (colour excepted), its `isValueSet` is true once it was loaded, and its default
    value (Boolean false, Double 0, Font Small, others none) is what `value()` gives when it was never loaded.
K15. UI fonts (exact case): Small, Medium, Large, Massive, MainMenu1, MainMenu2, Cred1, Cred2, NewSmall, NewMedium,
    NewLarge, Code, CodeSmall, CodeMedium, CodeLarge, MediumNew, AutoNormSmall, AutoNormMedium, AutoNormLarge, Dialogue,
    Intro, Handwritten, DebugConsole, Title, SdfRegular, SdfBold, SdfItalic, SdfBoldItalic, SdfOldRegular, SdfOldBold,
    SdfOldItalic, SdfOldBoldItalic, SdfRobertoSans, SdfCaveat (34; class E for the list, confirmed for the names stock
    skins use by the check).

## Lookups (the Lua view)

K16. `XuiManager.GetSkin(name)` gives the skin of that name, or, for an unknown name (including nil), the default skin (and a
    warning for a non-nil name). `XuiManager.GetDefaultSkin()` and `XuiSkin.Default()` give the skin named `default`.
    `XuiManager.getDefaultSkinName()` is `default`. `skin:getName()`.
K17. `skin:getEntityUiStyle(alias)`: nil gives the skin's default entity style; an alias with no named style gives the
    default style as well (a warning is logged). An entity style gives `getLuaWindowClass`, `getXuiStyle`, `getDisplayName`,
    `getDescription`, `getBuildDescription` (each passed through the translator by key, so a key with no translation
    comes back as the key, and `<br>` becomes a line break; nil input gives the translator's answer for nil), `getIcon`
    (a texture; none on a server), `getLuaCanOpenWindow`/`getLuaOpenWindow` (the Lua function of that name, or nil),
    `getComponentUiStyle(ComponentType.X)` (nil when the style has no such component), `isComponentEnabled`. A component style
    gives `getLuaPanelClass`, `getXuiStyle`, `isEnabled`, `getListOrderZ`, `getDisplayName` (translated), `getIcon`.
K18. `skin:color(name)`: the skin's colour of that name, else the system colour of that name (K14), else nil; nil name gives
    nil. `skin:get(class, alias)` and `skin:getDefault(class)` give the named or default style of a Lua class, or nil when the
    class has no style table; the style has `getXuiLuaClass`, `getXuiStyleName` (`default` for the default style),
    `getVars()` (the variable list, K12 order) and `getVar(name)`; a variable has `getLuaTableKey`, `getType`, `isValueSet`,
    `getUiOrder` (1000), `getAutoApplyMode` (`IfSet`), `getValueString`, `value()`, and for colour variables `getR`, `getG`,
    `getB`, `getA`. Source: golden for the values and order of all stock styles; the accessors by the dump.
K19. **The display name of an entity recipe** (closes data.recipes.entity.001): `craftRecipe:getTranslationName()` of the
    recipe of an entity script with a `UiConfig` component is the `getDisplayName()` of the entity style named by that
    component's `entityStyle` in the skin named by its `xuiSkin` (an unknown skin name gives the default skin, an unknown or
    missing style name gives the skin's default entity style), after the entity's scripts are loaded and the Lua has run;
    for an entity script without a `UiConfig` it is the translation of the recipe name from `Recipes.json` (or the name).
    The same style gives the recipe's icon. Source: all 202 stock entity recipes (check_skins.py, 0 differences); E32 for
    unknown skin or style names.

## Experiment E32 (invented skins and entities)

Scripts `tests/oracle/entities/scripts/e32c_skins.txt` (skins `ZzSkin`, `ZzSkin2`, a body added to `default`, a skin in another
module), `e32a_entities.txt` and `e32b_entities_second.txt`; checker `tests/oracle/entities/check_e32.py`. The results
are in the rules above; the run ids and the expectations are in `spec/PROVENANCE.md`.

## Harness

`data_scripts` kinds `xui_skin` and `entity` (`tools/oracle_mod/media/lua/server/PzrScriptsDump.lua`): the skin line holds
the entity styles (for every alias found in the skin texts and in the entity scripts), the colours, and the variables of
every style found in the texts, as listed in K12; the entity recipe name check is `data_recipes` property
`getTranslationName` for `recipe:entity` (the deferral can be removed). Checkers: `check_skins.py`, `check_entities.py`.
