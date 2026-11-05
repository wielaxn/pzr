# Timed action scripts: animation, sound and effort settings of crafting actions

Ledger id: data.timedactions.parse.001        Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced
with the oracle: golden `scripts_dump` runs `20261103T175119Z-d73b92` and `20261103T175142Z-0ad1e0` (identical lines, and the same lines for these kinds in the later runs `20261103T181359Z-365855` and `20261103T181426Z-bdcb8a`, which add models and sounds;
118 timed actions), the rule checker `tests/oracle/script_kinds/check_rules.py` (recomputes every timed action value
and the list order from the install's scripts: 0 differences) and experiment E26 with invented scripts
(`tests/oracle/script_kinds/`). Rules that rest on the source alone say "source only". Provenance entry:
`spec/PROVENANCE.md`. Examples are invented.

Shared file format: [item-scripts](item-scripts.md) "Grammar" and "Files and order"; the generic block rules
([craft-recipes](craft-recipes.md) "Grammar of a recipe block"); hash order O1: craft-recipes. Sibling specs:
[evolved-recipes](evolved-recipes.md), [fixing](fixing.md).

Evidence: golden runs above; E26 explore runs `20261103T175008Z-2b0218` (mod `T32`: scripts `e26a_timedactions.txt`,
`e26b_timedactions_second.txt`; probe `probes/scripts.lua`) and `20261103T175653Z-0a1c55` (same mod plus one block
whose last entry has no comma); enumeration names from run `20261103T175415Z-4622ad`.

## Behaviour

A `timedAction` block describes the animation, the sounds and the effort of a crafting action: craft recipes and
entity build recipes name one with their `timedAction` key (craft-recipes P2, V6). When the player crafts, the shipped
Lua asks the recipe for its action script and reads the animation name, animation variable, sound names and the items
shown in the hands. The block holds only these settings; the action's progress, the player's exertion and the sounds
are played by other systems.

## Inputs

All script files (item-scripts "Files and order"): 119 stock `timedAction` blocks, all in `generated/timedactions.txt`,
118 names (one name is defined twice and merged). The stock blocks use `metabolics` (all), `actionAnim` (all), `sound`
(75), `prop2` (61), `prop1` (48), `muscleStrainFactor`, `muscleStrainSkill`, `muscleStrainParts` (37 each),
`completionSound` (25), `soundTime` (9) and `animVarKey`, `animVarVal` (4 each). No stock block sets `time`,
`faceObject` or `cantSit`.

## Outputs

- The list `getScriptManager():getAllTimedActionScripts()`; each element is an action script with the getters of V1.
- The action a craft recipe names, through `recipe:getTimedActionScript()` (craft-recipes).
- A world that does not start when a recipe names an action that does not exist (craft-recipes V6).

## Grammar of a timed action block

```
timedAction <Name>
{
    <key> = <value>,             (any order; every entry ends with a comma)
}
```

T1. The block's name is the header text after the word `timedAction` with every occurrence of that exact text
    (capital A) removed, trimmed. The match is case-sensitive: `Zztimedactionz` keeps its name (E26), `ZztimedActionz`
    would become `Zzz` (source only). The block is identified by module and name (`Base.CraftWeapon2H`; `getFullType`).
T2. (quirk Q010) Entries follow the generic block rules (craft-recipes P1): an entry is the text up to a comma; text after the
    last comma before the closing brace is dropped (E26 `ZzTaNoComma`: `time = 33` without a comma was lost, the entry
    before it was kept); an entry is cut at its first `=`, key and value are the trimmed texts before and after it
    (`prop1 = a=b` gives `a=b`, E26 `ZzTaEquals`); an entry with an empty key or an empty value is ignored (E26
    `ZzTaBlankValue`: `prop1 = ` left the value unset), as is an entry without `=` (E26 `ZzTaNoEq`). **Keys compare
    ignoring case** (E26 `ZzTaUpperKeys`: `METABOLICS`, `Time`, `FACEOBJECT`, `ActionAnim`, `SOUND`). An unknown key is
    ignored. Values keep their case. A repeated key in one block: the last wins (E26 `ZzTaRepeat`: time 2).
T3. (quirk Q056) The keys, what they set and when a bad value removes the action:

| Key | Value | Effect |
|---|---|---|
| `metabolics` | one of the exertion names below, exact case | `getMetabolics`; default `Default`; any other text (including a different case: `heavywork`) removes the action (E26 `ZzTaBadMetabolics`) |
| `time` | integer (signed 32-bit; surrounding spaces are trimmed first, E26 `ZzTaSpaceTime`) | `getTime`; default -1; negative kept (E26 `ZzTaNegTime` -5); `1.5` or `abc` removes the action (E26 `ZzTaFloatTime`, `ZzTaBadTime`) |
| `faceObject`, `cantSit` | boolean | true exactly when the text equals `true` ignoring case (`TRUE` true, `yes` false; E26 `ZzTaBoolWords`); `isFaceObject`, `isCantSit`; default false |
| `prop1`, `prop2` | text | `getProp1`, `getProp2`: item full types shown in the character's hands; not checked against the items |
| `actionAnim` | text | `getActionAnim` |
| `animVarKey`, `animVarVal` | text | `getAnimVarKey`, `getAnimVarVal`: an animation variable the action sets |
| `sound` | text | `getSound`: sound name played with the action |
| `soundTime` | `action_start`, `animation_event` or `animation_start`, exact lowercase | `getSoundTime` (shown by that text); default `action_start`; anything else removes the action (E26 `ZzTaBadSoundTime`: `ACTION_START`) |
| `completionSound` | text | `getCompletionSound` |
| `muscleStrainFactor` | decimal (32-bit float) | with the parts, decides `hasMuscleStrain`; not a number removes the action (E26 `ZzTaBadFloat`); default 0 |
| `muscleStrainSkill` | a perk id | the skill that lowers the strain; an unknown perk id is only a logged warning and the key is ignored (E26 `ZzTaUnknownSkill` loaded) |
| `muscleStrainParts` | `;` list of body part names, each trimmed, compared ignoring case | the body parts that stiffen; a name that is not a body part is kept as an unknown part and still counts as a part (E26 `ZzTaOnlyUnknownPart`: `hasMuscleStrain` true); a second entry with an empty value is ignored (E26 `ZzTaStrainPartsReplace`), a second entry with a value replaces the list (source only) |
| `Enabled`, `DebugOnly` | text | as for every script kind (evolved-recipes E3): not enabled, or debug only outside debug mode, leaves the action out of the list (E26 `ZzTaDisabled` absent); a recipe naming it then fails (craft-recipes V6) |

    The names of `metabolics` (an enumeration Lua can read: `Metabolics`): `Sleeping`, `SeatedResting`,
    `StandingAtRest`, `SedentaryActivity`, `Default`, `DrivingCar`, `LightDomestic`, `HeavyDomestic`, `DefaultExercise`,
    `UsingTools`, `LightWork`, `MediumWork`, `DiggingSpade`, `HeavyWork`, `ForestryAxe`, `Walking2kmh`, `Walking5kmh`,
    `Running10kmh`, `Running15kmh`, `JumpFence`, `ClimbRope`, `Fitness`, `FitnessHeavy`, `MAX` (24; the oracle
    lists them; `MAX` is accepted, E26 `ZzTaMetaMax`). Stock uses nine of them (golden counts: SedentaryActivity 31,
    HeavyWork 26, HeavyDomestic 24, LightDomestic 17, Default 10, UsingTools 3, StandingAtRest 3, MediumWork 3,
    LightWork 1). The body part names (Lua: `BodyPartType`): `Hand_L`, `Hand_R`, `ForeArm_L`, `ForeArm_R`,
    `UpperArm_L`, `UpperArm_R`, `Torso_Upper`, `Torso_Lower`, `Head`, `Neck`, `Groin`, `UpperLeg_L`, `UpperLeg_R`,
    `LowerLeg_L`, `LowerLeg_R`, `Foot_L`, `Foot_R` and `MAX` (the unknown part).

T4. `hasMuscleStrain` is true exactly when the parts list is not empty and the factor is greater than 0 (E26:
    `ZzTaStrainNoFactor`, `ZzTaStrainZeroFactor`, `ZzTaStrainNegative`, `ZzTaStrainNoParts` false; `ZzTaFull`,
    `ZzTaUnknownPart`, `ZzTaStrainCase` (`hand_l ; HAND_R`) true). The golden shows 37 of 118 stock actions with strain.
    Which body part an unknown or lowercase name maps to is not observable from Lua; only that the list is not empty.
T5. Defaults of a block that sets nothing (E26 `ZzTaEmpty`): metabolics `Default`, time -1, no face object, may sit,
    no props, animation, variable, sound or completion sound, sound time `action_start`, no strain.
T6. (quirk Q033) Merging. The same module and name defined again (same file, other files, mods; file order as for items) is
    applied after the earlier definition onto the same action: each key that appears (with a non-empty value) sets its
    value, other keys keep theirs (E26 `ZzTaMerge`: metabolics `LightWork` and `prop1` from the first block, `time` 20,
    `prop2`, animation `ZzSecond` and `faceObject` false from the second, `sound` from the file read last; `ZzTaFull`
    `time` 99 from a later file). A later definition that fails to read removes the whole action (source only).
T7. A bad value removes the action and loading continues (T3; E26: `ZzTaBadMetabolics`, `ZzTaBadTime`,
    `ZzTaBadSoundTime`, `ZzTaBadFloat`, `ZzTaFloatTime` absent from the list). A recipe that names a removed action then
    stops the world (craft-recipes V6).
T8. List order: hash order (craft-recipes O1) of the names, modules in the order first met, N the number of loaded
    actions of the module. Stock: all 118 positions reproduced (`order` field of the golden).

## Lua view (V1)

V1. Getters of an action: `getName` (block name), `getFullType` (`<module>.<name>`), `getMetabolics`, `getTime`,
    `isFaceObject`, `isCantSit`, `getProp1`, `getProp2`, `getActionAnim`, `getAnimVarKey`, `getAnimVarVal`, `getSound`,
    `getSoundTime`, `getCompletionSound`, `hasMuscleStrain`, and the script getters of every kind
    (`getScriptObjectName`, `getScriptObjectFullType`, `getScriptObjectType` `TimedAction`, `getScriptVersion`,
    `getLoadedScriptBodyCount`, `getObsolete`, `isEnabled`, `isDebugOnly`). A getter whose value is unset shows nothing.
    Script versions: the same hash as evolved recipes (evolved-recipes E8; reproduced for all 118).

## Not specified

- Applying muscle strain (`applyMuscleStrain(character)`): how much stiffness each part gets per update. It needs a
  character and belongs to the body and muscle systems (ledger row `gameplay.muscle.strain.001`).
- What the metabolic names mean as energy use (the body model), and the sound events behind `sound` names.

## Randomness

None.

## Ranges and edge cases

- Time is the only integer; `-1` (the default and the only stock value) means the action does not set a duration.
- Save and load: script data only.

## Lua-visible API

Names and signatures only. Script manager: `getAllTimedActionScripts()` (ordered list), `getTimedActionScript(name)`.
Action script: getters of V1; `applyMuscleStrain(character)`. Craft recipe: `getTimedActionScript()`.

## Harness

Scenario `scripts_dump`, harness `data_scripts` (`tools/parity/data_scripts/`), kind `timed_action`: every action's
getters. Stock only; the experiment rules are checked by the E26 runs (re-runnable with `tests/oracle/script_kinds/`).
