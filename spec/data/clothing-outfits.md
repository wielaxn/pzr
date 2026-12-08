# Clothing items, outfits and decals

Ledger ids: data.clothing.outfits.001, data.clothing.items.001, data.clothing.decals.001        Tier: exact (files, lists, lookups,
reading rules, worn order); statistical (the random choices when an outfit is worn)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the readers, then reproduced every rule that the Lua
API can show with oracle runs on the stock server, using the real install's files (class A) and invented mods (nothing
from the game): reading rules, merging of mods, the lists, the item properties, and the result of dressing a character in an
outfit (about 100,000 dressings, tabulated). Rules that no Lua call can show (the masks, the folders, the shader, the attach
bone, the decal geometry, how the textures are drawn) are marked **source only**. Hair, beard and voice styles, and the
hair choice that belongs to an outfit, are in [hair-voice](hair-voice.md). Provenance entry: `spec/PROVENANCE.md`
(`spec/data/clothing-outfits.md`). Shared: the guid table is introduced in
[item-derived-properties](item-derived-properties.md) D19; the shared XML attributes `x_include` and `x_extends` in
[anim-sets](anim-sets.md) X1 to X4; body locations are defined by the shipped Lua (`NPCs/BodyLocations.lua`) and the item
script key `BodyLocation` ([item-scripts](item-scripts.md)).

Evidence (golden explore runs, ids in `tests/oracle/appearance/runs.json`; checkers `check_stock.py`, `check_mods.py`,
`check_files.py`, `check_sorted.py`): 27,108 expectations on the stock files (0 differences), 751 on the invented mods (0
differences), 15 on list order (0 differences). Invented inputs are built by `tests/oracle/appearance/build_mods.py`.

## Files in the install

F1. `media/clothing/clothing.xml` holds the outfits (root `outfitManager`; 170 `m_FemaleOutfits` and 239 `m_MaleOutfits`
    elements, one per outfit, in file order). `media/clothing/clothingItems/*.xml` holds 1,795 clothing item files (root
    `clothingItem`); `media/clothing/clothingDecals.xml` holds 21 decal groups (root `clothingDecals`) and
    `media/clothing/clothingDecals/*.xml` 60 decal files (root `clothingDecal`). `media/fileGuidTable.xml` lists every clothing
    item file once (1,795 pairs of `path` and `guid`; paths are unique ignoring case, guids are unique, and the guid in each
    item file's own `m_GUID` equals the table's). All other element names are below. Stock files start with a byte order mark.
    Source: class A (`check_files.py`).
F2. In stock, 984 of the item guids are used by outfits; the other 811 item files are used only through item scripts (an
    item's `ClothingItem` key) or `m_SpawnWith`. Every guid an outfit names is in the table. Subitems are one level deep.
    Source: class A.

## Reading rules (all XML files of this spec, and the hair, beard and voice files)

The files are read with a lenient binding; these rules were measured with invented files (`ZzP_*` items, `ZzHairLvl*`,
`ZzO_BadProb`, `ZzO_Float`, `ZzO_Bools*`).

X1. **Element names and the root are case sensitive.** A wrong root element (`clothingitem` for `clothingItem`, another name) or
    a lower case variant of a child tag makes the file fail (wrong root) or leaves the field alone (wrong child tag:
    `m_malemodel` and `M_FemaleModel` were ignored). Unknown child elements and XML comments are ignored. The order of the
    child elements does not matter. Source: golden (ZzP_Case, ZzP_BadRoot, ZzP_WrongRoot, ZzP_Order).
X2. **A single-valued field takes the last element** of that name (`m_MaleModel` twice: the second; `probability` twice: the
    second; `name` twice: the second). **A list field collects every element of its name, in order**, even when other
    elements stand between them (`textureChoices`, `m_BaseTextures`, `m_Masks`, `m_SpawnWith`, `trimChoices`, `m_items`,
    `subItems`, `decal`, `group`, `alternate`). Source: golden (ZzP_Dups, ZzHairFirstOnly).
X3. **Text** is kept exactly: not trimmed, newlines kept (`<m_BaseTextures>` with the text on its own line gives a texture name
    that starts and ends with a newline and tabs), character entities and CDATA are decoded, a byte order mark is accepted. An
    empty element gives the empty string (not "none"); in a list it adds one empty entry. A missing element leaves the
    field at its default (none, unless a rule below gives another). Source: golden (ZzP_Order, ZzP_Empty with list sizes of 1).
X4. (quirk Q006) **Booleans** are read from the trimmed text: `true` and `1` are true; **everything else is false**, including `TRUE`,
    `True`, `yes`, `on`, `0`, `false`, a blank element, and text that is not a boolean, **even when the field's default is
    true** (`m_Top` etc. read as `FALSE`, `yes`, or blank are false). A missing element keeps the default. Source: golden
    (ZzP_B1 to B6, ZzO_Bools, ZzO_Bools2, ZzO_Bools3).
X5. (quirk Q006) **Integers** are read from the trimmed text: an optional sign and decimal digits only. Anything else (`3.0`, `0x10`, `1e2`,
    a blank, non-ASCII digits, junk) gives **0**, not the default. A value above 2,147,483,647 wraps modulo 2^32
    (`2147483648` reads as -2,147,483,648). The element after a bad integer is read normally (a bad `m_Masks` value did not
    stop the file). Source: golden (ZzHairLvlA to K, ZzP_BadInt, voice `bodyTypeDefault` `abc` gives 0 where the default is 1).
X6. **Floats** (the `probability` element) are read from the trimmed text: `NaN`, `INF` and `-INF` are themselves; the text is
    refused (value 0) when its last character is `f`, `F`, `d` or `D`, or when its first or last character is not a digit,
    `.`, `+` or `-`; otherwise it is read as a decimal or hexadecimal floating point number (`.5`, `5.`, `+0.25`, `1E-1`,
    `0x1p-1` = 0.5). Refused text gives **0**: `abc`, `50%`, `Infinity`, `1f`, `0,5`, `1_0`, a blank. Source: golden (ZzO_BadProb,
    ZzO_Float: eleven forms measured as probabilities).
X7. **A file the reader cannot parse is dropped as a whole**: malformed XML, an empty (zero byte) file, or a wrong root. For
    the mod files of a kind that have a version folder and a `common/` folder (below), a dropped version file lets the
    `common/` file be tried. An error is logged; nothing else happens. Source: golden (ZzAppC).
X8. (quirk Q005) The binding of `x_include` and `x_extends` (root attributes) applies to the **outfit file and the clothing item files**
    (read through the shared XML loader), with the meaning of [anim-sets](anim-sets.md) X1 to X4: a root `x_include` puts the other
    file's child elements first; `x_extends` takes the extended file and overrides child elements matched by tag and index (or
    `x_name`). The extended value can be a relative path or a guid. Measured: an item file extending another by file name and by
    guid (the child's `m_FemaleModel` replaced the parent's; the child's first `m_BaseTextures` replaced the parent's first and
    the parent's second stayed; all other parent values stayed); an outfit file including another gave both outfits. The single
    decal files use the same loader (source only). The **hair, beard, voice and decal group files are read without that
    loader**: an `x_include` there is ignored (golden for the hair file, ZzAppD). Source: golden (ZzP_Ext, ZzP_ExtGuid, ZzAppD).

## Which files, in which order (all five managers)

L1. At startup, after the item scripts are loaded, the managers load in this order: decal groups, beard styles, hair styles,
    outfits (then every clothing item file named by an item script), voice styles. Source: class E (order only; the
    Lua-visible results do not depend on it).
L2. The game's own file is read first. Then each enabled mod, in the mod load order, adds its file for that kind from its
    **version folder** (`<mod>/42/media/...`); only when that file is missing or cannot be read, the file of the same relative
    path in `<mod>/common/media/...` is used. A valid version file hides the `common/` file completely (golden: ZzApp has both
    voice files; only the version one is used). A mod that has neither adds nothing. Source: golden (ZzApp, ZzAppC).
L3. **Merging** (decal groups, hair, beard, voice, outfits): for each entry of the mod file in file order, find the existing
    entry with the same key ignoring case. If found, the mod's entry **replaces it in place** (keeps its list position, takes
    the mod's spelling of the name and all of the mod's values; nothing is merged field by field). If not found, the entry is
    appended. Because the lookup sees entries added a moment ago, two entries of one mod file with the same key collapse
    into one: the later wins (golden: ZzO_Dup, ZzO_CaseDup, ZzGrpDupName, ZzHairDup/zzhairdup). Entries of the game's own file
    are **not** merged with each other. Keys: the outfit name (separately for the female and male list), the decal group
    name, the hair name (separately for female and male), the beard name, and for voices the **prefix** (not the name; see
    [hair-voice](hair-voice.md)). Source: golden (ZzApp, ZzAppB).
L4. A mod file at the same relative path as a **clothing item file** of the game (`media/clothing/clothingItems/<name>.xml`)
    replaces the game file's content wherever that file is read (golden: ZzAppB's `Hat_GasMask.xml` changed the models and
    hat category the game's item showed). The same holds for decal files. See [item-scripts](item-scripts.md) for the general
    same-path rule. Source: golden.

## The guid table and guids

G1. A guid is a string. The table maps guid to path and path to guid. Both lookups compare ignoring case (golden: an outfit
    naming a guid in capital letters found the item; a guid with spaces around it, and a guid already written with the mod
    prefix in a mod file, were not found).
G2. (quirk Q004) A mod's `fileGuidTable.xml` (in its version folder and its `common/` folder, both are read, `common/` first; the `common/` table is source only) adds pairs.
    Every guid of a mod's table, and every `itemGUID` and `subItems` guid of a mod's outfit file, gets the prefix `<mod id>-`
    when the file is read; the game's own table gets `game-`. A mod's outfit therefore names the mod's own guids unprefixed
    in both files. The `m_SpawnWith` guids are prefixed with `game-` at use, whatever mod wrote them (rule O9). Source:
    golden (asset guid text `ZzApp-...`; ZzO_GuidMod, ZzO_Spawn).
G3. (quirk Q038) When a guid or a path occurs twice in the merged table, **the later pair wins for both lookups**. Measured: a mod table
    that lists a game path (`Shirt_Denim.xml`) under a new guid makes that guid the asset's guid, and an outfit of the mod can
    name it (golden: outfit `police` of ZzAppB); two files listed under one guid: the later file is used for both items
    (ZzDupGuidX shows ZzDupGuidY's content). The guid written inside a clothing item file (`m_GUID`) is **ignored**; the table's
    guid is the identity (ZzMismatch).
G4. The asset of an item is found from the item script's `ClothingItem` text: the path `media/clothing/clothingItems/<text>.xml`
    compared ignoring case ([item-derived-properties](item-derived-properties.md) D19). The asset's **name** is the file name
    as the table spells it. A file that is on disk but not in the table gives no asset (golden: ZzNotInTable).
    A table entry whose file is missing, or a file that cannot be read (X7), gives an asset that is **not ready** (below).

## Clothing item files (data.clothing.items.001)

I1. Elements of `clothingItem` (all optional; stock files have 17 of them, counts in `check_files.py`). Names and defaults:

    | Element | Type | Default | Lua view |
    |---|---|---|---|
    | `m_GUID` | text | none | ignored (G3) |
    | `m_MaleModel`, `m_FemaleModel` | text | none | `getMaleModel`, `getFemaleModel` (backslashes become `/`) |
    | `m_AltMaleModel`, `m_AltFemaleModel` | text | none | `getAltMaleModel`, `getAltFemaleModel` |
    | `m_Static` | boolean | false | none (source only: static model rather than skinned) |
    | `m_BaseTextures` | list of text | empty | `getBaseTextures` |
    | `textureChoices` | list of text | empty | `getTextureChoices` |
    | `m_AttachBone` | text | none | none (source only: a bone name; a model is attached to it when not empty) |
    | `m_Masks` | list of integer | empty | none (I6) |
    | `m_MasksFolder`, `m_UnderlayMasksFolder` | text | `media/textures/Body/Masks` | none (I6) |
    | `m_AllowRandomHue`, `m_AllowRandomTint` | boolean | false | `getAllowRandomHue`, `getAllowRandomTint` |
    | `m_DecalGroup` | text | none | `getDecalGroup` |
    | `m_Shader` | text | none | none (source only: shader name used for the model) |
    | `m_HatCategory` | text | none | `isHat`, `isMask` (I4) |
    | `m_SpawnWith` | list of text | empty | `getSpawnWith` (as written; the backslash change applies) |

    The reading rules are X1 to X6. Source: golden (all 1,580 stock assets reachable from item scripts match the files with
    0 differences, `check_stock.py`; invented files).
I2. After reading, every backslash in the model, texture, mask folder and `m_SpawnWith` texts is replaced by `/`. Case is kept
    (`Zz\Dir\m_full` reads `Zz/Dir/m_full`). The decal group and hat category are not changed. Source: golden.
I3. `hasModel` is true when both the male and the female model are present and not blank (not only whitespace). Blank, absent
    and whitespace-only models count the same. Source: golden (ZzP_Full, ZzP_Min, ZzP_Empty, 1,580 stock assets).
I4. `m_HatCategory` decides two flags, comparing case-sensitively: `isHat` is true when the category is not blank and is not
    exactly `nobeard`; `isMask` is true when the category is not blank and is either exactly `nohairnobeard` or does not
    contain the text `hair`. Measured for 15 categories (golden: `NoBeard` is a hat; `NOHAIR` is a mask; `Group01` is hat and
    mask; `hairy` is a hat and not a mask). Stock categories: `Group01` (111 files), `default` (43), `nobeard` (34), `Group02`
    (28), `nohairnobeard` (22), `nohair` (20), `Group05` (12), `Group04` (2). The category is also the key of the hair style
    alternates ([hair-voice](hair-voice.md) H5) and, by text, decides whether the beard model is drawn (source only: the
    beard is not drawn when the category contains `nobeard`).
I5. Asset state. An asset is **ready** when its file was read without error. An asset for a file that does not exist, that cannot
    be parsed, or has the wrong root, is created anyway with state FAILURE, not ready, with all lists empty and all other
    values none (`getState` prints `FAILURE`, `isReady` false, `isFailure` true, `isEmpty` false). Outfits skip items whose
    asset is not ready (O6). Source: golden (ZzMalformed, ZzP_BadRoot, ZzP_Empty0, ZzNoFileItem, ZzP_WrongRoot).
I6. The masks: `m_Masks` lists body areas this item hides on the character (integers 0 to 15; others are ignored with a
    warning, source only). The names, **source only**: 0 head, 1 torso (= 12 chest + 13 waist), 2 pelvis (= 14 belt + 15
    crotch), 3 left arm, 4 left hand, 5 right arm, 6 right hand, 7 left leg, 8 left foot, 9 right leg, 10 right foot, 11 dress.
    Hiding a subdivided area (1 or 2) hides all its parts. Stock uses every value except 1 (counts in `check_files.py`).
    The only effect that Lua can see is on the T-shirt choice (O7): the torso counts as visible only when neither 1, nor 12,
    nor 13 is hidden by an **active** item of the outfit (golden: ZzO_TopTorsoHidden, TopChestHidden, TopWholeHidden,
    TopMaskInactive). The mask folder holds one image per area (`<folder>/<Area>.png`, source only); a folder text `none` or
    a missing folder means no mask images.
I7. Linkage to rendering data (source only for how they are drawn, data-checked for how they resolve): a texture name `t` means
    the image `media/textures/<t>.png` (a loose file or a sub-texture of a texture pack, [texture-packs](texture-packs.md)); all 689
    stock `m_BaseTextures` names and all 60 decal textures resolve; 1,603 of 1,812 stock `textureChoices` names resolve by file
    name (`check_links.py`); **the other 209 uses are 8 distinct names, `bk\f_hair_black`, `_blonde`, `_brown`, `_browndark`, `_brownlight`, `_grey`, `_red`, `_white`**
    (hair textures with a `bk\` folder prefix): the client's texture lookup (`getTexture`) returns nothing for any spelling of them (as written, with `/`,
    as `media/textures/<name>.png`, with the prefix cut off and no folder), and finds `media/textures/f_hair_<colour>.png` (the file `F_Hair_<Colour>.png`, case
    ignored) for seven of them with the prefix cut off (not for `browndark`: the install has no `F_Hair_BrownDark.png`); there is no `bk` folder in `media/textures`
    (oracle `tex-g1`, 2026-11-04). So these names never resolve by the lookup; what the game does with them (hair drawn by its own rule) is not covered. A model name `m` is lowercased and its backslashes replaced, then
    looked up as a model by the model manager ([models](models.md)). A clothing item shows its `textureChoices` entry on a
    model, or its `m_BaseTextures` entry painted onto the body texture when it has no model (stock: `m_BaseTextures` items
    have no model).
I8. Lua view of an asset (`Item:getClothingItemAsset()`): `getBaseTextures`, `getTextureChoices`, `getSpawnWith`
    (`ArrayList<String>`), `getMaleModel`, `getFemaleModel`, `getAltMaleModel`, `getAltFemaleModel`, `getModel(boolean female)`,
    `getAltModel(boolean female)`, `hasModel`, `getAllowRandomHue`, `getAllowRandomTint`, `getDecalGroup`, `isHat`, `isMask`,
    `GetATexture` (a uniformly random `textureChoices` entry, nil when there are none; golden: 4000 draws, 976 to 1018 per
    entry), `isReady`, `isFailure`, `isEmpty`, `getState`, `getPath`, `getType`, `getCombinedMask`. The text of an asset is
    `ClothingItem{ Name:<name>, GUID:<guid>}`. No getter exists for the static flag, attach bone, masks, folders or shader.

## Decal groups and decal files (data.clothing.decals.001)

D1. `clothingDecals` holds `group` elements, each with a `name`, any number of `decal` texts and any number of `group` texts
    (names of other groups). Stock: 21 groups, 88 `decal` entries, 3 `group` entries (the group `TShirtAll`). A decal text names a
    file `media/clothing/clothingDecals/<decal>.xml`. Merging is L3 with the group name as key.
D2. (quirk Q007) **Expanding a group** into the list of decals: first all of the group's own `decal` texts in order (even when written after a
    `group` element), then, for each `group` text in order, the expansion of the named group (compared ignoring case; a name
    that does not exist adds nothing). Repeats are kept and blank decal texts are kept. A group that refers back to itself
    (directly or through others) is not guarded against (source only; not tested because it would not end). Source: golden
    (ZzP_Dec1 to Dec7, 21 stock groups, 0 differences in `check_stock.py`).
D3. Lua: `getAllDecalNamesForItem(InventoryItem)` gives the expansion of the item's decal group as an `ArrayList<String>`
    (empty when the item has no clothing item, a blank group name, an unknown group, or when no group file loaded).
D4. When an outfit is worn (O5), a clothing item with a non-blank decal group gets one decal chosen **uniformly from the
    expansion, repeats counting as extra chances** (golden: 20,000 dressings, a group of ten entries with two decals twice and
    two three times, picked 0.2 and 0.3 of the time within 5 sigma; an unknown or blank group gives no decal).
D5. A decal file (`clothingDecal`) has `texture` (text, the image `media/textures/<texture>.xml` is read as `<texture>.png`),
    and integers `x`, `y`, `width`, `height` (the rectangle of the T-shirt body texture the decal is painted into; X5 rules).
    The decal is usable only when the texture is not blank, `x` and `y` are not negative and `width` and `height` are above
    zero. All 60 stock files have the same rectangle (102, 118, 52, 52). A file is read when the decal is first used and
    cached under the name; a file that cannot be read logs an error and the decal is left out. **Source only**: no Lua call shows a
    decal file, and the character appearance is not drawn in a server.

## Outfits (data.clothing.outfits.001)

O1. An outfit element (`m_FemaleOutfits` for the female list, `m_MaleOutfits` for the male list):

    | Element | Type | Default | Meaning |
    |---|---|---|---|
    | `m_Name` | text | `Outfit` | the outfit's name (key for L3 and for lookups) |
    | `m_Guid` | text | none | ignored (stock has one per outfit) |
    | `m_Top` | boolean | true | a default top is added (O7) |
    | `m_Pants` | boolean | true | default pants are added (O7) |
    | `m_AllowPantsHue` | boolean | true | default pants may be the hue form |
    | `m_AllowPantsTint` | boolean | false | default pants may be the tint form (when hue is not allowed) |
    | `m_AllowTopTint` | boolean | true | default top may be the tint form |
    | `m_AllowTShirtDecal` | boolean | true | default top may be the decal T-shirt |
    | `m_TopTextures`, `m_PantsTextures` | lists of text | empty | (quirk Q039) read and kept; **no effect found** (an outfit that lists them dressed like one that does not) |
    | `m_items` | list of item references | empty | the listed clothing (O2) |

    A mod outfit with no `m_Name` is named `Outfit`. Stock: `m_Top` is present only as `false` (196 outfits), `m_Pants` only as
    `false` (255), `m_AllowPantsHue` `false` (215), `m_AllowPantsTint` `true` (3), `m_AllowTopTint` `false` (172),
    `m_AllowTShirtDecal` `false` (172); the texture lists never occur. Source: golden (ZzO_Unknown, ZzO_Bools*, `check_files.py`).
O2. An item reference (`m_items`) has `probability` (float, default 1; X6), `itemGUID` (a guid, G1/G2) and any number of `subItems`,
    each of which is again an item reference with `itemGUID` and possibly its own `subItems`. Stock: 6,000 references with 0 to
    29 subitems, 1,940 with no `probability`, the rest 0.001 to 3 (0 three times, 3 once), subitems one level deep and
    without `probability`.
O3. **Choosing among alternatives.** A reference with subitems chooses one of the `n + 1` candidates (itself and the choice of each
    subitem) with equal chance, so each has probability 1/(n+1). A subitem with its own subitems makes its own choice first
    (the reference's candidates are itself and each subitem's *choice*): measured for a reference with one subitem that has two
    subitems: reference 1/2, subitem 1/6, the two leaves 1/6 each. Source: golden (ZzO_Sub: 1/4 each of four
    candidates; 1/3 of three; ZzO_Nest). A guid that cannot be resolved (not in the table, wrong case-sensitive spacing,
    already prefixed) makes that candidate unusable: when it is chosen the reference is inactive (O4).
O4. **Presence.** A reference is worn when the clothing item of the chosen candidate exists and is ready, and a random number in
    [0, 1) is **at most** the reference's `probability`. The probability of the *reference* is used, not a subitem's. So 1 or
    more is always, 0 or less (and NaN, and refused text, X6) practically never. Measured over 4,000 dressings: probabilities
    0.3, 0.5, 0.05, 0.95, 0.1, 0.9 gave counts within 5 sigma; `3` always; `0`, `-1`, `abc`, `NaN` never. Source: golden
    (ZzO_Probs, ZzO_BadProb, ZzO_Float).
O5. **Appearance of a chosen item** (all drawn when the outfit is worn): hue is a number from `-1.00` to `0.99` in steps of 0.01
    (200 values, uniform) when the item allows random hue, otherwise 0; tint is a random colour (O10) when the item allows
    random tint, otherwise white; a base texture entry and a texture choice entry are each picked uniformly from their lists
    (the position is what the character keeps; -1 when the list is empty; a single entry gives position 0); the decal is D4.
    Source: golden (ZzO_Props: 20,000 dressings: 200 distinct hues, mean about 0; positions 1/3 and 1/4 each).
O6. **Wearing an outfit.** The player or code asks for an outfit by name; the lookup compares ignoring case in the list of the
    character's sex. An unknown name, a blank name, or the other sex's outfit adds nothing (no error is raised) (golden: ZzO_FemaleOnly worn by a male; `NoSuchOutfit`; blank; spaces). Then, in order:
    default pants (O7), the default top (O7), then each reference in file order whose item is active (O4). An item is added
    as follows: the clothing item's name is looked up in the map from `ClothingItem` texts to item scripts (the **exact** text of
    the script, case sensitive; when two scripts use one name the later one wins, source only); no script gives no item (golden:
    ZzO_Names: a script spelling the clothing item name in lower case is not found when worn, though the asset exists);
    the item's body location is its `BodyLocation`, else its `CanBeEquipped`; none gives no item. Then:
    1. unless the location allows several items, an item already worn at that location is removed (golden: two hats, the
       later stays; ZzO_Slots);
    2. every worn item whose location is **exclusive** with the new item's location is removed, in both directions (skirt
       after pants, pants after skirt; a full hat removes hat and mask; golden: ZzO_Exclusive, Exclusive2, FullHat);
       the exclusions are defined by the shipped `BodyLocations.lua`;
    3. the item is inserted before the first worn item whose location comes later in the location group's order (the order in
       which `BodyLocations.lua` creates them), else at the end (golden: ZzO_Order: belt, hat, shirt, shoes, pants, jacket).
    Each worn item records script item type, hue, tint, base texture position, texture choice position and decal (the
    values O5).
    **Measured 2026-11-22 on zombies** (WPN-PROBE-ARMOUR-1: 72,000 zombies of `Generic01`, males, made by the client's spawn call at world age 2 hours; weapon-melee "Measured on the stock: the zombie's clothes"): never two garments at one location (0 of 72,000); the sweater location holds the jumper (50 percent of the outfit's roll, one of three) or the later hoodie (20 percent) replacing it: jumper 39.3, hoodie 20.9 percent; jacket 49.0, cap 10.5, glasses 10.3, ring 29.0, watch 31.3, the default top 49.9 T-shirt and 50.1 tank top (the decal T-shirt in 5.7 percent of the T-shirts); **briefs or boxers on 70.0 percent of the zombies, which no line of the outfit gives (source not read: QUESTIONS `zombie.dressing.002`)**; 4 to 10 garments, mean 6.60. The shares move between game sessions by 2.4 to 5.7 times the chance spread of 12,000 zombies (hoodie 18.3 to 24.6, jacket 46.2 to 51.5, cap 8.4 to 12.8 percent over six sessions); a tolerance on a garment's share is +- 4 points.
O7. **Default clothing.** When `m_Pants` is true, one default pants item is added first: the *hue* form when `m_AllowPantsHue`,
    else the *tint* form when `m_AllowPantsTint`, else the *texture* form. When `m_Top` is true, one default top is added
    (a top is always added when `m_Top` is true): with probability 1/2 a T-shirt, otherwise a vest; a T-shirt is the
    decal T-shirt with probability 1/4 when `m_AllowTShirtDecal` and the torso is visible (I6), else the plain T-shirt. Each form
    exists in a tint version (`m_AllowTopTint`) and a texture version. Which clothing items these are is a table of the shipped
    Lua (`Definitions/DefaultClothing.lua`, global `DefaultClothing`: sub tables `Pants`, `TShirt`, `TShirtDecal`, `Vest`, each with the
    lists `hue`, `texture`, `tint` of clothing item **file names**); one entry is picked uniformly from the list; an empty or
    missing list adds nothing. Stock: one entry per list. Measured (6,000 dressings): pants always; vest 0.512, plain
    T-shirt 0.375, decal T-shirt 0.122 (expected 0.5, 0.375, 0.125); the decal T-shirt never while a worn item hides the
    torso, and 0.1135 when the hiding item was inactive. The default pants and top keep their own random hue (pants hue form)
    and tint (tint forms) per O5 (golden: hue 200 values; tints non-white). The `m_Top`-false outfits never get a top.
O8. The worn items are exposed to Lua as an `ItemVisuals` list; for each, `getItemType()` is the full item type, `getHue()`,
    `getTint()`, `getBaseTexture()`, `getTextureChoice()` (positions, -1 for none), `getClothingItemName()` (the asset's name),
    `getDecal(ClothingItem)`; the visual's other fields (blood, dirt, holes, patches) belong to the character spec.
O9. (quirk Q001) **`m_SpawnWith`.** After an item is worn, each guid in its `m_SpawnWith` list is looked up as `game-<guid>` (the prefix is
    `game-` for every outfit, also for a mod's outfit), and when that clothing item exists, is ready and has a script item
    with a location, it is worn too (the copy of the first item's hue, tint, texture positions and decal is source only). Spawned items do not
    spawn further items. Measured: a mod item naming a game elbow pad guid gave both items; the mod's own unprefixed guid gave
    nothing (golden: ZzO_Spawn). Stock: 48 items name one other item (the elbow pads and similar).
O10. **Random colour.** Hue uniform in [0, 1), saturation uniform in [0, 0.6), brightness uniform in [0.2, 0.9) when the sandbox
    option `NoBlackClothes` is true (the default and the oracle server's setting), else [0.1, 0.9); the colour channels are
    rounded to multiples of 1/255. Measured over 20,000 tints: brightness 0.200 to 0.898 mean 0.55 (0.102 to 0.898 mean 0.50
    with the option false), saturation 0 to 0.61 (rounding) mean 0.30, no white. The hue distribution is source only.
O11. **Randomness.** Every draw above uses a random generator that is separate from the gameplay one and that callers can
    seed (zombie spawning seeds it so that a zombie keeps its look; not specified here). Parity is statistical
    (`docs/parity/workflow.md`): compare counts with the tolerances of `check_mods.py`.
O12. Outfit entries Lua can list: `getAllOutfits(boolean female)` gives the names of the female or male list as an
    `ArrayList<String>` **sorted in Java string order** (UTF-16 code units, upper case before lower case: `1RJTest`, `Agent`,
    ...), duplicates kept; stock: 170 female and 239 male names, no duplicates ignoring case.  The list the game keeps internally is shuffled at
    startup (source only; it matters only to rule O13).
O13. **Random outfit pickers** (engine side, no Lua access; **source only**): a random outfit is one element of the sex's list
    chosen uniformly; the "not silly" picker repeats until the name contains none of `Santa`, `Spiffo`, `Naked` (case
    sensitive substrings); the "non-professional" picker (shop mannequins) takes `Generic01` to `Generic05` uniformly, and with
    probability 1/4 replaces it, for women by `Mannequin1`, `Mannequin2` or `Classy` (1/3 each) and for men by `Classy`,
    `Tourist` or `MallSecurity` (1/3 each); the outfit is looked up by name (a name that does not exist gives none). Users: zombie
    outfit choice (`ZombiesZoneDefinition`), survivor creation, mannequins.

## Boundaries not covered

- Zombie outfit choice from zone definitions and persistent outfit ids; appearance saving and syncing; `ItemVisual` and
  `HumanVisual` details beyond what is listed (character spec).
- Model, texture and shader rendering of the clothing, the mask composition and the decal painting (render spec).
- File watchers that reload the files when they change on disk (a development feature; not specified).
- `replacePrimaryHand` / `replaceSecondHand` item keys that name a clothing item for a held bag: they are read by the item script
  reader ([item-scripts](item-scripts.md)); the clothing item they name is found like any other (G4).

## Lua-visible API

`getAllOutfits(boolean female) : ArrayList<String>`; `getAllDecalNamesForItem(InventoryItem) : ArrayList<String>`;
`Item:getClothingItem() : String`, `Item:getClothingItemAsset() : ClothingItem`, `Item:getClothingItemExtra()`,
`Item:getClothingItemExtraOption()`; class `ClothingItem` methods in I8; `SurvivorFactory.CreateSurvivor(type, female)`,
`SurvivorDesc:dressInNamedOutfit(String)`, `SurvivorDesc:getHumanVisual()`, `HumanVisual:dressInNamedOutfit(String, ItemVisuals
[, boolean clear])`, `HumanVisual:dressInClothingItem(String guid, ItemVisuals [, boolean])`, `HumanVisual:getOutfit()` (an opaque
object: calling a method on it from Lua fails), `HumanVisual:synchWithOutfit(outfit)`, `ItemVisuals.new()` and its list methods,
`ItemVisual` getters in O8. Server commands that use outfit names (`addZombiesInOutfit`, `addZombiesInOutfitArea`) belong to the zombie
spec.

## Harness

`data_appearance` (to build; reference reader `tests/oracle/appearance/check_*.py`): kinds `outfit_names` (both sorted lists),
`clothing_asset` (the I8 getters for every item that has an asset, 1,580 stock), `decal_expansion` (21 stock items), and
`dressing` (statistical: counts per item and per property for a fixed list of outfit names and sample sizes, with the
5-sigma tolerances of `check_mods.py`; deterministic invariants exact: worn order, exclusion, location replacement, empty cases,
spawnWith). Golden: runs listed in `tests/oracle/appearance/runs.json`. Mod cases are replayed with the mods that
`build_mods.py` writes.
