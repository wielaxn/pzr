# Entity scripts and their components

Ledger ids: data.entities.components.001 (all component kinds that entity scripts use except `CraftRecipe`, which is
[craft-recipes](craft-recipes.md) N1 to N3, and `FluidContainer`, which is [item-derived-properties](item-derived-properties.md)
C5), data.entities.parse.001 (the entity script itself)        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the entity script reader, the component script
readers and the sprite config manager. **Oracle evidence**: (1) the golden `scripts_dump` kind `entity` (219 stock entities,
every component script's Lua getters, the faces, layers, rows and tiles of every sprite config, the context menu entries and
the bench queries); the checker `tests/oracle/entities/check_entities.py` recomputes them from the install's scripts with
the rules below and finds **8,426 expectations, 0 differences**. (2) Experiment E32: about 120 invented entities (inputs
`tests/oracle/entities/scripts/e32a_entities.txt`, `e32b_entities_second.txt`, `e32x1_entities_invalid.txt`, mods built by
`make_e32.py`), checker `check_e32.py`. Three component kinds have **no Lua view of their values** (the Lua bridge exposes
only their base getters): `Resources`, `SpriteOverlayConfig`, `CraftBenchSounds`; their rules are source only. Provenance:
`spec/PROVENANCE.md` (`spec/data/entity-components.md`). Related: [xui-skins](xui-skins.md) (what the `UiConfig` component
names), [script-kinds](script-kinds.md) (the survey of block kinds and counts).

## What an entity script is

An entity script describes an object the player can build or use (a bench, a furniture piece, a wall frame, a rain
collector): a name, and a set of **components**, each configuring one aspect (its icon and window, its sprites, the recipes it
offers, its fluid container, its drying logic, its resources). Stock: 219 entity scripts in `generated/entities` (some in
files holding craft recipes too), each defined once. Entity scripts exist on the server; the client windows are driven by
the shipped Lua (`getComponentScriptFor`). Entities are distinct from item scripts, but share the world dictionary id
space ([item-derived-properties](item-derived-properties.md) Q-registry).

## The entity block

N1. `entity <Name> { entityTemplate = <TemplateName>, component <Type> { ... } ... }` in a module (stock: `Base`). The name is the
    header text after the kind word (script-kinds S6). Keys of the entity block, compared ignoring case, non-empty key and
    value: **only `entityTemplate`** is read (others ignored). Every child block must be `component` (ignoring case) or an error
    is logged and the block is ignored (E32 `widget`: the entity still loads with its components). `enabled = false` leaves
    the entity out (E32). Source: stock, E32.
N2. `component <Type> { ... }`: `<Type>` is a component type name compared **exactly** (case sensitive). The names that have a script
    class are listed in C1. A name that is not a component type (`Bogus`, `uiconfig`) logs an error and the block is ignored,
    the entity loads with its other components (E32). `Undefined` is ignored the same way. `Script` and `MetaTag` are
    component types without a script class: the entity fails to load and is left out (E32).
N3. **Components keep the order of their first appearance.** A component of a type that the entity already has is read **into
    the same component script**: a second `component UiConfig { ... }` in the same definition or in another definition of the
    entity changes only the keys it gives (E32 `ZzEntUiRepeat`: three definitions, the last value of each key wins; lists
    grow, as the component rules say). A component block with no braces is not a block (it is read as part of the next header).
N4. **Templates.** `template entity <Name> { component ... }` defines a template; an entity's `entityTemplate` names it
    (a name that is not a template removes the entity, E32). The template's components are added to the entity first, and
    each is **created but not copied from the template** for the component kinds in C1 except SpriteOverlayConfig (its styles
    are copied) and Attributes (its pairs are copied): an entity from a template with a `UiConfig` has a `UiConfig` with no skin
    and no style (E32). A template with a `SpriteConfig` removes the entity (E32; the copy raises an error). Stock: no
    entity uses a template.
N5. A definition of an existing entity adds to it (N3); `enabled`/`debugOnly` follow the common rules of small-kinds K1. The
    script version is the usual hash of the definitions (item-derived-properties R3). A load error in the entity or any
    component removes the entity, the usual rule, and logs the exception; the world still loads.
N6. (quirk Q018) **Errors that stop the world from loading** are raised after the scripts are read, not while reading a block: a `CraftBench`
    with no `Recipes` (C5: the exception "Recipe tag query null or whitespace" is raised when the scripts are finished
    loading, which marks the script manager as failed), and, when the sprite configs are processed after the tile
    definitions, a `SpriteConfig` that is not valid (no face, an unknown face id as the only child, a duplicate tile name), whose
    sprite does not exist in the tile table, or whose sprite is already used by another entity or by another face. The
    server then stops with "World loading could not proceed, there are script load errors" (E32 X1, run
    `20261103T203449Z-3cec40`, discarded by design: the log names `ZzSpDuplicateTile`, `ZzSpNoFace`, `ZzSpBadFace`,
    `ZzSpRowNoValue` and the bench). An exception while reading a single block (a bad enumeration word, a bad number, a
    missing template) removes only that entity and does **not** stop the world (E32 main run). The tile definitions
    must therefore contain every sprite an entity names, and the entity files must not share sprites.
N7. Lua: `getScriptManager():getAllGameEntities()` (list order: modules in first-seen order, within a module the hash order of the
    entity names, craft-recipes O3), `getGameEntityScript(name)`; the entity script has `getName`, `getFullName`, `getModuleName`,
    `getModID` (`pz-vanilla` for stock), `getExistsAsVanilla`, `getRegistry_id`, `hasComponents`, `getDisplayNameDebug` (the
    skin's display name, xui-skins K17), `getComponentScripts()` (list in N3 order), `containsComponent(ComponentType.X)`,
    `getComponentScriptFor(ComponentType.X)` (nil when absent). Every component script has the base getters of small-kinds K2
    (with `getScriptObjectType` = `EntityComponent`, `getLoadedScriptBodyCount` 0, `getScriptVersion` -1: component scripts
    keep no text) and `getName` (the entity's name), `isoMasterOnly`.

## Component kinds (C1)

C1. The component type names (23; `ComponentType` in Lua): Attributes, FluidContainer, SpriteConfig, Lua, Parts, Signals, Script,
    UiConfig, CraftLogic, FurnaceLogic, TestComponent, MashingLogic, DryingLogic, MetaTag, Resources, CraftBench, CraftRecipe,
    Durability, DryingCraftLogic, ContextMenuConfig, SpriteOverlayConfig, CraftBenchSounds, WallCoveringConfig, plus
    `Undefined`. Entities use 11 of them in stock (counts of the 219 entities: UiConfig 215, SpriteConfig 210, CraftRecipe 202,
    CraftBench 35, ContextMenuConfig 14, FluidContainer 11, CraftBenchSounds 9, SpriteOverlayConfig 8, WallCoveringConfig 8,
    Resources 7, DryingCraftLogic 7). Source of the list: class E (names), golden for the used ones.
    Unused in stock and with little reading code (source only): `Attributes` (item-derived-properties C7), `Lua`, `Parts`,
    `Signals`, `TestComponent` read nothing; `CraftLogic` (C4), `FurnaceLogic` (keys `furnaceRecipes`, `fuelRecipes`,
    `startMode`, `inputGroup`, `outputGroup`, `fuelInputGroup`, `fuelOutputGroup`), `DryingLogic` (keys `dryingRecipes`,
    `fuelRecipes`, and the same five) and `MashingLogic` (`recipes`, `inputGroup`, `fluidID`) use the key reading of C4; all
    keys compare ignoring case, non-empty key and value. `Durability` is an item component (item-derived-properties C6).
    A component block's unknown keys are ignored, and the unknown child blocks that each kind names as the only legal ones log
    an error (not visible).

### UiConfig (C2)

C2. Keys (ignoring case, non-empty key and value, else skipped): `xuiSkin` (skin name), `entityStyle` (entity style name),
    `uiEnabled` (`true` in any case is true, anything else false; absent or blank: true). Both names are kept as written; no
    check that the skin or style exists (E32: `ZzNoSuchSkin` is kept). Lua: `getXuiSkinName`, `getEntityStyle` (nil when not given or
    blank), `isUiEnabled`, `getDisplayNameDebug` (the display name of the entity style in the skin, with the unknown-skin and
    unknown-style fallbacks of xui-skins K16, K17). Child blocks log an error (ignored). Source: stock (215 entities, all 3
    keys), E32 (case, blank, `yes`, `1`, repeated blocks, unknown names).
    Stock: every `xuiSkin` is `default`; `uiEnabled = false` for 15 entities (for example wall frames: they have a style and
    a recipe name but no window).

### SpriteConfig (C3)

C3. (quirk Q054, Q055) A sprite config lists the tiles of the object in each of its **faces** (directions). Reading:
    * Child blocks must be `face <Id>`. The id is compared ignoring case: `n` = 0, `w` = 1, `s` = 2, `e` = 3, `n_open` = 4,
      `w_open` = 5 and `single` = 0 (face numbers; `single` and `n` share 0). An id not in the list logs an error and the block
      is skipped (it does not count as a face; the entries below are then not read for that child, see (b)). Any other kind
      of child block logs an error. Once a `single` face has been read, **later `face` blocks are ignored** (error logged).
      A later face with the same number replaces the earlier one (E32: `face N` then `face single` leaves only the single
      face; `face single` then `face W` ignores W).
    * **(b) The entries of the component block (health and the rest, below) are read once per child block, after that child
      was read, and never when the block has no child blocks.** So `component SpriteConfig { health = 50 }` with no `face`
      leaves `health` at its default, and a `face X` (unknown id) as the only child skips them too (E32 `ZzSpBadFace`, `NoFace`).
      The same entries read more than once are idempotent except `previousStage`, which **appends again per child block**
      (two faces and `previousStage = x;y` gives `x, y, x, y`, E32).
    * A face block: if it has `row = ...` entries directly, those rows are its only layer and nested `layer` blocks are
      ignored (E32 `ZzSpDirectAndLayer`); otherwise each nested `layer { row = ..., }` block is a layer (z level) in order,
      and the face's `lightOffsetX`, `lightOffsetY`, `lightOffsetZ` entries (integers, a bad one raises an error that removes
      the entity) are read, default 0 (they are read only in this second case, E32 `ZzSpLightOffsets`, `...Direct`). A
      `row` entry's value is cut at runs of white space into tiles; a tile `true` or `false` (any case) is an empty space (blocks
      the square or not), anything else is a sprite name (a blank row value gives one tile with the empty name; the sprite manager
      resolves the empty name to a sprite, so the first such tile passes and a second one anywhere in the game is reported
      as a duplicate sprite, which stops the world, E32 X1 `ZzSpRowNoValue`). The key `row` compares ignoring case.
    * Entries (key ignoring case; the value trimmed):

      | Key | Value | Default and Lua getter |
      |---|---|---|
      | `health` | integer, bad value gives -1 | -1; `getHealth` |
      | `skillBaseHealth` | integer, bad value gives 0 | 20 when never read; `getSkillBaseHealth` |
      | `bonusHealth` | integer, bad value gives 0 | 0; `getBonusHealth` |
      | `lightRadius` | integer, bad value gives **10** | 0; `getLightRadius` |
      | `isProp`, `isPole`, `dontNeedFrame`, `needWindowFrame`, `isThumpable` | `true` in any case, else false (`isProp`, `needToBeAgainstWall` and `canBePadlocked` use the same rule) | false; `isProp`, `isPole`, `getDontNeedFrame`, `getNeedWindowFrame`; `isThumpable` default true, `getIsThumpable` |
      | `needToBeAgainstWall`, `canBePadlocked` | as above | false; `getNeedToBeAgainstWall`, `getCanBePadlocked` |
      | `lightsourceItem` | text; **a value that contains the text `tags` anywhere** is read as a tag list (the pieces cut at `;`, trimmed, after removing `tags[` and `]`) and kept in `getLightsourceTagItem` instead of `getLightsourceItem` (E32: `Base.ZzTagsLamp` becomes a one-element tag list) | none |
      | `lightsourceFuel`, `debugItem`, `OnCreate`, `OnIsValid`, `TimedActionOnIsValid`, `corner` | text as written (a blank value is the empty text) | none; `getLightsourceFuel`, `getDebugItem`, `getOnCreate`, `getOnIsValid`, `getTimedActionOnIsValid`, `getCornerSprite` |
      | `breakSound` | text (a blank value is the empty text) | `BreakObject`; `getBreakSound` |
      | `previousStage` | `;` list appended (pieces untrimmed, a blank value appends the empty text once) | none; `getPreviousStages` |

      Integers are read as signed decimal 32-bit with optional sign and surrounding blanks; `1.5`, `abc`, a value above 32
      bits give the key's fallback above (E32 `ZzSpBadInts`, `ZzSpIntForms`: `+12` is 12).
    * **After reading**: when a `single` face was read, every stored face whose number is not 0 is dropped. The tile names
      of all remaining faces, in face-number order, layer, row, tile order, are collected into `getAllTileNames` (empty
      spaces left out); a name seen twice marks the config invalid (the first occurrence is kept in the list). A face's
      width is its widest row (tiles), height its tallest layer (rows). The config is **multi-tile** when it has more than one
      face or any face wider or taller than 1. It is **valid** when it has at least one face and no duplicate tile name.
      Faces of numbers 0 and 4, or 1 and 5, of different sizes log an error.
    * A second definition of the entity reads into the same config: its faces replace faces of the same number, its tile names
      are **added to the list kept from the first definition** (the old tile names stay in the list, E32 `ZzSpRepeat`
      lists both).
    * Lua: `getFace(id)` (id 0 to 5; nil when none) gives a face with `getFaceName` (lower case, `single` kept), `getTotalWidth`,
      `getTotalHeight`, `getZLayers`, `getLayer(z)` (`getHeight`, `getRow(y)`: `getWidth`, `getTile(x)`: `getTileName` (nil for an empty
      space), `isEmptySpace`, `isBlocksSquare`), `getLightsourceOffsetX/Y/Z`; the config has `isSingleFace`, `isMultiTile`, `isValid`.
    * **World start checks (N6)**: an invalid config, a tile name that is not in the tile table
      ([tile-definitions](tile-definitions.md)), or a tile name already used by another entity's sprite config stops the
      world from loading. For every tile of an entity's config the sprite gets the property `EntityScriptName` and the
      flag `EntityScript` (tile-definitions "Later changes during start-up").
    Source: stock (210 configs, every value), E32 (47 invented configs through the model of the checker; the invalid ones in X1).

### CraftBench and the logic components (C4, C5)

C4. `CraftLogic`, `DryingCraftLogic` (same keys): `Recipes` (tag query, C6), `StartMode` (exactly `Manual`, `Automatic` or `Passive`;
    another text, including `manual`, removes the entity; default Manual), `inputGroup`, `outputGroup` (names of `Resources`
    groups), `actionAnim` (animation name). A repeated block merges (E32). Lua: `getRecipeTagQuery` (formatted, nil if none),
    `getStartMode` (prints `Manual` ...), `getInputsGroupName`, `getOutputsGroupName`, `getActionAnim`. A `craftProcessor` child
    block logs that it is deprecated; any other child an error. An empty `Recipes` is allowed here. Stock: 7
    `DryingCraftLogic` (all `StartMode = Manual`, groups `craft_inputs`/`craft_outputs`), no `CraftLogic`.
C5. `CraftBench`: `Recipes` (tag query, C6), `fluidInputChannels`, `energyInputChannels` (`;` lists of resource channel names, exact
    case, one of `NO_CHANNEL`, `Channel_Red`, `Channel_Yellow`, `Channel_Blue`, `Channel_Orange`, `Channel_Green`, `Channel_Purple`,
    `Channel_Cyan`, `Channel_Magenta`; another name, including a different case, removes the entity, E32). **A CraftBench without
    `Recipes` (blank counts) stops the world from loading** (N6, E32 X1). Lua: `getRecipeTagQuery` (formatted), `getRecipes()`
    (list of the recipes matching the query, C6), `getFluidInputChannels()`, `getEnergyInputChannels()` (sets: their printed text
    is unreliable for sets with more than one channel and is not specified; stock sets none). A `craftProcessor` child is the only
    legal child block (kept for old scripts). Stock: 35 benches, all with only `Recipes`.
C6. **Recipe tag queries** (used by `Recipes` of the three components above, case-insensitive, formatted at world start): the query
    text `a;b;c` lists tags, each trimmed and lower-cased, sorted in plain string order, **duplicates kept**, rejoined with `;`
    (E32 `Forge ; primitiveforge ; FORGE ; advancedforge` gives `advancedforge;forge;forge;primitiveforge`). A `-` splits it:
    the text before is the whitelist and the text after (a `;` list) the blacklist; the formatted text is `<white>-<black>`
    (E32: `forge-primitiveforge`, `-forge` keep the form; a text starting with `-` has no whitelist). A recipe matches when it
    has **at least one** whitelist tag (or the whitelist is empty) and none of the blacklist tags. `getRecipes` returns the matches
    in the order of the global recipe tag list (the order in which recipes were registered: `getAllCraftRecipes` order,
    craft-recipes O2). A query with only an unknown tag registers an empty result. Source: stock (35 benches: formatted
    text equals the rule), E32 (forms), the matched recipe sets equal the tags of the golden recipes dump (check in
    `check_e32.py`); the details of the tag registry are in craft-recipes P2 (Tags) and O2.

### ContextMenuConfig (C7)

C7. Child blocks `contextEntry { ... }` each add an entry (an empty block adds an empty entry); another kind of child logs an error. Entry
    keys (ignoring case): `menu`, `icon`, `customSubmenu`, `customFunction`, `openWindow`, `timedAction`, `extraParam` (text as
    written; a blank value is the empty text), `allowDistance` (`true` in any case), `time` (integer, default 5; a value that is not an
    integer removes the entity). Entries of the component block itself are ignored. A repeated block appends its entries. Lua:
    `getEntries()` (list) of entries with `getMenu`, `getIcon`, `getTimedAction`, `getOpenWindow`, `getCustomSubmenu`,
    `getCustomFunction`, `getExtraParam`, `getAllowDistance`, `getTime`. Source: stock (14 components, 14 entries), E32.

### WallCoveringConfig (C8)

C8. Keys (ignoring case): `type` (one of `paintThump`, `paintSign`, `plaster`, `wallpaper`, compared ignoring case; another text removes
    the entity), `name` (text), `sign` (integer, one of 32, 33, 34, 35, 36 (arrow right, left, down, up, skull); another
    value or a non-integer removes the entity). Lua: `getType()` (prints the lower-camel text), `getTypeString()` (the text;
    errors when no `type` was given), `getName()` (the `name`), `getSignIndex()` (the number; errors without `sign`),
    `getSignSpriteName()` = `constructedobjects_signs_01_<number>`. Stock: 8 components (`type` 8, `sign` 5). Source: stock,
    E32.

### Components without a Lua view (source only)

C9. `Resources`: the block's own entries and the entries of `group <Name> { ... }` child blocks (a group name must not be blank) are lines
    of resource blueprints; the block's own lines belong to the group `resources`. An entry counts only if its text contains an `@`;
    the line is then `key@value` when the entry has `=` with a key and a value, otherwise `<group>_<index>@<text>` where index is
    the number of lines the group has so far. A blueprint line is cut at `@`: 4, 5 or 7 pieces (another count fails the
    entity): `id@Type@IO@capacity[@StackAny]` or `id@Type@IO@capacity@filter@channel@flags`, with `Type` one of `Item`, `Fluid`, `Energy`,
    `Any` (exact case), `IO` one of `Input`, `Output`, `Any`, capacity an integer for `Item` and a float otherwise, `StackAny` (any case)
    the optional fifth piece, `filter` and `channel` (a channel name, C5) may be `null` (any case), `flags` is `null` or a
    `:` list of `AutoDecay`, `Temporary`. Bad words fail the entity. The lines are turned into blueprints after all scripts are read
    (a failure there stops the world, N6). `internal` and `external` child blocks log that they are deprecated. Stock: 7
    components, groups `craft_inputs` and `craft_outputs` with `Item@Input@N`/`Item@Output@N` lines (N 1 or 20, outputs
    sometimes `@StackAny`), so every stock id is `craft_inputs_0`, `craft_outputs_0`.
C10. `SpriteOverlayConfig`: `style <Name> { progress <N> { face <Id> { layer { row = ... } } } }`; N is an integer (bad value fails the
    entity); each (style, progress) pair makes an overlay style named `<Name>_<N>` (a duplicate pair logs an error and the later
    block is ignored); faces and layers are read as in C3 (the whole-config rules of `single`, face replacement, tile list,
    multi-tile, but no component-level entries and no `lightOffset` keys) and a style is valid when it has a face; the config is valid
    when all styles are. Tiles of overlay styles are not checked against the tile table at start. Stock: 8 components, 45 styles
    (progress 0, 50 and 100 each, the style names are crop or hide names such as `Wheat`, `PigLeather`, plus `default`). Used by
    the client to show a growth or drying stage; no other behaviour here.
C11. (quirk Q053) `CraftBenchSounds`: each entry `Name = Sound [p1 [p2 [p3]]]` (non-empty key and value) adds a sound entry with the key as id and the value cut
    at white space: the first piece is the game sound name, pieces 2 to 4 are parameters (the fourth takes the third piece's text:
    a bug of the game, kept). Stock keys: `AddInput`, `RemoveInput`, `StartCraft`, `AddFuel`, `LightFire`, `Running` (9 components). The
    sound names refer to `sound` scripts ([sounds](sounds.md)).

## Harness

`data_scripts` kind `entity` (219 lines: entity props, every component with its props, sprite faces, menu entries, bench channel text).
The engine's reader must reproduce, for every stock entity, the getter values and the extras; for the E32 inputs the set of
entities that load, and the values `check_e32.py` expects.
