# Sandbox options: the option table, value rules, presets, files and the Lua API

Ledger id: data.options.sandbox.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

The sandbox options are the world-rule settings of a game (zombie count, loot, day length, farming speed and so on).
The game defines **269** of them in a fixed order, adds the options that mods declare, fills them from a preset or
a server file, and publishes them to Lua as the `SandboxVars` table and the `getSandboxOptions()` object.
Written by a spec writer who read the decompiled source (class E) for the reading rules; every rule below that the
oracle can see was reproduced on the dedicated server (experiments E40 to E49, checkers in `tests/oracle/options/`).
Rules marked **source only** were not reproduced. Provenance entry: `spec/PROVENANCE.md`.

The machine-readable table is [sandbox-options.tsv](sandbox-options.tsv) (measured from the game, golden run
`20261103T202734Z-d8765b`): one row per option in the game's order, columns `index`, `name` (full name, `Table.Short`
for options inside a table), `table`, `type`, `default`, `min`, `max`, `values` (number of enum values), `page`,
`name_key`, `value_key`. Related: [server-options](server-options.md) (the server file lives next to the server
options), [item-scripts](item-scripts.md) "Grammar" (the `sandbox-options.txt` mod file uses the script block syntax).

## The table

T1. 269 options: 96 double, 87 enum, 45 boolean, 39 integer, 2 string. 183 are top-level; 86 live inside five named
    tables: `ZombieLore` (29), `ZombieConfig` (15), `MultiplierConfig` (37), `Map` (4), `Basement` (1). The order of
    the tsv is the order the game lists, saves and writes them. Source: golden `sandbox_dump` (`getNumOptions` = 269).
T2. A full name containing exactly one `.` splits into table and short name (`ZombieLore.Speed`); a name without a dot
    is top level. A name with two or more dots is **not** split: it is a top-level option whose short name contains the
    dots (only mods can produce one, see M5). Source: E43.
T3. Types. **boolean**: true or false. **integer**: whole number in `[min, max]`. **double**: number in `[min, max]`.
    **enum**: whole number in `[1, values]`; the text of value *i* comes from the translation key
    `<value_key><i>` (tsv column `value_key`, e.g. `Sandbox_ZombieCount_option` + `1`). **string**: any text, no length
    limit. `min`/`max` of a few options are large sentinels (`2147483647`) meaning "no practical limit". One stock
    minimum is a 32-bit float widened to double: `ZombieLore.FenceDamageMultiplier` min is `0.009999999776482582`.
    Source: golden table.
T4. The **default** of every option is the value the shipped preset `Apocalypse` gives it (the game loads that preset
    when it creates the options and then records the current values as the defaults). Only `LootItemRemovalList` is
    not in the preset; its default is the empty text. Defaults therefore equal the `Apocalypse` column of the presets
    (P2). Source: golden table and `check_presets.py` (Apocalypse: 268 entries, 0 differences from the game).
T5. Name translation key: `name_key` in the tsv (`Sandbox_<short name>` unless the option names another key; 32
    options do). Tooltip key: `<name_key>_tooltip` (`_help` for the `ZombieConfig` table). The Lua getter
    `getTranslatedName()` returns the text of the name key, or the key itself when no text exists; `getTooltip()` returns
    the tooltip text, plus for number options a line "Min: a Max: b Default: c" (doubles with two decimals), plus for
    enums a line naming the default value; it returns nil when there is nothing to say. Source: golden (S lines).
T6. Page (tsv column `page`): the page of the admin and new-game screens that lists the option, as the shipped Lua
    table of those screens names it (translation key `Sandbox_<page>`). 12 options are on no page (`StartYear`,
    `AlarmDecayModifier`, the six `...LootFactor` options, `Farming`, `PlantAbundance`, `NightLength`,
    `AnimalMetaStatsModifier`): they exist, are loaded and saved, and are only edited through other controls or by hand.
    The pages belong to the shipped Lua that runs unmodified; the engine only has to expose the option table. Source:
    shipped Lua read as data (`build_tables.py`).

## Value rules (all paths)

V1. Setting an option from **text** (`parse`): boolean: the words `true`, `false`, `1`, `0` in any letter case;
    anything else (including `yes`, a blank, a number with a decimal point) is an error. Integer and enum: the text is
    read as a decimal number (a decimal point or exponent is allowed) and cut toward zero (`4.9` gives 4, `3.7` gives
    3); not a number is an error. Double: read as a decimal number. String: the text as is. Source: E40a, E49.
V2. A number outside `[min, max]` (after cutting) is an error. **An error never changes the value and never stops
    loading**: the game logs a line naming the option and the reason and continues with the next option. Min and max
    themselves are accepted. Source: E40a (`RollsMultiplier` = min accepted, `SirenShutoffHours` = max accepted).
V3. Setting from a **Lua value** (`SandboxOptions:set(name, value)`, and the table path below after conversion):
    boolean option: a Lua boolean as is, a number is true unless 0 (`0` false, `1` and `2` true), text by V1; integer,
    enum and double options: a number as is (cut for integers), text by V1, a Lua boolean is ignored; string option:
    text as is, a number becomes its Java text (`12` gives `12.0`), a boolean becomes `true`/`false`; nil is ignored.
    `set` with an unknown name logs an error and changes nothing; no error reaches the Lua caller. Source: E49.
V4. `isValidString(text)` on an option answers whether V1/V2 would accept the text: strict, so `"3.5"` is not valid for
    an enum or integer, while `"3.5"` is valid for a double in range. Source: E49.
V5. `resetToDefault()` sets every option back to its default; `copyValuesFrom(other)` copies every value;
    `newCopy()` gives a new options object with the same values (and the same 269 options plus mod options).
    `SandboxOptions.new()` makes an object that starts at the defaults (T4). Source: E49.

## Files and sources of values

F1. **Server file** `<cachedir>/Server/<servername>_SandboxVars.lua` (default server name `servertest`, source only; the
    oracle always names its server). It is a Lua chunk that sets the global `SandboxVars` to a table. Table keys are
    option short names, tables are the five named tables, plus an optional `VERSION`. Source: E40, first-start file.
F2. (quirk Q044) When the server starts it loads this file after the shipped Lua, **if it exists**. Loading runs the file as Lua,
    takes the global `SandboxVars` it assigned, reads and removes its `VERSION`, converts **every value to text**
    (booleans `true`/`false`, numbers in Java double text such as `3.0`, `0.0`), upgrades by version (F5) and sets each
    option by V1/V2. Consequences observed: a boolean option given the number `0` or `1` is **rejected** (text `0.0`
    and `1.0` are not boolean words); given `"0"`, `"1"`, `"TRUE"` or `true` it is accepted; an enum given `true` is
    rejected; a number for an integer option is cut (`5.9` gives 5); a string option given a number gets the text
    `123.0`. Names are case sensitive (`zombies` is unknown); unknown names and unknown names inside a named table are
    ignored without an error; a table value for a plain option (`FogCycle = {}`) is ignored. Source: E40a (325
    expectations, `check_e40.py`, 0 differences).
F3. The load **fails**, and the server stops at start with the message "Exiting due to errors loading <file>", when the
    file has a Lua syntax error (E40g), assigns no `SandboxVars` table (E40h), or the table has a key that is not a text
    (for example a positional entry `[1] = 5`, E40j). An empty table is valid and leaves every default (E40f).
    Source: three discarded-by-design oracle runs `20261103T202035Z-8d7304`, `20261103T202046Z-34215d`,
    `20261103T202120Z-5e0b05`.
F4. When the file does **not** exist the server writes one with the default values (F8) and carries on.
    After a successful load the file is **rewritten** in the canonical form of F8 (all 269 options and the mod
    options, in table order, unknown keys dropped, comments regenerated). Source: E40a and the first-start file.
F5. (quirk Q045) `VERSION` (any letter case is **not** accepted: exactly `VERSION`) is a whole number; a non-number value is logged
    ("VERSION=...") and treated as 0; absent also means 0. The current version is **6**. Upgrades run on the
    text of a value when the version is below the stated one and the name matches: below 3, `DayLength` 8 becomes 14 and
    9 becomes 26; below 4, `CarSpawnRate` above 1 moves up by one; below 5, `RecentlySurvivorVehicles` above 0 moves
    up by one (and the ten old loot options `FoodLoot` ... `OtherLoot`, which no longer exist, would move up by two
    but are then unknown names and ignored). A further rule for versions below 6 (`DayLength` above 3 moves up one) has
    **no effect**: its result is discarded. Oracle: VERSION 2 gave `DayLength` 8 -> 14, `CarSpawnRate` 3 -> 4,
    `RecentlySurvivorVehicles` 2 -> 3 (E40b); VERSION 1 gave `DayLength` 9 -> 26 (E40k); VERSION 4, 5 and a text
    version left `DayLength` 5 as written (E40c, E40e, E40i); no VERSION gave `CarSpawnRate` 3 -> 4 (E40d).
F6. **Old zombie file** `<cachedir>/Server/<servername>_zombies.ini`: if present at start, its `Name=value` lines (same
    line format as the server options file, [server-options](server-options.md) I2) set the `ZombieConfig` options of
    the same short name (`PopulationMultiplier=1.7` sets `ZombieConfig.PopulationMultiplier`), applied **after** the
    SandboxVars file (so it wins), then the file is **deleted** and the server file is rewritten. Unknown names and
    bad values are ignored as in V2. Source: E48a, E48b (1.7 beat the file's 0.5; file gone).
F7. **Save folder**: `<save>/map_sand.bin` is written when the world is saved. At world load, if it exists its values
    replace the server file's (the file is still loaded and rewritten at start, but the world uses the save's
    values): E44b, with the save from E44a (Zombies 2) and a server file saying 5, gave 2; E44c (no server file)
    gave 2. If it does not exist (a new world) the options start from the defaults and then take the values of the
    global `SandboxVars` table, which the server file filled (E44a: 2). Layout (big endian), confirmed on the saved
    file of E44a: the four bytes `SAND`; int 251 (the save format number); int 6 (the sandbox version); int count
    (269); then `count` pairs of text, each name then value as the option's text form; finally the text of the world
    preset name (`Apocalypse` in the oracle). A text is a 16-bit length then the bytes. The same layout is what a
    connecting client receives. Loading from this layout applies the same version upgrades (F5) with the stored
    version. Source: E44a/b/c; the upgrade-on-load is source only.
F8. (quirk Q046) **Canonical file written by the server**, as produced by the game (golden scratch of E40a, E44a):
    first line `SandboxVars = {`, then `    VERSION = 6,`; then each top-level option in table order, each preceded by
    comment lines `    -- <tooltip text>` (the tooltip of T5 with its text breaks as separate comment lines) and, for an
    enum, one comment line `    -- <i> = <value text>` per value; then the line `    <Name> = <value>,`; then each
    named table in order of first appearance (`Basement`, `Map`, `ZombieLore`, `ZombieConfig`, `MultiplierConfig`)
    as `    <Table> = {`, its options written the same way with eight spaces, and `    },`; last line `}`. Values:
    booleans `true`/`false`, integers and enums as whole numbers, doubles in Java text (`1.0`, `0.65`, `24.0`),
    strings in double quotes with `\` and `"` escaped. Mod options follow the stock ones, top-level mod options before
    the tables. The comment text is language dependent and is not read back, so it only matters for fidelity.
    A mod option whose name has two dots is written as `Mod.Deep.X = 1,`, which is not valid Lua: the next start
    fails by F3 (E43). Source: scratch files of the runs.
F9. **Preset files** shipped in `media/lua/shared/Sandbox/`: `Apocalypse`, `Outbreak`, `Extinction`, `Rising`
    (268 entries each, every option except `LootItemRemovalList`) and `SixMonthsLater` (118 entries, 116 of them
    options; `XpMultiplier` and `LootRespawn` are old names that no longer exist and are ignored). Each file returns a
    table (same shape as F1, nested tables for the five named tables). A preset is applied to a fresh options object
    (all defaults) by `loadGameFile(name)`: entries set options by V1/V2, **the `VERSION`/`Version` key is ignored**
    (no upgrades), and other options keep the defaults. A name with no file is a success that changes nothing.
    A value written as a call (`tonumber(ZombiePopulationMultiplier.VeryHigh)` in `SixMonthsLater`) reads a text
    constant defined in `media/lua/shared/defines.lua`, which the game runs first. Effective values (all 5 x 269) match
    the file entries overlaid on the defaults with 0 differences (`check_presets.py`, run `20261103T202759Z-634aee`).
    Count of options that differ from `Apocalypse`: Outbreak 69, Extinction 77, Rising 63, SixMonthsLater 37.
F10. **Saved preset** (user presets in `<cachedir>/Sandbox Presets/<name>.cfg`): a text file, first line
    `Version=6`, then for each option in table order the comment lines of the tooltip prefixed `# ` (and the enum value
    lines indented `    -- <i> = text`), the line `Name=value` (full name, `ZombieLore.Speed`), and a blank line
    between options; no trailing newline. `savePresetFile(name)` returns false for an invalid name; a valid name has no
    `/`, `\`, `:`, `;`, `"`, `.` and is not empty (spaces are fine; checked by `SandboxOptions.isValidPresetName`).
    `getSandboxPresets()` lists the names of the `.cfg` files. `loadPresetFile(name)` returns false when the file does
    not exist or cannot be read (a line with an empty name, such as `=3`, makes the whole read fail: E42 `ZzHand`), and
    otherwise sets options from `Name=value` lines by V1/V2. Line rules are those of the server option file
    ([server-options](server-options.md) I2 with the version word `Version`). For `Version=1` files: a name that is a
    short name inside `ZombieLore` is read as `ZombieLore.<name>`, and `WaterShutModifier`/`ElecShutModifier` are read
    as `WaterShut`/`ElecShut`; E42b (`Speed=1`, `Sight=2`, `SprinterPercentage=77`, `WaterShutModifier=5`,
    `ElecShutModifier=6`, `DayLength=8` -> 14, `CarSpawnRate=3` -> 4) all behaved so. Source: E42, E42b.

## Mod options

M1. (quirk Q047) A mod may add options with the file `media/sandbox-options.txt` in its version folder (`42/media/` for the
    pinned build) or, when that file is absent, in `common/media/`. Every active mod is checked in the mod order
    (the `common/media/` path loaded in run `20261103T203415Z-8a1a87`). The file uses the script block syntax
    ([item-scripts](item-scripts.md) "Grammar"): comments stripped, a top-level entry `VERSION = 1,` and blocks
    `option <FullName> { key = value, ... }`. The word `option` is compared ignoring letter case (`Option` works,
    E43x9). A missing `VERSION`, a `VERSION` other than 1 (E43x6, E43x7), or a block whose word is not `option`
    (E43x8) raises an error that is **logged and ends the reading of that file**: options of blocks before the bad
    block (none in these tests) stay, the rest of that file is lost, the game carries on with 269 options.
M2. Block keys (spelling as written, keys case sensitive): `type` (`boolean`, `double`, `enum`, `integer` or
    `string`, exact lower case; anything else is skipped with a warning), `default`, `min`, `max` (integer and double),
    `numValues` (enum), `page`, `translation`, `valueTranslation` (enum). Numbers are read as decimal text; text values
    are trimmed. A block that lacks a needed key (boolean/string: `default`; integer/double: `min`, `max`, `default`;
    enum: `numValues` > 0 and `default` > 0), whose number does not parse, or whose id is blank is **skipped with a
    warning** and the others still load (E43: BadEnum, BadBool, BadInt, BadType, IntDefaultText, `type = Boolean` all
    skipped). A boolean `default` is true only for the word `true` in any case (`yes` is false).
M3. **A default outside `[min, max]` (or an enum default above `numValues`, or a double default outside its range) is
    fatal**: the game stops at start with an exception (E43x1, x2, x3). `min` above `max` is also fatal (E43x4).
M4. The new options are appended to the table after the 269 stock options, in file order (E43: indexes 269 to 278).
    They are normal options in every other respect: value rules V1 to V5, the server file F2/F8 (their table written
    after the stock tables), `isCustom()` is true, `getPageName()` is the `page` text or nil, the name key is
    `Sandbox_<translation or short name>` and the enum value key is `Sandbox_<valueTranslation or translation or short
    name>_option<i>` (the Lua `getValueTranslation()` returns that middle part). Two blocks with the same id both
    create an option; name lookup then finds the later one (E43x5: an integer and a boolean option with one id, indexes 269 and 270). Custom options are
    removed again when the game resets between worlds.
M5. A page name that no stock page has makes the admin and new-game screens add a page of that name (shipped Lua).
    Source: shipped Lua read as data.

## Derived values (Lua-callable on the options object)

D1. `getDayLengthMinutes()`: option `DayLength` 1 to 4 give 15, 30, 60, 90 minutes; 5 and above give
    `(value - 3) * 60` (5 gives 120 ... 27 gives 1440). `getDayLengthMinutesDefault()` the same for the default.
D2. `getCompostHours()`: `CompostTime` 1 to 8 give 168, 336, 504, 672, 1008, 1344, 1680, 2016 hours.
D3. `getEnduranceRegenMultiplier()`: `EndRegen` 1 to 5 give 1.8, 1.3, 1.0, 0.7, 0.4.
    `getStatsDecreaseMultiplier()`: `StatsDecrease` 1 to 5 give 2.0, 1.6, 1.0, 0.8, 0.65.
D4. `getFirstYear()` is 1993; `StartYear` n means year `1993 + n - 1`. Start time of day by `StartTime` 1 to 9 is
    7, 9, 12, 14, 17, 21, 0, 2, 5 hours, start month and day are `StartMonth`, `StartDay` minus one (source only; set
    into the game clock by `applySettings()`).
D5. `randomWaterShut(m)`, `randomElectricityShut(m)`, `randomAlarmDecay(m)` give a whole number of days drawn
    uniformly from a range by the mode `m`. Water: 2: 0 to 29, 3: 0 to 59, 4: 0 to 179, 5: 0 to 359, 6: 0 to 1799,
    7: 60 to 179, 8: 180 to 359, 9: never (2147483647), else -1. Electricity: the same but the low end is 14 for modes
    2 to 6. Alarm decay: modes 2 to 6 as water, otherwise 0. Oracle: 400 draws per mode stayed inside these bounds
    and mode 9 always gave 2147483647 (golden `sandbox_dump`, D lines; the lower bounds of modes 5 and 6 were not
    reached in 400 draws, so exactness of the bottom of those two ranges rests on the source, **source only**).
    Uniformity: source only.
D6. `getCurrentRatIndex()`, `getCurrentLootedChance()`, `getCurrentDiminishedLootPercentage()`,
    `getCurrentLootMultiplier()`, `doesPowerGridExist()`: functions of world age and the options listed in their
    names; **source only**, not specified here (world-time dependent gameplay rules).
D7. `lootItemRemovalListContains(item)` and `worldItemRemovalListContains(item)`: the option text is split at commas
    with all white space removed, and the item is looked up in that set. Oracle: `"Base.A, Base.B ,Base.C"` finds
    A, B and C and not D (E49).

## Lua-visible API

Globals: `getSandboxOptions()` (the single options object), `SandboxVars` (table, filled by the server file or the
save at load: numbers for enum, integer and double options, booleans, strings; named tables nested; plus any extra keys
the loaded preset defined, for example `Version`), `SandboxOptions.new()`, `SandboxOptions.isValidPresetName(name)`,
`getSandboxPresets()`. Options object methods: `applySettings`, `copyValuesFrom`, `doesPowerGridExist`,
`getAllClothesUnlocked`, `getCompostHours`, `getCurrentDiminishedLootPercentage`, `getCurrentLootMultiplier`,
`getCurrentLootedChance`, `getCurrentRatIndex`, `getDayLengthMinutes`, `getDayLengthMinutesDefault`,
`getElecShutModifier`, `getEnduranceRegenMultiplier`, `getErosionSpeed`, `getFirstYear`, `getNumOptions`,
`getOptionByIndex(i)` (0 based), `getOptionByName(name)` (nil when unknown), `getRainModifier`,
`getStatsDecreaseMultiplier`, `getTemperatureModifier`, `getTimeSinceApo`, `getWaterShutModifier`,
`handleOldServerZombiesFile`, `handleOldZombiesFile1`, `handleOldZombiesFile2`, `initSandboxVars`, `load`,
`loadCurrentGameBinFile`, `loadGameFile(name)`, `loadPresetFile(name)`, `loadServerLuaFile(server)`,
`loadServerTextFile(server)`, `loadServerZombiesFile(server)`, `lootItemRemovalListContains`, `newCopy`,
`newCustomOption`, `randomAlarmDecay`, `randomElectricityShut`, `randomWaterShut`, `resetToDefault`, `save`,
`saveGameFile`, `savePresetFile(name)`, `saveServerLuaFile(server)`, `sendToServer`, `set(name, value)`,
`setDefaultsToCurrentValues`, `toLua`, `updateFromLua`, `worldItemRemovalListContains`. Option object methods
(by type): `getName`, `getType` (`boolean`, `integer`, `double`, `enum`, `string`), `getTableName`, `getShortName`,
`getValue`, `getDefaultValue`, `getMin`, `getMax` (not on boolean/string), `getNumValues` (enum),
`getValueTranslation`, `getValueTranslationByIndex(i)`, `getValueTranslationByIndexOrNull(i)` (enum),
`getTranslatedName`, `getTooltip`, `getPageName`, `isCustom`, `getValueAsString`, `getValueAsLuaString`,
`getValueAsObject`, `parse(text)`, `setValue`, `setValueFromObject`, `isValidString(text)`, `resetToDefault`,
`setDefaultToCurrentValue`, `makeCopy`, `toTable(table)`, `fromTable(table)`, and `getSplitCSVList` (string).
`toLua()` writes every option into `SandboxVars`; `updateFromLua()` reads every option from `SandboxVars` by the
table-text rules F2 (it also sets the game clock and the real-zombie cap, source only); `initSandboxVars()` reads then
writes every option (this is how mod options get into a preset-based table; the shipped `SandboxVars.lua` calls it).
Method behaviour not listed in the rules above is source only.

## Randomness

None in the table or in loading. D5 draws uniformly (source only).

## Harness

`data_sandbox` (to be written): load the 269-row table; run the E40 inputs through the engine's reader and compare the
option values with the expectations of `tests/oracle/options/check_e40.py`; load the five presets and compare all
5 x 269 values with golden run `20261103T202759Z-634aee` (`check_presets.py`); read the E43 mod option file and compare
the 10 appended options (golden `20261103T203350Z-5eacf2`); write the canonical server file and compare with the
golden scratch file ignoring comment lines. Engine-side comparison of `getTooltip` and translation texts is deferred
until the translation tables are loaded.
