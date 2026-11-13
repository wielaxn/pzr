# Animation clips: files, sampling, blending of poses, root motion

Ledger ids: anim.clips.files.001, anim.clips.sample.001, anim.clips.track.001, anim.clips.blend.001, anim.clips.rootmotion.001,
anim.clips.twist.001, anim.clips.twist.allow.001, anim.clips.reparent.001, anim.clips.yaw.001, anim.clips.order.001, anim.player.aimstance.001, anim.clips.skin.001, anim.clips.turnmove.001
Tier: exact for the file facts (every file of the install read), for the root motion against the measured speeds of the player and of eight zombie walk types, and for the twist, the re-parenting and the drawn angle
against the stock's own bone matrices (AC19 to AC20b); the sampling and the rest of the pose maths are source only (no Lua call returns a bone transform; the bone dumps of the java agent are the exception, `docs/parity/oracle.md`),
with the weight ramps checkable through the track weights the Lua API shows (animation-api.md)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/render/animation-clips.md". Sibling specs: [models-formats](models-formats.md) (mesh and skeleton
files), [animation-state](animation-state.md) (which nodes play and with what speed and weight), [animation-ragdoll](animation-ragdoll.md),
[anim-sets](../data/anim-sets.md) (the XML files), [movement-combat](../sim/movement-combat.md) and [client-rates](../sim/client-rates.md)
(measured speeds).

Method: the reader `tools/oracle/pzmodel_read.py` decodes every animation file of the install (2,232 files), the survey is
`tests/oracle/anim/check_formats.py` (output kept under `.local/golden/anim/formats.json`), root motion is checked by
`tests/oracle/anim/check_root_motion.py`, the twist and re-parenting by `tools/parity/player_motion/twist_check.py` on the stock's bone dumps. The sampling and blending rules were read from the original's
source (class E) and are marked **source only** unless a measurement is named; the final pose of a dump rebuilt from its tracks (AC12 with AC19b and AC20b) agrees with the stock's.

## Behaviour

A character's pose at one instant is the weighted mix of the poses of the tracks that play at that instant. A track plays one clip (a list of
keys per bone) at a time position that advances by the frame time times the track's speed. The mix is made bone by bone, from the track of the
highest layer down, until the weights add up to one. The clip also carries the movement of the character: one bone of the clip is not drawn but
read for how far and how much the clip moves the character between two instants (root motion), and the game moves the character by that.

## Files (tier exact; install data, read with the reader above)

AC1. A clip is stored in a DirectX text file (`xof 0303txt 0032`) under `media/anims_X/<folder>/`. All 2,232 files are text; there is no binary
     `.x` and no FBX or glTF animation file in the stock install (the loader also accepts FBX and glTF animations, AC4, models-formats MF5). 20 folders:
     `Bob` 1,637 files (male and the shared human clips), `Zombie` 185, `Sheep` 59, `Deer` 50, `DeerDead` 47, `Chicken` 46, `Cow` 43, `Pig` 32,
     `Rabbit` 25, `Turkey` 15, `Turkey_Poult` 14, `HeadEnd` 14, `LegsEnd` 14 (the dragged body clips), `Raccoon` 13, `Kate` 11, `Mouse` 9, `Rat` 8,
     `ThrownWindow` 8, one clip each for `Mannequin_Scarecrow` and `Mannequin_Skeleton`. (`Kate` holds 11 clips, and the animation sets name a `Kate_` clip in 5 places, all of them for mannequins; the female character plays the
     `Bob_` clips, as the male one does - animation-state AS3.)
AC2. Every file has: a skeleton (nested frames with a rest matrix each), the tick rate, exactly **one** animation set holding one animation per
     animated bone, and (leftover from authoring, ignored) a mesh. **Tick rate: 4,800 ticks per second in all 2,232 files**; times are whole ticks.
     A clip's duration is the last key tick of the set divided by 4,800: **0.1667 s to 14 s, mean 1.851 s**; the common locomotion cycles
     (`Bob_Walk`, `Bob_Run`, `Bob_Sprint`, `Bob_Idle`) are all **0.6667 s** (3,200 ticks).
     Source: data, `check_formats.py` (88,731 animated bones, each with all three key kinds below).
AC3. Each animated bone has three key lists in every file: rotation (kind 0, four numbers: a quaternion), scale (kind 1, three numbers) and position
     (kind 2, three numbers). The position of the root bone is in the bone's parent space and in model units (AC5). The three lists have their own
     key times (the walk cycle's pelvis has 21 rotation keys and 2 scale keys). Source: data (all 88,731 bone entries, counts of kinds and lengths).
AC4. **The clip name is the animation set's name inside the file, not the file name.** 2,227 files agree; five do not and define a clip of another
     file, so the two files compete for one name: `Cow/CowCalf_Body.x` defines `CowCalf_Walk`, `Zombie/Zombie_CrawlLunge_Defended.x` defines
     `Zombie_CrawlLunge_Defend`, `Bob/Bob_Sit_FishingStrike_Hard.x` defines `Bob_Sit_FishingStrike_Normal`, `Sheep/Sheep_RamSheared.x` and
     `Sheep/Sheep_RamFleece.x` both define `SheepRam_Walk`. A clip is looked up by that name; a name defined twice keeps one of the two
     definitions (which one is not measured: question R-clipdup). An animation set of an FBX animation file is named by the text after the last
     `|` in the take's name, trimmed. Source: data (the five files), class E (the FBX rule, source only).
AC5. Skeleton of the human clips: frames `Dummy01` (the root, its rest matrix turns the model from the file's z-up to the game's y-up: a quarter
     turn about x), `Bip01` (hips, carries the walking height), `Bip01_Pelvis`, `Bip01_Spine`, `Bip01_Spine1`, `Bip01_Neck`, `Bip01_Head`, left and right
     clavicle, upper arm, forearm, hand and two fingers, `Bip01_BackPack`, left and right thigh, calf, foot and toe, `Bip01_DressFront`,
     `Bip01_DressFront02`, `Bip01_DressBack`, `Bip01_DressBack02`, `Bip01_Prop1`, `Bip01_Prop2` and **`Translation_Data`** (the root-motion bone,
     AC15) = 35 frames plus the mesh frame. The game reads at most **60 bones** per skeleton (the skin palette and the key tables have 60 entries).
     The files of the `Bob` folder have 17 variants of the frame list with 36 or 37 entries (extra props), the `Zombie`, `Kate` and mannequin
     folders have 46, the animals 18 (Chicken) to 44 (Sheep) (listing in `formats.json`); frames a skeleton does not have are skipped when a clip
     is applied (a key for an unknown bone is dropped). Source: data; the 60-bone limit from the shader (`basicEffect.vert`, `MatrixPalette[60]`) and class E.
AC6. Which clip files a skeleton accepts: the animation scripts (`animationsMesh` blocks, `media/scripts/generated/animations_meshes.txt`) pair a mesh with
     a list of clip folders and name prefixes. `Human` = mesh `Skinned/MaleBody` with folders `Bob`, `Kate`, `Zombie`; `Mannequin_Scarecrow` and
     `Mannequin_Skeleton` one folder each; the animals pair one folder with prefix lists, for example `Deer` folder with prefix `Deer_` for the doe,
     `DeerFawn_` for the fawn and `DeerStag_` for the stag; `Chicken` with `Chk_` (hen: excludes `Chk_Chick_` and `Chk_Cock_` by a leading `!`),
     `Chk_Chick_`, `Chk_Cock_`; `Sheep` with `Sheep_` (excluding `SheepRam_`), `SheepLamb_`, `SheepRam_`; and so on for Cow, Pig, Rabbit, Mouse,
     Rat, Raccoon, Turkey. A prefix test is case-insensitive on the file name; a leading `!` excludes. Files of other folders in `anims_X` that
     no `animationsMesh` names are human clips (`HeadEnd`, `LegsEnd`, `ThrownWindow`). Source: data (the script) and class E (the matching rule).
     Mods add clip folders in their own `media/anims_X`.

## Playing a clip: time

AC7. A track has a time position, a speed factor (from the node, animation-state AS15) and flags: looping, reversed, playing. Every update the
     position moves by frame time times speed factor (nothing while not playing). Looping: when the position reaches the duration it wraps by remainder
     (`t mod duration`), and a "looped" signal is given (the node's end-time events fire then, animation-state AS19). Not looping: the
     position stops at the duration, a "finished" signal is given once; a track whose node has early-transition-out gives a "fading out" signal
     when the position crosses `duration - blendOutTime * speed`. A reversed track samples the clip at `duration - position`. A track whose node has a
     "track time variable" takes its position from that animation variable (a fraction of the duration) instead of the clock. Source only.
AC8. The frame time is the real time of the update scaled by the game speed multiplier, so the animation speeds up with the multiplier (fast-forward
     and sleeping). Source: spec/sim/client-rates.md (updates at frame rate), class E for the use.

## Playing a clip: sampling

AC9. Keys of a bone are sorted by time. At time t: before the first key the first key's values; at or after the last key the span of the last two
     keys is used (linear extrapolation is possible only when t exceeds the last key, which the track's own clamp prevents); otherwise the span
     around t. In a span from key a to key b the fraction is `(t - a.time) / (b.time - a.time)` (the later key's values if both times are equal);
     **position and scale are interpolated linearly and rotation by spherical interpolation** (shortest arc). Source only.
AC10. Pose adjustments (a track may carry a per-bone transform that is multiplied onto the sampled bone transform) are used by the look-at and the
      grapple placements; the stock animation sets do not use them. Source only.

## Mixing the tracks into one pose

AC11. Every update the live tracks are sorted into an ordered list: by layer (0 is the root layer, higher layers are the sub-layers of
      animation-state AS8), inside a layer by priority (the node's priority, default 5), inside that by blend weight, all ascending; at most 32 live
      tracks are mixed (more are an error and are dropped) and layers 0 to 15 exist. A track whose weight is below 0.001 is left out, and a
      finished non-looping track of a layer above 0 is left out. When the weights of the first layer's tracks do not add up to 1, they are scaled so
      that they do (equal shares if all are 0) - this holds while the character's bones have no first frame yet. Source only.
AC12. For each bone the list is walked from the last (highest) entry to the first with a budget of 1 that starts full. A track contributes
      `w = trackWeight * boneWeight`, where the bone weight is 1 on a root-layer track and the node's bone weight for the bone on a sub-layer track
      (animation-state AS18); an entry with `w <= 0.001` is skipped; the contribution is `min(w, budget)` and the budget falls by `w` (not below
      0). The bone's result position is the sum of contributions times each track's sampled position, and the rotation is built by
      successive spherical interpolation: the second contributing track is blended into the first with fraction `w2 / (w1 + w2)`, the third with
      `w3 / (w1 + w2 + w3)`, and so on (the blend is the engine's: spherical along the shortest arc, but with plain linear weights when the two quaternions are within about 52 degrees, `|dot|` above 0.9, the result normalised when it is made a matrix; the dumps of AC19 follow it to 1e-5). **If budget is left after all tracks the remainder is taken from the bone's pose of the previous update**
      (position added with weight = budget, rotation and scale blended with the contributed total as the fraction), so a pose fades in from, and out
      to, the pose the character had; this does not happen on the first frame. The result is stored as the bone's local transform. Source only.
AC13. Weights of one node's tracks are smooth ramps, not linear: when a node becomes active its weight rises over its blend-in time, when it is
      deactivated falls over its blend-out time, and the weight used is the ease function `f(x) = 2 x^2` for `x < 0.5` and
      `0.5 + (1 - (2 - 2x)^2) / 2` for `x >= 0.5` of the raw fraction `x = time / blendTime` (0 to 1). Blend times: animation-state AS13.
      The track weights of a played node are visible through the Lua API (`dbgGetAnimTrackWeight`, animation-api.md); the ramp is
      measured in animation-state's oracle table. Source: class E; the shape of the ramp is checked by the trace in animation-state AS-E.
AC14. The mixed local transforms are turned into model-space transforms by multiplying each bone's local transform by its parent's model transform
      from the root down, and the **skin matrix** of a bone is its model transform times the mesh's rest offset (the inverse rest pose) for that
      bone of the mesh being drawn (the mesh's bone list is mapped to the animation skeleton's by bone name; a mesh bone with no animation bone
      gets the identity skin matrix). The skin matrices go to the shader as the palette (models-scene.md MS10). Source only.

## Root motion (tier exact, measured)

AC15. **Root motion bone.** Each node names the bone that carries the movement (`m_DeferredBoneName`, default `Translation_Data`; the stock nodes
      that name one use `Bip01` 129 times, the empty name 29 times meaning the default, and one `Dummy01`) and an axis mode (all 143 stock nodes that
      give one say `Z`; the default of a node that gives none is `Y`). The bone is not drawn moving: its position is held fixed to the clip's start
      value (the mixed pose gets "the bone's own position plus the counter position", so it does not move the picture) while the difference
      between its position at the previous and at the current time is given to the game as the movement of the character. Source: class E; data for
      the node values.
AC16. **Movement per update.** For each live track whose root-motion weight is above 0.001 (walking from the last track of the list, with a budget
      of 1 as in AC12), the displacement of the root bone between the previous and the current track time is read (for a looping track that wrapped,
      from the previous time to the clip end and from 0 to the current time); the displacement is the bone's position difference as a horizontal
      vector (axis mode `Y`: x and minus z of the bone's position; mode `Z`: x and y), the sum over tracks weighted by `weight * boneWeight`
      (a node with `m_useDeferredMovement` false contributes nothing; default true), then turned by the character's rendered body angle and
      **multiplied by the motion scale 1.6** (media/AnimSets/Defaults.xml, `MotionScale`), and the game moves the character by that vector.
      Rotation works the same way with the bone's rotation about the up axis, weighted by `m_deferredRotationScale` and the **rotation scale 1.1**
      (`RotationScale`), when the node says `m_useDeferedRotation` (default false). The sum of rotation weights is the "deferred rotation weight" that
      decides how much of the character's turning comes from the clip (animation-state AS23). Source: class E and data (`Defaults.xml`).
      **The side of the displacement** runs to the character's left in both axis modes (a left strafe has a positive x with the movement bone in the first mode; the turn-around clips' movement bone in the second mode has its side to the left like the
      walking clips'), so a place built from the clips' sums takes the side with the right-negative sign in both modes (measured: the walking turn-around's position error rms falls from 0.160 to 0.084 tiles with the sign alone). The second mode's side is a few
      thousandths of a tile an update. Measured on the aiming captures `aim-a`, `aim-b` (48 scenarios): the recorded place of 96 percent of the updates is the previous place plus the clips' sum, on the stock's float places (1/1024 tile at x about 10,690), with
      the aim layer's idle clip at root weight 0 (the default list has neither the movement bone nor its parent); the aiming grid's speeds 0.9944, 0.938 and 0.746 (AIM-S) are those places rounded, the clips' own travel is 1.0205, 0.961 and 0.7212 tiles a second at the strafe variable 0.72.
      **The turn clips' movement is composed by AC16a, not by a fixed line.** The line of travel of a turn-around clip that looks fixed on the map, with a lean that shrinks as the clip plays (a left turn leans clockwise,
      a right turn the other way; +21 degrees at 0.10 s down to +9 at 0.35 s for the running left turn), is the result of AC16a and needs no table: the clip's own twist is taken out of its travel and the body angle, which the clip itself turns, is put back.
AC16a. **Composition of the movement of one update (tier: exact against the stock's logged movement; derived, nothing fitted).** The movement of an update is made so, for every live track, in the order of AC12 (from the last of the list to the first, a budget of 1 that the track weights use up,
       `min(weight, budget)` taken from each; the list is by layer, then by weight, ascending, so a sub-layer's turn clip comes before the run tracks and of two run tracks the heavier comes first):
       (1) the **step** of the track is the difference of its movement bone between the time the track had in the update before and the time it has now (a new track: from the start of the clip; a looping track that wrapped: to the clip's end and from its start);
           a run, walk, sprint or idle clip uses the bone `Translation_Data` (forward is minus z, side is x, AC15); a turn clip (every turn node of the animation-set folders `turning`, `turningMovement180`, `turningIdle180` and `turningAim180`, sneaking and low-sneaking ones included, says bone `Bip01`, axis z, deferred rotation on) uses the bone `Bip01` (x and y of its position);
       (2) the step of a **turn clip** is first **turned back by the clip's own absolute twist at the current time**: the twist is the angle in the horizontal plane that the bone's rotation gives to the bone's x axis (taken from the clip file's quaternion with the signs of its vector part reversed; for `Bob_RunToTurn180L` it reads 90 degrees at time 0 and falls to -86 at 0.73 s, and 1.1 times the clip's own
           turn is what the body angle takes, AC19); the step keeps its length, is turned by minus (twist plus a quarter turn) and reversed. A plain clip's step is not turned;
       (3) the weighted steps are summed, the sum is turned by the **body angle of this update plus a quarter turn** (the angle after this update's step, AC20c) and reversed, and multiplied by the motion scale 1.6 (AC16);
       (4) a **finished** non-looping turn clip (its time at its duration, the last frame held, animation-state AS29) is skipped: it adds no step and uses up no budget (so the body is turned by the plain step, AC19).
       The heading of a turn clip's travel on the map is therefore the body angle minus the clip's own twist plus a constant, and the body angle gains 1.1 times the clip's turn (one update late, AC20c) while the clip's twist gains 1.0 times: the heading drifts 0.1 times the turn done, plus the
       share of the body's plain step that the clip's weight leaves (AC20c's second term), plus the clip's constant start twist (left and right clips of one family differ in it): that is the "lean". **Entered with the body already turning** (the first key change of a circle: the body steps 2.75 degrees an update at run before
       the turn-around flag rises), the first four updates' clip weights are 0.056, 0.222, 0.5, 0.778 and the body keeps the plain step weighted by one minus the clip's weight, so the clip's travel follows the turning body for the first updates and then holds its line; a fixed line from the heading at the start of the turn-around
       with a table of leans per clip (what ours has, taken from steady-body turns) shortens the travel of those four updates: speeds of ours 4.08, 3.63, 2.64, 1.80 tiles a second against the stock's 4.22, 4.12, 3.66, 2.83 (`circle_run_asdw_8`, updates 145 to 148, the speed of an update is the
       movement of the update before, AC16b). Rebuilt from the logged tracks of the same rows (`circle_run_asdw_8` updates 144 to 151, track weights Run 0.647, 0.638, 0.5, 0.222, 0.056 and the turn clip 0.056, 0.222, 0.5, 0.778, 0.944, 1.0) the rule gives the logged movement vector to 1e-5 tile in every one of the eight updates.
       **Measured, all stock captures with a movement log (`tests/oracle/anim/check_turn_movement.py`; its inputs per row are the track list with times and weights and the body angle of the log, and the clip files read from the install at run time): 22,331 of 22,335 rows that have a turn clip and only run, walk and turn clips live agree within 1e-4 tile (99.98 percent), 33,792 of 33,814
       rows with a run or walk clip only (99.93), by family: running turn-around 18,052 of 18,054 rows with such a clip live, walking turn-around 1,585 of 1,587, start turn to a run 659 of 659, start turn to a walk 11 of 11.** The 26 rows (of 56,149) that differ by more than 1e-4 are: rows after a hitch of the real frame time (6; the row covers 3 to 6 updates of movement), the first update of a sprint's start with three run tracks under weight 0.03 (5), rows where a fresh track of the same clip starts beside the old one (3), and one row at the release of the keys with an idle turn clip live; the rule has no case it does not explain. Of the 22,335 rows,
       9,095 of `circle-a` and 5,882 of `circle-b` were never used for the earlier lines (those were taken from `core-c`, `owner2-a`, `mash-a` and one more capture): 9,095 and 5,880 of them agree within 1e-4, as do 1,979 of 1,979 of `core-c`, 2,316 of 2,316 of `owner2-a`, 1,069 of 1,069 of `core-b` and 1,992 of 1,994 of `mash-a`; the rule has no fitted number (the scale 1.6 and 1.1, the bones and the order are data and rule), so there is no hold-out to report apart. The sneaking turn clips (`Bob_RunSneakToTurn180L` and the other sneak and low-sneak turn clips) have the same bone, axis and deferred rotation in their nodes; there is no stock row of them, so
       the rule is checked on them by data only (unconfirmed, no lean table is needed for them). Source: class E (the rule: counter-rotation by the clip twist, the budget, the finished-track skip, the rotation by the body angle) and oracle (the 99.98 percent); data (the node settings of the turn nodes).
AC16b. **The movement of an update is applied one update later (measured).** The place the log shows for update n + 1 is the place of update n plus the movement made at update n (the median distance to the place of update n plus the movement of update n is 3.5e-4 tile, the places are on a grid of 1/1024 tile at x about 10,690, against 1.5e-3 tile when the movement
       of update n + 1 is taken: 393 of 435 rows of `circle_run_asdw_8` are nearer the first). The speeds of the table in AC16a are those places' differences. Source: oracle.

AC17. **Check against the measured speeds.** The root bone of `Bob_Walk` moves 0.944882 clip units forward in its 0.6667 s, `Bob_Run` 2.094488 and
      `Bob_Sprint` 2.755905, `Bob_WalkSlow` 0.5906. With AC16 and the node speed scales of the stock nodes (walk and run nodes 1.04, sprint 0.96;
      the speeds of the sub-clips of a blend field are not used, animation-state AS15) the prediction for the full walk, run and sprint variable
      is 2.358, 5.228 and 6.350 tiles per second and 1.474 for the slowest walk; the measured values of spec/sim/client-rates.md G2 at the same
      variables are 2.359, 5.216, 6.335 and 1.461: **errors -0.04, +0.23, +0.24 and +0.90 percent**. So the player's walking speed is exactly the
      clips' travel times the motion scale times the playing speed, and the speed variables only move the blend between the clips. Source:
      oracle (the speeds), data (clips, nodes, Defaults.xml); `check_root_motion.py`.
AC17b. **Zombies obey the same law, to a tenth of a percent.** The stock zombie walk nodes (the `walktoward` state of the `zombie` animation set, speeds resolved up their `x_extends`
       chain: a node that writes no speed takes its parent's 0.80) and the clips' root travel (`Translation_Data` forward distance, clip seconds in brackets) give,
       with MotionScale 1.6: walk type 1 (`Zombie_Walk` 0.5512, 0.667 s, node 0.92) 1.217 tiles per second; type 3 (`Zombie_Walk3` 0.9913, 1.0 s, 0.80) 1.269; type 4
       (`Zombie_Walk4` 0.9913, 0.667 s, 0.60) 1.428; type 5 (`Zombie_Walk3`, 0.92) 1.459; sprinter 1 (`Zombie_Sprint` 1.8898, 0.667 s, 0.80) 3.628; shambler slow1
       (`Zombie_Walk5` 0.3661, 1.0 s, 0.80) 0.469; slow2 (`Zombie_Walk2` 0.6295, 0.64) 0.645; slow3 (`Zombie_Walk5`, 0.72) 0.422 - against the measured
       [client-rates](../sim/client-rates.md) Z1 values 1.217, 1.269, 1.428, 1.459, 3.629, 0.469, 0.639 and 0.425: errors 0.00, -0.01, -0.03, +0.02, -0.02, -0.07,
       +0.88 and -0.75 percent. The walking speed of every zombie kind is therefore a property of the clip files, with no speed table of its own. Source: oracle (the
       speeds), data; `check_root_motion.py` (zombie rows).
AC18. Movement does not accumulate in the first frame after a track starts (the previous time of a new track is its start). Source only.

## Twist, re-parenting and the drawn angle (the upper body follows the aim; tier exact, rebuilt from the stock's bones)

Measurement: the java agent of `docs/parity/oracle.md` ("Player motion", hooks in the gitignored `.local/oracle-hooks/`) dumped the stock player's bones at paused updates of the
motion oracle: per bone the final local and model matrices, per live track its own local matrix of every bone with its blend weight and bone weights, and the animation
player's angle variables. Sessions `pose-a` (run `pmpose-20261109T040331Z-9a9e79`, the grid below: 106 scenarios, 132 scenario runs with the repeats of unclean ones) and `pose-b` (armed aims), smoke run `pmpose-20261109T035539Z-01a9b2`. `tools/parity/player_motion/twist_check.py`
does the rest of an update from the tracks alone (the mix AC12, the twist AC19b, the re-parenting AC20b) and compares the model matrices: **every dump it can rebuild
(101 of the 116 of `pose-a`: 72 aiming, 17 turning with the twist on, 12 with it off; and all 12 of `pose-b`) agrees within 0.001 per matrix element**, so AC19b and AC20b are exact, not approximate. A dump it cannot rebuild has bones with weight left over for the previous update's pose,
which one dump does not hold (turn clips during their blend). The numbers below are from those dumps unless a rule says otherwise; the rest is source only.

AC19. **The angles.** The animation player keeps a *body angle* (the angle the model is drawn at, less a quarter turn; east 0, south a quarter turn), takes the *wanted angle*
      from the character's forward direction (set by the game code every update, `getAnimAngle()`), and keeps a *twist* and a *shoulder twist*. The *target twist* is the signed difference from
      the body angle to the wanted angle, wrapped to plus and minus pi; the twist follows it clamped to plus and minus the *maximum twist* (the `m_maxTorsoTwist` of the playing nodes,
      blended by node weight from the last live node with a budget of 1, each clamped by the parent layer's value; 15 degrees is the default of a node, so in the
      aim and strafe states the clamp measured is 15.00 degrees). **The weight that no node of the bottom layer uses** (the idle node leaving while the run node waits behind its
      transition clip at weight 0, a node still rising, so that the nodes' weights sum to less than 1) takes the default 15 degrees, not a larger limit; 70 degrees is only the ceiling above every node's own
      limit, which no blend reaches. Measured (the 31 cases of the face probe, runs `coneface`, `conefaceb`, `conefacec`, agent traces `.local/oracle-hooks/out/face-a`, `face-b`, `face-c`): the maximum twist stays 15 degrees through the
      whole start of a run from standing (40 updates with the run node held at weight 0) and never goes above 45 in the aim swing; with the unused weight at 15 the maximum twist is within **0.15 to 4.0 degrees rms** of the stock's in all 31 cases. Whether the weight no node of an upper layer uses also takes 15, or the limit of the layer below, is not
      distinguished by these cases (our engine uses the layer below's: [QUESTIONS](../QUESTIONS.md) render.anim.maxtwist.001). The part of the target twist beyond the clamp is the *excess twist* (it makes the body turn). Each update, after the bones
      are mixed and before the movement is computed (AC20c): the body angle moves toward the wanted angle by `0.15 * m` radians (at most pi), `m = frame seconds * 0.8 * 60 * speed bias` (0.8 at 60 updates
      per second and normal speed), scaled by the angle step variable (`getAnimAngleStepDelta()` of the character, animation-state AS23); the twist moves toward its target by the same step times the
      twist delta variable (`getAnimAngleTwistDelta()`, 0.9 in the stock states measured, 0 would freeze it); the shoulder twist moves toward the twist at 0.55 of that speed. A step never passes its
      goal. All three are in radians in the dumps. Measured, a 90 degree turn of a walking player (key change at update 60, dumps at updates 62, 64, 66, 68, 70, 72, 75, 80): the twist is at the 15 degree clamp at the first dump and the shoulder twist is 9.59, 15.00, 15.00, 15.00, 15.00, 15.00, 13.75 (the target twist has fallen under the clamp) and 0.00 degrees. While aiming and standing or strafing with the body at the wanted angle, all three are 0.
      Cross-check with the measured turns ([client-rates](../sim/client-rates.md) T1: 3.45 degrees per update at 60 updates per second for turns up to 90 degrees): the base step is
      0.15 * 0.8 = 0.12 rad = 6.9 degrees per update, so the state code's step variable is about 0.5 in those states (the dumps show `angleStepDelta` 0.5 in the walking turn, 0.4 in the running one, 0 when the
      body is at the wanted angle). Source: class E for the rates and the clamp rule; oracle for the clamp, the shoulder twist values and the variables above.
      **Measured step per update (clean runs without pauses, 2026-11-10, run `core-b`, scenarios `turn_walk_d_s`, `turn_run_d_a`, `reversal_walk_da`, `reversal_sprint_da`; 60 updates a second):** the step variable is 0.5 walking and
      standing, 0.4 running and 0.375 sprinting (`(1 - 1/2) x turn delta` with the turn delta 1.0, 0.8, 0.75: [player-locomotion](../sim/player-locomotion.md) PL-T2) and the body angle moves **3.438, 2.750 and 2.578 degrees an update**
      (`0.15 x 0.8 x` the variable, in radians), update after update, until the wanted angle is reached. A pause of the world for a picture (the `shot` of the replay) makes the next update a double step; the "4.1 degrees an update" of a running turn
      that was reported from the `pose_turn_*` dumps is that artifact (shots every second update of the turn), not a rate of the game: the clean running turn and ours both step 2.75 degrees.
AC19a. **When the twist is applied, and with what weight.** Only people (the player and the other players) twist. A character twists when its twist switch is on: off while attacking, knocked down,
       getting up or performing a timed action; on while aiming; otherwise off while sneaking and on when the target twist is more than 1 degree. The *shoulder twist weight* is 1.0 while aiming,
       otherwise 0.6 while sneaking and 0.75 (measured on a walking and a running turn: 0.75). Zombies and animals never twist (their switch is always off), nor do vehicles, mannequins and
       ragdolling characters. When the switch is off the five bones are left as the mix made them. Source: class E; oracle for aiming (switch on, weight 1.00, 72 dumps), walking and running turns
       (switch on, weight 0.75; off once the target twist is under 1 degree), standing and walking without the aim (off); **sneaking measured 2026-11-10** (run `pmsneak-20261111T031146Z-c54da3`, bone dumps `.local/oracle-hooks/out/sneak-a`, 3 sneaking turns, 27 dumps at the updates 62 to 90): the switch is **off in every dump while sneaking and not aiming** (a walking turn of 90 and 180 degrees and a running turn of 90, target twist 13 to 170 degrees) although the twist and shoulder twist angles step to their clamp as in a plain turn (15 degrees, 5 and 10 at the top of a turn-around), and the weight variable reads 0.6 (so 0.6 is real but unreachable: nothing is applied while it is read); sneaking **and aiming** (pointer south with keys north-west, north and none, 3 dumps) is switch on, weight 1.0, maximum twist 15 degrees moving and 45 standing, as without the sneak. **The switches of the other states, measured 2026-11-10** (run `twist_states-20261111T034446Z-24d545`, valid, `tests/oracle/player_motion/twist_states.lua`, bone dumps `.local/golden/player_motion/twist-states/`; the aim input held throughout, which is switch on, weight 1.0, maximum twist 45): **performing a timed action** (eating, action variable `PerformingAction` `Eat`, 60 updates in): **switch off**, maximum twist 15; **attacking** (a hammer swing, 12 updates after the click, step variable 0.5): **switch off**, maximum twist 15, and on again 32 updates after the click; **getting up** after a knock-down (the state `getup`, 25 and about 60 updates after the knock-down flag with the aim input still held): **switch off**, and on again when the state is back to `aim`. The twist angles keep their values while the switch is off (8.7 degrees held through the knock-down and the get-up). Not captured: the state `knockeddown` itself (the flagged knock-down was already in `getup` at the first dump), a hit reaction and a remote player (no event can be raised from Lua: [player-states](../sim/player-states.md), the gap).
AC19b. **What the twist does to the bones.** The five *twist bones* are, in this order, `Bip01_Pelvis`, `Bip01_Spine`, `Bip01_Spine1` (the shoulders), `Bip01_Neck` and `Bip01_Head`. Define the **heading** of a bone as the angle
       `atan2(x, z)` of the horizontal part of its reference axis in model space, the reference axis being the bone's local -Z axis carried by the bone's current model matrix (in the stock's row-vector
       layout the negated third row of the 3 by 3 part). A walking, not aiming pose has the head at about 0 (-0.2 degrees measured) and the shoulders at 4.6, the aim idle upper body has the shoulders 22.0
       degrees ahead of the head. A turn adds to a heading when it turns the model's +Z axis toward +X; a positive twist angle is a positive heading. Then, once per update for a twisting character, after the mix and
       before the re-parenting:
       1. the **full turn** is `phi = wrap(shoulder twist - heading of the head bone)`, the head measured on the mixed pose before any twist bone has been turned this update (not clamped: only the twist is clamped);
       2. one **step** is the turn `phi` blended with no turn by the fraction `w / 4`, `w` the shoulder twist weight (AC19a), 4 being the number of twist bones minus one. The blend is the engine's quaternion blend
          (spherical, but with plain linear weights when the two are within about 52 degrees of each other, which makes the step 0.2 percent short of `w / 4 * phi` at a 15 degree turn and 1 percent at 45; every dump follows it to 1e-3);
       3. the steps are applied one after the other, in the order Pelvis, Spine, Spine1, Neck, and then, **when the character is aiming, Spine1 again, otherwise Head**: each application turns the bone about the vertical axis through its own
          origin by one step (a model-space turn, adding the step to the headings of the bone's axes), recomputing the bone's local matrix against its parent's current model matrix, so that every child keeps its own local matrix
          and follows (a bone's turn is its own steps plus its ancestors' steps). Totals, in steps: aiming 1, 2, 4, 5 and 5 for Pelvis, Spine, Spine1, Neck and Head; not aiming 1, 2, 3, 4 and 5. At full weight and
          aiming the shoulders therefore end `phi` further round and the head `1.25 * phi` further round, i.e. 25 percent past where the head was asked to point. Nothing is turned when the head's heading already equals the twist angle, or is exactly opposite to it.
       Example (stock, pointer south, key south-west, update 90): head heading 12.09 degrees, twist angle 0, so phi = -12.09; the five turns of 3.02 degrees give Pelvis -3.02, Spine -6.04, Spine1 -12.08, Neck -15.10, Head -15.10, the head ending at -3.01.
       Consequence for the aim stance (weight 1, twist angle 0): the shoulders end at `shoulders - head + twist angle` of the mix, i.e. at the head-to-shoulders offset of the aim idle upper body whatever the strafe
       clip below does (AC19c). Source: class E; oracle, exact (the final bones of every rebuilt dump).
AC19c. **The aim stance, measured** (`pose-a`: the right button held, no weapon, walking, the pointer 400 pixels away in each of the eight screen directions, the move key in each of the eight, 64 cases, and standing, 8 cases; headings of
       AC19b in degrees, the shoulder line being the heading of the vector from the left to the right upper arm bone's position; "mix" is the pose before the twist, which is what a pose without AC19b gives; the facing is the pointer). The key cases go round in the sense of the screen clock from the facing: 0 toward the aim,
       2 to the right of the facing (a strafe to the right), 4 backward, 6 to the left. The clips are those at the cardinal pointers (the diagonal pointers blend a diagonal clip in, at shares of 0.34 to 0.55):

       | key | layer 0 clips (weight 1) | full turn phi | shoulders: mix, after | head: mix, after | shoulder line: mix, after |
       |---|---|---|---|---|---|
       | 0 | `Bob_WalkAim1Hand` | -11 to -9 | 31 to 33, 22 | 9 to 11, -3 | -58 to -55, -69 |
       | 1 | `Bob_WalkAim1Hand_DiagR` | -15 to -9 | 31 to 37, 22 | 9 to 15, -4 to -2 | -57 to -50, -69 |
       | 2 | `Bob_Strafe_Right` | -24 to -22 | 44 to 46, 22 | 22 to 24, -6 to -5 | -42 to -39, -69 |
       | 3 | `Bob_WalkBwdAim1Hand_DiagR` | -13 to -10 | 31 to 35, 22 | 10 to 13, -3 to -2 | -57 to -52, -69 |
       | 4 | `Bob_WalkBwdAim1Hand` | -14 | 36, 22 | 14, -3 | -52, -69 |
       | 5 | `Bob_WalkBwdAim1Hand_DiagL` | -12 to 0 | 22 to 34, 21 to 22 | 0 to 12, -4 to 0 | -69 to -54, -69 |
       | 6 | `Bob_Strafe_Left` | 9 to 18 | 4 to 13, 22 | -18 to -9, 2 to 4 | -91 to -80, -69 |
       | 7 | `Bob_WalkAim1Hand_DiagL` | -12 to 0 | 22 to 34, 22 | 0 to 12, -3 to 0 | -69 to -54, -69 |

       (the spread inside a row is the eight pointer directions, which differ in how far the body has turned and which diagonal clip is blended in; the exact numbers per dump are printed by `twist_check.py --table`).
       What it shows: **the shoulders, the head and the shoulder line end at the same heading in every case** (shoulders 21.2 to 22.3 degrees, head -6 to +4.5, shoulder line -69.4 to -68.5, against -85 for a plain walk and -92 for the hips) while the
       mix swings over 40 degrees across the clips (shoulders 4 to 46, shoulder line -39 to -91): in the mix the strafe to the right has the shoulders 22 to 24 degrees more turned than the stock draws them (the "profile" look of a pose
       without AC19b), the strafe to the left 9 to 18 degrees less; the legs are the clip's (AC20b). Standing and aiming (key none, the aim idle clip alone): the same law with a twist angle that is not 0, because the maximum twist of the standing aim
       is 45 degrees (the aim node's value; the strafe states clamp the sub-layer node at the parent layer's 15), so a pointer within 45 degrees of the body leaves the body angle where it is and the shoulders take the
       difference: pointer 16.7 degrees round, body unmoved, twist 16.7, the shoulders end at 22.0 + 16.7 = 38.7 (measured 38.8). With a weapon in the hands (`pose-b`: 12 dumps, pointer south, keys north, east, west and none; all rebuilt within 0.0001) the aim idle clip is another one and the shoulders end at its own offset from the head: 22 degrees for a hammer
       (`Bob_IdleAim1Hand`, as with bare hands), 41 for a pistol (`Bob_IdleAimHandgun` over `Bob_StrafeAimHandgun_*`), 45 for an axe held in both hands (`Bob_IdleAimBat` over `Bob_StrafeAimBat_*`); the head ends within 5 degrees of 0 in all.
       The law is therefore: **the shoulders end at (the aim idle clip's shoulders minus its head heading) plus the twist angle**; the offset is a property of the clip. Source: oracle.
AC20. A character that is ragdolling is not twisted; the twist bone list of an animal is its head bone only (and its switch is off, AC19a). For both people and animals the **counter-rotation bone** is
      `Bip01`: when a playing track uses deferred rotation (`m_useDeferedRotation`), the heading part of that bone's rotation (the turn about the vertical axis; the other two Euler angles are kept) is replaced by
      a fixed quarter turn for that track, so the drawn model does not turn by the clip's own rotation; the body angle takes the clip's rotation instead (AC16). **No other track is counter-rotated**: the aim,
      strafe, walk and run tracks carry their own root heading (the aim idle clip has the root heading -60 degrees and the strafe clips -70 to -72, against -93 for the walk), and it stays in the pose.
      Measured: the root bone's rotation in 61 aim dumps equals the plain mix of the tracks' own rotations (largest difference 1e-5). Source: class E; oracle for the aim and walk tracks.
AC20a. **The drawn angle.** The model is drawn turned about the vertical axis by the body angle plus a quarter turn, and by nothing else: no yaw from the twist, the aim, the move variables (`DeltaX`,
       `DeltaY`), the angle between the move key and the facing, the root bone's heading or the direction of the key, in any of the 45 degree cases measured. What makes a strafe or an aim look front on or in profile is
       the pose: the track rotations including the root's (AC20), the twist (AC19b) and the re-parenting (AC20b). Source: class E; oracle (the rebuilt dumps reproduce the final pose with no other yaw).
AC20b. **Re-parenting (people only, not animals).** The player's `Bip01_L_Thigh` and `Bip01_R_Thigh` are re-parented to `Bip01`, `Bip01_L_Clavicle` and `Bip01_R_Clavicle` to `Bip01_Spine1`, `Bip01_Prop1` to `Bip01_R_Hand` and
       `Bip01_Prop2` to `Bip01_L_Hand`. These six bones are not mixed in the ordinary pass of AC12 (their local transform keeps last update's value until the pass below). After the twist, in the order listed, each is
       made like this: walk the live tracks as AC12 does (last entry first, weight = track weight times the track's bone weight for the bone, unit budget, entries at or under 0.001 skipped); for a track take the bone's own
       local matrix `P` in the track, the model matrices `UA` of its old parent and `UB` of its new parent in the same track (the products of the track's own local matrices up to the root), and form
       `P * UA * inverse(UB) * MB * inverse(MA)`, where `MA` and `MB` are the *current* model matrices of the old and the new parent (after the twist and after the bones re-parented before this one;
       matrices multiplied in the row-vector order of AC14, a bone's model matrix being its local times its parent's); its position and rotation are blended over the tracks exactly as AC12 does (the budget left over goes to
       the bone's previous value as there). The bone then keeps the placement the track gives it relative to its new parent and follows the new parent's current pose instead of the old one's: **the legs are not
       turned by the pelvis and spine twist** (the thigh model matrices of every aim dump are unchanged by the twist, difference under 1e-4), **the arms follow the shoulders** (the clavicle turns as Spine1 does, not as the
       neck does, which has one step more) and the held items follow the hands. Without a twist the result is the plain mix for a single track and differs a little where tracks blend. Source: class E; oracle,
       exact (thighs, clavicles, props in every rebuilt dump).
AC20c. **The order of one update of one character** (the animation player's update): the tracks advance (AC7) and the live list is made (AC11); the bones except the six of AC20b are mixed (AC12, with the leftover
       weight taken from the previous update's *final* bones, that is after the twist and the re-parenting, and the counter-rotation of AC20); the body angle, twist and shoulder twist step (AC19), the body angle
       using the deferred rotation and its weight left by the previous update's movement calculation; the movement of the update is made from the root bone's travel and turned by the *new* rendered body angle (AC16),
       which also sets the deferred rotation and weight for the next update's step; the twist (AC19b); the re-parenting (AC20b); the model matrices (AC14). Source: class E; **the order of the angle step against the
       movement is measured (2026-11-10, run `core-c` (valid), the 14 non-aiming scenario runs of the session, 15,922 updates, and the 180 degree running turn with the turn clip of `turn_run_d_a` in particular): the body angle step of update `u` equals
       `d(u-1) x w(u-1) + (1 - w(u-1)) x s(u)`, with `d` and `w` the deferred rotation and its weight that the movement calculation left at the end of update `u - 1` (the values the log reads after that update) and `s` the plain step toward
       the wanted angle (2.75 degrees running, capped at the angle left), to 0.001 degrees in every update of a run without hitches (the 72 updates of 15,922 that differ by more than 0.05 degree are all in runs with timing hitches). So the step reads the previous update's deferred rotation, not the one the same update's movement
       makes. Example: at the end of update 91 the log reads deferred rotation -1.7335 degrees and weight 0.2222; update 92 steps -1.7335 x 0.2222 - 2.75 x 0.7778 = -2.524 degrees, as logged.**

## Runtime animation scripts (tier exact for the data)

AC21. `animation <Name>` blocks (`media/scripts/generated/animations.txt`, the script kind `runtime_animation`) build a clip at load time from frames of other clips:
      the stock file has two, `Runtime1` with two `CopyFrame` commands (`frame`, `source` clip name, `sourceFrame`) and `Runtime2` with one `CopyFrames` command (`frame`,
      `source`, `sourceFrame1`, `sourceFrame2`), both copying frames 1 to 21 of `Bob_IdleDrinkPopCan`. No animation node, Lua file or script names them (searched), so they
      are test leftovers; the engine reads the block (names, bodies, version as in [small-kinds](../data/small-kinds.md)) and need not execute it. Mods can use the same
      commands to make clips; the frame numbering is not specified (question in QUESTIONS, anim.clips.skin.001's neighbour). Source: data.

## Not covered

How the FBX and glTF animation paths convert (scale 0.01, a quarter turn about x on the root; no stock animation uses them), bone re-parenting (used
for carried items, source only), grapple placement (animation-ragdoll AR12), the animated models of non-character objects (media/models_X door
glb files with their own animation, `IsoObject` animations: models-formats MF14), and the frame-by-frame bone transform output, which no Lua call
reaches on this build (animation-api AP14).

## Randomness

The start position of a looping node can be advanced by a random fraction of the clip (`m_randomAdvanceFraction`, animation-state AS9), and a node
with several clips picks one at random each time it starts (AS9). Both are uniform draws; statistical parity.

## Lua-visible API

`IsoGameCharacter:dbgGetAnimTrack(layerIdx, trackIdx)`, `dbgGetAnimTrackName(layerIdx, trackIdx)`, `dbgGetAnimTrackTime(layerIdx, trackIdx)`, `dbgGetAnimTrackWeight(layerIdx, trackIdx)`, `getDeferredMovement()`,
`getDeferredAngleDelta()`, `getDeferredRotationWeight()`, `getAnimationDebug()`, `getCurrentAnimationTranslationTarget()`,
`getNextAnimationTranslationLength()`, `hasAnimationPlayer()`, `getAnimationPlayer()`. Details in [animation-api](animation-api.md).

## Harness

`tests/oracle/anim/check_formats.py` (file facts AC1 to AC6, totals must equal the table above), `tests/oracle/anim/check_root_motion.py` (AC17, at
most 2 percent error), `tests/oracle/anim/check_turn_movement.py` (AC16a, AC16b: the movement of one update rebuilt from the logged tracks and the clips, 22,331 of 22,335 turn rows within 1e-4 tile). A renderer's clip reader must decode all 2,232 files without error and give the durations of `formats.json`.
