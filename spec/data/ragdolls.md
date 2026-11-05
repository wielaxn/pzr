# Ragdolls and physics hit reactions

Ledger ids: data.ragdolls.parse.001, data.physics.hitreactions.001        Tier: exact (reading and lookup); the physics that
consumes the values is not specified here
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

Written by a spec writer who read the decompiled source (class E) for the two readers, then checked every reading rule
that can be seen from Lua with an oracle experiment (E31: 229 expectations, 0 differences after one correction recorded in G6). **Neither kind has a Lua
view of its values**: the game keeps them in lists that no Lua function reaches; Lua sees only the script object (name,
bodies, version, enabled flags) and only for scripts that are in the script table. Everything E31 could measure is
therefore a registration fact: a script whose reading fails is removed from the table, a disabled one is left out, any
other can be looked up by name. Rules that are not visible that way (which list a block goes to, the order of the
lists, the lookup of impulses) are marked **source only**. Provenance entry: `spec/PROVENANCE.md`
(`spec/data/ragdolls.md`). Shared formats: [item-scripts](item-scripts.md) "Grammar", [craft-recipes](craft-recipes.md)
P1 (generic block rules) and O1 (hash order); the kinds' place in the survey: [script-kinds](script-kinds.md);
[small-kinds](small-kinds.md) D1 pointed here.

## Files in the install

F1. `media/scripts/ragdolls/` holds four files, `generated/physics/physics_hit_reactions.txt` one. Stock blocks, all in
    module `Base`:

    | File | Blocks | Name pattern | Keys per block |
    |---|---|---|---|
    | `ragdoll_bodydynamics.txt` | 11 | `BODYPART_<PART>_bodydynamics` | `part`, `linearDamping`, `angularDamping`, `deactivationTime`, `linearSleepingThreshold`, `angularSleepingThreshold`, `friction`, `rollingFriction` |
    | `ragdoll_bodypartinfo.txt` | 11 | `BODYPART_<PART>_bodypartinfo` | `part`, `calculateLength`, `radius`, `height`, `gap`, `shape`, `mass`, `offset` |
    | `ragdoll_constraints.txt` | 10 | `JOINT_<JOINT>_constraint` | `joint`, `constraintType`, `constraintPartA`, `constraintPartB`, `constraintAxisA`, `constraintAxisB`, `constraintPositionOffsetA`, `constraintPositionOffsetB`, `constraintLimit` (no `constraintLimitExtended`) |
    | `ragdoll_anchors.txt` | 34 | `<BoneName>_anchor` | `bone`, `bodyPart`, `reverse`, `original`, `enabled` |
    | `physics_hit_reactions.txt` | 10 | an ammo type or an item name | eleven `impulse_<part>` then eleven `upwardImpulse_<part>` |

F2. Index tables, read from the stock names and values (every stock block agrees; class A):
    * **Body parts** (`part`, `bodyPart`, the impulse order): 0 pelvis, 1 spine, 2 head, 3 left upper leg, 4 left lower
      leg, 5 right upper leg, 6 right lower leg, 7 left upper arm, 8 left lower arm, 9 right upper arm, 10 right lower
      arm; 11 is "no body part" (count). The stock names are `BODYPART_PELVIS`, `BODYPART_SPINE`, `BODYPART_HEAD`,
      `BODYPART_LEFT_UPPER_LEG`, `..._LOWER_LEG`, `BODYPART_RIGHT_UPPER_LEG`, ..., `BODYPART_RIGHT_LOWER_ARM`; the
      hit-reaction keys use the same order with the words lower case (`impulse_left_upper_leg`).
    * **Joints** (`joint`): 0 pelvis-spine, 1 spine-head, 2 left hip, 3 left knee, 4 right hip, 5 right knee, 6 left
      shoulder, 7 left elbow, 8 right shoulder, 9 right elbow (stock names `JOINT_PELVIS_SPINE`, `JOINT_SPINE_HEAD`,
      `JOINT_LEFT_HIP`, ...). Each stock constraint joins the body parts it names: hips join 0 and the thigh (3, 5), knees
      the thigh and the calf (3-4, 5-6), the spine joins 0 and 1, the neck 1 and 2, shoulders 1 and the upper arm, elbows
      the upper and lower arm.
    * **Bones** (`bone` of an anchor, 35 skeleton names): 0 `Dummy01`, 1 `Bip01`, 2 `Bip01_Pelvis`, 3 `Bip01_Spine`,
      4 `Bip01_Spine1`, 5 `Bip01_Neck`, 6 `Bip01_Head`, 7 `Bip01_L_Clavicle`, 8 `Bip01_L_UpperArm`, 9
      `Bip01_L_Forearm`, 10 `Bip01_L_Hand`, 11 `Bip01_L_Finger0`, 12 `Bip01_L_Finger1`, 13 `Bip01_R_Clavicle`, 14
      `Bip01_R_UpperArm`, 15 `Bip01_R_Forearm`, 16 `Bip01_R_Hand`, 17 `Bip01_R_Finger0`, 18 `Bip01_R_Finger1`, 19
      `Bip01_BackPack`, 20 `Bip01_L_Thigh`, 21 `Bip01_L_Calf`, 22 `Bip01_L_Foot`, 23 `Bip01_L_Toe0`, 24
      `Bip01_R_Thigh`, 25 `Bip01_R_Calf`, 26 `Bip01_R_Foot`, 27 `Bip01_R_Toe0`, 28 `Bip01_DressFront`, 29
      `Bip01_DressFront02`, 30 `Bip01_DressBack`, 31 `Bip01_DressBack02`, 32 `Bip01_Prop1`, 33 `Bip01_Prop2`, 34
      `Translation_Data`. Indices 0 to 33 are confirmed by the 34 stock anchor names and `bone` values (zero
      differences); 34 has no stock anchor (source only). The same names are the skeleton the animation files use
      ([anim-sets](anim-sets.md)).
    * **Constraint types** (`constraintType`): stock uses 4 (knees, elbows: a hinge) and 5 (hips, shoulders, spine, neck:
      a cone twist). These are the constraint type numbers of the public Bullet physics library
      (3 point to point, 4 hinge, 5 cone twist, 6 six degrees of freedom; class C: the Bullet header
      `btTypedConstraint.h` of https://github.com/bulletphysics/bullet3). Whether the game accepts other numbers is
      decided by its native library and is not specified.
    * `shape` (body part info): stock uses 0 for every limb and 1 for pelvis, spine and head (a capsule-like and a
      sphere-like collision shape, inferred from the radius and height values; the native library decides).

## Registration (what Lua can see)

G1. A block `ragdoll <Name> { ... }` or `physicsHitReaction <Name> { ... }` is a script of that kind; the name is the
    header text after the kind word, trimmed, with the **exact kind word removed wherever it occurs inside it**
    (script-kinds S6; E31 `Zzragdoll_inner_anchor` is registered as `Zz_inner_anchor`). Both kinds follow the common
    rules of [small-kinds](small-kinds.md) K1 to K3 for names, modules and versions.
G2. The only Lua access is a lookup by name, `getScriptManager():getRagdollScript(name)` and
    `getPhysicsHitReactionScript(name)` (a name may carry a module prefix, `Base.<name>`); there is **no function that lists
    them**, and none for the values. The script object has the base getters of small-kinds K2 (`getScriptObjectName`,
    `getScriptObjectFullType`, `getScriptObjectType` = `Ragdoll` or `PhysicsHitReaction`, `getLoadedScriptBodyCount` = two
    per definition, `getScriptVersion`, `isEnabled`, `isDebugOnly`, `getObsolete` = false). Source: golden
    `scripts_dump` `20261103T185602Z-e9aa9c` (42 ragdolls and 10 hit reactions found by name).
G3. A script is **left out of the table** (a lookup gives nil) when: its `enabled` key has a value that is not `true` in any
    case (a blank value or no key leaves it enabled; `enabled = yes` disables it); or `debugOnly = true` on a build that is
    not in debug mode (a dedicated server and a normal client); or reading any of its definitions fails (G6). The common
    keys compare ignoring case (`Enabled`, `DEBUGONLY` work), keys inside the readers do not (G5). Source: E31 (every
    kind: `enabled = false`, `= yes`, `= TRUE`, blank, `Enabled`, `debugOnly = true`, `= abc`, `DEBUGONLY`).
G4. **The 24 stock anchors that are not in the table** are the ones with `enabled = false` (stock: 24 of 34; the ten
    enabled ones are `Bip01_Pelvis`, `Bip01_Spine1`, the left and right thigh, calf, upper arm and forearm anchors).
    Their values are still read and used (G9). The same flag is also each anchor's own `enabled` value. Source: golden
    (10 found, the 24 others absent); that they are still read is source only.

## Reading a ragdoll block

G5. A ragdoll block is routed by its **name**, by plain text search, case sensitive, in this order, first match wins:
    name contains `_constraint` (constraint), else `_anchor` (anchor), else `_bodypartinfo` (body part info), else
    `_bodydynamics` (body dynamics); a name with none of them reads nothing (it is still registered, E31
    `ZzR_route_plain`). The text may be anywhere in the name: `X_anchors`, `X_constraintY` and `X_bodydynamicsY` route;
    `X_ANCHOR`, `X_Bodydynamics` and `Xanchor` do not; `X_constraint_anchor` is a constraint (the anchor reader never
    sees it), `X_bodypartinfo_anchor` and `X_anchor_bodydynamics` are anchors, `X_bodydynamics_bodypartinfo` is a body part
    info. Source: E31 (14 routing cases, 0 differences, observed through which keys cause a failure).
G6. (quirk Q028) Entries are read with the generic block rules (K1): the last entry before the closing brace is lost without its comma
    (E31: a bad last entry without a comma is harmless in all four routes). **Every other entry is cut at every `=`**
    and the second piece, trimmed, is the value (so `bone = 7 = abc` reads 7 and `bone = abc = 7` fails; a third piece is
    ignored); the key is the first piece, trimmed, **compared exactly, case sensitive** (E31: `Bone = abc` is ignored, `bone =
    abc` fails). An entry with no `=`, or with `=` as its last character (`bone =,`), **fails the whole script** (E31 for
    all four routes); so does a value that cannot be read as the key's type (G7). The entry text is not trimmed before it is
    cut: `reverse = ,` has a blank second piece (a space), which reads as an empty value (false for a boolean, a failure for
    every other type), while `reverse =,` has no second piece and fails (E31 `ZzR_anchor_boolblank`, `..2`). Keys the route does not know are
    ignored, including the keys of the other routes. When reading fails the script is **removed from the table**; if it
    was defined twice, a failure in either definition removes it (E31 `first_bad` and `second_bad` for all four routes).
    Source: E31.
G7. Value types (E31, one failing and one passing form each):
    * **int** (`bone`, `bodyPart`, `part`, `shape`, `joint`, `constraintType`, `constraintPartA`, `constraintPartB`):
      optional sign and decimal digits only, 32-bit range. Fails: `abc`, `1.5`, `7.0`, `0x10`, `1e2`, `1_0`, `7 7`, a blank,
      `2147483648`, `99999999999`. Reads: `7`, `-7`, `+7`, `007`, `2147483647`, `-2147483648`, `  7  ` (outer blanks trimmed).
    * **float** (`radius`, `height`, `gap`, `mass`, the dynamics values, every hit-reaction value): decimal with optional
      sign, fraction, exponent and a trailing `f` or `d` (either case), plus the words `NaN`, `Infinity`, `-Infinity`
      (exact case) and hexadecimal floats with a `p` exponent (`0x1p3`). Fails: `abc`, `1_0`, `1 5`, `1;5`, a blank, `nan`,
      `inf`, `.`, `0x10` (no `p`). Reads: `1.5`, `1.5f`, `1.5d`, `1.5F`, `1e3`, `.5`, `5.`, `+2`, `-0.5`, `  2.5  `, `1e400`
      (an infinity, no failure). The value is a 32-bit float.
    * **boolean** (`calculateLength`, `reverse`, `original`, `enabled` as a field): `true` in any case is true, **anything
      else is false and never fails** (E31: `calculateLength = abc` is fine).
    * **vector of three floats** (`offset`, `constraintAxisA`, `constraintAxisB`, `constraintPositionOffsetA`,
      `constraintPositionOffsetB`, `constraintLimit`, `constraintLimitExtended`): the trimmed value cut at **single spaces**;
      the first three pieces are read as floats, **a fourth and later piece is never read** (`1 2 3 x` reads). Fails: fewer
      than three pieces (`1 2`, `1`, a blank, and tab separators, which make one piece), a blank piece from two spaces in a
      row (`1  2 3`), a bad piece among the first three. Reads: `1 2 3`, `1 2 3 4`, `  1 2 3`, `1 2 3 ` (outer blanks
      trimmed), `1f 2d 3`, `NaN Infinity -Infinity`, `0x1p3 1 2`.
G8. Missing keys leave the field at 0, false, or the zero vector (a block with no entries is valid and reads all zero,
    source only; E31 confirms such scripts are registered). A key given twice keeps the last value. Source only.

## What the readers keep (source only, no Lua view)

G9. The game keeps four **global lists**, one record per *successful reading of one definition*, whatever the script's
    enabled state later is:
    * constraint: `joint`, `constraintType`, `constraintPartA`, `constraintPartB`, `constraintAxisA`, `constraintAxisB`,
      `constraintPositionOffsetA`, `constraintPositionOffsetB`, `constraintLimit`, `constraintLimitExtended` (the last four
      vectors default to zero);
    * anchor: `bone`, `bodyPart`, `reverse`, `original`, `enabled` (this `enabled` is the block's own entry; a blank or
      absent entry is false, so an anchor with no `enabled` entry is **not** enabled);
    * body part info: `part`, `calculateLength`, `radius`, `height`, `gap`, `shape`, `mass`, `offset`;
    * body dynamics: `part`, `linearDamping`, `angularDamping`, `deactivationTime`, `linearSleepingThreshold`,
      `angularSleepingThreshold`, `friction`, `rollingFriction`.
    A definition that fails adds no record (the record is added after the last entry is read), but an earlier good
    definition of the same name has already added its own; a script defined twice therefore adds two records, one
    per definition (the second does not replace the first). Disabled scripts (G3, G4) still add their records. Records
    are never merged by `part`, `joint` or `bone`: two records for the same part both exist.
G10. **List order** is the order the scripts are visited at load: modules in the order they were first met, and within a
    module the hash order (craft-recipes O1) of *all* the module's ragdoll block names (every `ragdoll` block counts toward
    N, including disabled, failing and unrouted ones). Stock: N = 66, T = 128. Records of one list are the blocks of its
    own route in that order. Stock first entries: body dynamics `BODYPART_LEFT_UPPER_ARM`, body part info
    `BODYPART_RIGHT_LOWER_ARM`, constraints `JOINT_RIGHT_KNEE`, anchors `Bip01_R_Finger0` (computed with the O1 formula
    over the 66 names, `tests/oracle/script_kinds/check_ragdolls.py`). Names that share a bucket are met in file order, and the only ties inside one list are between blocks of one file, so
    the order of each list is fixed (the checker prints the 14 ties, all across different lists or in one file). Source only for the
    order; the O1 formula is oracle-verified for other kinds. A mod that adds a ragdoll block in module `Base` changes N and so can reorder
    the stock records.
G11. **Where the lists are used** (source only). On a **client**, after all scripts are loaded, the four lists are handed to
    the physics library as flat arrays of floats, one row per record in list order: constraint 22 floats (joint, type,
    part A, part B, then the six vectors in the order axis A, axis B, offset A, offset B, limit, extended limit), anchor 5
    (bone, body part, reverse as 0/1, original as 0/1, enabled as 0/1), body part info 10 (part, calculate length as 0/1,
    radius, height, gap, shape, mass, offset x y z), body dynamics 8 (part, then the seven values in the key order of F1).
    A **dedicated server** reads the scripts and fills the lists but uploads nothing. Beyond the upload, the game uses
    exactly one record from the lists: when a ragdoll character is created, the **first body dynamics record** (G10)
    supplies the damping, deactivation, sleeping threshold and rolling friction values of the "touching a vehicle" state,
    with the friction replaced by the fixed value 0.4 (a constant of the game's code, not of the data; source only, no
    oracle). The anchors, constraints and part infos are consumed only by the native physics library. Specifying
    their physical effect is left to the physics step (native-subsystems: the library is replaced by our own physics).
    The meaning of `calculateLength`, `original`, `reverse`, `gap` and the constraint limit vectors is not observable
    from Lua and is not specified.

## Physics hit reactions

P1. `physicsHitReaction <Name> { impulse_<x> = <float>, ..., upwardImpulse_<x> = <float>, ... }`. Registration, names and
    versions are G1 to G3. A block is read as follows (E31: 27 cases, 0 differences):
    * An entry is read as in G6 (cut at every `=`, last entry without a comma lost, an entry without a value or without
      `=` fails the script, a bad float fails it). **Keys are not looked up by name**: an entry whose key **contains the text
      `impulse_`** (lower case; anywhere, so `upwardimpulse_head` and `myimpulse_x` count) is the next *forward* value, tried
      first; otherwise an entry whose key contains `upwardImpulse_` (exact case) is the next *upward* value; any other key
      is ignored (`Impulse_head = abc` is harmless).
    * The n-th forward value goes to body part n-1 of F2 in order of appearance, whatever the rest of the key says; the same
      for the upward values. The tail of the key (`head`, `left_upper_leg`) is decoration. Values given fewer than eleven
      times leave the remaining parts at 0. **A twelfth forward or twelfth upward value fails the script** (11 pass, 12
      fail). A key containing both texts counts as forward.
    * A definition that fails adds no record; a script defined twice adds one record per good definition (G9 applies),
      so the second definition does not modify the first, it is a second record with its own values.
    Source: E31.
P2. **What a block is about** (source only): the block name is first looked up as an ammo type (the id text `bullets_556`
    means the ammo type `base:bullets_556`; the registered ammo types are `bullets_3030`, `bullets_308`, `bullets_357`,
    `bullets_38`, `bullets_44`, `bullets_45`, `bullets_556`, `bullets_9mm`, `cap_gun_cap`, `shotgun_shells`, and weapons
    name theirs with the `AmmoType` item key, `base:bullets_556`). When the name is not an ammo type it names an *item* and
    is resolved to the item's full type by the item rules (a name with a dot is kept; otherwise the module's item, then
    any module's item, else `???.<name>`, which matches nothing). Stock: the seven blocks `bullets_308`, `bullets_38`,
    `bullets_44`, `bullets_45`, `bullets_556`, `bullets_9mm`, `shotgun_shells` are ammo types; `Aerosolbomb` and
    `PipeBomb` are items (`Base.Aerosolbomb`, `Base.PipeBomb`, the `PhysicsObject` of the stock bombs); `bullets_223` is
    neither an ammo type nor an item and never matches. The ammo types 3030, 357 and cap gun cap and the
    other stock physics objects (`Firecracker`, `FlameTrap`, `Molotov`, `NoiseTrap`, `SmokeBomb`) have no block, so they
    get the defaults of P4. Items must be loaded before the hit reaction (they are: items load first).
P3. Records are kept in one global list in the same visiting order as G10 (modules, then hash order of the hit-reaction
    names; stock N = 10, T = 16: `shotgun_shells`, `bullets_38`, `bullets_223`, `bullets_9mm`, `bullets_45`,
    `bullets_556`, `PipeBomb`, `bullets_44`, `Aerosolbomb`, `bullets_308`, computed by `check_ragdolls.py`). The scripts
    cannot switch the override flag or set the override values on (they are fixed at "off", 80 and 40).
P4. **Lookup** (source only): for a body part and either an ammo type or an item type, the **first** record (list order)
    for that ammo type, or, for an item type, whose resolved item type text equals the weapon's `PhysicsObject` text
    exactly, gives `impulse[part]` (forward) and `upwardImpulse[part]` (upward). With no record the forward value is
    **80** and the upward value **40**. The fixed numbers 80 and 40 are constants of the game's code (source only).
P5. **When it is used** (source only): when a character is hit by a firearm bullet, with the client option
    `UsePhysicsHitReaction` on (default true; ignored on dedicated servers and multiplayer clients, where it is off) and the
    debug switch for it on (default true). The weapon's ammo type is used when it has one; otherwise only an *explosive*
    weapon is used, with its `PhysicsObject`; any other weapon applies no impulse. The impulse on the hit body part is the
    horizontal unit direction from the attacker to the target times the forward value, plus the upward value as the
    vertical part (an explosive uses the blast target square instead of the attacker's position). Nothing here is
    visible on a server; this is for the client physics.
P6. The server option `UsePhysicsHitReaction` (default false) exists and is read by the server for zombies hit by shots in
    multiplayer; its effect is not specified here.

## Stock counts

C1. 66 ragdoll blocks (11 + 11 + 10 + 34), 10 hit reaction blocks; keys per block as in F1; no stock block uses
    `constraintLimitExtended`, `useImpulseOverride`, or any key not in F1; every stock hit-reaction block has exactly
    eleven forward and eleven upward values in the order of F2. Counted from the files (class A). The 42 table entries and
    the 10 hit-reaction entries match the golden `scripts_dump`.

## Harness

`data_scripts` kinds `ragdoll` and `physics_hit_reaction` (base getters; looked up by the names the runner reads from the
scripts). For the values the engine side has no oracle; the checks are the E31 registration table (`e31.py --check`,
experiment scripts generated into `tests/oracle/script_kinds/scripts/e31_ragdolls.txt` and `e31_hitreactions.txt`, run
as mod `T40`, runs `20261103T200447Z-c4dc0f` (ragdolls; the first run `20261103T200055Z-3a77a8` lacked the three blank-boolean cases) and `20261103T200122Z-058ff1` (hit reactions)) and the order
computation of `check_ragdolls.py`. An implementer's reader must reproduce, for the E31 scripts, exactly the set of
names that are present.
