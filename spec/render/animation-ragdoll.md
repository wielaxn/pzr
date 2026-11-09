# Ragdolls, hit reactions, death falls, grappling and the absence of IK

Ledger ids: anim.ragdoll.scope.001, anim.ragdoll.enable.001, anim.ragdoll.node.001, anim.ragdoll.sim.001, anim.ragdoll.motion.001, anim.hitreact.select.001,
anim.fall.states.001, anim.grapple.nodes.001, anim.ik.none.001
Tier: exact for the data facts (every ragdoll node and state counted); **source only** for the physics and the hand-over (a ragdoll cannot be started or read
from Lua on the stock server, and the client harness has not run one; the Lua variables that say a ragdoll is active are listed for the next client run)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/animation-ragdoll.md". Data of the physics (body parts, joints, impulse tables): [ragdolls](../data/ragdolls.md);
physics engine tolerances: [physics](../sim/physics.md); saved corpse bones: [corpses](../save/corpses.md); animator: [animation-state](animation-state.md).

## Behaviour

When a zombie is shot, shoved, stabbed, run over or falls, the game can switch it from clips to a physical body: a skeleton of rigid bones joined by limited
joints that is simulated for a few seconds while it falls and settles, and whose bone positions replace the clip's pose. Before and after that the zombie
plays ordinary clips (the fall, the lying pose, the get-up). Nothing else in the game uses IK: all poses come from clips and mixing. Players, animals and
mannequins never ragdoll in the stock data.

## Scope and switches (tier exact for data)

AR1. The stock animation sets hold **56 ragdoll nodes (`m_isRagdoll` true), all in the `zombie` set** (10 of them in sub-folders of `hitreaction-ragdoll`), in 23 ragdoll action states of the `zombie` action group and
     in the nodes of other states that can start a ragdoll (`bumped` (sprinter tripping), `climbfence`, `climbwindow` (falling off), `face-target`, `hitreaction`,
     `hitreaction-gettingUp`, `hitreaction-onfloor`, `pathfind`, `staggerback`, `turnalerted` (the vehicle-collision node `ragdollVehicleCollision`)). Other
     character sets have none. The 23 ragdoll states: `falldown-ragdoll`, `falldown-fakedead-ragdoll`, `falldown-onknees-ragdoll`, `falldown-whilesitting-ragdoll`,
     `falldown-eatingbody-ragdoll`, `falldown-headleft|headright|headtop-ragdoll`, `falldown-uppercut-ragdoll`, `falldown-knifedeath-ragdoll`,
     `falldown-speardeath1|2-ragdoll`, `hitreaction-ragdoll`, `hitreaction-shothead-bwd|fwd|fwd02-ragdoll`, `hitreaction-knifedeath-ragdoll`,
     `hitreaction-speardeath-ragdoll`, `staggerback-ragdoll`, `staggerback-knockeddown-ragdoll`, `vehicleCollision-ragdoll`, `onground-ragdoll`,
     `onground-ragdoll-breathing`. Source: data.
AR2. A character can become a ragdoll only when all hold: (a) the game is a single-player or listen-less local game: **a character in a multiplayer client or on a
     dedicated server never ragdolls**; (b) the client option `usePhysicsHitReaction` (default true) is on; (c) fewer than the option `maxActiveRagdolls` (default
     20, range 5 to 60) simulations are running (a character that already has a controller keeps it); (d) it wears no item tagged `NO_RAGDOLL`; (e) its current
     action state allows it. This is the animation variable `canRagdoll` (the node's extra condition, AS10) and `usePhysicHitReaction`, `isRagdoll`, `isRagdollFall`,
     `useRagdollVehicleCollision` are the character variables the state code and the action transitions read (320 `hasHitReaction`, 75 `usePhysicHitReaction`, 41
     `useRagdollVehicleCollision`, 40 `canRagdoll`, 13 `isRagdollFall` transition conditions in the action group). Source: class E, data ([client-options](../data/client-options.tsv)
     rows `usePhysicsHitReaction`, `maxActiveRagdolls`).
AR3. When the condition is false the same state plays the ordinary fall node of the state (the non-ragdoll sibling: for each `falldown-*-ragdoll` state a `falldown-*`
     state with a clip, e.g. `Zombie_HitDeath_HeadLeft`). So the game has two complete sets of fall animations. Source: data (state lists), class E.

## The ragdoll node (tier exact for data, source only for the rule)

AR4. Fields (animation-state AS9): `m_isRagdoll`, `m_chanceToRagdoll` (default 1; every stock ragdoll node has 1), `m_ragdollStartTimeMin`/`Max` (seconds; a start time is
     drawn uniform in [min, max], at least 0), `m_ragdollMaxTime` (default 5; every stock ragdoll node leaves it at 5), `m_BlendTime` (the blend of the ragdoll in).
     Stock start times (min..max seconds; read from the 46 nodes that sit directly in a state folder, the other 10 follow the same pattern): staggers 0.2 to 0.5; the headshot falls 0.4 to 0.6 (`ShotHeadFwd02` 1 to 1.4); head-left/right/top falls 0 to 1.3;
     knife and spear deaths 0.83 to 1.39; uppercut 0.36 to 1.07; on-knees and fake-dead and generic falls 0.1 to 0.2; eating-body falls 0.23 to 0.43; vehicle
     collision 0 (at once); blend times 0 to 0.5 (0.1 and 0.2 most). Source: data.
AR5. A ragdoll node starts with a clip track (the fall animation named by the node's `m_AnimName`, e.g. `Zombie_HitDeath_Spear01`, `Zombie_ShotHeadFallBwd`) and a
     **ragdoll track** named `Ragdoll_<node name>`. If the drawn start time is 0 (within 0.01) the node starts as a ragdoll at once and no clip plays. Otherwise the clip
     plays and, when the node's time reaches the start time, the ragdoll track starts: its weight rises linearly from 0 to 1 over the node's blend time
     (`(time - start) / blendTime`, clamped; stays 1 after; if the node has no clip track the weight is 1 at the start) and the clip's weight is the rest. The ragdoll track's
     duration is the max time; it ends then. The per-character ragdoll weight is the sum of the weights of ragdoll tracks in the mix (AC12), clamped to 1.
     Source: class E.
AR6. While a ragdoll track is playing, the physics controller of the character is created once (if allowed) and stepped every update; the first frame copies the
     clip pose into the rigid bodies as the starting transforms (position and rotation of each of the bones), then the simulation moves them. The pose that the
     animation player mixes for a bone is the blend of the clip pose and the physical pose by the ragdoll weight. The controller is released when no
     ragdoll track is left or the character can no longer ragdoll. Source: class E.
AR7. **Movement.** While the ragdoll is fully active and its direction is known, the character's logical position follows the simulated body: each update the ragdoll
     reports the movement of the pelvis (the "deferred movement from ragdoll") and the game moves the character by that, instead of the clip's root motion (the clips'
     root motion is ignored for ragdoll tracks, animation-clips AC16). The ragdoll sleeps (is considered settled) after a movement threshold of 0.01 over 1.5 seconds,
     with a timeout decay of 10. A ragdoll closer than 1 square to the camera character counts as active for the limit. Source: class E; the numbers 0.01, 1.5, 10 and
     1.0 are constants of the controller (**not measured**).
AR8. **Physics data.** Body parts and their mass, size, damping, friction, rest thresholds; joints and limits; the hit-reaction impulse tables by weapon, direction and part: the
     scripts in `media/scripts/ragdolls` and `physics_hit_reactions.txt` read by [ragdolls](../data/ragdolls.md) (11 body dynamics, joints, anchors 24; the values
     have no Lua view). A vehicle collision uses a body dynamics set of its own and a friction of 0.4 against the vehicle. Source: data, class E.
AR9. After the max time or when the ragdoll has settled the state machine leaves the ragdoll state (`onground-ragdoll` -> `onground` ...) and the zombie plays its lying
     or getting-up clips from the pose the ragdoll left; the animator's first clip frame blends in from the previous pose by the leftover-weight rule of AC12. Dead
     zombies keep the last pose as the corpse pose ([models-assembly](models-assembly.md) MA18). Source: class E.

## Hit reactions and falls without ragdoll (tier exact for data)

AR10. Hit reaction selection is the action state `hitreaction` (and `hitreaction-hit`, `-shot`, `-bite`, `-biteGeneric`, `-crawlerBite`, `-endDeath`, `hitreactionpvp` for
      players) plus the animation variable `HitReaction` (text such as `ShotChest`, `OnKnees`, `Eating`, `BiteDefended`) and the flags `hasHitReaction`, `bKnockedDown`,
      `bOnFloor`, `bDead`: the hit code sets the variable, the action transition leaves to the state and the node whose conditions match plays. Zombie nodes of
      `hitreaction`: `ShotDefault`, `ShotChest`, `ShotChestFromBehind`, `OnKnees`, `EatingBody`, `EatingBodyFromBehind`, `BiteDefended`, `ragdollVehicleCollision`, melee and shot
      sub-folders. Players: `HitReaction`, `HitReactionFromBehind` (+ bite, shot, pvp states). Source: data, class E.
AR11. The direction of a hit (front/behind/left/right) comes from the attacker's angle to the target (`getHitDir`, `isHitFromBehind`); death falls pick the node by the part hit
      (`headleft`, `headright`, `headtop`, `uppercut`, `knife`, `spear1/2`). The sim rules for who gets hit and killed: [combat-hit](../sim/combat-hit.md). Source: class E.

## Grappling and corpses (tier exact for data)

AR12. A **grapple** is two characters sharing one animation: the grappler's node names the grappled one's node (`m_MatchingGrappledAnimNode`), the grappled one is
      placed relative to the grappler by `m_GrappleOffsetForward` and `m_GrappleOffsetYaw` (set when the grapple starts), tweened in over `m_GrappleTweenInTime` (default 0.25
      s) and the offset is applied to the grappler or the grappled according to `m_GrapplerOffsetBehaviour` (default GRAPPLED). Shared variables `SharedGrappleType`
      (BwdDragHead, BwdDragHeadOnFront, BwdDragLegs, ...), `SharedGrappleAnimNode`, `SharedGrappleAnimTime` keep the two in step. The stock sets use it for dragging and
      carrying corpses (player: `draggingBody-*`, `pickUpBody-*`, `layDownBody-*`, `grabCorpseFromContainer-*`, `dropBodyAndRun`; zombie: 31 `corpse*` states) and for
      bites and zombie grabs (`grappleGrab`). Events `GrapplerLetGo` (10) and `SetSharedGrappleType` (11) drive the hand-over. Source: class E, data.
AR13. **Reanimation**: a dead player's corpse becomes a zombie through the crawler set's `reanimate` state; the reanimation timer and frame are readable
      (`getReanimateTimer`, `getReanimAnimFrame`). Source: data, class E.

## No inverse kinematics

AR14. The game has **no IK, no foot placement on slopes or stairs, no look-at solver and no aim IK**: a search of the animation and character code for IK and foot-plant
      routines found none. What looks like it is done by clips and layers: the aim direction is the `Bip01_Spine1`/head twist of animation-clips AC19, the head-look is a
      sub-layer state (`headlook`) with the bone weights of AS18 and a head direction the game sets, stair and slope walking is plain clips with the character's height
      following the floor. Source: class E (negative search), data (`AnimSets/player/headlook`).

## Not covered

The physics solver itself (Bullet-based; tolerance parity target in [physics](../sim/physics.md): any solver may be used if the bodies settle in the same poses
statistically), the debug ragdoll editor, and the exact weighting of the hit-reaction impulse (data only in [ragdolls](../data/ragdolls.md)).

## Randomness

Start time (uniform in the node's range), the chance to ragdoll (all 1), the physics (a deterministic solver with the random impulse jitter of the hit table). Statistical
parity on settled pose and time-to-rest.

## Lua-visible API

`IsoGameCharacter:canRagdoll()`, `isRagdoll()`, `isFullyRagdolling()`, `isRagdollSimulationActive()`, `isRagdollFall()`, `setRagdollFall(bool)`, `usePhysicHitReaction()`,
`setUsePhysicHitReaction(bool)`, `useRagdollVehicleCollision()`, `getRagdollController()`, `releaseRagdollController()`, `doDeferredMovementFromRagdoll(...)`,
`getDeferredMovementFromRagdoll()`, `isEditingRagdoll()`, `setEditingRagdoll`, `hasHitReaction()`, `getHitReaction()`, `setHitReaction(text)`, `getHitDir`, `setHitDir`,
`setHitForce`, `getHitForce`, `isHitFromBehind`, `setHitFromBehind`, `isDeathDragDown`, `setDeathDragDown`, `getReanimateTimer`, `setReanimateTimer`, `getReanimAnimFrame`,
`isPerformingGrappleAnimation()`, `getSharedGrappleAnimNode()`, `setSharedGrappleAnimNode`, `getGrapplePosOffsetForward`, `setGrappleDeferredOffset`. See [animation-api](animation-api.md).

## Harness

Counts by the scripts of `tests/oracle/anim/check_formats.py` family (AR1, AR4). A client run that shoots a script-made zombie with a firearm at five distances and
records `isRagdoll`, `getDeferredMovementFromRagdoll` and the track names per update would settle AR5 to AR7 (queue item in `spec/QUESTIONS.md`, anim.ragdoll.001).
