# Translations: languages, text tables, lookup functions, mod translation files

Ledger id: data.translations.001        Tier: exact (file reading, merge order, lookup results, formatting of the data's own
forms); the rules marked **source only** are not visible from the dedicated server
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the translation reader, the language list, the
translator credits reader and the callers that set the language, then measured everything that Lua can see with oracle
probes on the dedicated server (language switched at run time with `getCore():setOptionLanguageName(code)` followed by
`Translator.loadFiles()`; mod files made visible by calling `Translator.loadFiles()` again after the mods are active).
Evidence is in `tests/oracle/translations/` (README lists the commands): a reference reader `translator_ref.py` written from
this spec and `check_lang.py`, which compares a probe run with it. Result: **98,965 lookups in 7 languages, 0 differences**.
The experiments cited below:

| Id | What | Probe | Run |
|---|---|---|---|
| T1 | language state, basic lookups | `probes/t1_basic.lua` | `20261103T201321Z-480688` |
| T2 | language switch, every table route (FR 6,329 lookups; RO, UA, STREW, TH, CA, EN 92,636) | `gen_lang_probe.py` | `20261103T201701Z-981264`, `20261103T201819Z-5d7640` |
| T3 | mods `TrA`, `TrB`: override order, tables, empty values, before and after a reload | `probes/t3_mods.lua` | `20261103T202011Z-770c7c` |
| T3b | `getText` arguments and text forms (mods `TrB`, `TrA` in that order) | `probes/t3b_format.lua` | `20261103T202128Z-fb5575` |
| T4 | map and mod title/description (mod `TrC`) | `probes/t4_maps.lua` | EN `20261103T202442Z-c8540d`, FR `20261103T202504Z-07c6b0` |
| T5 | 22 malformed or unusual file forms (mods `TrF*`) | `probes/t5_badfile.lua`, `forms.py` | `forms_runs.txt` |
| T6 | credits translators, moveable keys, language objects, perk names | `probes/t6_misc.lua` | `20261103T203610Z-5c329c` |
| T7 | stock files no lookup reaches | `probes/t7_unread.lua` | `20261103T204454Z-0a28fd` |

Already covered elsewhere and linked, not repeated: item display names ([item-derived-properties](item-derived-properties.md)
N1 to N5), recipe names ([craft-recipes](craft-recipes.md) R9), perks ([perks.tsv](perks.tsv)), fluids
([fluids](fluids.md)), radio lines ([radio-data](radio-data.md)). Mod layout (`common` and the version folder `42`):
[item-scripts](item-scripts.md) "Files and order" rule 5. Provenance entry: `spec/PROVENANCE.md` (`spec/data/translations.md`).

## What the player and Lua see

The game keeps one set of text tables for the selected language. Lua gets text with `getText(key, ...)` and a few
named lookups. The selected language's text is layered over English, so a key that a language lacks, or leaves empty,
shows the English text. Mods can add and override text. The data files are JSON objects from key to text.

## Files in the install (class A, read as data)

F1. `media/lua/shared/Translate/` holds **29 language folders**: AR, CA, CH, CN, CS, DA, DE, EN, ES, ES_CL, ES_MX, FI, FR,
    HU, ID, IT, JP, KO, NL, NO, PL, PT, PTBR, RO, RU, STREW, TH, TR, UA. Each has `language.json`. (Checker
    `survey.py`.)
F2. Every folder holds the same 44 entries: `language.json`, `Credits_Translator.json`,
    `glossary.tbx`, `MultiStageBuild.json`, 29 text-table files (every table of F3 except `Items`) and 11 map files
    named `<map folder>.json` (rule P1). PTBR has one more entry (`News.json`) and TH two more (`credits.txt`,
    `language.txt`). **No lookup reads `glossary.tbx`, `News.json`, `credits.txt`, `language.txt` or `MultiStageBuild.json`**
    (T7: a key of `MultiStageBuild.json` is not found by `getText`; class E has no reader for the others; no shipped Lua
    mentions them). Source: `survey.py` (file names per language), T7.
F3. The 30 text tables the game reads, in the order it reads them (rule R6), with the leading text that routes a `getText`
    key to the table (rule K1), and the stock English key count:

    | Table file | `getText` key starts with | EN keys |
    |---|---|---|
    | `Tooltip.json` | `Tooltip_` | 603 |
    | `IG_UI.json` | `IGUI_` | 6,956 |
    | `Recipes.json` | (named lookup only, rule K3) | 1,923 |
    | `RecipeGroups.json` | (named lookup only) | 1 |
    | `Farming.json` | `Farming_` | 161 |
    | `ContextMenu.json` | `ContextMenu_` | 888 |
    | `SurvivalGuide.json` | `SurvivalGuide_` | 229 |
    | `UI.json` | `UI_` | 2,243 |
    | `Items` (`Items.json`, **no stock file**) | (named lookup only) | 0 |
    | `ItemName.json` | (named lookup only) | 4,889 |
    | `Moodles.json` | `Moodles_` | 190 |
    | `Sandbox.json` | `Sandbox_` | 1,085 |
    | `Challenge.json` | `Challenge_` | 59 |
    | `Stash.json` | `Stash_` | 324 |
    | `Moveables.json` | (named lookup only) | 1,181 |
    | `MakeUp.json` | `MakeUp` (no underscore) | 31 |
    | `GameSound.json` | `GameSound_` | 361 |
    | `DynamicRadio.json` | `AEBS_` | 78 |
    | `EvolvedRecipeName.json` | (named lookup only) | 11 |
    | `Recorded_Media.json` | `RM_` | 5,846 |
    | `SurvivorNames.json` | `SurvivorName_` and `SurvivorSurname_` | 6,008 |
    | `Attributes.json` | `Attributes_` (also a named lookup) | 12 |
    | `Fluids.json` | `Fluid_` (also a named lookup) | 197 |
    | `Print_Media.json` | `Print_Media_` | 341 |
    | `Print_Text.json` | `Print_Text_` | 310 |
    | `Entity.json` | `EC_` (also a named lookup) | 37 |
    | `RadioData.json` | `RD_` | 13,166 |
    | `BodyParts.json` | `BODYPART_` | 11 |
    | `MapLabel.json` | `MapLabel_` (also a named lookup) | 14 |
    | `Credits.json` | `credits_` | 100 |

    Source: the 29 x 30 stock files (`keys_en.py`, `survey.py`); routing and read order: T2 (every table row of the checker
    passes), class E for the read order after `UI`.
F4. A stock language file may hold keys the English file lacks (49 for STREW up to 2,417 for PTBR; obsolete or extra keys,
    still found by `getText`), may lack keys English has (6 to 2,104 per language, UA the most), and may hold **empty
    values** (7 in EN and STREW, 16 in FR, 6,731 in UA, 30,685 in RO). Source: `survey3.py`. All of these are read under
    the merge rule R2.
F5. Value forms in the data: `%1` to `%9` argument markers (rule X1), `%%` for a literal percent sign (written `%%` in
    the data), `<br>` and `<BR>` for line breaks (rule X3), the literal two characters backslash and `n` (kept as
    written; the user interface turns them into breaks), and rich-text tags such as `<LINE>`, `<CENTRE>` and
    `<SIZE:medium>` that the text widgets interpret (not the translator). Source: `survey2.py` (counts by file).

## Languages (data.translations.001)

L1. The language list is the folders of `Translate` that contain a `language.json`, plus the same folders found in each
    active mod's `common` and version folder (rule M1). `EN` is always in the list and is the default language. It is
    first; the others follow in **directory order, which is not alphabetical and not stable between machines** (the
    oracle listed CS, JP, AR, FR, NL, CN, STREW, ES, PL, HU, NO, CA, RO, IT, ES_MX, TR, DA, CH, DE, UA, TH, FI, PT, KO,
    ID, ES_CL, RU, PTBR after EN). The listing is the file system's own unsorted directory listing and nothing in the data depends on
    the order, but two screens show it: the option screen's language list and the credits' translator entries, which are listed in the
    same order (credits CR5a: 28 of 28 positions in two stock runs); a client that wants the stock's order on the same install reads the
    folder unsorted and does not sort. Source: T1 (`avail` line, 29 entries), credits CR5a.
L2. `language.json` is a JSON object with: `language_name` (required text; a missing, empty or blank value makes the
    folder be skipped with a logged error), `version` (integer or text of an integer; default 1; only 1 is accepted,
    anything else skips the folder), `base` (optional code of another language; **no stock file has it**), `azerty`
    (boolean or the text `true`/`false`; default false; stock FR has the text `"true"`, all other stock files
    omit it). Stock `version` values are the text `"1"`. Source: all 29 stock files; the skip rules and `base` are source
    only.
L3. A folder whose name equals (ignoring case) a language already in the list replaces that entry in its position; if the
    replaced one is EN, the new one becomes the default. Source only (it needs a mod-provided language and the dedicated
    server reads the language list before mods, rule M3).
L4. The language object Lua gets has `name()` (the folder name, e.g. `FR`), `text()` (its `language_name`), `base()` (nil
    for all stock languages), `isAzerty()` and converts to its name as text. Measured for EN, FR, STREW: `EN|English|nil|
    false`, `FR|Français|nil|true`, `STREW|Strewberrie|nil|false`. Source: T1, T6.
L5. **Selecting the language.** The option `language` (text, up to 64 characters, in `options.ini`) names a language
    folder, compared **ignoring case** (`fr` selects FR, T3b). If it is empty, unknown or not exactly a name (` FR` with a
    leading space is unknown), the language is the system user language upper-cased if that is a language in the list
    (the oracle machine's is English, so every unknown name gave EN: `xx`, a blank, ` FR`, T3b), else EN. A first run with
    no options file writes the system language into the option. Source: T1 (`opt lang` EN), T3b; the system-language and
    first-run parts are source only.
L6. `Translator.loadFiles()` re-reads every table for the language the option names (it forgets the previously selected
    language first). `getCore():setOptionLanguageName(code)` followed by `Translator.loadFiles()` switches the language
    (T2: 7 languages, 98,965 lookups). `Translator.setLanguage(language)` alone changes what `Translator.getLanguage()`
    returns but **does not reload the tables** (T3b: after `setLanguage` to the default, `getText` still gave German
    text); `setLanguage(nil)` selects the default language. The next `loadFiles` returns to the option's language. The
    game calls `loadFiles` at start-up, after the active mods are known on a client (source only), when the options screen
    applies a language (the shipped Lua restarts its Lua state), and when leaving a game. At the end of every
    `loadFiles` the perk display names are reset from the keys `IGUI_perks_<perk id>` (T6: `PerkFactory.getPerkName(Perks.Axe)`
    is `Axe` in English and `Hache` in French).
L7. `Translator.getDefaultLanguage()` is EN. `Translator.getAzertyMap()` is the list holding `FR` (a fixed list, not derived
    from `azerty`). Source: T3b.

## Reading the tables (rules R1 to R6)

R1. A table is filled from the languages of the **language stack**: English first, then the selected language (when it
    is not English). For each language, in order, the game's own file `<LANG>/<table>.json` is read first and then the
    mods' files (rule M2). A table file that does not exist for a language is skipped. If a language has a `base`, the
    stack is English, the base chain from the farthest base to the nearest, then the selected language (loops are
    cut); source only (no stock base).
R2. **Merge.** Reading a file into a table stores each key's text, except that an **empty text does not replace a key that
    already has text**. An empty text for a key not yet in the table is stored (the lookup then returns the empty
    text, not "missing"). So a language shows its own text when non-empty, else English (T2, 98,965 lookups: RO has
    30,685 empty values and UA lacks 2,104 keys, both fall back to English with 0 differences; T3 `UI_ZzEmptyNew`
    returns the empty text; `UI_mainscreen_return` empty in a mod keeps `RESUME`).
R3. A file is a UTF-8 JSON object read in a lenient mode: **accepted** are text after the closing brace (ignored), a
    trailing comma, single-quoted keys and values, unquoted keys, `;` as the separator between pairs, and the standard
    string escapes (`é`, `\/`, `\"`, `\\`, `\t`, `\n`). **Rejected** (load error, rule R5) are: a byte order mark,
    an empty or blank file, a top-level array, a truncated file, a raw line break inside a string, `=` instead of `:`,
    a repeated key in one file, comments (`/* */`, `//`), and any value that is not text (number, `true`/`false`, `null`,
    array, object, integer beyond 64 bits). A number written as text (`"5"`) is text. Source: T5 (22 forms: `num null
    bool arr obj comma squote unquoted comment dup empty blank bom toparr trunc esc rawnl semi eq trailtext keysonly bigint`;
    runs in `forms_runs.txt`, summary `summarize_forms.py`).
R4. (quirk Q050) **Stored form.** While a value is stored, every `%` followed by one digit 1 to 9 becomes `%` digit `$s` (so `%1` is
    stored as `%1$s`, and `%10` as `%1$s0`: only the first digit is read), and `%%` is kept as `%%`. Nothing else is
    changed: `%0`, `%s`, `%d`, `{}` and a lone `%` stay as written. Source: T3b (`Ten`, `Zero`, `S`, `D`, `Brace`), T3
    (`Base.ZzPct` is `100%% %1$s pure`).
R5. (quirk Q051) **A load error** (the R3 forms; source only: text that is not valid UTF-8, a file that cannot be read) stops `loadFiles`
    at that file with an error that names the file. Effects measured: tables read before the failing table are complete;
    the failing table holds the English game text and, for the mod file that failed, only the entries stored before the
    failing one (their order is not specified); **every table after it stays empty** (Moodles, Sandbox and all later
    tables, T5), except `Entity` (and the English-only media copy), which are not emptied when a reload starts and keep
    their previous contents (T5: `EC_Energy` survived). Lua that calls `Translator.loadFiles()` in `pcall` sees success:
    the error is logged and the call returns nothing. On the client at start-up this is fatal (source only). The
    dedicated server never reads mod files at start (rule M3), so a malformed mod file cannot stop it.
R6. **Read order of the tables:** as in the table of F3 (top to bottom), one table at a time with the full language stack
    for each; then the English-only copy of `Recorded_Media` (rule K5). Measured: after a failure in `UI`, `Tooltip`,
    `IG_UI`, `Recipes`, `Farming`, `ContextMenu` and `SurvivalGuide` were loaded and `Moodles` was empty (T5). The order
    after `UI` is source only.

## Looking text up

K1. `getText(key, ...)` chooses the table by the **leading text** of the key, by the starts of F3's middle column (the starts are disjoint; `MakeUp` has no underscore, so every key beginning with
    those letters goes to that table). A
    key with none of those starts, or a key of a table that has no start (`ItemName`, `Recipes` and so on), is **never found
    by `getText`** even when it is in a file: `Print_Media.json` keys `maptext`, `wrinkles`; `UI.json` keys `Author`, `map`,
    `vehicle`, `features`, `modpack`, `Status` and others, `ContextMenu.json` key `Puddle`, all gave nil in every language
    (T2). Keys are case-sensitive (`ui_zzboth` is nil, T3b). The empty key and the start alone (`UI_`) are not found.
K2. **Missing key.** `getText` returns the key text itself (after the formatting of rule X3, so a key can come back
    changed: `UI_Zz%sMiss` with the argument `a` gave `UI_ZzaMiss`); `getTextOrNull` returns nil. In a debug build a log
    line is written once per missing key (source only; the dedicated server logged none). A key that is present with an
    empty text returns the empty text from both functions. Source: T1, T3, T3b.
K3. (quirk Q052) **Named lookups** (each works on one table and does **not** convert `<br>` or format (measured for item names, source for the rest); they return the stored text,
    which still has the `%1$s` form of rule R4). The measured behaviours, T3 and T3b with mod tables:
    * `getItemNameFromFullType(fullType)`: the key is the full type (`Base.Axe`), case-sensitive (`base.axe` is returned as
      typed). Without a `.` in the argument it raises an error (nil). A missing key gives the display name from the item
      script of that type, and the full type when there is no such item. An empty stored text is returned as the empty text.
      See [item-derived-properties](item-derived-properties.md) N1 to N3 for the display name of an item.
    * `getRecipeDisplayName(name)` and `Translator.getRecipeName(name)`: the stored text for exactly `name` (a name with spaces
      is a key with spaces; `Zz_Spaced` does not find `Zz Spaced`); a missing or empty text gives `name`.
    * `Translator.getRecipeGroupName(name)`: the same, from `RecipeGroups` (stock key `RecipeGroup_OpenBox`).
    * `Translator.getItemEvolvedRecipeName(fullType)`: from `EvolvedRecipeName`; missing gives the item's display name, or
      the full type; needs a `.`. An item script key `EvolvedRecipeName` supplies the English text when the table has none
      (see [evolved-recipes](evolved-recipes.md)).
    * `getItemText(name)` / `Translator.getDisplayItemName(name)`: from the `Items` table (no stock file): the name with every space
      and `-` turned into `_` is the key; missing gives `name` unchanged.
    * `Translator.getMoveableDisplayName(name)` / `getMoveableDisplayNameOrNull(name)`: the key is `name` with each space
      and `-` turned into `_` (a `.` is kept, so `Zz Dot.Name` finds `Zz_Dot.Name`; two spaces give two underscores).
      Only the `OrNull` form also removes each `'` (`Zz Quote's Name` finds `Zz_Quotes_Name` in the `OrNull` form; the
      other form keeps the `'`) (quirk Q052, measured; this corrects the first version of this rule). Missing: the name as
      given, or nil for the `OrNull` form.
    * `Translator.getFluidText(key)`, `getEntityText(key)`, `getMapLabelText(key)`: the stored text or the key. 
      `Translator.getAttributeText(key)`: the stored text or the key; `getAttributeTextOrNull`: nil when missing.
    * `getTextMediaEN(key)`: for keys starting `RM_` the **English** media text (a table of its own, English only, mods
      applied) with `<br>` turned into line breaks; any other key, or a missing one, returns the key.
    * `Translator.getUI()` returns the `UI` table itself (2,269 entries in T3b with two mods), which includes the keys that
      `getText` cannot reach.
K4. `getText(nil)` and a non-text key (`getText(5)`) fail: the call returns nothing and an error is logged. `getText("")` returns
    the empty text.
K5. The English-only media table is filled from the English file of `Recorded_Media` (plus the mods' English files),
    with the same merge rule, and is not reloaded in other languages.

## Formatting (rules X1 to X5)

The text a table returns goes through formatting only in `getText` and `getTextOrNull`.

X1. **Line breaks.** The two exact spellings `<br>` and `<BR>` are replaced by a line feed before formatting (other
    cases such as `<Br>` are kept). The literal backslash-`n` text is kept (T3b `Dollar`: `\\ x \\n y` stays). Source:
    T2 (every stock `<br>` value), T3b (`Br`).
X2. **Arguments.** Each extra argument is converted to text first: nil becomes the empty text; a number whose value is a
    whole number within the 64-bit range (including -0) becomes its integer digits (`5`, `10000000000`, `0` for -0);
    any other number becomes its shortest decimal text in the Java style (`2.5`, `0.1`, `100000.5`, `1.0E19`, `1.0E-5`,
    `Infinity`, `NaN`; numbers of 10^7 or more or below 10^-3 in magnitude use the `E` form, e.g. `1.23456785E7`);
    booleans become `true`/`false`; text stays; any other object becomes its usual text (`table 0x...` for a Lua table).
    (Exactly 2^63 prints as 9223372036854775807, source only.) So **every number reaches the formatter as text**. Source: T3b (`Arg` lines: `5, 2.5`, `1e10, 1e19`, `-0, 0.1`, `123456789012,
    9007199254740993` (the nearest double, `9007199254740992`), `1/0, 0/0`, `1e15, 1e16`, `100000.5, 1.0E-5`).
X3. **Formatting.** The text is then used as a format string for the arguments: `%%` gives `%`; `%n$s` (n from 1) inserts
    argument n converted to text, in any order and any number of times (`%2 then %1` with `a`, `b` gives `b then a`; `%1 %1 %2`
    gives `a a b`); `%s` inserts the next argument. Extra arguments are ignored. This is the standard Java format-string
    language; the data only needs `%%`, `%n$s` and `%s`, but modders can write any specifier, and the results below are
    what the game does with them. Source: T3b.
X4. **Failures are not errors.** (a) A needed argument is missing (`a=%1$s b=%2$s` with no arguments, `%s and %s` with one):
    the text is returned **without any formatting at all**, with its `%n$s` markers and with `%%` still doubled
    (`50%% of %1$s` stays that way; a text with only `%%` and no marker formats normally: `100%% sure` gives `100% sure`);
    a warning is logged. (b) Any other format failure (`%d` or `%.2f` with a text argument, which is every number; a `%` followed
    by a letter that is no conversion; a lone `%` before a space such as `100% sure`; a trailing `%`; `x%0y`): a warning is logged
    and the text is tried again after two edits: every `%` not followed by `d`, `s` or `.` (or at the end) is doubled, then every `%%`
    followed by digits becomes `%` digits `$s`. If that format works its result is returned (`100% sure` gives `100% sure`;
    `50% off %1` with the argument 7 gives `50% off 7$s`); if it fails again the text is returned as it was. Measured: `%d`
    with 5 gives the text `n=%d`; `%.2f` with 2.5 gives `%.2f`; `x%0y` stays; `ends with %` stays; `x%10y` with `a` gives `xa0y`.
    Source: T3b (all lines of `getText` with `Arg`, `Pct`, `Lone`, `Ten`, `Zero`, `S`, `D`, `Prec`, `Trail`).
X5. (quirk Q049) **Quirk.** If formatting fails while the *key itself* contains a `%` (a missing key such as `UI_Zz%1Miss`, or one ending in
    `%`), the call raises an error instead of returning text: Lua gets nothing (T3b: `missing key %1`, `missing key 50%`).
    A missing key with a harmless specifier works (`UI_Zz%sMiss` with `a` gives `UI_ZzaMiss`).

## Mod translation files (rules M1 to M5)

M1. A mod's translation files are `media/lua/shared/Translate/<LANG>/<table>.json` under its `common` folder and under its
    version folder (`42`). Only the 30 table names of F3 are read; a file with another name is ignored (a mod `Zz.json`
    with a `UI_` key, or a key in the wrong table such as `ContextMenu_ZzWrongFile` inside `Tooltip.json`, is never
    found: T3). Source: T3.
M2. **Override order.** For each table and each language of the stack (R1): the game's file, then each active mod in the
    mod order (the server's `Mods=` order; later mods win), and inside a mod the `common` file, then the version
    folder's file (the version folder wins). Measured: with mods `TrB, TrA` the mod listed last won a shared key; `common`
    lost to the version folder (`UI_ZzOrder` is `v`); a mod's **English** file overrides the English game text but **loses to
    the selected language's own non-empty game text**: with FR selected `UI_mainscreen_exit` is the French `QUITTER` although
    the mod's English file set `COMMON-QUIT`, and `UI_mainscreen_option` is the French `OPTIONS` although the mod's English
    file set `MODEN-OPTIONS` (T3, FR section; English selected gave the mod text for both). A mod's file for the selected language overrides the game's
    (`UI_ZzBoth` is `FR-mod both` with FR selected). A mod can add keys to tables the stock files fill, and `Items.json`
    (no stock file).
M3. **On the dedicated server mod translation files are not read at start-up**: the tables are filled before the mods are
    active (T3, "before reload": every mod key nil, the stock text everywhere; item names unchanged, as
    [item-derived-properties](item-derived-properties.md) N2 found). They do apply as soon as `Translator.loadFiles()` is
    called again with the mods active (T3 after reload: every mod key found). A client reloads the tables after its mods are
    chosen (source only), so mod text works there; a mod cannot add a language on the dedicated server for the same reason.
    Mod-provided language folders are source only.
M4. A malformed mod file is a load error (R5), including a mod file in a table that is read before the stock file of a later
    language.
M5. The mod's own name and description come from `Translate/<LANG>/Mod.json` (keys `name`, `description`), read with the same
    stack and the common-then-version order; each missing key keeps the text from `mod.info`. Measured under English: the
    version folder's text won over `common`'s (`getModInfoByID(id):getName()`). The French part of this rule is source only
    (the mod description object is cached from the first read, so a later language switch is not visible).

## Map and credits texts

P1. Each map folder `media/maps/<folder>/` has a translation file named `<folder>.json` (stock: 11 files in every language,
    for example `Muldraugh, KY.json`) with the keys `title` and `description`. When the map's information is read, the
    stack (R1) and the mods' files (M2) are merged into one small table, and its `title` and `description` replace the
    values from the folder's `map.info` (the stock `map.info` title `Muldraugh P.O.T` is shown as `Muldraugh, KY`). A missing key keeps the
    `map.info` value. The result is read by Lua with `getMapInfo(folder)` (fields `title`, `description`; nil for an unknown
    folder). The description is rich text (`<CENTRE>`, `<SIZE:medium>`, `<LINE>`). The result is cached per map folder, so the
    language in force at the first read wins (source only; the runs read each map once, after switching). Source: T4 (EN run `20261103T202442Z-c8540d`, FR run `20261103T202504Z-07c6b0`: invented
    map `ZzMap` with only `title` in English gave `Zz EN Translated Title` and the `map.info` description; with FR it gave both
    French values; `ZzMap2` without files kept `map.info`).
C1. `Credits_Translator.json` (every language; EN has the text `" "`) has one key `Translator` whose text lists the
    translators, one per line (split at line feeds). `CreditsRole.getTranslatorCreditsList(language)` returns that list
    (empty when the text is empty or the file is missing; EN gives one element, a space). `CreditsRole.getTranslatorCredits()` returns a
    Lua table from each non-default language's `text()` to its list for languages whose list is not empty (28 entries).
    It reads the install files only (not mods). Measured: FR 1 name, DE 4, RU 7, STREW 2, TH 3, CN 4. Source: T6.
C2. `Credits.json` keys `credits_...` are ordinary `getText` keys of the `Credits` table (rule K1).

## Ranges and edge cases

* Language options naming a language with no folder fall back (L5). A selected language with an incomplete file set works
  (R1, R2).
* A language folder without `language.json` is not a language (L1) even if it has tables; its tables are never read.
* A value can be very long (stock values up to several thousand characters, `Print_Media`); there is no length limit.
* Non-BMP and accented text pass unchanged (T3b `café 中`).
* Debug builds: a switch adds a `*` or `!` prefix to found or missing texts, and a file `translationProblems.txt` lists missing
  texts; a development flag validates the stock files at start-up (placeholders, look-alike characters). None of
  that exists in the release game; **not specified**.
* `Translator.getText` with a text key that contains a trailing `%` and no arguments: see X5 only when the call fails.

## Randomness

None.

## Lua-visible API

`getText(key, ...)`, `getTextOrNull(key, ...)`, `getItemText(name)`, `getTextMediaEN(key)`, `getItemNameFromFullType(fullType)`,
`getRecipeDisplayName(name)`, `getCore():getOptionLanguageName()`, `getCore():setOptionLanguageName(code)`,
`getMapInfo(folder)`, `getModInfoByID(id):getName()/getDescription()`; the class `Translator`: `getLanguage()`, `setLanguage(language)`,
`getDefaultLanguage()`, `getAvailableLanguage()`, `getAzertyMap()`, `loadFiles()`, `getText`, `getTextOrNull`, `getUI()`,
`getRecipeName`, `getRecipeGroupName`, `getItemNameFromFullType`, `getItemEvolvedRecipeName`, `getDisplayItemName`,
`getMoveableDisplayName`, `getMoveableDisplayNameOrNull`, `getFluidText`, `getEntityText`, `getMapLabelText`,
`getAttributeText`, `getAttributeTextOrNull`, `getTextMediaEN`; the class `Language`: `name()`, `text()`, `base()`,
`isAzerty()`; `CreditsRole.getTranslatorCreditsList(language)`, `CreditsRole.getTranslatorCredits()`; `PerkFactory.getPerkName(perk)`.

## Harness

`data_translations` (none yet). Oracle side: `tests/oracle/translations/gen_lang_probe.py` writes the probe for any language
list (`--all` for every key); `check_lang.py` and `translator_ref.py` are the reference. A harness would run the engine's
loader for the same languages and key lists and compare the lookups line by line (text, item, recipe, group, moveable,
evolved routes), then the mod cases of T3 and T3b, the format cases of T3b and the 22 malformed forms of T5 (expect the same
accept/reject split and the same set of tables left empty). The dedicated server's golden runs are
`20261103T201321Z-480688` (T1), `20261103T201701Z-981264` and `20261103T201819Z-5d7640` (T2), `20261103T202011Z-770c7c` (T3),
`20261103T202128Z-fb5575` (T3b), `20261103T202442Z-c8540d` and `20261103T202504Z-07c6b0` (T4), the 22 runs of
`tests/oracle/translations/forms_runs.txt` (T5), `20261103T203610Z-5c329c` (T6), and `20261103T204454Z-0a28fd` (T7).
