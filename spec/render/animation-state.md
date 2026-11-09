# Animation state machine: action states, animation sets, nodes, blends, events

Ledger ids: anim.state.action.001, anim.state.select.001, anim.state.layers.001, anim.state.blend.001, anim.state.transition.001,
anim.state.events.001, anim.state.speed.001, anim.state.turn.001
Tier: exact for the data facts (every file of the install counted) and for the weight ramp; the selection, transition and event rules are
**source only** unless a trace is named (animation-api.md lists what a Lua script can read: the action state, the animator's state, every live
track with time and weight)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/animation-state.md". File formats: [anim-sets](../data/anim-sets.md) (XML, inheritance, counts).
Clips and pose maths: [animation-clips](animation-clips.md). What the states mean for play (movement, combat): [movement-combat](../sim/movement-combat.md),
`spec/sim/player-*` (written by the player spec session; this spec owns only how states are drawn and animated).

Counts below are from `media/AnimSets` and `media/actiongroups` of the install, taken with small scripts over the raw XML (no inheritance
resolved, so they count what the files write; tool: the one-liners recorded in `tests/oracle/anim/README` are the `check_formats.py` family; the numbers
are stable across the two reading passes of this session).

## Behaviour

Every character has two cooperating machines. The **action state machine** (files in `media/actiongroups/<kind>/`) says what the character is
doing (idle, walking, attacking, falling, climbing) from its flags and variables; it is evaluated every update. The **animator** (files in
`media/AnimSets/<kind>/`) turns the current action state, with the variables, into clips: the action state names an animation state of the same
name; the animation state holds nodes, each with conditions on the variables; the nodes that pass play their clips with fades, and the fade
between two nodes can play a transition clip of its own. Events at given moments of a clip call back into the game (footsteps, the moment a
swing hits, setting variables). The result is the set of tracks that animation-clips AC11 to AC14 mix into a pose, and the root motion that
moves the character (AC15, AC16).

## Which sets exist, which character uses which

AS1. Animation set folders (28) and action group folders (28) of the same names: `player`, `player-vehicle`, `player-avatar`, `player-editor`,
     `zombie`, `zombie-crawler`, `mannequin`, `animal-editor` and one per animal kind (`buck`, `chick`, `cockerel`, `cow`, `cowcalf`, `doe`, `ewe`,
     `fawn`, `hen`, `lamb`, `mouse`, `pig`, `piglet`, `rabbit`, `rabkitten`, `raccoon`, `ram`, `rat`, `turkey`, `turkeypoult`), plus the action
     group `deerdead`. Node files per animation set (all folder depths, 2,961 in all, `check_animsets.py`): `player` 1,845, `zombie` 411, `player-vehicle` 168, `zombie-crawler` 40, animals 19 to 30 each,
     `player-avatar` 9, `mannequin` 8, `player-editor` and `animal-editor` 2 each. Source: data.
AS2. Choice of set: a player uses `player`, and `player-vehicle` while it sits in a vehicle (the set switches when the vehicle state changes); a
     zombie uses `zombie`, and `zombie-crawler` while it crawls (the action group is exchanged with it); an animal uses the set named by its
     animal definition (`animset` of the definition, `cow` if it has none); the editor and avatar sets are for the character preview widgets.
     Source only.
AS3. The male and the female character play the same set and the same `Bob_` clips; the model (female or male mesh) is the only difference. Evidence:
     no node of the `player` or `zombie` sets names a `Kate_` clip (the five `Kate_` names in the sets belong to mannequin nodes), and both body
     meshes list `animationsMesh = Human` in their model script (`media/scripts/generated/models_characters.txt`). Source: data.

## The action state machine (what state the character is in)

AS4. Per update, with the current state and its list of transitions (in file order, then stable-sorted by their condition priority, anim-sets G1):
     (a) the first transition that is not marked `asSubstate`, whose conditions all pass and whose target state exists, makes its target the
     current state (only one such change per update); (b) then every `asSubstate` transition whose conditions pass tries to add its target as a
     child (sub) state of the current state. A target that does not exist or is empty is a logged warning. Source only.
AS5. A **child state** can sit under a parent only when the parent's `childTags` and the child's `tags` share a tag (a state with no `childTags`
     has no children; a state is never its own child; 49 states have child tags, 207 `tag` entries). A child is inserted in the list so that
     each state in the list can hold the next one. When the current state changes, children the new state cannot hold are removed. Each child's own
     transitions are evaluated every update: a passing `transitionOut` removes the child; a passing transition to another state replaces the child
     by it when the parent can hold it, otherwise, if the transition says `forceParent`, makes that state the parent (children re-checked).
     A `transitionOut` on a normal state returns to the state the character was in before (a history of the last 5 states; a mismatch clears the
     history with an error). Source only.
AS6. Transition conditions (all must pass): `isTrue`/`isFalse` (the named variable equals true/false), `compare a=... op=... b=...` with
     `==`, `=`, `!=`, `<>`, `<`, `>`, `<=`, `>=` and the shorthands `gtr`, `less`, `equals`, `notEquals`, `lessEqual`, `gtrEqual`, `eventOccurred`
     and `eventNotOccurred` (an animation event of that name, optionally of a given state, came during this update), and `lua` (a call to a Lua
     function that answers true or false). Counts in the install: `isTrue` 2,738, `isFalse` 1,427, `compare` 418, `eventOccurred` 330, `lessEqual` 19,
     `less` 2, `gtr` 2, `gtrEqual` 2, `notEquals` 1, `eventNotOccurred` 4. Operands: a number (`12`, `-1.5`, `0,5`: a comma in the digits is
     skipped), `true`/`yes`, `false`/`no`, a quoted string, or a bare word that is a variable name (left side only for a lookup on the compare form).
     When both sides are numbers they compare as numbers; two strings compare in text order; a variable that does not exist equals an empty
     string and a false flag. Source only.
AS7. The three variables that appear most in the action transitions are `bOnFloor` 620 times, `bDead` 512 and `hasHitReaction` 320; the full
     list (132 variables) is printed by `tests/oracle/anim/check_animsets.py` (JSON under `.local/golden/anim/animsets.json`). Source: data.
AS8. When the action state or its child list changes, the animator is told (state name and the child names). The root layer takes the state;
     each child state becomes a **sub-layer** (layer 1, 2, ...) that holds the child's nodes, kept in the order of the child list. A sub-layer that
     loses its state fades out through its nodes' blend-out times and is removed when its tracks have ended. When no state was ever set, the animator
     starts in the state `Idle`. Source only.

## Choosing nodes in a state (tier: exact for the data, source only for the rule)

AS9. A node file has: `m_Name`, `m_AnimName` (the clip name; also the clips of the blend field and `m_AlternateAnims`), conditions, blend times, speed,
     looping, events, transitions, bone weights, root-motion bone (animation-clips AC15), twist. Defaults when absent: priority 5, condition priority
     0, looped **true** (537 stock nodes say `false`, 5 say `true`), blend time 0, blend-out time -1 (use the blend-in time), speed scale `1.00`,
     max torso twist 15 degrees, deferred bone `Translation_Data` with axis `Y`, root-motion movement on, deferred rotation off with scale 1,
     sync tracking on, `m_StopAnimOnExit` false, `m_EarlyTransitionOut` false (105 stock nodes true), `m_AnimReverse` false (6 true), random advance
     fraction 0, speed random multipliers 1 and 1. Source: data (frequencies) and class E (defaults).
AS10. A node is **abstract** when it names no clip, no alternate clip and no blend field (and is not a ragdoll node); abstract nodes are only
      templates for `x_extends` and are never chosen. A ragdoll node (`m_isRagdoll`) gets the extra condition `canRagdoll == true` added at load.
      Source only.
AS11. **Selection.** The state's playable nodes are kept sorted so that a larger `m_ConditionPriority` comes first and, at equal priority, the
      node with **more conditions** comes first. Every update the list is walked from the front: the first node whose conditions pass becomes the
      best node and is active; the walk goes on only over the following nodes of the **same** priority and number of conditions, each of which
      that passes is also active (so two equal nodes can play together); the walk stops at the first node that is lower. Conditions are tested in
      order; `OR` entries split them into groups (a group passes when all its tests pass; the node passes when any group passes). Condition types:
      `STRING` (the variable's text equals the value ignoring case), `STRNEQ`, `BOOL`, `EQU`, `NEQ`, `LESS`, `GTR` (numeric), `ABSLESS`, `ABSGTR`
      (absolute value), `OR`; a missing variable counts as the empty text: `STRING` passes when the node's value is empty, `STRNEQ` passes when the value is not empty, `BOOL` passes when the value is
      false, and every numeric test fails. Stock counts (node and transition conditions, `check_animsets.py`): `STRING` 2,302, `BOOL` 1,263, `GTR` 37, `LESS` 35, `EQU` 15, `NEQ` 6, `STRNEQ` 1, 89 conditions
      with no type (read as `STRING`), and 6 conditions whose type text is the number 2 or 3 (an invalid type: read as `STRING`; `OR` entries are conditions too, 383 in the file counts of anim-sets.md). The text `$this` or `$source` in a value is replaced by the
      node's own name, `$target` (transitions only) by the target node's name. While the variable `AnimLocked` is true the active set does not
      change. When no node passes, a "no condition passes" signal goes out once until a node passes again. Source: class E (rule), data (counts).
AS12. The most used condition variables in nodes (all sets; 177 distinct names, case-insensitive): `Weapon` 1,124, `Ext` 333, `SitOnGround` 204, `PerformingAction` 173, `Sneaking` 129,
      `IdleAction` 105, `FromBehind` 81, `bMoving` 67, `AnimalRunning` 60, `bFalling` 55, `ZombieWalkType` 53, `TargetTwist` 47, `TrailerAnimation` 43, `FallSpeedSeverity` 41,
      `SittingOnFurniture` 36, `isMoving` 35, `HitReaction` 34, `FoodType` 34, `bIsGrappling` 27, `bDoContinueGrapple` 27, `isTurning90` 27, `CriticalHit` 26, `bLandLightMask` 26, `aim` 25,
      `FallOnFront` 24, `AttackType` 24, `isTurningAround` 23 (the complete list is printed by `check_animsets.py`). The variables are character variables: some are set by the game's state code each update, some by Lua with
      `setVariable`, some by animation events (AS20). Their meaning belongs to the gameplay specs. Source: data.

AS13. **Fade of a node.** A node that becomes active starts at weight 0 and rises over its blend-in time (`m_BlendTime`; if a transition applies, see
      AS14); a node that stops being active falls over its blend-out time (`m_BlendOutTime`, or the blend-in time when it is -1, or the
      transition's value) and is removed when it is not active, its weight is at most 0.01 and no transition clip of it is still audible. The weight is
      the ease curve of animation-clips AC13 of the fraction `elapsed / blendTime`; a blend time of 0 jumps at once. The fade clock is the update's
      frame time (not scaled by the node speed). **Measured shape of the ease function** by calling the game's own function in the stock server:
      table AS-E below. Blend times in the install (the nodes that write `m_BlendTime`, `check_animsets.py`): 0.20 s 661, 0.40 s 155, 0.10 s 146, 0.50 s 57, 0.30 s 54,
      0.75 s 34, 0.25 s 25, 0.35 s 16, 0.15 s 16, 0.05 s 12, 0.32 s 12, 0.70 s 11, 1.00 s 4; `m_BlendOutTime` writes: 0.50 s 76, 0.40 s 48, 0.20 s 44, 0.60 s 23, 0.70 s
      22, 0.30 s 15, -1 13, 0.25 s 12, 0.00 s 11, 0.10 s 10. Source: class E (rule), oracle (ease table), data (values).
AS14. **Transitions.** When in one update a node B becomes active and a node A leaves (was active, now is not), the transition list of A is searched
      from the top for the first entry whose `m_Target` equals B's name (ignoring case) and whose conditions pass (the conditions may use `$source`
      and `$target`). Several (A, B) pairs across layers are all searched. An entry without target is the node's "transition out" and gives A's
      blend-out time. If an entry is found:
      (a) with a clip (`m_AnimName`): a transition track plays that clip once at speed `m_speedScale` (the target node's speed when absent) with A's
      bone weights and priority, weighted by the same ease curve: in over `m_blendInTime` (infinite = unset, then 0), out over `m_blendOutTime` (unset:
      the blend-in time of B). B's own tracks do not play (they are held at their start) while the transition clip fades in and holds; they start
      when the transition clip begins to fade out, which is when it has `blendOutTime * speed` seconds left or when its conditions stop passing, and
      B's own weight rises over the same blend time, so the transition clip hands the pose over to B;
      (b) with no clip: only the blend times are replaced by the entry's `m_blendInTime`/`m_blendOutTime` when it gives them.
      The transition ends early (starts fading out) when its conditions stop passing. `m_SyncAdjustTime` shifts B's start. Stock: 1,108 `m_Transitions`
      entries. Source only.
AS15. **Speed.** A node's playing speed is `m_SpeedScale` when it is a number, otherwise the current value of the animation variable it names
      (`ReloadSpeed` 18 nodes, `animalSpeed` 7, `FitnessSpeed` 7, `WalkSpeedGrapple` 4, `StrafeSpeed` 4, `IdleSpeed` 4, `sneakLimpSpeedScale` 2,
      `WalkSpeedTrees` 2, `EatSpeed` and `AttachItemSpeed` 1), times a random multiplier drawn uniformly between `m_SpeedScaleRandomMultiplierMin` and
      `Max` when the node starts. The speed is fixed when the node's tracks start; an event can change it later (a variable-named speed is
      re-read when the game announces a change of that variable). All tracks of a node, including those of a blend field, play at the node's speed
      (the per-entry `m_SpeedScale` of a blend entry is not used: animation-clips AC17). A node with `m_AnimReverse` samples backwards. Source: class E,
      oracle for the effect on the walk speed (AC17).
AS16. **Blend field.** A node with `m_2DBlends` has one track per entry (the entry whose clip equals the node's `m_AnimName` is the primary track) and
      a triangle list (`m_2DBlendTri`, 261 stock triangles over 1,110 entries). The node's two scalars (`m_Scalar` = x, default 0, and `m_Scalar2` =
      y, default 0, both names of variables) pick the triangle that contains the point (x, y) of the entries' (`m_XPos`, `m_YPos`) and the three
      tracks of its corners get the barycentric weights of the point (below `1e-4` is 0), all others 0; each track's weight is the node weight times its
      share. Outside every triangle the point is scaled by 1.1 about the origin and projected onto the nearest edge of the outline of all
      entries: the two entries of that edge get weights `1 - s` and `s` (s the position along the edge), or the nearest entry gets 1 when the
      projection falls beyond the edge's end. For the walk/run node the scalars are `WalkInjury` and `WalkSpeed`: x is the
      injury (-1 heavy left limp, -0.5 light left, 0, 0.5 light right, 1 heavy right), y the walk speed variable (0 slow walk, 1 full), and the run
      node puts `Bob_Walk` at y 0 and `Bob_Run` at y 1. For a plain node the single scalar `m_Scalar` (clamped to 0..1, default 1) multiplies the
      weight. Source: class E and data (the nodes `defaultWalk`, `defaultRun`, `defaultSprint`).
AS17. **Sync.** Looping tracks of one layer that have sync tracking on (default) are kept in step: each update the track of the node with the
      highest weight is the sync track and every other looping track is moved to the same fraction of its own duration. This keeps the legs of a
      blended walk and run in phase. Source only.
AS18. **Sub-layer bone weights.** A node on a sub-layer plays only on the bones listed in its `m_SubStateBoneWeights` (bone, weight, `includeDescendants`
      meaning the weight goes to all children too); when the node lists none, the default list is `Bip01_Spine1` 0.5, `Bip01_Neck` 1, `Bip01_BackPack`
      1, `Bip01_Prop1` 1 and `Bip01_Prop2` 1. A bone not listed has weight 0 on such a track. (9,537 stock entries.) The root layer's tracks have
      weight 1 on every bone. Source: class E and data.

## Events

AS19. A node lists events with a name, a time and a text parameter. Time kinds: `Start` (when the primary track starts or starts a new loop),
      `End` (when the primary track loops or finishes, or when an early-transition-out node fades out), and a fraction of the clip (`m_TimePc`, 0 to 1;
      the events are sorted by it). A fraction event fires in the update in which the primary track's fraction crosses it, including across the loop
      boundary of a looping node. Events fire only from the primary track of an active node. Stock: 2,018 `m_Events`. Source only.
AS20. Event meanings. `SetVariable` (197 stock events, parameter `name=value`; the prefix `$GrappledTarget.` sets the variable on the grappled
      character) sets an animation variable; `FlagWhileAlive` (142, parameter a variable name) holds that boolean variable true for as long as the
      node lives (counted: several nodes can hold it); every other event is announced by name with its parameter to the character, which the game
      code or the Lua `addAnimEventListener` handlers receive (animation-api AP9), and recorded for the `eventOccurred` conditions of the action
      transitions. Source only.
AS21. **Event names in the stock sets** (count, sets): `PlayBreedSound` 211 (animals), `SetVariable` 197, `Footstep` 153 (`player`, `zombie`; parameter
      `walk` 80, `sprint` 52, `strafe` 4, `sneak_walk` 4, `run` 4, none 5; the stock walk, run and sprint nodes fire it at 0.2 and 0.65 of the
      cycle), `FlagWhileAlive` 142 (`isAnimatingBackwards` 29, `BlockMovement` 21, `hideEquippedHandR` 20, `hideEquippedHandL` 20), `PlaySound` 113
      (`BodyHitGround` 49), `FallOnFront` 89, `idleActionEnd` 78, `PlayerVoiceSound` 63, `SetState` 54 (zombies), `AttackCollisionCheck` 39 (parameter
      `Shove`, `MeleeSwing`, `Bite`, `MeleeStab`, `Shot`: the moment a swing's hit is tested), `BlockMovement` 38, `AttackAnim` 31, `PlayDeathSound` 22,
      `Collide` 22, `SetOnFloor` 22, `playReloadSound` 22, `SetMeleeDelay` 17 (parameter 8, 12 or 5), `unloadFinished` 16, `loadFinished` 16,
      `CancelKnockDown` 15, `rackingFinished` 14, `rackBullet` 14, `OnFloor` 12, `PlayLadderFootstep` 12, `SetSharedGrappleType` 11, `KnockDown` 10,
      `GrapplerLetGo` 10, `detachConnect` 10, `PlayFenceSound` 9, `PushAwayZombie` 8, `ThumpFrame` 7, `TurnAround_FlipSkeleton` 7, `IsAlmostUp` 6 and 60
      names with fewer than 6 each (window, door, garage-door and fence handling, emotes, fitness, eating, shaving, painting, washing). The
      complete table is printed by `check_animsets.py`. Source: data.
AS22. The hit moment of a melee swing is the `AttackCollisionCheck` event of the swing clip (not a time in the weapon script); `SetMeleeDelay` sets
      the delay before the next swing in 30ths of a second units of the combat code (spec/sim/combat-hit.md). The footstep sound is the `Footstep`
      event with the parameter naming the gait and the sound bank of audio.md. Source: class E; the footstep time fractions 0.2 and 0.65 are data.

## Zombie variety (tier exact: nodes read from the install, speeds verified in animation-clips AC17b)

AS-Z. A zombie's gait is a node chosen by the string variable `zombieWalkType`, set when the zombie is made ([zombie-behaviour](../sim/zombie-behaviour.md) B1): fast shamblers
      `1` to `5`, shamblers `slow1` to `slow3`, sprinters `sprint1` to `sprint5` (the node name in the `walktoward` state). The node's clip and speed scale (`x_extends`
      chain resolved): `1` `Zombie_Walk` 0.92; `2` `Zombie_Walk2` 1.04; `3` `Zombie_Walk3` 0.80; `4` `Zombie_Walk4` 0.60; `5` `Zombie_Walk3` 0.92; `slow1` `Zombie_Walk5` 0.80;
      `slow2` `Zombie_Walk2` 0.64; `slow3` `Zombie_Walk5` 0.72; `sprint1`, `sprint5` `Zombie_Sprint` 0.80; `sprint2` `Zombie_Sprint02`, `sprint3` `Zombie_Sprint03`,
      `sprint4` `Zombie_Sprint05` (0.80 each); the default node (no type, in trees: `Zombie_WalkTrees`) has speed 0.80, blend time 0.20 to 0.35. Footstep events at
      0.15 and 0.60 of the cycle for the shambler clips. Crawlers use the `zombie-crawler` set (animation-state AS2), all at the same speed. Other zombie states
      (lunge, attack, stagger, climb, fall, get up, eat, fake dead) are nodes of the `zombie` set (357 files). Source: data.

## Turning and the body angle

AS23. The animator does not decide the character's facing; the game code sets the wanted angle (`getAnimAngle`) and the animation player moves the
      body angle toward it a step per update (animation-clips AC19): the step is `0.15 * multiplier` radians scaled by `getAnimAngleStepDelta()`, which the
      state code sets per state; the difference that remains is the twist. A node that uses deferred rotation (`m_useDeferedRotation`) replaces
      the step by the rotation of its root bone times the rotation scale 1.1 (animation-clips AC16), weighted by the node weight, so turning clips
      turn the body by their own motion (the `turn_*` and `Turn*` nodes). The excess twist beyond `m_maxTorsoTwist` (values in the install:
      0 degrees on 31 nodes, 5 degrees on 17, 70 degrees on 6, 45 degrees on 2; default 15) makes the body turn. What the pose shows of the remaining difference is the spine twist
      ([animation-clips](animation-clips.md) AC19b); nothing turns the drawn model by more than the body angle (AC20a): the aim and strafe nodes have no deferred-rotation flag, so the turned root
      of their clips stays in the pose and the twist straightens the upper body (AC19c). Source: class E; oracle for the pose.

## What runs where

AS24. The action state machine and the animator's selection run in the client for its own player and zombies and in the single-player process;
      a dedicated server keeps an action state name for its characters (a zombie made by a script on the stock server answers `idle` and an animation
      debug text of `State: zombie` with no track: `tests/oracle/anim/zombie_probe0.lua`, experiment E54) but no tracks for them; the server does not
      draw. Physical ragdolls exist only in a single-player game (animation-ragdoll AR2). Source: oracle (E54) and class E.

## Oracle: the ease table (tier exact)

AS-E. The game's own weight function called from Lua on the stock server (`tests/oracle/anim/ease_probe.lua`, run `20261108T041646Z-ad87fa`) returns, at x = 0, 0.05,
0.1, ... 1.0: 0, 0.005, 0.02, 0.045, 0.08, 0.125, 0.18, 0.245, 0.32, 0.405, 0.5, 0.595, 0.68, 0.755, 0.82, 0.875, 0.92, 0.955, 0.98, 0.995, 1; the formula of
animation-clips AC13 reproduces all 21 values to **1e-7** (`tests/oracle/anim/check_ease.py`). Tier exact.

## Results of the traces

Client trace `anim_loco` (run `.local/motion/anim_loco-20261108T044947Z-91f6b9`, 2,795 animator rows, one per update, scripted input through the
oracle mod; the player is the stock male character in a clear field, the zombie and the crawler are one placed zombie each). The numbers below are
measured, not read.

- AS-T1. Idle to walk: the blend field weights match AS16 (the walk clip and the run clip share the field, the walk clip takes weight 1 within 0.3 s)
  and the ramp follows the ease curve AS13 and AS-E (confirmed shape, 0.3 s). The deferred movement per update at the walk speed is 0.036358 tile units, at the
  run speed 0.070382, at the sprint speed 0.088047; the medians over each phase are 0.0361, 0.0703 and 0.0879 (the first update of each phase is lower).
- AS-T2. Action states seen: `idle` while standing and while stopping, `movement` while walking and sneaking, `run` while running, `sprint` while
  sprinting, `aim` while the weapon is aimed. Stopping from a walk goes back to `idle` at once (1 update in `movement`), stopping from a run or a sprint
  goes to `idle` at once and plays a stop clip from the transition (AS-T4).
- AS-T3. Start of a run plays the idle-to-run clip for about 0.7 s while the run clip carries its weight; the walk clip keeps a share (0.35 walk and
  0.64 run in the first update of the blend field) and falls off over about 25 updates.
- AS-T4. Stop clips: the run stop clip and the sprint stop clip reach weight 1 in the update the transition fires (no ramp); the idle clip then ramps
  in over about 12 updates (0.05, 0.22, 0.49, 0.77, 0.93, 0.99 at every second update) while the stop clip ramps out with the complement. The two
  ramps sum to 1 (the pose mix of AC12: the leftover weight goes to the previous pose).
- AS-T5. Turn clips (turn in place after a stop, turn of 180 degrees while walking, sneak turn, aim turn) reach weight 1 in 5 to 6 updates (0.085 s)
  and last 17 to 26 updates; turning while walking keeps the walk clip as the layer below.
- AS-T6. Sneak: the sneak walk clip, with the transition clip from sneak idle to sneak walk for 26 updates on the first turn; speed 0.0303 per update.
- AS-T7. Zombie, slow shambler type 1 (walk5 clip, `walktoward` state) and crawler: the zombie plays one walk clip only (weight 1); the crawler plays the
  crawl clip with the right turn clip at the same time during turns (96 updates in the turning half of the run). Zombie rows carry no blend field.

Second run `anim_loco2` (`.local/motion/anim_loco2-20261108T051933Z-dcd6e7`, 24 tracks per layer, same script, valid, 0 Lua errors) gives the full
track lists, including the transition tracks:

- AS-T8. Track time is in seconds and advances by one update's real duration (1/60 s, 0.0167 per update; 0.05 per three updates) at speed 1.
- AS-T9. The walk blend field in the stock player set holds two clips: `Bob_Walk` at weight 0.8 and `Bob_WalkSlow` at 0.2 at the stock walk speed
  (the two share one time, so they stay in sync, AS17). The run blend field holds `Bob_Walk` 0.35 and `Bob_Run` 0.65 at the stock run speed.
  The weights stay constant over 40 or more updates at constant speed.
- AS-T10. Idle to walk: the idle clip falls from 0.98 to 0.05 over 14 updates (0.23 s) while the walk field rises (0.04, 0.12, 0.24, 0.56, 0.76, 0.8,
  at updates 2, 4, 6, 10, 14, 20); the idle clip is gone at update 20. No transition clip is played for a walk start from rest.
- AS-T11. Idle to run: the transition clip `Bob_IdleToRun` rises to weight 0.94 within 3 updates while the idle clip falls to 0.05, holds weight 1 from
  update 6 to about update 42, then, at its clip time 0.8 s, hands the pose over to the run field in 4 updates (weights 0.5, 0.06, gone at update 48;
  the run field then starts at its own time 0.02, not at the time the walk had). The hand-over fades the field in (walk 0.17 and run 0.32 at
  update 44, 0.33 and 0.61 at update 46, 0.35 and 0.65 at update 48).
- AS-T12. Walk and a turn of 180 degrees: a start clip (`Bob_IdleToWalk180L`, then `Bob_IdleToWalk180R`, 0.06 and 0.15 weight) rises for a few
  updates and is dropped again; the clip that carries the turn is `Bob_WalkToTurn180R`, which reaches weight 0.78 at update 6 after the command and 1
  at update 10, holds 1 until about update 27 (its time 0.31 at update 20), and then hands over to the walk field in a few updates; the walk field
  restarts at its own time (0.14 at update 30) and has weights 0.8 and 0.2 again.
- AS-T13. The number of live tracks in a phase is at most 3 while standing, 9 to 13 in the walk, run and stop phases and 17 in the sprint phase
  (fields of more than one clip plus transition tracks that fade out; a track is dropped when its weight reaches 0, and the engine's own limit on live
  tracks per layer is not reached).

Not resolved: the exact rule for which node the walk start clip belongs to when two starts fire in one update (AS-T12), and why the sprint phase
shows 17 live tracks (AS-T13); the second pass of `spec/QUESTIONS.md` entry anim.trace.001 lists both.

## Randomness

A node with several clips picks one at random each time it starts (uniform over its `m_AnimName` and `m_AlternateAnims`), the speed multiplier and
the random advance fraction are uniform draws, a ragdoll node's start time is a uniform draw between its minimum and maximum. Statistical parity.

## Lua-visible API

`IsoGameCharacter:getActionStateName()`, `getCurrentActionContextStateName()`, `getPreviousActionContextStateName()`, `getAnimationStateName()`,
`getAnimationDebug()`, `getAdvancedAnimator()`, `setVariable(name, value)`, `getVariableString/Boolean/Float(name, default)`, `clearVariable`, `isVariable`,
`addAnimEventListener`, `animEvent`, `GetAnimSetName()`, `getAnimAngle()`, `getAnimAngleStepDelta()`, `getAnimAngleTwistDelta()`, `dbgGetAnimTrack*`.
See [animation-api](animation-api.md).

## Harness

Data counts: `tests/oracle/anim/check_formats.py` family (AS1, AS9, AS12, AS21 counts). Ease table: `tests/oracle/anim/ease_probe.lua` through
`tools/oracle/run.py --scenario explore`. Traces: `tests/oracle/anim/trace_locomotion.lua` through `tools/oracle/client_motion.py`,
reader `tests/oracle/anim/trace_report.py`.
