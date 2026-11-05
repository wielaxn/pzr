# Hair styles, beard styles, voice styles, and the hair an outfit picks

Ledger ids: data.hair.styles.001, data.voice.styles.001 (the beard styles are part of data.hair.styles.001)        Tier: exact (files,
lists, lookups, merging); statistical (the random choices)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the three readers, the lookups, the random hair choice
and the growth of hair; every rule that a Lua call can show was then reproduced with oracle runs (stock files read back
through the Lua API: 0 differences in `check_stock.py` over all 49 + 42 hair styles, 10 beard styles, 9 voice styles; invented
mods: `check_mods.py`; list order: `check_sorted.py`; hair choice: run `hair` of `tests/oracle/appearance/runs.json`, 6,000
draws per case). **Source only** rules are marked. The XML reading rules (case, lists, booleans, integers, bad files), the
file lookup of mods and the merge rule are in [clothing-outfits](clothing-outfits.md) X1 to X7 and L2, L3; this file adds what is
particular to these files. Provenance entry: `spec/PROVENANCE.md` (`spec/data/hair-voice.md`).

## Files

F1. `media/hairStyles/hairStyles.xml` (root `hairStyles`; 49 `female` and 42 `male` elements), `media/hairStyles/beardStyles.xml`
    (root `beardStyles`; 9 `style` elements) and `media/voiceStyles/voiceStyles.xml` (root `voiceStyles`; 8 `style` elements).
    Each element is a style; the file order is the list order. Mods add the same relative paths in their version folder, else in
    `common/` (clothing-outfits L2). `x_include` is ignored in these files (clothing-outfits X8). Source: class A.

## Hair styles

H1. A hair style element (`female` or `male`) has these children (all optional; reading rules X1 to X6):

    | Element | Type | Default | Lua view |
    |---|---|---|---|
    | `name` | text | empty | `getName` |
    | `model` | text | none | none (the head model; `isValid`) |
    | `texture` | text | `F_Hair_White` | none (`isValid`) |
    | `alternate` | list of elements with attributes `category` and `style`, no text | empty | `getAlternate(category)` |
    | `level` | integer | 0 | `getLevel` |
    | `trimChoices` | list of text | empty | `getTrimChoices` |
    | `growReference` | boolean | false | `isGrowReference` |
    | `attachedHair` | boolean | false | `isAttachedHair` |
    | `noChoose` | boolean | false | `isNoChoose` |

    Stock: every style has `name`, `model`, `texture`, `level`; `alternate` 210 male and 245 female entries in total; `trimChoices`
    190 and 241; `growReference` 5 and 6 styles; `noChoose` 4 and 5; `attachedHair` 1 and 4. Stock `texture` is always `F_Hair_White`
    and the stock `Bald` style has an empty `model`. Source: golden (all stock styles, 0 differences), invented styles.
H2. `isValid` is true when the model and the texture are both present and not blank. A style whose model is missing or blank is
    still in the lists and can be found by name; it is only not drawn (the stock `Bald`, `isValid` false). A blank `texture`
    element makes the style invalid; a missing one gets the default and stays valid. Source: golden (ZzHairNoModel, BlankTex, NoTex).
H3. `getAlternate(category)`: the first `alternate` element whose `category` attribute equals the asked category **ignoring case**
    gives its `style` attribute; when none matches the style's own name is returned. An element without a `category` attribute never
    matches. Source: golden (`GROUP01` written, `Group01` asked and the first match returned; a later duplicate ignored).
H4. The female and the male lists are independent. Lists in Lua: `getHairStylesInstance():getAllMaleStyles()` and
    `getAllFemaleStyles()` give the styles in list order (file order after merging); `getAllHairStyles(boolean female)` gives the
    **names** sorted by the English display text of `IGUI_Hair_<name>` (H8).
H5. **Hats.** `getHairStylesInstance():getAlternateForHat(style, category)`: when the category is `nohair` or `nohairnobeard`
    (ignoring case) the result is nil; otherwise the style named by `style:getAlternate(category)` is looked up in the style's own sex
    list (nil when the alternate's name does not exist there). A style that is in neither list is returned unchanged.
    The category is the hat's `m_HatCategory` ([clothing-outfits](clothing-outfits.md) I4). Measured with a male and a female stock
    style for `default`, `Group01`, `GROUP02`, `Group03`, `nobeard`, unknown, `nohair` forms (`check_stock.py`, `check_mods.py`).
    Drawing rules **source only**: the hair is drawn when the character's head is not hidden by the masks of the worn items, using the
    alternate for the worn hat, when it is valid; a mask item's category is not used for hair.
H6. Lookup: `FindMaleStyle(name)` / `FindFemaleStyle(name)` return the first style, in list order, whose name equals the asked name
    ignoring case, **or** (when the asked name is the empty string) whose name is `bald` ignoring case; nil otherwise. The empty name
    therefore finds Bald in stock, and finds the first of the two if both exist. A blank (spaces) name finds nothing. Source: golden
    (`""`, `bald`, `BALD` find Bald; `" "` nothing; `PICARD` finds `Picard`).
H7. (quirk Q002) **Merging** is clothing-outfits L3 with the lookup of H6 as the "same key" test, in each sex list. Quirk (golden): a mod style with
    **no `name`** (name empty) is matched by H6 to the stock `Bald` style and **replaces it**: the list then has an unnamed style
    at Bald's position (index 0) and no `Bald`, and `FindMaleStyle("")` finds the mod's style. Likewise, a mod style named `picard`
    replaces `Picard` and the list shows `picard`. Source: golden (ZzAppB).
H8. **Sorted name list (`getAllHairStyles`, `getAllBeardStyles`, `getAllVoiceStyles`).** The order is by the translated text
    `getText("IGUI_Hair_" .. name)` (beard: `IGUI_Beard_`, voice: `IGUI_Voice_`), compared as Java strings (UTF-16 code units, case
    sensitive); a style with the empty name sorts first; a name without a translation uses the key text itself (`IGUI_Hair_Xyz`) as
    its sort text; equal texts keep list order (stable). The stock English texts are in `Translate/EN/IG_UI.json`, 64 hair, 10 beard
    (including `IGUI_Beard_None` for the empty name, only used by the Lua screen) and 8 voice keys. Because of the translation,
    the order depends on the language (the oracle used English). `getAllVoiceStyles` returns the style **objects**, not names, and
    leaves out styles whose name is empty. Source: golden (`check_sorted.py`, 15 expectations, stock and invented names).
H9. The shipped Lua screens (character creation, haircut, character screen) list styles with `getAllHairStyles`, `getAllBeardStyles`
    and look each name up again with `FindMaleStyle` / `FindFemaleStyle` / `FindStyle` (the result is used without a nil check, so the
    engine must keep every name returned by the lists findable, including the empty name). They read `getLevel`, `getTrimChoices`,
    `isGrowReference`, `isAttachedHair` and `isNoChoose` to decide which cuts are offered; the character creation screen leaves out
    `noChoose` styles and shows the empty name as "Bald" (hair) and "None" (beard). Those scripts run unmodified; only the data rules
    of this file belong to the engine.
H10. **Growth (source only).** For a human, not a zombie, every game hour of sleeping time counts (or any time when sleep is not
    required on the server): after more than 120 hours since the last beard growth the character's beard becomes the first beard
    style in list order with `growReference` true and level one above the current beard's level (level 1 when the current style is
    not found); after more than 480 hours since the last hair growth, the hair becomes the first hair style of the character's sex with
    `growReference` true and level one above the current style's level (1 when not found). The `OnClothingUpdated` event fires after a change.
    Not verified by an oracle run (needs a player).

## Beard styles

B1. A beard style (`style` element) has `name` (default empty), `model`, `texture` (default `F_Hair_White`), `level` (default 0),
    `trimChoices` (list), `growReference` (boolean); there is no `alternate`, `attachedHair` or `noChoose`. Lua: `getName`, `getLevel`,
    `getTrimChoices`, `isValid` (as H2); `getBeardStylesInstance():getAllStyles()`, `FindStyle(name)`, `getInstance()`.
    Stock: 9 styles, none with `alternate`; 3 with `growReference`; 4 with `trimChoices`.
B2. **The list starts with one extra style that is not in the file: name empty, no model, level 0, `isValid` false** (the "no beard"
    choice). `FindStyle(name)` returns the first style whose name equals the asked name ignoring case (no `bald` alias): the empty
    name finds the extra first style. Merging is L3 with this lookup: a mod style with no `name` replaces the extra first style (golden:
    ZzAppB's nameless beard became a valid style at index 0 with level 5). Source: golden (list of 10 in stock: index 0 empty).
B3. A mod style named like a stock style in other case replaces it in place and keeps the mod's spelling (`chops` for `Chops`).
    Source: golden.

## Voice styles

V1. A voice style (`style` element) has `name` (text, default empty), `prefix` (text, default empty), `voiceType` (integer, default 0)
    and `bodyTypeDefault` (integer, default 1; a present element that is not an integer gives 0, X5). Lua: `getName`, `getPrefix`,
    `getVoiceType`, `getBodyTypeDefault`, `isValid` (true when the prefix is not blank). Stock: 4 female styles with prefix
    `VoiceFemale`, types 0 to 3, body type 1, and 4 male styles with prefix `VoiceMale`, types 0 to 3, body type 2.
    `getVoiceStylesInstance():getAllStyles()` and `FindStyle(prefix)`; `getAllVoiceStyles()` (H8).
V2. As for beards, **the list starts with one extra style that is not in the file: empty name and prefix, type 0, body type 1, not
    valid.** `FindStyle(prefix)` compares the **prefix** (not the name) ignoring case and returns the first style with that prefix.
V3. (quirk Q003) **Merging is by prefix** (L3, key = prefix): a mod style whose prefix equals the prefix of an existing style replaces **the first
    existing style with that prefix** in place. Consequences, all measured (golden): a mod voice with prefix `voicemale` replaced the
    first male voice (`Bob`) and not a new entry; a mod voice with a new prefix is appended; two mod voices with prefixes differing
    only in case replace each other (the later wins, the list keeps one); a mod voice with **no prefix** replaces the extra first
    style. To add a voice, a mod must therefore use a prefix that no existing voice has, so every voice has its own prefix, or it replaces one.
V4. Use (Lua, shipped): character creation lists `getAllVoiceStyles()`, picks a style whose `getBodyTypeDefault()` matches the body
    type of the character at random, and sets `desc:setVoicePrefix(prefix)` and `desc:setVoiceType(type)`. The sound played is
    `<prefix>ShoutHey` and so on, with the type as a sound parameter (sound spec).

## Hair, beard and hair colour by outfit

An outfit decides the look of the head when a character is dressed in it and `HumanVisual:synchWithOutfit(outfit)` is called
(the shipped Lua and the engine do so for characters created from an outfit). `dressInNamedOutfit` alone does not change the hair.

C1. The dressing draws a hair style name for each sex, a beard name and a hair colour. `synchWithOutfit` gives the visual the hair colour
    (the beard colour is the same colour), the hair name of the visual's sex, and for men the beard name; **a woman's beard is
    none**. Golden: after dressing and synching a woman got a female style and no beard; a man got a male style and a beard name;
    hair colour equals beard colour. Hair and beard are unchanged by `dressInNamedOutfit`. Over 200 dressings in one outfit the
    man's hair took 49 different values.
C2. (quirk Q061) **Lua tables.** Two tables of the shipped Lua (`Definitions/HairOutfitDefinitions.lua`, global `HairOutfitDefinitions`) are read
    once (the first time a hair is chosen) and decide the rest; mods change them by editing the table in a shared Lua file before then:
    - `haircutDefinition`: a list of tables `{ name = <hair style name>, onlyFor = "<outfit>,<outfit>,...", minWorldAge = <days> }`
      (`minWorldAge` default 0; `onlyFor` is split at commas, names compared exactly, case-sensitive). Stock: 6 entries (four mohawk
      styles, `LibertySpikes`, `Cornrows`; 3 have a `minWorldAge`) restricting styles to outfits like `Punk`, `Bandit`, `Goth`, `Biker`.
    - `haircutOutfitDefinition`: a list of tables `{ outfit = <name>, haircut = <chances>, femaleHaircut = <chances>,
      maleHaircut = <chances>, beard = <chances>, haircutColor = <chances> }`; stock: 83 entries (63 with `beard`, 34 `femaleHaircut`, 60 `maleHaircut`, 7 `haircut`, 44 `haircutColor`). A `<chances>` text is a list
      `text:number;text:number;...`; the number is a percentage; a missing or whitespace-only text means "no entry". If the
      numbers add to less than 100 an entry `random` with the rest is added. A text without a colon or a number that is not a
      number is an error that breaks the reading of the whole table (source only; not tested). Outfit names are compared exactly
      (case sensitive; the engine passes the outfit's own spelling).
C3. **Valid styles for an outfit** (the random draw's candidate list, per sex): the styles of that sex's list in list order, without
    those with `noChoose`, and without those named by a `haircutDefinition` entry for which the outfit is not listed in `onlyFor`, or
    for which `minWorldAge` is above the world's age in days (a new world: 0). An empty outfit name makes every style valid except
    `noChoose` ones. Measured (golden): the support of the draw for an outfit without definitions is exactly this list
    (38 male, 39 female with the invented mod), each style about equally likely, 6,000 draws; styles with `noChoose` or restricted
    never appeared; `Messy` (restricted to the outfit) appeared for that outfit; `Short` with a huge `minWorldAge` never appeared;
    the empty outfit name gave `Cornrows` and the mohawks.
C4. **Hair draw** (male and female the same way). Choose one valid style uniformly (no valid style: the empty name). Then go through
    the `haircutOutfitDefinition` entries in order and take the **first entry for the outfit that has a usable list**: for a woman
    its `femaleHaircut`, else its `haircut`; for a man its `maleHaircut`, else its `haircut`; an entry for the outfit that has neither is
    skipped (source only). With that list: draw a number uniformly in [0, 100); add up the entries in order; the first entry whose running total is
    above the number gives the result: its text, where `null` (any case) means the empty name (bald) and `random` means a new
    uniform draw from the valid styles. The text is used **as written**, even when no such style exists for the sex or when the style
    is restricted or `noChoose`. Because `random` pads the list to 100, some entry always matches. The padding is
    100 minus the whole-number part of the running total (kept as whole numbers step by step, source only). Totals above 100 are allowed:
    later entries get only what is left (golden: `Recede:70;Short:50` gave 0.697 and 0.303). With no entry for the outfit, the first
    uniform draw stays. Measured (6,000 draws per case, 6 sigma): `CrewCut:20;Picard:10` gave CrewCut 20 percent plus its share of
    the 70 percent random, Picard 10 percent, for both sexes (the woman's hair `Picard` does not exist for women and was
    returned); `null:10` gave the empty name 10 percent; a restricted style named in a definition (`MohawkFan:100`) always came out; the
    first of two entries for one outfit was the only one used; `femaleHaircut` and `maleHaircut` override `haircut` per sex; a definition
    with only `haircut` served both sexes; an entry's outfit name is matched exactly (`zzo_hairH` did not serve `ZzO_HairH`).
C5. **Beard draw.** A beard name is chosen uniformly from the whole beard list, **including the extra empty first style, and
    including styles that are invalid** (no validity or restriction filter); then the first entry of the outfit that has a `beard` list (same
    list format as C4, `null` = no beard, `random` = another uniform draw from the beard list) may override. Measured: 13 styles
    each about 1/13 (the empty one too); `Full:30;null:20` gave Full 30 percent plus 1/26 of the rest and the empty beard 20 percent
    plus the same share; the stock `Punk` definition gave the empty beard 90 percent.
C6. **Hair colour.** A colour is chosen uniformly from the list of **common hair colours** (the shipped Lua fills it through
    `SurvivorDesc.addHairColor`; `SurvivorDesc:getCommonHairColor()` lists it; the oracle server has 20 entries). Then the first
    entry of the outfit that has a `haircutColor` list (C4's list format; the entries are `r,g,b` three numbers 0 to 1 separated by commas, or
    `random`) may override: with the draw of C4, an entry gives its colour (alpha 1), `random` a new uniform draw from the common
    colours. Measured: colour `0.1,0.2,0.3:40` gave exactly that colour 40 percent of 6,000 draws and each of the 20 common colours
    about 3 percent; an outfit without a definition gave the 20 colours about 5 percent each. Colours of outfits that no
    definition names are always from the common list.
C7. These draws use the generator that outfit dressing uses (clothing-outfits O11), one draw per list; parity is statistical.

## Lua-visible API

`getHairStylesInstance() : HairStyles` with `FindMaleStyle(name)`, `FindFemaleStyle(name)`, `getAllMaleStyles()`, `getAllFemaleStyles()`
(`ArrayList<HairStyle>`), `getAlternateForHat(style, category)`, `getRandomMaleStyle(outfitName)`, `getRandomFemaleStyle(outfitName)`
(the C4 draw; return a name); `HairStyle`: `getName`, `getLevel`, `getTrimChoices`, `getAlternate(category)`, `isAttachedHair`,
`isGrowReference`, `isNoChoose`, `isValid`; `getBeardStylesInstance() : BeardStyles` with `FindStyle(name)`, `getAllStyles()`,
`getRandomStyle(outfitName)` (C5), `getInstance()`; `BeardStyle`: `getName`, `getLevel`, `getTrimChoices`, `isValid`;
`getVoiceStylesInstance() : VoiceStyles` with `FindStyle(prefix)`, `getAllStyles()`, `getInstance()`; `VoiceStyle`: `getName`,
`getPrefix`, `getVoiceType`, `getBodyTypeDefault`, `isValid`; globals `getAllHairStyles(boolean female) : ArrayList<String>`,
`getAllBeardStyles() : ArrayList<String>`, `getAllVoiceStyles() : ArrayList<VoiceStyle>`;
`HumanVisual:synchWithOutfit`, `getHairModel`, `getBeardModel`, `getHairColor`, `getBeardColor`, `setHairModel`, `setBeardModel`
(character spec).

## Harness

`data_appearance` (see [clothing-outfits](clothing-outfits.md)): kinds `hair_style` (the H1 getters for every style of both sexes
in list order, 91 stock), `beard_style` (10), `voice_style` (9), `style_lookup` (the H6, B2, V2 lookups for a fixed list of names), `sorted_names`
(the three global lists), and `hair_draw` (statistical: histograms for fixed outfit names; the support must equal the C3 list;
counts within 6 sigma). Mod cases are replayed with the mods `build_mods.py` writes.
