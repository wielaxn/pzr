# Fixing scripts: repair recipes for broken items

Ledger id: data.fixing.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T175119Z-d73b92` and `20261103T175142Z-0ad1e0` (identical lines, and the same lines for these kinds in the later runs `20261103T181359Z-365855` and `20261103T181426Z-bdcb8a`, which add models and sounds;
29 fixings), the rule checker `tests/oracle/script_kinds/check_rules.py` (recomputes every fixing value, the list
order and the fixings found per required item from the install's scripts: 0 differences) and experiment E25 with
invented scripts (`tests/oracle/script_kinds/`). Rules that rest on the source alone say "source only". Provenance
entry: `spec/PROVENANCE.md`. Examples are invented.

Shared file format: [item-scripts](item-scripts.md) "Grammar" and "Files and order"; hash order O1:
[craft-recipes](craft-recipes.md). Sibling specs: [evolved-recipes](evolved-recipes.md),
[timed-actions](timed-actions.md).

Evidence: golden `scripts_dump` runs above; E25 explore runs `20261103T175632Z-d8f449` (mod `T31`: scripts
`e25a_fixing.txt`, `e25b_fixing_second.txt`; probe `probes/scripts.lua`; one block whose last entry has no comma),
`20261103T174937Z-f7c60c` (the same mod without that block), `20261103T174851Z-d524b6` (same mod plus a fixing with no `Require`
entry, which makes `FixingManager.getFixes` fail: X1).

## Behaviour

A fixing says which items it can repair (`Require`), which items are used up to repair them (`Fixer` entries, in order
of preference, each with the skills that make the repair better), an optional extra item every repair also uses
(`GlobalItem`) and a factor on the repaired amount (`ConditionModifier`). Stock fixings repair guns, car parts, doors
and armour. Lua lists the fixings through the script manager and asks `FixingManager.getFixes(item)` which fixings
apply to a broken item. The repair itself (chance of failure, condition gained, experience, use of the fixer items) is
not specified (see "Not specified").

## Inputs

All script files (item-scripts "Files and order"): `fixing` blocks in module `Base` only in the stock scripts (19 in
`generated/fixing.txt` and 10 in `generated/vehicles`; 29 in all).

## Outputs

- The list `getScriptManager():getAllFixing(list)` (the call fills and returns the list it is given; the shipped Lua
  passes an empty list): the fixings in the order of F11.
- Each fixing's getters (F12), and `FixingManager.getFixes(item)` (F10).

## Grammar of a fixing block

```
fixing <Name>
{
    Require = <full type>[;<full type>...],
    Fixer = <item>[=<uses>][;<skill>=<level>[;<skill>=<level>...]],
    GlobalItem = <item>[=<uses>],
    ConditionModifier = <number>,
}
```

F1. The block's name is the header text after the word `fixing` with every occurrence of that exact lowercase text
    removed, trimmed (E25: `Zzfixingz` is `Zzz`). The name keeps spaces (all 29 stock names have two or more words:
    `Fix Assault Rifle`). The block is identified by module and name.
F2. (quirk Q010, Q032) Entries are read as for evolved recipes (evolved-recipes E2): the pieces between the opening brace and the first
    following brace of either kind, split at commas; a piece without `=` is ignored; a piece is cut at the first `=`,
    key and value trimmed; **keys are case-sensitive** and spelled exactly as above (E25 `LowerKeys`: a block of
    `require`, `fixer`, `globalitem`, `conditionmodifier` read as empty: no required item, no fixer, no global item,
    modifier 1). Unknown keys are ignored. A last entry without a closing comma is still read (E25 `Zz Fix NoComma`
    kept its `Require` and its last `Fixer`).
F3. `Enabled` and `DebugOnly` are not read for fixings: a block with `Enabled = false` is loaded and listed
    (E25 `Zz Fix Disabled`).
F4. (quirk Q011) `Require`: the value is cut at every `;` and each piece trimmed and appended to the fixing's required item list, as
    written (no check that the item exists: E25 `Zz Fix NoItemExists`). A repeated `Require` entry or definition
    appends again (E25 `RequireTwice`: `Base.Axe`, then `Base.HandAxe; Base.Crowbar`, giving three items). A fixing
    with no `Require` entry has no required item list at all (`getRequiredItem` shows nothing, E25 X1), which is not
    an empty list (F10).
F5. `Fixer`, value without a `;`: the item and an optional amount. Without `=` the item is the whole value and the
    amount is 1; with `=` the item is the text before the first `=` (not trimmed) and the amount the integer after it,
    which must be an integer with no spaces (`Base.Nails=3` is amount 3; `Base.Nails = 3` removes the fixing because
    ` 3` is not an integer, E25 `Zz Fix SpacedEq`; `Base.Nails=-2` is accepted, E25 `Zz Fix Negative`; `Base.Nails=x`
    removes the fixing, E25 `Zz Fix BadUses`). The fixer has no skill list (`getFixerSkills` shows nothing).
F6. `Fixer`, value with a `;`: the part before the first `;`, trimmed, is read as in F5 (item and amount). Every other
    part is a skill requirement `<skill>=<level>`: each side trimmed, the level an integer (negative accepted); a part
    without `=` or with a level that is not an integer removes the fixing (E25 `BadSkill`, `BadSkillLevel`); the skill
    text is kept as written with no check that the skill exists (E25 `UnknownSkill`: `ZzNoSuchSkill`); text after a
    second `=` in a part is dropped (E25 `Equals2`: `Woodwork=2=3` is level 2). A trailing `;` or blank parts after
    the last `;` add nothing, but the fixer still has a skill list, now empty, which `getFixerSkills` shows as an
    empty list (E25 `EmptyParts`, `SkillOnlySpace`).
F7. Each `Fixer` entry adds one fixer after the earlier ones; equal fixers are kept (E25 `DupFixer`). The order of
    the fixers is the order of the entries (and across definitions F9); it is the order of preference the repair
    uses.
F8. `GlobalItem`: the same forms as a `Fixer` without `;` (item, optional `=amount`), no skills. A repeated entry
    replaces the earlier global item (E25 `Zz Fix Global`: `Base.Glue=3` after `Base.DuctTape`). A `;` in a `GlobalItem` value is not special:
    it stays in the item text (source only). A bad amount removes the fixing (E25 `BadGlobal`).
F9. `ConditionModifier`: a decimal (32-bit float), default 1; the last entry wins (E25 `Zz Fix Global`: 1.25 after
    2); text that is not a number removes the fixing (E25 `BadModifier`). The same module and name defined again
    (same file, other files, mods) is applied onto the same fixing after the earlier definition: `Require` items and
    fixers append, `GlobalItem` and `ConditionModifier` are replaced when the later block has them and kept
    otherwise (E25 `Zz Fix Merge`, and `Zz Fix Plain` across two files: required items `Base.Axe`, `Base.HandAxe`,
    fixers `Base.Hammer`, `Base.Nails=5`, modifier 0.75). A later definition that fails to read removes the whole
    fixing, earlier definitions included (source only).

### Failing blocks

A fixing that fails to read (F5, F6, F8, F9) is removed and loading continues: it is absent from the list
(E25: the six invented blocks `BadSkill`, `BadSkillLevel`, `BadUses`, `BadGlobal`, `BadModifier` and `SpacedEq` are absent). A fixing with missing parts loads: no
fixer, no `Require`, or items that do not exist (E25 `NoFixer`, `NoItemExists`).

## Lua view

F10. (quirk Q011) `FixingManager.getFixes(item)` returns the fixings, in list order (F11), whose required item list contains the
     item's full type (an exact, case-sensitive text comparison; a fixing lists an item once however often its
     `Require` text repeats it). If any loaded fixing has no required item list the call fails for every item (E25 X1:
     the call raised an error for every item tried, whichever item it was; an engine must keep that behaviour or at least never
     create such a fixing from stock scripts). Verified: the stock fixings found for each required item of all 29
     fixings (golden `extra:fixes`), and E25 (`Base.Axe` found thirteen fixings, `Base.HandAxe` four, `Base.Crowbar`
     three, in list order).
F11. List order: `getAllFixing` lists the fixings in hash order (craft-recipes O1) of the names, modules in the order
     they were first met, N being the number of loaded fixings of the module. Stock: all 29 positions reproduced
     (`order` field of the golden).
F12. Getters: a fixing: `getName`, `getRequiredItem` (list of texts, absent when none), `getFixers` (list of fixer
     objects), `getGlobalItem` (a fixer object, absent when none), `getConditionModifier` (a float read back as
     a double: stock 1.2 reads 1.2000000476837158, 0.8 reads 0.800000011920929), and the script getters of every kind
     (`getScriptObjectName`, `getScriptObjectFullType` = `<module>.<name>`, `getScriptObjectType` `Fixing`,
     `getScriptVersion`, `getLoadedScriptBodyCount`, `getObsolete`, `isEnabled`, `isDebugOnly`). A fixer object:
     `getFixerName` (text), `getNumberOfUse` (integer), `getFixerSkills` (list of skill objects, absent when the entry
     had no `;`). A skill object: `getSkillName`, `getSkillLevel`. Script versions: the same hash as evolved
     recipes (evolved-recipes E8; reproduced for all 29).
F13. Stock figures (golden): 8 of 29 fixings have a global item; `ConditionModifier` is 1 for 20, 1.2 for 6, 0.5 for 2 and
     0.8 for 1; 16 have one fixer, 10 two and 3 three; they require 1 item (19 fixings), 3 (7), 9 (2) or 10 (1).

## Not specified

- Repairing (`FixingManager.fixItem` and its helpers): the chance of failure from the skills and the number of
  earlier repairs, the condition restored by the first, second and later fixers, the experience given, the removal of
  fixer items (drainable and weapon items, weapon parts and magazines returned), the fixing sound; and the checks
  `usedInFixer`, `haveGlobalItem`, `haveThisFixer`, `countUses`, `getRequiredItems` that look for fixer items in a
  character's inventory. A gameplay rule system (ledger row `gameplay.fixing.repair.001`).

## Randomness

None in the parts above.

## Ranges and edge cases

- Fixer amounts and skill levels may be zero or negative (E25 `Negative`): kept.
- Two fixings may require the same item (stock: car doors, seats); each is listed (F10).
- Save and load: script data only.

## Lua-visible API

Names and signatures only. Script manager: `getAllFixing(list)` (fills and returns `list`), `getFixing(name)`.
`FixingManager.getFixes(item)` (list of fixings). Fixing object: getters of F12; calls that take items or
characters (`usedInFixer(item, character)`, `haveGlobalItem(character)`, `haveThisFixer(character, fixer, item)`,
`countUses(character, fixer, item)`, `getRequiredFixerItems(...)`, `getRequiredItems(character, fixer, item)`); setters
(`setName`, `setGlobalItem`, `setConditionModifier`, `addRequiredItem`). `FixingManager.fixItem`,
`getChanceOfFail`, `getCondRepaired`, `useFixer`.

## Harness

Scenario `scripts_dump`, harness `data_scripts` (`tools/parity/data_scripts/`), kind `fixing`: every fixing's getters
(nested fixers and skills) and `extra:fixes` (for each required item, `<item>=<names of the fixings getFixes returns,
joined by ;>`). Stock only; the experiment rules are checked by the E25 runs (re-runnable with
`tests/oracle/script_kinds/`).
