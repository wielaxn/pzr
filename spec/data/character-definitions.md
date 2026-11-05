# Character trait and profession definitions

Ledger ids: data.traits.parse.001, data.professions.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T185602Z-e9aa9c` and `20261103T185641Z-7ded7f` (identical; 97
trait definitions and 25 profession definitions as the Lua `CharacterTraitDefinition.getTraits()` and
`CharacterProfessionDefinition.getProfessions()` list them) and the rule checker
`tests/oracle/script_kinds/check_characters.py` (recomputes every value of all 97 + 25 lines from the install's scripts and
translation files: 0 differences). No invented-script experiment exists for these two kinds: a script has to name a
trait or profession that the game's code registers (V8), which a script-only mod cannot add. Rules that rest on the
source alone say "source only". Provenance entry: `spec/PROVENANCE.md`.

Shared file format: [item-scripts](item-scripts.md) "Grammar" and "Files and order"; hash order O1:
[craft-recipes](craft-recipes.md). Perk ids: [perks.tsv](perks.tsv).

## Behaviour

A `character_trait_definition` block describes one trait of the character creation screen (cost, display name,
description, experience boosts, traits it excludes or grants); a `character_profession_definition` block describes one
profession (cost, name, icon, boosts, granted traits and recipes). Each block becomes a definition object in a list
the shipped Lua reads (character creation, the player stats screens, mods). The scripts name a trait or profession by an
identifier of the form `base:slowlearner` that the game registers in its own tables.

## Inputs

All script files. Stock: 97 `character_trait_definition` blocks in `generated/characters/character_traits.txt` and 25
`character_profession_definition` blocks in `character_professions.txt`, all in module `Base`, every name different.
The English translation file `media/lua/shared/Translate/EN/UI.json` (class A, read as data) for the display names
and descriptions, `IG_UI.json` for perk names.

## Outputs

- `CharacterTraitDefinition.getTraits()` and `CharacterProfessionDefinition.getProfessions()` (lists),
  `getCharacterTraitDefinition(type)` and `getCharacterProfessionDefinition(type)`.
- Getters on a trait definition: `getType`, `getUIName`, `getLabel`, `getLeftLabel`, `getRightLabel`, `getCost`,
  `getDescription`, `isFree`, `isDisabledInMultiplayer`, `getGrantedTraits`, `getGrantedRecipes`, `hasGrantedRecipes`,
  `isGrantedRecipe(name)`, `getMutuallyExclusiveTraits`, `hasMutuallyExclusiveTraits`, `isMutuallyExclusive(definition)`,
  `getXpBoosts` (a map from perk to level), `getTexture`; setters `setDescription`, `setDisabledInMultiplayer`,
  `setTexture`, `addXPBoost`, `addMutuallyExclusive`, `addGrantedTrait`, `addGrantedRecipe`, and the static
  `setMutualExclusive(a, b)`. A profession definition has `getType`, `getUIName`, `getLabel`, `getLeftLabel`,
  `getRightLabel`, `getCost`, `getDescription`, `getGrantedTraits`, `getGrantedRecipes`, `hasGrantedRecipes`,
  `isGrantedRecipe`, `getXpBoosts`, `getTexture`, and `setDescription`, `addGrantedTrait`, `addGrantedRecipe`,
  `addXPBoost`.

## Grammar

```
character_trait_definition <Name>               character_profession_definition <Name>
{                                               {
    CharacterTrait = base:slowlearner,              CharacterProfession = base:burgerflipper,
    UIName = UI_trait_SlowLearner,                  UIName = UI_prof_BurgerFlipper,
    Cost = 6,  UIDescription = ...,                 Cost = 2,  UIDescription = ...,  IconPathName = ...,
    IsProfessionTrait = false,                      XPBoosts = Cooking=2;Maintenance=1,
    DisabledInMultiplayer = false,                  GrantedTraits = base:cook2,  GrantedRecipes = A;B,
    XPBoosts = Cooking=2;Maintenance=1,         }
    MutuallyExclusiveTraits = base:a;base:b,
    GrantedTraits = ..., GrantedRecipes = ..., Texture = ...,
}
```

C1. The block's name is the header text after the kind word with every occurrence of the exact kind word removed
    (script-kinds S6), trimmed; stock names equal the registered identifier. The name only keys the block (V7); the
    definition's type comes from the `CharacterTrait` (or `CharacterProfession`) entry.
C2. (quirk Q028) Entries are read with the generic block rules (craft-recipes P1): an entry is the text up to a comma; the last entry
    without a comma is lost. An entry is cut at its **first** `=`; the key and the value are trimmed; an entry with an
    empty key or an empty value (including an entry without `=`) is ignored without error. **Keys compare ignoring
    case.** A key that the kind does not know is logged as an error and ignored (a debug build stops loading the
    script instead; the oracle server is not a debug build). Source: source only for the unknown key; golden for the
    rest (all stock keys read).
C3. The keys and their values:

| Key | Kind | Reader | Notes |
|---|---|---|---|
| `CharacterTrait` / `CharacterProfession` | both | identifier of the form `namespace:name` | looked up in the game's table of traits (professions); see V8 |
| `UIName` | both | text: a translation key | display name, see C5 |
| `Cost` | both | integer (item-scripts I3); default 0 | a value that is not an integer makes the script fail to load (source only) |
| `UIDescription` | both | text: a translation key | description, see C5 |
| `IsProfessionTrait` | trait | boolean (`true` in any case, anything else false) | the trait is free: `isFree` |
| `DisabledInMultiplayer` | trait | boolean as above; default false | |
| `GrantedRecipes` | both | list cut at `;`, **not trimmed**, appended | recipe names, kept as written |
| `GrantedTraits` | both | list cut at `;`, each trimmed, each a trait identifier | |
| `MutuallyExclusiveTraits` | trait | list cut at `;`, each trimmed, each a trait identifier | |
| `XPBoosts` | both | list cut at `;` of `<perk id>=<level>` | C4 |
| `IconPathName` | profession | text | icon texture path (no value to Lua except the texture) |
| `Texture` | trait | text | texture path; without it the trait uses `media/ui/Traits/trait_<lowercase trait name>.png` or, when that file does not exist, `trait_generic.png` (source only) |

    Source: golden (all 97 + 25 definitions), source for the readers' unmeasured cases.
C4. `XPBoosts`: each piece is cut at the first `=` (a piece without `=` is ignored); the perk id is the trimmed text
    before it and must be an existing perk id of `perks.tsv` (case-sensitive; an unknown perk is ignored); the level is
    the integer after it (a value that is not an integer reads as 1). Pieces of one entry and of repeated entries
    accumulate into the map; **a later piece for the same perk replaces the earlier**. `getXpBoosts` is that map; its
    own text order is not stable, the dump writes it sorted. Source: golden (`xpBoosts` of all 122 definitions: 35
    traits and 24 professions have boosts); source only for the unknown perk and the non-integer level.
C5. **Names and descriptions.** `getUIName`, `getLabel` and `getLeftLabel` are the translation of the `UIName` key;
    `getDescription` starts as the translation of the `UIDescription` key (a trait without the key has no
    description (nil); a profession without it has the empty text). The translation of a key beginning with `UI_` is the
    value of that key in the language's `UI.json` (English here); a key that is missing gives the key text itself; the
    text `<br>` (either case) in a translation becomes a line end. Source: golden (all 122 names and the translated
    descriptions), source only for the missing key and `<br>`.
C6. `getRightLabel`: the empty text for cost 0, otherwise `-` followed by the cost for a positive cost and `+` followed
    by the absolute value for a negative cost (cost 4 gives `-4`, cost -6 gives `+6`). Source: golden (all 122).
C7. **Mutually exclusive traits.** The list is kept in the order written (no de-duplication; source only). When a
    definition X receives a granted trait (the `GrantedTraits` entry; one step per listed trait, after boosts,
    exclusions and recipes were set) the game closes the exclusions for X over the definitions that exist at that
    moment: for every other definition D, if X *excludes* D or D excludes X, then D's type is appended to X's list and X's
    type to D's list, each when not there yet. "A excludes B" means B's type is in A's list, or B's type is in the list of
    one of A's granted traits' definitions. Stock: the two traits with `GrantedTraits` are `weightgain` (grants
    `overweight`) and `weightloss` (grants `underweight`); the lists the game shows for the 97 traits are
    reproduced by the checker's implementation of this rule (applied only to the definition that receives the granted
    trait: applying it to every trait with granted traits gives two lists too long, `weightloss` and `obese`).
    `isMutuallyExclusive(d)` is the "excludes" test. Source: golden (97 lists), checker.
C8. **Lists.** `getTraits()` returns a new list of the definitions in the order they were created, which is the order in
    which the script manager loads the blocks: the block names in hash order (craft-recipes O1, N = the number of
    trait blocks (97) or profession blocks (25); a type defined twice keeps its first position and the later
    definition replaces the earlier one (source only)). Source: all 97 and all 25 positions reproduced.
C9. A definition whose `CharacterTrait` entry names no registered trait fails and is not created (source only; the
    block's other settings are lost; the world still loads).
C10. **Lua after boot.** The shipped Lua (`MainCreationMethods.lua`: `DoTraits`, `DoProfessions`) rewrites every
    description when the game boots: it appends one line per boost, sorted by the perk's display name, `+<n> <perk name>`
    (`<n>` with a `+` for positive levels, `-<n>` for negative, `0` for zero), each on its own line after the
    description text (a new line is added only when the text so far is not empty); for a profession it then appends the
    label of each granted trait, one per line. So the golden `getDescription` of a stock definition is that final
    text; the engine's own value before the Lua runs is C5's text. The checker reproduces the final text of all 97 + 25
    definitions from C5, C4 and the perk display names (`IG_UI.json`, perks.tsv), 0 differences. Source: golden.
C11. A cost or boost level is not clamped (source only). Stock trait costs range from -12 to 10 and profession costs from -8 to 8. Source: stock
    scripts.

## Registered identifiers (V7, V8)

V7. A definition list is keyed by the `CharacterTrait` type, not by the block name.
V8. The set of trait identifiers and of profession identifiers is registered by the game's code (97 traits, 25 professions
    in stock, equal to the stock script names). They are lists of names the engine must carry; the stock scripts name
    exactly these. A mod that adds a trait with a script needs a registered type; adding types is out of scope here.
    Source: golden lists (`getType` of every line).

## Ranges and edge cases

- Two definitions for one type: see C8.
- A trait with `GrantedTraits` (2 stock traits): C7.
- Names of perks in boosts: the 42 ids of `perks.tsv`.

## Randomness

None.

## Harness

`data_scripts` lines `trait` and `profession` (props and `extra:xpBoosts`). **Not yet in the harness's compared kinds:**
`getDescription` is rewritten by the shipped Lua (C10), which the engine cannot run before phase 6; a deferral for it
needs the owner's decision (`spec/QUESTIONS.md`). Rule checker `tests/oracle/script_kinds/check_characters.py`.
