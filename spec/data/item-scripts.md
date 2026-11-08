# Item scripts: file format, item blocks, merging, exposed properties

Ledger ids: data.scripts.grammar.001, data.scripts.order.001, data.items.parse.001, data.items.properties.001,
data.items.override.001, data.items.api.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

First written on Track C from oracle runs, the shipped script files read as data, and public documentation. A
second pass (2026-11-03, answers to the implementer's questions) read the decompiled source to find rules and then
reproduced each with the oracle (experiments E12 to E15); rules from that pass name their experiment, and rules
that rest on the source alone say "source only" (provenance entry in `spec/PROVENANCE.md`). Derived values,
registry ids, script versions, display names and components are in
[item-derived-properties](item-derived-properties.md). Examples below are invented; none is game text.

## Behaviour

The game's data is described by plain text script files under `media/scripts/`. Each file holds one or more
`module` blocks; a module holds named blocks of different kinds (`item`, `craftRecipe`, `model`, `sound`, `vehicle`,
`entity`, `fluid`, ...). This spec covers the file format that all kinds share, and in full the `item` kind.

Items are read once at start-up from the base game's files and then from each enabled mod's files. An item is
identified by its module and name (`Base.Axe`). Defining the same full type again, in the same file, another file
or another mod, does not replace the first definition: the definitions are applied one after the other onto one
item. Each item then exposes its settings to Lua as read-only values (`getActualWeight`, `getTags`, ...).

## Inputs

- The base game's script files (`media/scripts/**.txt`, 1004 files in this build) and each enabled mod's script
  files (`media/scripts/**.txt` inside the mod's version folder), plus the order in which mods are enabled.
- Nothing else: translations and icons are looked up later and do not change what a script means.

## Outputs

- The set of items, each with a full type and the values listed under "Exposed properties".
- Items that fail to load are absent. A logged error names the item.

Stock build counts (golden `items_dump`): 5105 item blocks in 5092 distinct full types (13 types are defined twice,
all in one file), all in module `Base`, 364 distinct keys (case-folded), 15 item types.

## Grammar (data.scripts.grammar.001)

Informal; "text" means any characters including newlines, "space" means space or tab. Sources: oracle
experiments E1, E4, E9, E10, E11 (`tests/oracle/item_scripts/`), the shipped files read as data, and the public pages
listed in the provenance entry.

```
file      := ( text-outside-blocks | module )*
module    := "module" SPACE name  "{"  module-body  "}"
block     := header "{" body "}"            (any block, at any depth; header text = everything since the last
                                             brace, comma or start of body)
item      := "item" SPACE name "{" ( entry "," )* entry? ( component | unknown-block )* "}"
entry     := key "=" value
component := "component" SPACE name "{" ( entry "," )* "}"        (nested blocks allowed, see Components)
```

Rules:

1. (quirk Q030) A script file is text. Line ends may be LF or CRLF (a CR is ignored); a UTF-8 byte order mark is not skipped: it
   becomes part of the first header, so a file starting with one has its first block unrecognised (rule 6).
   Shipped files are ASCII, without one. A last line without a line end is fine. Source: E9, shipped files.
   The file is read line by line and the lines are joined with one LF each (also after the last line), so a CR
   alone also ends a line (source only; CRLF measured in E9). This joined text is what definition bodies hold
   ([item-derived-properties](item-derived-properties.md) R4).
2. Comments are `/* ... */` and may appear anywhere, including inside a value, between a key and `=`, and inside
   nested blocks. A comment is removed before anything else is read. Comments do not nest in the usual sense:
   removal pairs each `*/` with the nearest preceding `/*`; an opener that is never closed stays in the text as
   ordinary characters and is then read as part of the surrounding header or entry. A closer with no opener is
   ordinary text. Source: E1 (A03), E4 (f10, f11).
3. (quirk Q029) `//` is NOT a comment. The text from `//` up to the next comma becomes part of the next entry (usually making an
   unknown key, which is ignored, so the real entry after it is lost). A line comment must therefore be written
   as a block comment. Source: E1 (A02).
4. Whitespace (space, tab, newline) is insignificant around keys, values, headers and braces, except that interior
   whitespace of a value is kept exactly, including newlines and the indentation after them. Source: E1 (A12, A17).
5. Text outside any block is ignored. Text before a block's opening brace is its header. The header of an `item` is
   the word `item` followed by the name; the word is case-sensitive lowercase (`Item`, `ITEM`, `MODULE` are not
   recognised and the whole block is skipped). The name is the header with every occurrence of the lowercase text
   `item` removed, then trimmed of surrounding whitespace (`item Zitemz` is the item `Zz`; `SomeItem` keeps its
   capital `I`; E12). It may itself contain spaces or dots or quote characters (taken literally). A newline between
   the word and the name makes the block unrecognised. Source: E4 (f02, f03), E12 (Zitemz).
6. A header is the text since the previous `{`, `}` or (inside item and component bodies) comma. So stray text
   or an entry-like line placed directly before an `item` header, at module level, spoils that header (the block is
   then unrecognised and skipped): `Foo = bar,` or a comma after a closing brace before the next `item` loses that
   item. Source: E4 (f09).
7. `module <Name> { ... }`: the name is case-sensitive (`t4` and `T4` are different modules); the `module` word is
   lowercase only, and any text before it since the last brace (a stray word, a BOM) spoils the header, so that
   module is skipped with all its items (E9). A module header with extra words (`module Foo Bar`) does not put its
   items in module `Foo` (E9); the module name it gets was not read back. A file may hold any number of modules, and the same module name may appear in many modules,
   files and mods; they accumulate. Items are put in the module they appear in. Source: E4 (f03, E3).
8. Inside a module, blocks of other kinds are skipped by the item reader (they belong to other readers), an
   `imports { ... }` block is accepted and has no effect on items (the entries in it are not read), and an
   unknown kind is skipped. Source: E4 (f08, f09).
9. (quirk Q028) Inside an `item` body, an entry is the text up to a comma. Text after the last comma before the closing brace is
   NOT an entry: it is dropped without a message, so the last entry must end with a comma (`Weight = 6, Icon = L6 }`
   loses the icon; E1 A06, E12 Q07; correction of the first version of this rule). Several entries may share a line.
   A missing comma between two entries merges them into one entry, which then usually fails value parsing (rule
   I3). An entry that is empty or only whitespace is skipped. Every other entry is cut at each `=` into pieces;
   empty pieces at the end are dropped (pieces before them are kept, even empty ones). Fewer than two pieces left
   removes the item, whatever the key, known or unknown: `Tooltip,` and `strayword,` (no `=`), `Tooltip=,` and
   `Tooltip==,` and `FooUnknown=,` (nothing after the `=`) and `=,` (E1 A14, E12 Q01, Q02, Q04, Q06, E15 E04). With
   two or more pieces, the key is the first piece and the value the second, both trimmed; further pieces are
   discarded: `Tooltip = a=b` gives `a`, `Tooltip==x` and `Tooltip= ,` and `Tooltip = ,` give the empty text (E12
   Q03, Q05), `=x` has the empty key, which is unknown and ignored (E15 E03). Source: E1 (A04, A05, A06, A10, A11,
   A15), E12, E15. (Answers the question on `Key=`.)
10. Key names are case-insensitive (`weight`, `Weight`, `WEIGHT` are one key). Values keep their case (they are
    lowercased only where a rule below says so). Unknown keys are ignored without a message. Source: E1 (A07,
    A16).
11. A repeated key in one block: the last occurrence wins (for keys whose merge rule is "replace", rule M2).
    Source: E1 (A08). Quote characters are ordinary characters: `"Foo"` is the five-character text including quotes.
    Source: E1 (A09).
12. (quirk Q031) A block (of any kind) that is not closed before the end of the file raises an error in the loader; no item of
    that file is defined (measured for the unclosed item; items before it in the same file: source only) and no file that comes after it in the load order is read, whichever mod it belongs to
    (E14: a file of an earlier-enabled mod that sorts after the broken file is lost too; files sorting before it are
    read). An extra `}` at module level is ignored. Source: E4 (f06, f07), E14.
13. A nested block inside an `item` body whose header is not `component ...` is read and its entries ignored; the
    entries around it still apply. Source: E4 (f05).

### Components

An item may hold `component <Name> { key = value, ... }` blocks (133 fluid container blocks, 74 of them with a nested
`Fluids { fluid = Name:amount, }` block; 5 `Durability`; 1 `ContextMenuConfig` with `contextEntry` blocks in the
shipped item files). The name selects the component kind. Keys inside are read by that kind's reader. A second
`component` block of the same name in a later definition of the item merges key by key onto the first (E4 f01
variant, E8 X4: a later capacity replaces the earlier, a key absent from the later block keeps its value). The keys
of the stock component kinds, their order and what Lua sees are in
[item-derived-properties](item-derived-properties.md) C1 to C7.

## Files and order (data.scripts.order.001)

1. Every file whose name ends in `.txt` below `media/scripts/`, at any depth, is a script file. Source: shipped
   tree (1004 files), E3, E6.
2. Files are read in ascending order of their relative path below `media/scripts/`, compared as lowercase text,
   byte by byte, with `/` as an ordinary character (so `a/e.txt` comes before `alpha.txt`), except that files whose
   own name (the last path part, lowercase) starts with `template_` come before all files whose name does not; the
   two groups are each in path order. The rule applies to the base game's list and to the mods' list separately.
   Source: E3, E6, E12 (`template_e12_order.txt` read before `e12_template_order_a.txt`). Stock: 43 template files,
   none with items.
3. The base game's files are all read before any mod's file, whatever their names. Mod files from different mods
   are interleaved by the path rule in 2 (not grouped by mod). Source: E5 (`Base.Axe` kept the base definition
   first although a mod file name sorts before it), E6.
4. If a mod has a file at a relative path that an earlier source also has, the earlier file is not read at all
   (replaced), and the mod's file is read once, in the earlier file's place in the order: a mod file replacing a
   base game file is read among the base game files, before every mod file (E13: its definitions came before those
   of a mod file `aaa_repl.txt`). The paths compare ignoring case (E13: `Generated/Items/Moveable.txt` replaced
   `generated/items/moveable.txt`). Definitions from the replacing file carry the mod's id and the lowercase
   relative path as file name. A mod replacing a base game file by its path removes that file's items unless it
   repeats them; a tag whose only users were in it then breaks world loading (E7). Between two mods with a file at
   the same path, the mod enabled later wins. Source: E6 (same-path files, both mod orders), E7, E13. (Answers the
   question on replacement order and case.)
5. Mods are enabled in the order of the server's `Mods=` list. Each mod's `common/media/scripts` and
   `<version>/media/scripts` (`42` in this build) are both read and their files join the one mod list of rule 2. A
   relative path present in both folders of a mod is read once, from the version folder (E13: `0_same.txt`).
   Source: E13 (answers Q-layout).
6. Each definition remembers which source it came from (`pz-vanilla` for the base game, the mod id otherwise) and
   its relative file name. Source: golden dump `bodies`, E3, E5.

## Item blocks (data.items.parse.001)

An `item` block is turned into an item in four steps: the definitions of its full type are collected in file order
(Files and order), their entries are merged in order (Merging), each merged entry is converted by its key's
reader, and the item is registered. The first failing conversion removes the whole item, including every
definition of it, with a logged error (`removing script due to load error`); loading continues. Source: E1, E2,
E10.

An item that loads but whose merged values say `Obsolete = true`, `Enabled = false` or `DebugOnly = true` (booleans,
rule I2; the oracle server is not a debug build) is not registered either: `getItem` returns nil and `getAllItems`
leaves it out. Removed, obsolete, disabled and debug-only items still take a registry id
([item-derived-properties](item-derived-properties.md) R1). Source: E12 (R02), E15 (E01, E02).

Value conversion by type. Which numeric keys are integer-typed and which float-typed was measured for all 364 keys
with a probe (experiment E11, `tools/oracle/probe_item_key_types.py`; result `spec/data/item-key-kinds.tsv`: 69
integer keys, 81 float keys, 214 others) and is repeated in the `type` column of `spec/data/item-property-map.tsv`:

I1. **Text** keys: the trimmed value, any characters including empty (`Tooltip = ,` is the empty string; some
    keys reject an empty value, and then the item is removed: observed for `Icon`). No case change. Exceptions
    (answers the question on `null`):
    - `ImpactSound` and `HitSound`: the exact text `null` (lowercase only) means no value; `NULL` is kept as text.
      Source: golden (22 stock items), E12 N01, N02. (`HitSound` has no zero-argument getter.)
    - These keys treat an empty or whitespace-only value as no value (the property is absent, and an earlier value
      is cleared): `DropSound`, `OpenSound`, `CloseSound`, `PutInSound`, `PlaceOneSound`, `PlaceMultipleSound`,
      `EquipSound`, `UnequipSound`, `InsertAmmoStartSound`, `InsertAmmoSound`, `InsertAmmoStopSound`,
      `EjectAmmoStartSound`, `EjectAmmoSound`, `EjectAmmoStopSound`, `BringToBearSound`, `AimReleaseSound`,
      `FillFromDispenserSound`, `FillFromLakeSound`, `FillFromTapSound`, `FillFromToiletSound`,
      `BulletHitArmourSound`, `WeaponHitArmourSound`, `PhysicsObject`, `OnlyAcceptCategory`, `AcceptItemFunction`.
      Source: E12 N03 (`DropSound`), N06 (`OpenSound`); the rest of the list is source only. They keep the text
      `null` (`EquipSound = null` shows `null`, E12 N04).
    - Every other text key keeps `null` and the empty text as written (`WeaponSprite = null`, golden
      `Base.BareHands`, E12 N05; `BreakSound = ,` gives the empty text, E12 N07).
    - `StaticModel` and `WorldStaticModel`: see item-derived-properties D16 (blank gives no value).
I2. **Boolean** keys: the value, trimmed, compared case-insensitively with `true`: equal gives true, anything else
    (`1`, `yes`, empty, `abc`, `tru`) gives false, never an error. Source: E2 (C01 to C12).
I3. **Integer** keys: optional leading `+` or `-`, digits (leading zeros allowed, `009` is 9), surrounding
    whitespace ignored, must fit a signed 32-bit integer. Anything else removes the item: `5.7`, `1e2`, `0x10`,
    `5.0`, `abc`, empty, `2147483648`, `1 2`, `1,000` (the comma splits the entry; the second piece has no `=`).
    Source: E2 (B20 to B28), E8 (I1 to I4), E11. Integer and float keys both reject `abc` and `true`; only float keys accept `5.5`.
I4. **Number** (floating point) keys: read as a 32-bit float by the platform's usual decimal rules: surrounding
    whitespace ignored; optional sign; decimal digits with optional fraction and exponent (`.5`, `1e2`, `+3`, `1.`);
    an optional trailing `f`, `F`, `d` or `D`; hexadecimal floating point (`0x1p3` is 8); `NaN`; `Infinity`. A
    result outside float range becomes infinite (`1e40` gives `inf`). The value shown by Lua is that 32-bit
    float widened to 64 bits (`0.12345679104328156` for `0.1234567890123`). Anything else removes the item:
    `abc`, `1 2`, `3e`, `1_000`, `1.5.2`, empty, `0x10` (a hex integer without `p`). Source: E2 (B01 to B19),
    E8.
I5. Some number keys clamp (answers Q-clamp): a negative `Weight` becomes 0 (`-2` gives 0; E2 B07);
    `BiteDefense`, `BulletDefense`, `ScratchDefense` are capped at 100 (`BiteDefense = 150` gives 100 on the runtime
    item, E12 X01; `BulletDefense` source only); `Capacity` is capped at the integer part of 50 minus the weight
    applied so far (item-derived-properties D10, E12 T11, T12); a fluid container's capacity is at least 0.05
    (item-derived-properties C5). No other item key clamps (source).
I6. **List** keys: values separated by `;`, each trimmed. An empty element in the middle or a wholly empty value
    removes the item (`a;;b`, empty); a single trailing `;` is tolerated (`a;`). Source: E2 (D05, D09, D10), E1
    (A19).
I7. **Tag** keys (`Tags`, `Categories`, and other keys that name registered identifiers): each element is
    lowercased; an element without `:` gets the namespace `base:` (`HasMetal` and `BASE:HASMETAL` and
    `base:hasmetal` are the same element); duplicates collapse; an element that names nothing registered does not
    remove the item and does not add a tag, but the Lua view of the set then holds a null element in its place
    (its size counts it). Source: E2 (D01 to D11), E10 (U3), run `explore` tags probe.
I8. **Item type** (`ItemType`): the value is lowercased and given the `base:` namespace like a tag. A registered
    type selects the item's class and the defaults that belong to it (loot type and flags: item-derived-properties);
    the type is one of: alarmclock, alarmclockclothing, animal, clothing, container, drainable, food, key,
    keyring, literature, map, moveable, normal, radio, weapon, weaponpart (16 registered types; stock items use all
    but keyring; `base:keyring` loads, E12 T09). An unknown value is ignored (the item loads with no type). The
    older key `Type` is not read (ignored). Source: E2 (E01 to E07), golden dump, E12.
I9. Keys naming other things (`Icon`, sounds, recipe names) are kept as text and not checked. `StaticModel` and
    `WorldStaticModel` are resolved against the model blocks when all scripts are read, which is where the module
    prefix and the `<module>.null` and `???.` forms come from: item-derived-properties D16 to D18 (answers the I9
    question). No other key is shown with a module prefix in the dump. `LearnedRecipes` elements are kept exactly as
    written (the 117 stock items that show `base:...` names have them so in their scripts; golden, all 197 items
    match). Source: golden dump vs scripts, E12.
I10. Any non-blank entry without `=`, or with nothing after its `=`, removes the item, whatever its key (rule 9).
     Source: E1 (A14), E12.
I11. An entry whose value part is a different type than the key expects (rules I3, I4 and I6) removes the item;
     a key that is unknown to the item reader never does. Source: E1, E2.

## Merging of repeated definitions (data.items.override.001)

Public documentation says only that a second definition "overrides or merges" ("soft override"); the oracle gives
the rules. Source: E3, E5, E6, E8, E10; docs: https://pzwiki.net/wiki/Scripts (soft override).

M1. All definitions of one full type are applied in load order (Files and order) onto one item, so a later
    definition changes only the keys it names.
M2. Scalar keys (text, number, integer, boolean, item type, single identifiers): the last definition that names the
    key wins; keys it does not name keep the earlier value.
M3. Tag-like set keys (`Tags`, `Categories`): sets accumulate (union) across definitions. Source: E8 (X1), E10 (L1).
M4. `EvolvedRecipe` (a list of `Name:number` pairs): later definitions append their pairs after the earlier ones.
    Source: E10 (L1).
M5. Other list keys (`IconsForTexture`, `WorldStaticModelsByIndex`, ...) are replaced as a whole by the last
    definition that names them. Source: E10 (L1, IconsForTexture).
M5a. Keys that accumulate (answers Q-merge-keys). Each entry adds to what earlier entries and definitions gave,
    instead of replacing it:
    - `Tags`, `Categories` (sets, M3); `EvolvedRecipe` (M4);
    - `Palettes`: names split at `/`, trimmed, appended in order (`getPaletteChoices`, shown as `o:[PalA, PalB,
      PalC]`; E12 H01);
    - `ResearchableRecipes`: names split at `;`, trimmed, appended unless already present (E12 H01: `ZRecA` then
      `ZRecB;ZRecA` gives `ZRecA, ZRecB`; craft recipes extend this list, [craft-recipes](craft-recipes.md) U5 and U6);
    - `VehiclePartModel` (item-derived-properties D20) and `SoundParameter` (D21), measured in E12 H01;
    - `ReplaceTypes` and `ReplaceOnUseOn` (a map by key), `SoundMap` (a map by name), `ModelWeaponPart` (a list),
      `book_subject`, `magazine_subject` (sets): source only; no zero-argument getter shows them.
    Every other key replaces (M2, M5). `LearnedRecipes`, `ClothingItemExtra`, `ClothingItemExtraOption`, `GunType`,
    `MountOn`, `BloodLocation`, `StaticModelsByIndex`, `WeaponSpritesByIndex`, `RequireInHandOrInventory`,
    `FireModePossibilities`, `AttachmentsProvided` are replaced as a whole (source).
M6. A key whose first definition set it and a later definition sets again with a bad value: the item is removed
    (rule above), the earlier valid definitions do not rescue it. Source: E10 (U5).
M7. The item keeps the module of its full type, the file name and source id of the LAST definition. Its loaded
    definition count (`getLoadedScriptBodyCount`) is twice the number of definitions in this build (it counts the
    source id and the text of each). Source: E3, E5.
M8. A mod's definition of a base item (`module Base { item Axe { Weight = 9, } }`) merges onto the base item in the
    same way; the other keys of the base item are kept. Source: E3, E5.
M9. Same name in different modules is a different item. Source: E3 (`T3.Dupe` and `T3b.Dupe`).
M10. Components with the same name merge key by key (Components above).

## Exposed properties (data.items.properties.001)

Each item exposes read-only values to Lua through getters of the item object. The golden dump contains every getter
that can be called with no arguments: 231 on the stock build (`meta` line of the dump: `readable` and `needs_args`
lists); 221 are present with a value on at least one item. A property is left out of the dump for an item when the
getter returns nothing.

`spec/data/item-property-map.tsv` (generated by `tools/oracle/derive_item_map.py` from the golden run
`items_dump_inst` `20261103T095330Z-e9a8b4`) lists, for each script key that could be explained, the property
whose value follows the key, the key's value type, the default of the property when the key is absent (the most
common value among items that do not set the key, with its share of those items in `default_share`), a numeric
`scale` (value shown = script value times scale; for example a colour component is divided by 255 and some
"change" values are divided by 100), and the match rate. Property names are prefixed `item:` (getter of the item
script object) or `inst:` (getter of the runtime object the game creates from the item with `instanceItem`).

P1. The Lua-visible value of a key is what the table says; where the property is `item:` the dump compares it
    exactly. Numbers are 32-bit floats widened to 64 bits when the script type is Number (rule I4) and integers
    otherwise.
P2. Properties that no key sets are derived or defaulted. Measured groups: identity (`getFullName`, `getName`,
    `getModuleName`, `getFileName`, `getModID`, ...), values that depend on the item type (loot category, flags),
    values derived from other blocks (the list of recipes that use or can teach the item: `getUsedInRecipes`,
    `getResearchableRecipes` (also set by a key, but extended)), the component list
    (`getComponentScripts`), and registration data (`getRegistry_id`, `getScriptVersion`). The rules for all of
    them, and the list of values that only later systems can produce, are in
    [item-derived-properties](item-derived-properties.md).
P3. `getDisplayName` comes from the base game's English item name table, then the `DisplayName` key, then the full
    type; `getDisplayNameDebug` is a fixed text (item-derived-properties N1 to N5).
P4. The dump leaves out values that are identity hashes, random draws at load (`getInitialAmount` of a fluid
    component), and the install's absolute path (`getFileAbsPath`). A second boot produces an identical dump
    (runs `20261103T095124Z-4ac2cd` and `20261103T095149Z-66d4dd`: byte-identical item lines).

Coverage of the derived map on the stock build (`tools/oracle/derive_item_map.py`): 316 of 364 keys (86.8 percent;
95.7 percent of the 75095 key uses) map to a property with at least 90 percent agreement; 179 of 221 item-object
property names are explained by a key or are identity data; the 48 unexplained keys are listed under Open
questions. Of 595 runtime-object getters only 150 are explained by a key; the rest are runtime state (position,
ids, wetness) and are out of scope for the item parser.

## Ranges and edge cases

- Empty item (`item Foo { }`): loads, all defaults. Source: E1 (A18).
- Two items with the same full type in one file: merge (E3 `Twice`).
- Unterminated file: loading stops (rule 12). Unterminated comment: the opener stays as text (rule 2).
- Keys differing only in case in one block are one key (last wins).
- An item type that is unknown, a key that is unknown: ignored. A value of the wrong shape: item removed.
- A script that removes a tag's last user can stop the world from loading (the loader checks that recipes' tag
  inputs have items). That is a consequence of other readers, not of the item reader.
- The `Base` module is special only by name: unqualified `Foo` in `getItem("Foo")` finds `Base.Foo`; lookups are
  case-sensitive on both module and name. Source: probe `explore` (case lookups).

## Randomness

None. The scripts and their order fully determine the dump. (Instances created from items draw random values;
that is outside this spec and excluded from the golden dump.)

## Lua-visible API (class D; names only)

- `getScriptManager()` : the script manager. Methods used: `getItem(fullType)` (nil when absent), `getAllItems()`
  (list of item objects), `FindItem`, `getItemsByType`, `getItemsTag`, `getSpecificItem`, `getItemTypeForClothingItem`,
  `isDrainableItemType`, `resolveItemType` (listed only; behaviour of these other than `getItem`/`getAllItems` is not
  specified here).
- Item object getters: the `readable` list in the golden meta line (231 names, e.g. `getName`, `getFullName`,
  `getModuleName`, `getActualWeight`, `getTags`, `getItemType`, `getIcon`, `getDisplayCategory`) and the 11 that take
  arguments (`needs_args`): `getComponentScriptFor`, `getReplaceType`, `getSoundByID`, `getSoundParameter`,
  `getUsedInFavouriteRecipes`, `getVersion`, `hasReplaceType`, `isBodyLocation`, `isFavouriteRecipeInput`,
  `isItemType`, `isUnwanted`, plus `hasTag` (takes a tag).
- `instanceItem(fullType)` creates a runtime item object from an item.
- Lua reflection helpers `getNumClassFunctions`, `getClassFunction`, `getNumClassFields`, `getClassField`,
  `getClassFieldVal`, `getMethodParameterCount`, `getMethodParameter`, `getClassSimpleName` exist in the global
  table (called from shipped debug UI); on the item object they returned nothing in the tests. The metatable's
  `__index` table lists the public method names and was used to enumerate getters.

## Harness

Scenario `items_dump` (oracle; `tools/oracle/run.py --scenario items_dump`) and `tools/parity/data_items/`
(`compare.py`, README with the engine-side line format). Exact tier. Ledger rows close when the engine probe
`crates/plugins/simulation/items/examples/probe/items.rs` passes with no ignored property. Q-registry and Q-display are answered
(item-derived-properties R1 to R4, N1 to N5), so the four pending properties can be compared with `--strict`; the
values that need later systems are listed under "Deferred" there (the owner decides how the harness treats them).

## Open questions (for a later spec pass; not blocking the parser's first version)

Answered on 2026-11-03: Q-registry, Q-display, Q-clamp (rule I5), Q-merge-keys (M5a), Q-layout (Files and order 5,
rule 12), Q-comp for the stock component kinds (item-derived-properties C1 to C7). Still open:

- Q-comp (rest): component kinds that stock items do not use (entity components), the fluid container's
  whitelist and blacklist blocks, and the random initial amount's distribution.
- Mod translation files on a client with mods (item-derived-properties N2 measured the dedicated server only).
- Unexplained keys (no zero-argument getter of the item or its runtime object follows them, so the harness cannot
  verify them; those now explained elsewhere: researchablerecipes, discomfortmodifier, mechanicsitem, soundparameter,
  vehiclepartmodel and the fluid container's rainfactor, see item-derived-properties): researchablerecipes
  (extended by derived recipes), discomfortmodifier (derived), idleanim, weaponlength,
  replaceinsecondhand, replaceinprimaryhand, mechanicsitem, soundmap, iconcolormask, aimingmod, hitanglemod,
  closekillmove, cantbeconsolided, removeunhappinesswhencooked, soundparameter, conditionlowerstandard,
  primaryanimmask, secondaryanimmask, activateditem, basevolumerange, ishightier, isportable, istelevision,
  maxchannel, micrange, minchannel, transmitrange, twoway, usesbattery, modelweaponpart, isdung, canattach,
  candetach, canstorewater, havechamber, rainfactor, requireinhandorinventory, canstack, protectfromrainwhenequipped,
  acceptmediatype, replaceoncooked, vehiclepartmodel, firemodepossibilities, needtobeclosedoncereload, wet,
  iswatersource, lowlightbonus, notransmit, scaleworldicon, map (not all are numbered rows; the list is exactly the
  unexplained set printed by the derive script).
- Item getters not explained by a key (derived or defaulted): see the derive script's report.

## Sources

- Oracle experiments E1 to E11 (inputs and probes in `tests/oracle/item_scripts/`; run on the stock server with a
  scratch mod, one explore run each, dated 2026-11-03, logs under `.local/golden/explore/`).
- Experiments E12 to E15 (same place; runs `20261103T115954Z-3005de`, `20261103T120236Z-c22a3f`,
  `20261103T120315Z-b4709d`, `20261103T120624Z-1aa2bf`), designed after reading the decompiled source to confirm
  the rules marked with them.
- Golden runs: `.local/golden/items_dump/20261103T095124Z-4ac2cd`, `.../20261103T095149Z-66d4dd` (identical),
  `.local/golden/items_dump_inst/20261103T095330Z-e9a8b4`.
- The shipped script files in `.local/oracle-install/media/scripts` read as data for the counts and block kinds.
- Public: https://pzwiki.net/wiki/Scripts (search-result summary: soft override, module prefix, `imports`),
  https://github.com/FWolfe/Zomboid-Modding-Guide/blob/master/scripts/README.md (block syntax, comments,
  modules, duplicates overwrite Base), https://github.com/GodisGoodAlways/Tekton-modder/blob/main/knowledge/games/project-zomboid/b42-data-scripts-entities-skills-traits-media-files.md
  (Build 42 block kinds and `base:` namespaces).
