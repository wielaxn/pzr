# Animation sets and action groups: file formats

Ledger ids: data.animsets.format.001, data.actiongroups.format.001
Tier: exact (structure); the state machine's behaviour is statistical and belongs to phase 5
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Status: format survey, and the XML inheritance rules (X1 to X6) confirmed by oracle experiment E55 in their general
form. The parsed animation sets and action groups themselves are not reachable from Lua on the dedicated server (the
script objects are not exposed; the only visible trace is the action state name of a character, `getActionStateName()`
and `getCurrentActionContextStateName()`, which a zombie object created in Lua on the server has: `idle`). The
inheritance routine is one routine that every XML file of the game goes through (animation set nodes, action group
files, the street file, the world map file and more), and one of those, `streets.xml`, is observable on the server
(its streets become Nav zones). E55 used it to confirm X1 to X4 exactly; X5 and X6 and the file-id form of a path are
source only. What stays unconfirmed: that the animation set and action group readers feed their files through that
routine (source: both do, by the same call), and the evaluation of states, conditions and blends (phase 5). A client
oracle (`getAnimationDebug()` on a character shows the active node names and track names) could confirm node
selection with scratch mod animation sets; it was not run in this pass (the client lock was in use). Provenance:
`spec/PROVENANCE.md`, entry `spec/data/anim-sets.md`.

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

One routine reads every XML file of this kind: it parses the file, applies `x_include`, then `x_extends`, and hands the
resulting tree to the reader. Source: the routine's behaviour confirmed by E55 for X1 to X4 (run
`20261104T042833Z-9ad198`, `tests/oracle/maps/check_xml_inherit.py`, reference `tools/oracle/pzxml_inherit.py`: the five
Nav zones of a street file that uses include, extends of the included file, positional and named matching and appended
elements equal the prediction in name order, position, length and width), the rest source only.

X1. Path forms. The value of `x_include` or `x_extends` is either a file id (a GUID of `media/fileGuidTable.xml`, the
    same table that maps clothing files; recognised when the table holds it) or a path relative to the file that names
    it. A path is never relative to the install root. Source: E55 (relative paths); the file-id form source only.
X2. Order. The file is parsed; then its root's `x_include` is applied (a); then the root's `x_extends` (b), reading
    the root as it is after (a). (a) The included file is itself parsed completely first (its own include, its own
    extends); if its root has the same tag as the including root, its child elements are inserted before the including
    root's own first child, in their order, as copies; the including root keeps its own attributes. An included root
    with another tag adds nothing. (b) The extended file is parsed completely first; then the including root is
    resolved against it by X3 to X5. Both attributes together are allowed: include, then extend. Source: E55 (a file
    that includes a file that itself extends a third, with its own extends: the included children took part in the
    positional matching of the extending step, as first elements).
X3. Resolving an element against its parent element: the result has the child's tag; its attributes are the parent's
    with every attribute the child also has replaced by the child's value (in place), then the child's new attributes
    after them. Text of either element is dropped; only child elements are kept. Source: E55.
X4. Child elements are matched by tag and key. The key of an element is its `x_name` attribute when that is not blank,
    else its position among the siblings with the same tag, counted from 0 (named siblings count; two siblings with the
    same `x_name` count once). A child without `x_name` matches the parent's element of the same tag at the same
    position, whether or not that parent element has an `x_name`; a child with `x_name` matches only the parent's
    element of the same tag with the same `x_name` (a parent element without one is never found by name). A matched
    pair is resolved by X3 to X5 and takes the parent's place; a child with no match is appended after all the parent's
    elements, in the child's order; parent elements without a match stay, in their order. The element a later child
    finds by name is the one already resolved by an earlier child. Source: E55 (the unnamed included child at position
    1 replaced the named parent element at position 1; a named child found it afterwards and resolved against the
    result; unmatched children came last in order).
X5. An element whose content is only text (it has no child element and its text is not blank) replaces the matched
    parent element whole: the parent's attributes and children do not carry over, and neither do its own. An element
    with only blanks, or with no content, is not text only; it is resolved by X3, X4 (an empty element inherits all of
    its parent's attributes and children). Source only.
X6. Hence in an extending node, an empty `<m_Transitions />` keeps the parent's first transition unchanged, and later
    `m_Transitions` elements refine the parent's second, third, ... by position (the stock `aim_1handed.xml`
    pattern). Source only (the positional rule is E55's).

Edge cases: a parse error in an included or extended file fails the whole file (a logged error, the reader sees
nothing); a cycle of includes or extends does not end (a crash guard is the reader's concern, mods-layout E4 shows the
same family). Source only.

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

## How the action group files are read

G1. A group is the folder `actiongroups/<name>`. Its `actionGroup.xml` gives the `initial` state name. Each sub-folder
    is a state of that name. Every `.xml` file in a state folder (compared ignoring case, sorted by file name with the
    English collation) is read as one of: root `ActionState` (flags `isGrapplerState`, `variables > var` entries with
    `key`, a type), root `transitions` or `transition` (the transitions it lists are appended to the state's list; a
    transition whose target is the state itself is dropped with a warning), root `tags` or `childTags` (tag lists
    joined to the state's). Another root is ignored with a warning. After all files the state's transitions are
    sorted by their condition priority (stable). The file names (`to_<target>.xml`, `transitions.xml`) do not matter.
    The six stock `x_include` uses (group `deerdead`, files `transitions.xml` of six states, each
    `x_include="../defaultTransitions.xml"`) therefore add the group's default transitions to those states. Source
    only (state evaluation: phase 5).
G2. The same read applies to every mod folder at the same relative path; a mod file with the same name replaces the
    stock file (mods-layout).

## What is left

- An engine reader for both trees with X1 to X6 is checked with the street file the way E55 does (any file that uses
  `x_include`, `x_extends` and `x_name` resolves to the tree of the reference `tools/oracle/pzxml_inherit.py`); the
  trees of the animation sets and action groups themselves have no oracle view (no harness): the harness is the
  structural counts of this spec on the stock files (the reader must resolve all 2,961 node files and 2,511
  transition files without an error).
- State machine semantics (which transition fires, substates, condition evaluation, blending): statistical
  behavioural specs in phase 5. The server shows the action state name of a zombie object and, with a scripted client,
  the active node names (`getAnimationDebug()`); both are the observables for that work.

## Lua-visible API

None for the parsed data. Characters expose animation variables to Lua (`setVariable`, `getVariableString`,
`getVariableBoolean`, ...) and the action state name (`getActionStateName()`, `getCurrentActionContextStateName()`,
`getPreviousActionContextStateName()`); `getAnimationDebug()` returns a text with the animation set and state name,
the live node names and the track names with their weights. Not specified here.

## Harness

E55 for the inheritance (`tests/oracle/maps/make_xml_inherit_mod.py`, `e55_streets_probe.lua`,
`check_xml_inherit.py`). No harness for the trees themselves (see "What is left").
