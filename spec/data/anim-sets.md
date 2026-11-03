# Animation sets and action groups: file formats

Ledger ids: data.animsets.format.001, data.actiongroups.format.001
Tier: exact (structure); the state machine's behaviour is statistical and belongs to phase 5
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Status: format survey. The parsed animation sets and action groups are not reachable from Lua on the server (no
script object or getter exposes them), so no oracle dump confirms these rules; they come from reading the install's
files as data and, for the inheritance rules X1 to X6, from the decompiled source (class E, no oracle confirmation:
extra review). How the game evaluates states, conditions and blends while characters move is not specified here; it
needs behavioural measurements (phase 5). Provenance: `spec/PROVENANCE.md`, entry `spec/data/anim-sets.md`.

## Files

A1. `media/AnimSets/` holds one folder per animation set (28 folders, such as `player`, `zombie`,
    `zombie-crawler`, `player-vehicle`, `player-avatar`, `player-editor`, `mannequin`, `animal-editor` and one per
    animal kind, and 12 files: `base.xml`, `Defaults.xml`, `Master_Bones.xml`, `Master_Variables.xml` and eight
    `<set>.xml` files with root `animSet`). Inside a set folder, each sub-folder is an animation state and each XML
    file in it is an animation node (root `animNode`): 2961 node files, 8 `animSet` files, 2 `KeyPairs`, 1
    `Defaults`. `base.xml` is empty (0 bytes) and is not a valid XML document.
A2. `media/actiongroups/` holds one folder per action group (28: the same character kinds, plus `deerdead`). Each
    has `actionGroup.xml` (root `actiongroup`: an `initial` state name and editor-only `commentBlock` elements),
    optionally `defaultTransitions.xml` (root `transitions`, a list of `transition`), and one sub-folder per action
    state. A state folder holds `<state>.xml` (root `ActionState`; 476 files), `to_<target>.xml` files (root
    `transition`; 2511 files), and optionally `childTags.xml` (root `childTags`, 49) or a `tags` file (32).
A3. Mods add or replace files at the same relative paths in their own `media/AnimSets` and `media/actiongroups`
    (the oracle runner creates these folders in its scratch mod because the game looks for them; source only).
A4. The single `media/animstates` file and the two `testanimstates*.xml` files are not read by these rules
    (not specified).

## XML inheritance (all these files)

X1. A root element with an `x_include` attribute takes, before its own child elements, the child elements of the
    included file's root, when that root has the same tag (6 stock uses, in action groups). The path is relative to
    the including file unless it is a file id.
X2. A root element with an `x_extends` attribute is resolved against the extended file (itself resolved first, so
    chains work; 1898 stock uses, all in animation sets). The path is relative to the extending file.
X3. Resolving an element against its parent element: attributes are the parent's, with each attribute the child also
    has replaced by the child's value, and the child's new attributes added after them.
X4. Child elements are matched by tag and key: the key is the `x_name` attribute when it is not blank, otherwise the
    element's position among the parent's children of the same tag (0, 1, 2, ...). A child element with a matching
    parent element is resolved against it (X3, X4 recursively); one without a match is appended after the parent's
    elements. Parent elements without a match stay, in their place.
X5. An element whose content is only text (no child elements, not just white space) replaces the parent's element
    whole.
X6. Hence in an extending node, an empty `<m_Transitions />` keeps the parent's first transition unchanged, and later
    `m_Transitions` elements refine the parent's second, third, ... by position (the stock `aim_1handed.xml`
    pattern).

## Animation node fields (identifiers and counts in the stock files, after nothing is resolved)

`m_Name` 6713, `m_AnimName` 3731, `m_Conditions` 4677 (with `m_Name`, `m_Type`, `m_Value`; `m_Type` values: STRING
2303, BOOL 1263, OR 383, LESS 43, GTR 37, EQU 15, NEQ 6, STRNEQ 2, numbers 2 and 3 (6), absent 619), `m_Events` 2018
(`m_EventName`, `m_Time`, `m_TimePc`, `m_ParameterValue`), `m_Transitions` 1108 (`m_Target`, `m_blendInTime`,
`m_blendOutTime`, `m_speedScale`, ...), `m_SubStateBoneWeights` 9537 (`boneName`, `weight`, `includeDescendants`),
`m_2DBlends` 1110 and `m_2DBlendTri` 261 (`node1`..`node3`, `m_XPos`, `m_YPos`), `m_BlendTime`, `m_BlendOutTime`,
`m_SpeedScale`, `m_Looped`, `m_SyncTrackingEnabled`, `m_DeferredBoneName`, `m_deferredBoneAxis`, `m_Priority`,
`m_EarlyTransitionOut`, `m_maxTorsoTwist`, `m_Scalar`, `m_Scalar2`, `m_isRagdoll`, ragdoll timing keys,
`m_ConditionPriority`. Attributes: `x_name` 6689, `x_extends` 1898, `referenceID` 349.

## Action group fields

Transitions: `transitionTo` (target state) 2928, `conditions` 2963 holding `isTrue` 2738 and `isFalse` 1427 (a
variable name), `compare` 418 (attributes `a`, `op` = `==` 191 or `!=` 227, `b`), `eventOccurred` 330,
`eventNotOccurred` 4, `lessEqual` 19, `less` 2, `gtr` 2, `gtrEqual` 2, `notEquals` 1; per transition `asSubstate`
145, `conditionPriority` 57, `transitionOut` 44. States: `bounds` (editor only), `isSubState` 26,
`isSometimesSubState` 3, `isGrapplerState` 2, `variables > var` 14 (attributes `key`, `type`), `tag` 207.

## What is left (proposed)

- An engine reader for both trees with X1 to X6, checked by a structural harness once a way to observe the resolved
  tree exists (none on the server; question in `spec/QUESTIONS.md`).
- State machine semantics (which transition fires, substates, condition evaluation, blending): statistical
  behavioural specs in phase 5, measured on characters through the oracle.

## Lua-visible API

None for the parsed data. Characters expose animation variables to Lua (`setVariable`, `getVariableString`,
`getVariableBoolean`, ...); not specified here.

## Harness

None yet (see "What is left").
