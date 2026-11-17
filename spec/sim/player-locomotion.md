# Player locomotion: input, gaits, speeds, turning, aiming, terrain, stairs and walk-to

Ledger ids: sim.player.loco.* (rows in `spec/ledger/player.tsv`, merged from the locomotion pass)          Tier: exact for the rules of the
input, the gait choice and the speed variables; the speeds themselves are measured lines (client-rates G2), the turn is statistical in shape
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-locomotion.md". Companions: [client-rates](client-rates.md) (the measured speeds, turn
rate, climbs, stairs, injuries: **read first, nothing in it is repeated here except where this file corrects or extends it**),
[movement-combat](movement-combat.md) (speed variables V1 to V12), [player-collision](player-collision.md) (what stops the player),
[body-skills](body-skills.md) (moodle levels), [anim-sets](../data/anim-sets.md) and [timed-actions](../data/timed-actions.md) (data formats).

Written by a spec writer who **read the decompiled source (class E)** to find the rules and then reproduced the observable ones with the stock
client (the motion oracle, `tools/oracle/client_motion.py`, scripts `tests/oracle/player/locomotion_*.lua`). Every rule says how it is known:
**measured** (an oracle run, with the run id), **data** (the install's item scripts, animation sets or action groups), **earlier** (a rule of
an existing spec that the oracle already confirmed) or **source only** (read, not reproduced: treat as `unconfirmed` and say so in the code).
Names of Lua-visible API members are kept; nothing else is taken from the source's structure.

## Behaviour

A local player is moved by its **animation**, not by a speed number. The player's own update reads the keys, decides a gait (walk, run, sprint,
sneak, aim-walk), and writes four numbers the animation reads (`WalkSpeed`, `RunSpeed`, `WalkInjury`, `StrafeSpeed`); the animation clip that
plays (its root motion) moves the character, scaled by the node's speed scale and the variable; the result is then checked against the world
(player-collision) and slowed by stairs. The facing the clip faces follows the direction of the keys (or the mouse when aiming) at a turn rate.
Other players' characters (remote) are not moved by their animation: they are moved by the received positions (PL-R1).

## Inputs

Keyboard keys (defaults of the install's key table, data `media/lua/shared/keyBinding.lua`): forward W, backward S, left A, right D, run Left Shift,
sprint Left Alt, interact E, crouch (sneak) C, walk-to (a click, `OnPressWalkTo`), cancel action Escape. Game options (`spec/data/client-options.tsv`):
`toggleToRun` false, `toggleToSprint` **true**, `dblTapJogToSprint` false, `toggleToAim` false. A gamepad stick (analogue, same rules with a vector
of any direction) and the auto-walk flag. The character's endurance and heavy-load moodle levels, its worn shoes and carried bags, its leg injuries,
the item in each hand, its square (tree, bush, hedge, stairs, outdoor floor), the climate's ground wetness, its profession.

## Rules: from keys to a move direction

- **PL-I1 Four keys, two axes, eight directions.** Forward and backward are one axis (forward wins when both are down), left and right the other
  (left wins). The two axes give a vector in screen directions; it is turned into a world direction by `world = (screen_y + screen_x, screen_y - screen_x)`
  with forward = (0, -1) and right = (1, 0) in screen terms. So W alone moves toward the world north-west, S alone south-east, A alone south-west, D
  alone north-east, and W+D north, S+D east, S+A south, W+A west (the table of client-rates G3 is this rule, measured). Source for the form; measured
  for the eight directions (earlier G3, 8 stretches).
- **PL-I2 The key vector has no size that matters.** Its length is 1.95 (2.0 with the run key down) but the speed is the animation's, so it is only
  a direction. A vector of length 0 means "not moving". A gamepad stick scales that length by the stick deflection; the deflection does not change
  the speed either (source only; no gamepad run).
- **PL-I3 The sneak key toggles.** A key press (not a hold) flips the sneaking flag. Sneaking persists through standing, walking, running and the other states (nothing in the
  player update clears it; it is copied to the other clients in the player's network flags). Measured: the flag read true after one press, false after two (earlier G7).
- **PL-I4 The run key is a hold; the sprint key is a hold, but with the option `toggleToSprint` (default true) one press of the sprint key
  switches "force sprint" on and it stays on until the character stops moving** (no move direction), the same for `toggleToRun`. While a climb of a
  fence or window has started the toggles are switched off. Source only (the oracle's key presses are held keys, which also satisfy the hold).
  With `dblTapJogToSprint` on, a second press of the run key within 30 update-units of the first starts a sprint that lasts while the run key is held.
- **PL-I5 Auto-walk.** When the auto-walk flag is set and no key gives a direction, the last key direction is used again, every update (the flag is
  set by the gamepad radial menu; no keyboard binding). Source only.
- **PL-I6 The mouse is aim, not move.** Moving the mouse changes the facing only while the aim input is held (the right mouse button or Left Ctrl: PL-A1, [player-aiming](player-aiming.md) AIM-A1). There is no mouse-driven walking
  except the walk-to of PL-P1. Keys that are held while the keyboard is "selecting all" in an inventory window (Ctrl and a direction key over an inventory) do not move the character. Source only.

## Rules: gait choice

- **PL-G1 Standing is `isMoving` false.** `isMoving` is true when a move vector is present (a key held, auto-walk, a gamepad stick), or when the
  character follows a path (PL-P1) and the path says it should be moving. Moving is the only thing that leaves the idle action state for the
  movement, run, sprint or strafe states (action group `player`, data: idle to movement when moving; to run when moving, not aiming and running;
  to sprint when moving, not aiming and sprinting; to strafe when moving and strafing; back to idle when not moving; run to movement when the run
  key is released; sprint to run when sprinting stops while running is still on; strafe to idle only when neither strafing nor moving). Source and data;
  the state names the game reports (`PlayerMovementState` for walking, running and sprinting alike, `IdleState`) are measured (earlier).
- **PL-G2 Running.** The character runs when the run key is down (and running is allowed, which it always is for a player) and the endurance
  moodle level is below 3. At endurance level 3 or 4 the run key is ignored and the walk clip plays (earlier G9: measured).
- **PL-G3 Sprinting.** The character sprints when the sprint key is down, it is moving, and all of the following hold: the endurance moodle level is
  below 2; neither hand holds an item whose script has `EquippedNoSprint = true` (data: the five umbrellas: `UmbrellaBlack`, `UmbrellaBlue`,
  `UmbrellaRed`, `UmbrellaTINTED`, `UmbrellaWhite`); sprinting is allowed (an option the tutorial uses). Sprinting clears the run flag. If the sprint
  key is down but a condition fails, the character runs (earlier G9: endurance measured; the carried-weight case of G9 is the heavy-load fall of the
  run variable, see PL-G4). The item rule is data plus source only. With a gamepad the sprint needs the run button and the sprint button together; running or sprinting switches a
  forced (toggled) aim off. With the sprint key held on a keyboard the sprint flag is the key itself (no run key needed).
- **PL-G4 Forced back to a run.** A sprinting character is put back to running, with the sprint force off, whenever any of these is true: it stands
  on a tree or hedge square (PL-T1), on a square with a collapsed (bent) fence, its `WalkSpeed` variable is below 0.4, or its `WalkInjury` variable
  is **above 0.5 (the signed variable: a wound that makes it negative, PL-V3, does not stop a sprint)**. In the first two cases the character also
  trips: it enters the bumped fall (PL-K4) with the obstacle type tree. When the character's run speed modifier is below 1 (no shoes on, or ruined
  ones) the "cannot sprint" moodle is shown for 300 update-units. Source only; the fall in trees is measured (earlier I1: sprinting through the
  east-arm stretch fell 2 to 3 times in 260 updates).
- **PL-G4a Which variable the sprint test reads (measured 2026-11-16; the turning audit, `docs/parity/turning-audit.md` section 2).** The test of PL-G4 reads the
  variable the character shows as `WalkSpeed`, and the character shows its **run variable** there while it runs or sprints (at heavy-load level 2: 0.35 and 0.35, the
  walk variable 0.50). At heavy-load level 2 (the load between 1.25 and 1.5 times the carrying limit: walk variable 0.50, run variable 0.35) the stock therefore **never sprints**
  with the sprint key held: it runs at 3.34 to 3.40 tile/s (steady, flat ground, 200 updates from standing; the run key gives the same), while a rule that read the walk variable (0.50, over 0.4)
  sprints at 4.83 tile/s (+43 percent), and the A and D spam on the sprint key covers 8.6 tiles in 240 updates against 15.1. Levels 1 (run variable 0.50, sprint 4.81 tile/s) and 4 (0.05, 2.52) agree either way.
  A standing character's first sprint update is a run (LM1), so it shows the run variable from the first moving update on; a walking character that presses the sprint key reads the walk
  variable it showed in the update before (not measured: one update at most). Evidence: stock `ld2_st_sprint_*` and `ld2_ad_sprint_*` (`.local/turnaudit/stock/C`: `WalkSpeed` and `RunSpeed` both 0.35 in every update, node `defaultRun`, never `defaultSprint`).
- **PL-G5 Ghost mode and noclip.** A player in ghost mode or noclip ignores PL-G4, is not solid for the separation of characters, is not
  slowed by trees and is not stopped by walls (noclip). A debug or admin feature; implement it as a flag only. The admin "fast move" cheat (switched together with admin god mode, needs the role capability) changes no
  speed in the player update; it only tells the server's no-clip and speed checks to let the player through ([anti-cheat](../protocol/anti-cheat.md)). Source only.

## Rules: the speed variables, additions to movement-combat V1 to V12

- **PL-V1 Correction: sneaking does not change the speed variables.** client-rates G7 reported "sneaking lowers the variables to walk 0.5 and run
  0.35". The base-speed computation has no sneak term. The golden of that run shows the character's endurance statistic at 0.35 (moodle level 2,
  idle variable 0.51) at the first sneak stretch, and level 2 costs exactly 0.3 (2 x 0.15): the 0.3 was the endurance penalty of a character that
  had sprinted just before. **Measured again at endurance 1.0 (2026-11-10): PL-N1** (the variables stay 0.8 and 0.65 while sneaking, the speed of a sneaking walk is 18 percent and of a sneaking run 19 percent below the plain line at the same
  variable, a different clip; a sneaking sprint is not slower than a sprint).
- **PL-N1 Sneak speeds at full endurance (measured; run `pmsneak-20261111T031146Z-c54da3`, valid, 100 scenario runs, the motion oracle's update-exact input with the sneak flag on, endurance reset to 1.0 each update; `.local/golden/player_motion/sneak-a`).**
  From rest on open ground, key held 90 updates, steady speed as the displacement over the updates 60 to 119 of the hold, in tiles per second (runs of one scenario agree to 0.001 apart from the first row):
  | gait | direction | speed | node |
  |---|---|---|---|
  | walk | east, west (keys D, A) | **1.7821** (every run) | `sneakWalk` |
  | walk | south (S), south-west (SA) | 1.823, 1.816 | `sneakWalk` |
  | walk | north-east (WD) | 1.712 | `sneakWalk` |
  | walk | north-west (W) | 1.603 in 3 runs and 1.816 in 1 (the stock's own ground near that path; read as inconclusive) | `sneakWalk` |
  | run (key R) | east (D), south (S) | **3.396**, 3.397 | `sneakRun` |
  | run | north-west (W) | 2.960 | `sneakRun` |
  | sprint (key P) | east (D), west (A) | **5.298**, 5.296 | `defaultSprint` (the sneak flag changes nothing: the plain sprint is 5.27, client-rates G2) |
  The variables read `WalkSpeed` 0.8 and `RunSpeed` 0.65 with the sneak flag on (PL-V1 confirmed). Relative to the plain lines of client-rates G2 (walk 2.168, run 4.219) a sneaking walk is 0.822 and a sneaking run 0.805 as fast. With real key events
  (`stealth_values.lua`, run `pstealth-20261111T031646Z-f21d60`) a sneaking walk is 1.816. Ours (the engine of 2026-11-09, 120-update stretches): walk 1.7953, run 3.3685, sprint 5.2818, so within 0.8, 0.8 and 0.3 percent of the east, south and sprint lines: **no difference worth a task** (the first updates differ by the start-up of the clip, the `compare.py` position errors of 0.05 tile are the placement of the stock, `docs/parity/oracle.md`).
- **PL-N2 The sneak limp scale** (measured; `pstealth-20261111T031646Z-f21d60`): `sneakLimpSpeedScale` is 0.6 while sneaking and **walking** with a leg injury above 0.1 in size, and 1 otherwise: see [player-stealth](player-stealth.md) PH3 for the values and speeds.
- **PL-N3 The turn while sneaking (measured; run `pmsneak-20261111T031146Z-c54da3`, `sneak_turn_*`).** The body angle step is the walking and running one (0.5 and 0.4 as the step variable, 3.44 and 2.75 degrees an update): a sneaking walk turning 90 degrees steps 3.44 degrees an update for 26 updates, the same as the plain one; the turn clips and the node sequence are those of the plain gaits with the sneak nodes (`sneakWalk`, `sneakRun`). The twist angles still step up to their clamp (15 degrees) but the spine twist is not applied to the bones: see [animation-clips](../render/animation-clips.md) AC19a.
- **PL-V2 The wet-ground and sand terms of V1 apply only outdoors and to natural floors.** Outdoors on a square whose floor is natural ground, the base
  speed falls by 0.25 times the ground-wetness value (0 to 1, the rain's wet-ground value of the climate: spec/sim/calendar-climate.md); on a square
  with sand it falls by 0.05 more; indoors, on a road or on any non-natural floor neither applies. The shoe, bag and endurance terms are unchanged.
  Measured at wetness 0, 0.25, 0.5, 1 on a field and indoors: see PL-W1 (pending/measured marker there).
- **PL-V3 The signed injury variable.** The sign of the walk-injury variable (movement-combat V6: negative when the odd-position parts of the leg list are
  worse) matters in three places: the run penalty uses its size; the sprint stop of PL-G4 uses it signed (> 0.5 only); a size above 0.1 replaces the
  walk variable by the unscaled base speed (V2); for a sneaking walker the limp scale of PL-N3 applies when the size is above 0.1. Source only; V2 and
  V6 are measured.
- **PL-V4 Walk and run variables are scaled by the tree factor on a tree square.** On a square holding a tree (an object of the tree kind, not a bush)
  with tree size 1 or 2 both variables are multiplied by 0.8, with size 3 or 4 by 0.5, and with any other size (5 to 8) by 1; a Park Ranger multiplies
  that factor by 1.5 and a Lumberjack by 1.2 (the larger when both). It is applied after the thermoregulator and after the strafe variable has been computed (the strafe variable is not scaled by it). Source only; PL-S1
  and the tree run measure which squares are "in trees" and the factor.
- **PL-V5 A slowed character.** While a "slow" timer is running (set by a few game effects, for example a trap) the walk and run variables are
  multiplied by 0.05 and the move vector's length by `1 - slowFactor`. The timer is real seconds. Source only.
- **PL-V6 Tutorial.** In the tutorial the run variable is at least 1. Source only (already V10).
- **PL-V7 Traits and skills that do not change position.** The player update builds a movement multiplier (1.0 for walking, 1.5 for running and
  sprinting, times the Sprinting skill factor 0.9, 1.1, 1.15, 1.2, 1.25, 1.3, 1.35, 1.4, 1.45, 1.5, 1.6 for levels 0 to 10, times 1.2 for Athletic, times
  0.99 Overweight, 0.85 Obese, 0.97 above 120 kg, 0.99 Out of Shape, 0.8 Unfit, times 0.7 when aiming and moving, times the Nimble factor 1.0, 1.1, 1.14,
  1.18, 1.22, 1.26, 1.3, 1.0, 1.0, 5, 5 for levels 0 to 10 when aiming) but, in this build, the multiplier is discarded: it only decides that the
  character "is walking". **The Athletic, Overweight, Obese, Out of Shape and Unfit traits and the Nimble level do not change the speed of the
  player in any gait except through the variables of movement-combat V1 and V11.** Source only; consistent with the measurement that the
  sprinting skill raises the run line only through the `Sprinting / 20` term (earlier G2). Do not implement the multiplier.
- **PL-V9 The thermoregulator factor of movement-combat V10 is a step by moodle level.** Walk and run variables are multiplied by 1 at hypothermia and
  hyperthermia moodle level 0 or 1, by 0.66 at level 2, 0.33 at level 3 and 0 at level 4 (the lower of the two moodles' factors wins when both show; they cannot
  at once). It is applied after the cap of 1 and before the aim and tree terms. At factor 0 the character cannot move by animation. Source only (V10 read 1 for the
  healthy scenario player); the moodle thresholds are body-skills M1.
- **PL-V8 The idle variable** `IdleSpeed = 0.01 + 0.25 x endurance level` (earlier V12) plays the idle clips at that speed scale; aiming and strafe
  idle use it (data: node speed scale `IdleSpeed`).

## Rules: how the variables become movement

- **PL-M1 The step per update is the clip's root motion for the update times the node's speed scale and the variable, and nothing else.** Walking
  nodes carry the scales 1.04 (default walk), 0.80 (limping, slow and most weapon variants) and the variable names `WalkSpeed`, `WalkSpeedTrees`,
  `sneakLimpSpeedScale`, `StrafeSpeed`; running nodes 1.04, 0.92 (sneak run) and 0.80; sprint nodes 0.96, 0.80. (Data: `media/AnimSets/player/{movement,run,sprint,strafe,aim}`.)
  The fitted lines of client-rates G2 are the measured result of these clips and are the reference an implementation must reproduce within 3 percent
  until the clips themselves are played; they are exact for the stock shoes, healthy legs and the four weapon-free cases measured. The position
  grid and float quantisation of client-rates G1 apply (PL-M7 makes it a rule of every direction). Earlier + data.
- **PL-M2 Frame-rate independence.** The turn and the step are scaled by the frame multiplier (30 times the frame time), so speeds in tiles per
  second do not depend on the frame rate (earlier G1: 30, 60, 144 per second).
- **PL-M3 Stairs multiply the whole step by 0.75.** After the world check, if the character's current square has stairs (any stair piece), both
  components of the step are multiplied by 0.75, when the step is larger than 0.01 in either component. Source. The measured stair speeds (earlier O3:
  0.70 of the flat speed walking, 0.67 running) came from a standing start 0.5 tile before the stairs, so the clip's start-up curve (G4) is in them;
  the run-up measurement of `locomotion_stairs.lua` is the steady value (see PL-Z2).
- **PL-M4 The height on stairs** is not integrated: the character's height is set from its position on the stair square every update:
  `z = floor level + lerp(a, b, 1 - d)`, `d` the distance from the high end of the piece along the stair direction (fraction 0 to 1 within the square),
  with (a, b) = (0.01, 0.4333) for the bottom piece, (0.4333, 0.7666) for the middle piece and (0.7666, 1.0) for the top piece (the 0.1 "fudge" is
  part of the default rendering mode). Measured: the climb of the stairway of client-rates O3 (run `clean-terrain`, 408 updates of `stairs_up_walk_1`)
  gives z 0.126, 0.384, 0.597, 0.861 at 0.273, 0.883, 0.492 and 0.406 of the way, and the formula gives 0.125, 0.384, 0.597, 0.861 (4 of 4 within 0.002).
  On the top square the character is at the floor above (z integer) from the moment its position leaves the stair squares.
- **PL-M6 Sloped surfaces.** A square whose tile properties give a slope direction (north, south, west or east) and a minimum and maximum height (whole
  percent of a level) sets the character's height to `floor level + lerp(min, max, t) / 100`, `t` the fraction across the square toward the high side
  (`1 - dy` for north, `dy` for south, `1 - dx` for west, `dx` for east), every update, when that height is above 0; leaving a slope whose high side is
  exactly one level up rounds the height to the nearest whole level. A character on a slope is not stopped by the edges between two slope pieces whose edge
  heights agree; edges whose heights differ are blocked. No speed factor. Source only (no slope was walked; the tile property names are in the tile
  definitions: see [tile-definitions](../data/tile-definitions.md)).
- **PL-M5 A remote player is not animated into place.** On a client, the characters of other players are moved only by the positions the network sends
  and, in the three states "collide with wall", "get up" and "bumped", by their own animation. Source only (protocol specs hold the rest).

- **PL-M7 The place is a pair of single-precision numbers and each update's step is added to it in single precision, so the steady speed depends on the key direction (measured; answers the old question "why does the stock walk 2.1963 along A or D and 2.1545 along W or S").**
  The place of a character (x, y, z) is kept as 32-bit floats. Each update the step of PL-M1 (two numbers: the clip's root motion rotated into the world by the body angle; nothing else scales or normalises it) is added to x and to y with
  single-precision addition (round to nearest, ties to even), and the result is the place the world check and the log see. A step is therefore always a whole number of **spacings** of the floats at that place: the spacing of a 32-bit float
  is 2^(e - 23) for a coordinate in [2^e, 2^(e+1)), so at the start place of the matrix (x 10690.5, y 9377.5, both in [8192, 16384)) it is 2^-10 = 0.0009765625 tile, and anywhere in [4096, 8192) it is 2^-11. A walking step is the same every
  update (the walk blend's root motion is 0.036359 tile an update, 2.18154 tiles a second, from the clips), so the rounded step repeats and **the mean speed is that of the rounded step, not of the clip**:
  W alone or S alone (body exactly on the diagonal, step 0.025709 on each axis = 26.33 spacings) adds (26, 26) spacings every update: 26 x sqrt(2) x 2^-10 x 60 = **2.1544** tiles a second (measured 2.1545); D alone (body 0.0108 rad
  short of its facing, step 26.62 and 26.05 spacings) adds (27, -26): **2.1963** (measured 2.1963); A alone adds (-26, 27): **2.1963**; two keys (the step on one axis, 37.23 spacings, the other 0.2) adds (37, 0): 37 x 2^-10 x 60 = **2.1680**
  (measured 2.1680; the older 2.168 of G1 is this number); the unrounded value of every direction is 2.1815. Run, sprint and the sneaking forms follow the same rule with their own per-update step (which is not constant: the rounding then
  averages out in part and leaves the smaller differences of the matrix: run along A 4.2657, D 4.2940, W 4.2269; sprint A and D 5.3033, the others 5.2747; sneak run 3.3974; each equal to the rounded sum of our own unrounded steps to 0.005).
  The same rounding is why G1 found 2.20 at 144 updates a second (a smaller step is a different number of spacings). The rule needs no per-direction constant: the key vector, the 1.95 and 2.0 lengths, the rotation and the clip are unchanged by it.
  Confirmation: **measured**: the place after every update equals the single-precision sum of the place and the logged step in 46,197 of 46,833 clean updates of the goldens (98.64 percent; of the 636 others 580 are more than three spacings off (a wall or fence the matrix's
  obstacle test does not see, or a hitch's double step) and 55 one spacing off (the log has six decimals), 1 two or three); applied to **our own** logged steps (our movement unrounded), the rule brings the steady speed of 110 of 110 clean
  scenarios with a long hold to within 0.005 tile a second of the stock (27 of 110 before the rounding), and 243 of 313 more that the other differences (objects, aiming) leave in (38 before): `python3 tests/oracle/anim/check_steady_speed_rounding.py`.
  Source: the base class of every moving object keeps its place as floats and adds the step to the next place as floats (read; the player, zombies and animals share it, measured on the player only).
  Difference from ours before the fix: ours keeps the place as 64-bit numbers (steady walk 2.1815 in every direction, queue task LM4). Not measured: places at other coordinates (the rule says what to expect: the spacing there), the zombies' own steps.

## Rules: the start of a walk or run, the blend shares, and the state of the character that sets them (PL-B1 to PL-B10)

Written 2026-11-16 (spec writer, class E read: yes, paths in `.local/class-e-reads/walk-start-weight-2026-11-16.txt`; answers QUESTIONS `sim.anim.walk.start.weight.001`).
Evidence: the stock's per-update logs of the locomotion matrix goldens (`.local/golden/player_motion/*`, 233,098 updates of every stock golden in which a walk or run blend of two clips shows), ours in
`.local/matrix-trip/ours` (the matrix run of 2026-11-16: 878 compared, 558 match, 320 differ). **No new stock run was made** (the client lock was held by another job and the memory
guard did not allow one); every number below is read from the existing goldens, and the one thing that only a new run can settle is marked **pending**.

**The finding in one sentence: there is no start weight rule that ours lacks.** The weights of the nodes at the start of a walk or run from standing are the same in the stock and in ours to
7e-5 (972 updates, the first 18 of 54 scenarios: the idle node's weight, every update); the clip shares inside the walk or run node are the speed variable (PL-B3), and what differs in the
`objcol_*` scenarios is the value of the speed variable itself: the stock's character in those captures was not a fresh character (PL-B6, PL-B7). The 0.01 an update the matrix shows is the
variable's gap (0.1 or 0.05) times the node's rising weight, not a ramp.

- **PL-B1 The fade from standing into a walk (measured; ours equal, no change).** With a movement key held from standing, the idle node gives its weight to the walk node on the ease
  curve of [animation-clips](../render/animation-clips.md) AC13 and [animation-state](../render/animation-state.md) AS13, AS-E and AS-T1 over **18 updates** (0.3 s at 60 updates a second): at update `u` (0 the first update with the key held) the walk node's
  weight is `E((u + 1) / 18)` and the idle node's `1 - E((u + 1) / 18)`, with `E(t) = 2 t^2` for `t` up to a half and `1 - 2 (1 - t)^2` above. Idle weights, updates 0 to 17:
  0.9938, 0.9753, 0.9444, 0.9012, 0.8457, 0.7778, 0.6975, 0.6049, 0.5000, 0.3951, 0.3025, 0.2222, 0.1543, 0.0988, 0.0556, 0.0247, 0.0062, then the idle node is gone (in the stock it
  leaves the list at update 17). Walk node weights are the complements: 0.0062, 0.0247, 0.0556, 0.0988 ... (that is `k^2 / 162` for `k = u + 1` up to 9). The very first update already
  carries weight (0.0062, one 162nd), not 0: the fade clock has run for one update when the weights are first read. Measured in 54 walk scenarios of `objcol-a`: stock minus ours at most 7e-5.
- **PL-B2 The fade from standing into a run (measured; ours equal for the idle weights).** The same curve over **6 updates** (0.1 s): idle 0.9444, 0.7778, 0.5000, 0.2222, 0.0556 at updates 0
  to 4, gone at update 5. The run node does not show its own two clips at first: the start clip `Bob_IdleToRun` takes the node's weight (0.0556, 0.2222, 0.5, 0.7778, 0.9444, 1.0) and plays at
  weight 1 for about 38 updates; then it fades out over 6 updates (its weight 0.9444 ... 0.0556, e.g. 0.7778 at update 44 and 0.2222 at update 46 of `objcol_fence_low_metal_n_1_run`) while
  the run node's two clips rise in the shares of PL-B3 (animation-state AS14; our log does not list the start clip, queue task LM9, so the matrix cannot compare it).
- **PL-B3 The shares of the two clips of a walk or run node are the speed variable (measured).** In the walk node (`defaultWalk`) the clip `Bob_Walk` has the share `WalkSpeed` and `Bob_WalkSlow`
  the share `1 - WalkSpeed` (injury variable 0; with a leg injury the limp clips take part, animation-state AS16). In the run node `Bob_Run` has the share of the variable `WalkSpeed` as it
  stands while running (that is the run variable `RunSpeed`, PL-V2 of movement-combat) and `Bob_Walk` the rest. A clip's weight is **node weight times share**, in every update from the first:
  the stock's `Bob_Walk` at update 0 of `objcol_fence_low_metal_n_1_walk` is 0.0043 = 0.0062 x 0.7, at update 1 0.0173 = 0.0247 x 0.7. The share read in an update is the variable of that
  update (no delay: the variable is written before the animation reads it). Confirmed on 233,098 updates of every golden in which two such clips show (the walk or run node alone at weight
  above 0.5, no leg injury, not on a tree square): the largest difference between the share and the logged variable is 1.3e-6; the 28 updates that disagree are the `objcol_tree_nosolid_*`
  walks on tree squares, where the factor of PL-V4 multiplies the variable after the share is chosen. Ours uses the same rule (its shares are 0.8 and 0.2 whenever its variable is 0.8).
- **PL-B4 So the blend at a start depends only on the variable and the fade.** A fresh character walks with `WalkSpeed` 0.8 (shares 0.8 and 0.2) and runs with `RunSpeed` 0.65 (0.65 and
  0.35): PL-V1 of this file and movement-combat V1, V2 at all moodles 0 with shoes on, as the matrix scripts run. Any other value of the variable moves the shares one for one.
- **PL-B5 The variable follows the square the character stood on at the end of the previous update (measured).** `objcol_barrel_1_walk` (the clean repeat `@3`) walks south along x 10961: the
  place passes y 9639.0 in update 50 (9639.002) and `WalkSpeed` goes 0.8 to 0.75 in update 51, `RunSpeed` 0.65 to 0.60 (the other two repeats the same, one update later: their place is one step behind). The variable of an update is computed from the square of the place the
  previous update left (the logged place is after the move, the variable before it). It is a step, not a ramp: the shares then move with the node's own fade only.
- **PL-B6 Sand takes 0.05 off the variables (measured at seven runs of squares; PL-V2 confirmed).** On the squares listed in the table below `WalkSpeed` read 0.75 and `RunSpeed` 0.60 while the
  character was healthy and on foot, and 0.80 and 0.65 on the squares next to them (the wet-ground value is not in the logs; the deficit is an exact 0.05 on a few squares, which a quarter of a varying wetness over all natural squares would not be: of the 2,484 squares the goldens walked, these 20 are the only ones with a deficit of 0.05
  on a healthy character; (10718, 9384), (10719, 9384) and (10720, 9384) of `objcol_bush_berry_2_walk` read 0.15 under the fresh value on the wounded character of PL-B7: 0.1 and 0.05). 0.05 is exactly the sand term of PL-V2 (a wet-ground term would be a quarter of a changing value, not a constant). **Which tile it is on those squares is not read
  yet** (no floor names in the logs); the expectation is a floor of the sand family named in PL-V2; **pending: one lookup of the floor tiles of those squares in the map data** (QUESTIONS
  `sim.player.ground.sand.squares.001`). Our played player has `WalkSpeed` 0.8 on them (it does not read the square's floor into the variable: the ground term is built in `pz-actors` but the
  played player's surroundings are not filled).

  | scenario (stock golden, the clean run the matrix uses) | squares (x, y) with the deficit 0.05 | stock updates with the 0.75 |
  |---|---|---|
  | `objcol_barrel_1_walk` (`objcol-a`) | (10961, 9639), (10961, 9640) | 51 on |
  | `objcol_barrel_3_walk` | (10971, 9654), (10971, 9655) | 52 on |
  | `objcol_bench_oak_3_walk` | (10719, 9465), (10720, 9465), (10721, 9465), (10722, 9465) | 0 to 79 |
  | `objcol_sign_streetname_1_walk` | (10662, 9434), (10663, 9434), (10664, 9434), (10665, 9434) | 106 to 190 |
  | `objcol_sign_streetname_2_walk` | (10665, 9432), (10665, 9433), (10665, 9434) | 107 to 163 |
  | `furn_lightroundtabl_nocont_TL_1_walk` (`furn-stock`) | (10984, 9681), (10985, 9681), (10986, 9681) | 0 to 52 |
  | `furn2_inc_recreational_sports_43_1_walk` | (10982, 9733), (10983, 9733), (10984, 9733) | 0 to 52 |

- **PL-B7 The stock character of the `objcol-a` session was wounded from about 1,023 s into the session on (measured as a variable; the cause is read from the source and unconfirmed).**
  From update 147 of the run `objcol_hedge_low_1_run@2` (the run variable 0.65 to 0.55; the walk variable at standstill 0.8 to 0.7) to the end of the session (the 89 runs from that one
  on, 26,700 updates of the 1,688 s session), `WalkSpeed` reads 0.70 and `RunSpeed` 0.55 on squares without sand (0.65 and 0.50 on sand), a constant 0.1 under the fresh values,
  **additive** (`0.55 = 0.65 - 0.1`; a factor would give 0.57). The V1 terms of movement-combat that are constant and worth 0.1 are one wounded part among Torso_Upper, Torso_Lower,
  Head and Neck (V5: minus 0.1 for each of the four with a scratch, cut, burn, bite, fracture, bullet or deep wound); the other terms do not fit (the pain term of V7 falls by 0.005 an
  update and cannot last 26,700 updates; the endurance and load terms move in 0.15; a bandage adds 0.05). In that run the character crossed a hedge square in the in-trees node from update
  61, vaulted it from update 119 to 146, and the variable fell one update after the vault clip ended. The source has two writers of a random body wound that fit (read, not seen working):
  the tree and hedge scratch roll of PL-S3 (in solo play it is also run by an event at half of each loop of the in-trees clips; a small chance per roll, then a second small chance,
  on a random one of the 17 body parts, 4 of which are torso, head or neck) and the knee fall that follows a stumble over a fence (its parts are arms and legs, so it does not fit a
  torso wound). **The harness never healed the character between the scenarios of a session** (the stock replay script sets the endurance to full at every update and does nothing else
  to the body), so the wound stayed. The differences that start in `weight` at update 0 or 1 are this session's later runs: 59 scenarios (44 walks and 12 runs with the 0.1 deficit, two
  tree walks and one bush walk that also show the tree factor or sand), which with the 7 sand scenarios of PL-B6 make the 66 of the matrix of 2026-11-16 whose first difference is a
  weight. **Pending:** a stock run that heals the character before each scenario (queue task WS1) must read 0.8 and 0.65 everywhere except on the sand squares of PL-B6; that run is the
  confirmation. Until then this rule is **measured as a variable, mechanism read from the source only**.
- **PL-B8 What ours must do (and what it must not).** Ours needs no change in the start fade (PL-B1, PL-B2) or in the shares (PL-B3): do not touch the node weights, the blend field or the
  ease curve for this. The difference to close is the variable: (a) the played player reads the ground term of PL-V2 from the square it stood on at the end of the previous update
  (PL-B5; sand 0.05, wet natural ground a quarter of the wetness value, indoors and roads nothing); (b) the matrix must not compare ours (a fresh character) with a stock run whose
  character was not fresh: a stock run whose walk or run variable is 0.1 or more under the fresh value outside tree squares is **stock state differs** (PL-B7), listed apart from match
  and differ, and the scenario is taken again from a healed session (queue "WS1"). A wound is not copied into ours to make the numbers agree.
- **PL-B9 What stays when the variable agrees: the rounded step.** Today the 66 scenarios also differ in the place (0.03 to 0.37 tile) and in the steady speed (stock 2.109 tile/s on the
  two-key diagonals at the variable 0.7 and 0.75, ours 2.182) because the variable differs. With the variable equal, ours walks about 2.09 tile/s at 0.7 (the clips: 1.461 + 0.898 x
  variable, animation-clips AC17) and the stock 2.109 (36 spacings of 2^-10 an update, PL-M7): about 0.02 tile/s and 0.03 to 0.10 tile of place stay until PL-M7 is done. So the 66 reach
  `match` only with the variable and PL-M7 (queue LM4) both done; the weight difference is gone with the variable alone.
- **PL-B10 Check tables (stock values per update, from the clean stock runs the matrix uses; ours is the matrix run of 2026-11-16).** Reproduce any line with
  `python3 tools/parity/player_motion/matrix.py --ours .local/matrix-trip/ours --detail NAME --range A:B`. The gate for the implementer is not these numbers but the matrix counts (queue
  "Matrix 2026-11-16"); the numbers say what the stock shows. (a) Twenty-four of the 66 scenarios whose first difference is a weight: the stock's variable (the update where it takes the
  value) and the shares of the two clips at one update of the steady stretch, ours today (shares 0.800 and 0.200, or 0.650 and 0.350 in a run):

  | scenario | keys | stock variable (update: value) | update | stock clip shares | ours now | first differing update (matrix) |
  |---|---|---|---|---|---|---|
  | `objcol_barrel_1_walk` | SA | 0: 0.8, 51: 0.75 | 80 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 52 (weight) |
  | `objcol_barrel_3_walk` | SA | 0: 0.8, 52: 0.75 | 80 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 53 (weight) |
  | `objcol_bench_oak_3_walk` | SD | 0: 0.75, 80: 0.8 | 40 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 2 (weight) |
  | `objcol_sign_streetname_1_walk` | WA | 0: 0.8, 106: 0.75, 191: 0.8 | 150 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 107 (weight) |
  | `objcol_sign_streetname_2_walk` | WD | 0: 0.8, 107: 0.75, 164: 0.8 | 130 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 108 (weight) |
  | `furn_lightroundtabl_nocont_TL_1_walk` | WA | 0: 0.75, 53: 0.8 | 30 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 2 (weight) |
  | `furn2_inc_recreational_sports_43_1_walk` | WA | 0: 0.75, 53: 0.8 | 30 | Walk 0.750 / Slow 0.250 | 0.800 / 0.200 | 2 (weight) |
  | `objcol_hedge_low_2_walk` | SA | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_bush_berry_3_walk` | WA | 0: 0.7 | 30 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_low_wood_n_2_walk` | WD | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_low_metal_n_1_walk` | WD | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_low_barb_n_2_walk` | SA | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_tall_wood_w_2_walk` | SD | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_tall_metal_n_3_walk` | SA | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_nocross_n_1_walk` | WD | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_fence_post_2_walk` | WA | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_gate_n_2_walk` | SA | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_control_fridge_1_walk` | SA | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_tree_solid_1_walk` | SD | 0: 0.7 | 60 | Walk 0.700 / Slow 0.300 | 0.800 / 0.200 | 1 (weight) |
  | `objcol_bush_berry_1_run` | RWA | 0: 0.55 | 150 | Run 0.550 / Walk 0.450 | 0.650 / 0.350 | 43 (weight) |
  | `objcol_fence_low_wood_n_1_run` | RSA | 0: 0.55 | 150 | Run 0.550 / Walk 0.450 | 0.650 / 0.350 | 43 (weight) |
  | `objcol_fence_tall_metal_w_1_run` | RSD | 0: 0.55 | 150 | Run 0.550 / Walk 0.450 | 0.650 / 0.350 | 43 (weight) |
  | `objcol_gate_n_1_run` | RSA | 0: 0.55 | 150 | Run 0.550 / Walk 0.450 | 0.650 / 0.350 | 43 (weight) |
  | `objcol_fence_low_barb_n_1_run` | RSA | 0: 0.55 | 150 | Run 0.550 / Walk 0.450 | 0.650 / 0.350 | 43 (weight) |

  (b) One injured start, update by update (`objcol_fence_low_metal_n_1_walk`, keys W and D held from update 0; the stock's idle weight equals ours to 7e-5, its two walk clips are the node's weight 1 - idle times 0.7 and 0.3; the last column is ours today multiplied by the stock's variable and must equal the stock's two columns):

  | update | Idle (stock = ours) | stock Walk | stock WalkSlow | ours Walk | ours WalkSlow | expected ours with the variable 0.7 (Walk / Slow) |
  |---|---|---|---|---|---|---|
  | 0 | 0.9938 | 0.0043 | 0.0019 | 0.0050 | 0.0012 | 0.0043 / 0.0019 |
  | 1 | 0.9753 | 0.0173 | 0.0074 | 0.0198 | 0.0049 | 0.0173 / 0.0074 |
  | 2 | 0.9444 | 0.0389 | 0.0167 | 0.0445 | 0.0111 | 0.0389 / 0.0167 |
  | 3 | 0.9012 | 0.0691 | 0.0296 | 0.0790 | 0.0198 | 0.0692 / 0.0296 |
  | 4 | 0.8457 | 0.1080 | 0.0463 | 0.1234 | 0.0309 | 0.1080 / 0.0463 |
  | 6 | 0.6975 | 0.2117 | 0.0907 | 0.2420 | 0.0605 | 0.2117 / 0.0907 |
  | 8 | 0.5000 | 0.3500 | 0.1500 | 0.4000 | 0.1000 | 0.3500 / 0.1500 |
  | 10 | 0.3025 | 0.4883 | 0.2093 | 0.5580 | 0.1395 | 0.4882 / 0.2092 |
  | 12 | 0.1543 | 0.5920 | 0.2537 | 0.6766 | 0.1691 | 0.5920 / 0.2537 |
  | 14 | 0.0556 | 0.6611 | 0.2833 | 0.7555 | 0.1889 | 0.6611 / 0.2833 |
  | 16 | 0.0062 | 0.6957 | 0.2981 | 0.7950 | 0.1988 | 0.6957 / 0.2981 |
  | 17 | 0.0000 | 0.7000 | 0.3000 | 0.8000 | 0.2000 | 0.7000 / 0.3000 |
  | 18 | 0.0000 | 0.7000 | 0.3000 | 0.8000 | 0.2000 | 0.7000 / 0.3000 |

  (c) The run node's hand-over from the start clip (`objcol_fence_low_metal_n_1_run`, variable `RunSpeed` 0.55; ours does not list the start clip, so its first column is absent; the sum of ours is the node's weight 1 - start clip; stock Run = 0.55 x the sum, Walk = 0.45 x the sum):

  | update | stock IdleToRun | stock Run | stock Walk | ours Run | ours Walk |
  |---|---|---|---|---|---|
  | 42 | 1.0000 | 0.0000 | 0.0000 | 0.0000 | 0.0000 |
  | 43 | 0.9444 | 0.0306 | 0.0250 | 0.0361 | 0.0195 |
  | 44 | 0.7778 | 0.1222 | 0.1000 | 0.1444 | 0.0778 |
  | 45 | 0.5000 | 0.2750 | 0.2250 | 0.3250 | 0.1750 |
  | 46 | 0.2222 | 0.4278 | 0.3500 | 0.5056 | 0.2722 |
  | 47 | 0.0556 | 0.5194 | 0.4250 | 0.6139 | 0.3305 |
  | 48 | 0.0000 | 0.5500 | 0.4500 | 0.6500 | 0.3500 |
  | 49 | 0.0000 | 0.5500 | 0.4500 | 0.6500 | 0.3500 |

  (d) The step at a sand square (`objcol_barrel_1_walk`, clean run `@3`, keys S and A; the place enters the sand square in update 50):

  | update | stock `WalkSpeed` | stock Walk | stock WalkSlow | ours Walk | ours WalkSlow |
  |---|---|---|---|---|---|
  | 50 | 0.80 | 0.8000 | 0.2000 | 0.8000 | 0.2000 |
  | 51 | 0.75 | 0.7500 | 0.2500 | 0.8000 | 0.2000 |
  | 52 | 0.75 | 0.7500 | 0.2500 | 0.8000 | 0.2000 |
  | 53 | 0.75 | 0.7500 | 0.2500 | 0.8000 | 0.2000 |
  | 54 | 0.75 | 0.7500 | 0.2500 | 0.8000 | 0.2000 |

## Rules: turning and facing

- **PL-T0 What turns.** Two angles exist: the **target facing** (the direction the character wants to face) and the **body angle** (what the animation
  shows and the clip's root motion uses). The reported eight-direction facing is the nearest of eight to the body direction.
- **PL-T1 Target facing.** While moving and not aiming, the target is the move direction (PL-I1) at once, every update. While aiming (PL-A1) it is the direction from the player to the mouse point at
  the height of the aim origin (the player's chest), whatever the keys say and at any mouse distance ([player-aiming](player-aiming.md) AIM-F2, AIM-F3). While not moving and not aiming nothing sets
  it: the character keeps the last facing, also when every key goes up in the same update (no settling to a diagonal or to a resting direction, at any gait and compass direction: golden `rest-a` run `pmrest-20261111T044733Z-c750a8`, `rest-b` run `pmrestb-20261111T045152Z-f0dd1a`, 140 updates). When one key comes up before the other (real key events) the key that is left is the move direction at once and the target is its direction, so the facing goes to it and the idle turn clip plays (golden `rest-c` run `pmrestc-20261111T045504Z-92e84e`, client-rates T1). Source and earlier T1; measured for the aiming case (aim-a and the aiming grid: the facing held within 0.3 degrees over 120 updates).
- **PL-T2 Body angle step.** Each update the body angle moves toward the target by `0.15 rad x frame multiplier x stepDelta` where the multiplier is
  the update's frame multiplier (0.5 at 60 updates per second), and `stepDelta = max(1 - moveDelta / 2, 0) x turnDelta`; `turnDelta` is 1.0 walking and
  standing, 0.8 running, 0.75 sprinting (character defaults), and states may raise it (a path-following runner uses at least 2). The step never passes the
  target. The 3.45 degrees per update (206 per second at 60 per second) of client-rates T1 is this step for the standing and walking case; the
  value of `moveDelta` the animation sets per clip is not read from the oracle, so only the product 206 degrees per second is fixed. Source (constants),
  earlier T1 (the product). **Measured 2026-11-10 (clean runs, [animation-clips](../render/animation-clips.md) AC19): `stepDelta` 0.5 walking and standing, 0.4 running, 0.375 sprinting (so `moveDelta` is 1.0 and the character's turn delta 1.0, 0.8, 0.75); the body angle steps 3.438, 2.750 and 2.578 degrees an update at 60 updates a second, sneaking included; ours does the same (turn_walk_d_s: 3.44 and 3.44 degrees for 26 updates).**
- **PL-T3 Large turns use turning clips; `isTurning90` is a latch.** A turn counts as "turning" (`isTurning`) while the difference between the target and the body angle exceeds 1 degree. `isTurning90` comes up together with `isTurning`
  **when a turn begins with the target more than about 65 degrees off the body, or when the turn is a turn-around** (a "turning 180" substate: the difference passes 110 degrees, until it falls under 45, or until the wanted direction has moved more than 90 degrees from the direction it had when the turn-around began, which ends it for one update at least and starts a new turn-around clip when the difference is still over 110 degrees: [animation-state](../render/animation-state.md) AS25), and it **stays up until the turn is over**,
  however small the remaining difference gets (measured on the stock's rows: a walking turn that began 131 degrees off reads true at 25 and at 3 degrees to go; a released sprint turning north reads true at 0.0). It is not the test
  "the difference is more than 65 degrees now". While it is up it keeps the idle node (its condition is `isTurning90` false) out until the body is round, so a released sprint's node fades over its own 0.15 s with no stop clip and the
  player stops after about 0.19 to 0.21 tiles (stock: 0.186 turning north, 0.209 turning west, 21 updates).
  The 90-degree turn is done by the turning clip (left or right by the sign), the turn-around by the turn-around clip; their own rotation takes over from the 0.15 step, which is why turns of 135 and 180 degrees reach 450 to 550 degrees per second
  ([client-rates](client-rates.md) T1). Walking continues during a turn of 90 degrees or less, with the turn animation as a substate; the movement of the turn-around and start-turn clips goes along a fixed line with a shrinking lean
  ([animation-clips](../render/animation-clips.md) AC16). Not known: whether a turn that begins at 45 to 65 degrees latches (the stock rows with `isTurning` true and `isTurning90` false at 20 to 45 degrees all belong to turns that began under 65: 1,219 updates of `turn_run_d_w`),
  and the same for a standing aimer (`isTurning90` false at a 40 degree aim turn, `standaim_e60`): QUESTIONS `sim.player.isturning90.001`. Source: oracle (the stock rows named; `rest-a`, `rest-b`, `core-b`); data (`turning`, `turningIdle180`, `turningMovement180`, `turningAim180` nodes and their conditions).
- **PL-T4 Twist.** The upper body may lag the legs by up to 15 degrees (the maximum twist); the twist rate is 1.8 times the turn delta, the shoulders follow
  at 0.55 of the twist rate (the clamp, and the twist delta variable 0.9 at the turn delta 0.5, are in the stock's bone dumps). While aiming the legs follow the aim vector and the upper body
  is turned by the spine twist: what the twist does to the pose (the shoulders square to the aim, the legs left alone) is [animation-clips](../render/animation-clips.md) AC19 to AC20b,
  measured on the stock's bones. A simulation with no skeleton may ignore it (nothing in the rules reads it).
- **PL-T5 Aim facing is continuous.** While aiming, the forward vector is the aim direction itself (not the nearest of eight); the eight-direction facing for tests (cone, "in front") is derived from the forward
  vector. The mouse pixel is taken at the player's chest height, so a pointer level with the feet leans to the south side of the world (AIM-F4). Source and measured ([player-aiming](player-aiming.md) AIM-F2 to AIM-F4).

- **PL-T7 No turn while down (measured 2026-11-16; player-traversal TV28c).** While the character is in the vault, the knock-down, the get-up or on the ground, the facing and the body angle ignore the keys (the vault's own axis aside); at the first update outside them the facing takes the key direction at once and the body turns by PL-T1 and PL-T2, so the turn clip plays then. Measured in 63 stumbles (the keys changed at 5 to 135 updates after the vault began: 0 degrees of turn beyond the vault's axis) and in the audit's 17 trials.
- **PL-T6 The rules see the target facing at once; the animation sees the body angle that lags.** The forward direction vector that other rules read
  (`getForwardDirection`, `getDir`, the eight-direction facing) jumps to the target facing in the update the keys change; the body angle (`getAnimAngle`)
  then follows by PL-T2/PL-T3 while `isTurning` is true. Measured (golden `clean-20261105T080005Z-f14431`, tag `turn_stand_E_SE` and `turn_stand_E_S`,
  60 updates per second): after the key change the forward direction read east (angle 0 deg, direction E) at the first update of the movement state
  while the body angle read -139.5, -130.5, -106.9, -79.4, -52.4, -26.3, -3.8, 0 (every third update) over about 21 updates for a 135-degree turn,
  and 41.6, 31.2, 20.9, 10.6, 0.3 over about 12 updates for a 45-degree turn; the idle character's facing before the keys was -135 (north-west) and 45
  (south-east), the direction of the key left down by the partial release of the trial before it (client-rates T1). Whether the field of view, the attack cone and the zombies' "is facing" tests read the forward
  direction or the body angle is for [vision](vision.md) and [combat-hit](combat-hit.md); this spec only fixes that both exist and how they differ.

## Rules: aiming, strafing and walking backwards

**The rules of aiming, strafing and walking backwards moved to [player-aiming](player-aiming.md) (2026-11-09, with a correction of client-rates G5): AIM-A (what sets the flag), AIM-F (the facing), AIM-S (the strafe and the speeds), AIM-M (the
step), AIM-C (the camera), AIM-J and AIM-V (controller, vehicle). The old numbers PL-A1 to PL-A4 are kept below as pointers.**

- **PL-A1 Aiming** is on while the aim input is held (the right mouse button or Left Ctrl, with any hands, or the forced-aim toggle), the character is not in a bump fall and it is not picking up or putting down a body; it is switched
  off in farming and while the mouse is over an inventory window with the input on a mouse button or Ctrl; it is also reported on while an attack, shove, stomp or grab animation plays. While aiming the run and sprint flags and the Lua method
  `isMoving` read false (the state machine still sees the animation variable `isMoving` and goes to `strafe`). Replaced by AIM-A1 to AIM-A6.
- **PL-A2 Strafe speed.** While aiming the strafe variable is `max(min(0.9 + Nimble / 10, 1.5) x min(2.5 x v, 1), 0.48) x 0.8` with `v` the walk variable (run variable when the run key is down); it is the speed scale of the strafe clips. The speed over the ground is
  the clips' travel: bare-handed 0.994 tiles per second toward or away from the facing, 0.938 at 45 and 135 degrees, 0.746 across, at the variable 0.72, whatever the run key (AIM-S6; **corrected**: the old text gave 0.9153 for "toward" a
  mouse at the screen right, which was 16.55 degrees off the facing, and called all aim speeds fixed). Walking backwards is the same clip family at the same speeds.
- **PL-A3 The strafe state has aim and no-aim variants.** Strafe plays when `isStrafing` (aiming, or a very short path) and moving; the no-aim family (data nodes `strafeDefault_NoAim`, ...) plays for the short path. Per weapon kind the node differs
  (one-handed, two-handed, handgun, rifle, heavy two-handed, spear, chainsaw, knife) with the same blend of nine clips; the speeds per kind are in AIM-S5. Data.
- **PL-A4 Backwards.** `isAnimatingBackwards` is an animation variable that the body-dragging clips set; when true the move vector is negated. Walking backwards while aiming is not this: it is the walk-backwards clip of the strafe
  blend (AIM-S3). Dragging a body (grapple) uses it. Source only.

## Rules: terrain, plants and surfaces

- **PL-S0 There is no terrain speed term in the engine except these.** The base speed has the wet-ground and sand terms (PL-V2), the thermoregulator
  factor (V10), the tree factor (PL-V4) and the stair factor (PL-M3); the movement clip changes on trees (PL-S1). **No other floor, road, indoors,
  snow, mud or shallow-water factor exists in the player's movement**; the oracle run `locomotion_surfaces.lua` measures that streets, concrete, grass
  and interior floors give the same walking and running speed (PL-S2). Source and oracle.
- **PL-S1 "In trees" is the animation switch for tree squares and hedges.** The `intrees` variable (and the tree walk/run clips) is on when the
  character's square holds a tree object whose size is above 2 (a size 1 or 2 tree counts as a bush and does not switch it), or when the square has
  a tile whose property `Movement` is `HedgeLow` or `HedgeHigh`. A plain bush (a tile with the `Bush` property and no `Movement` hedge value) does **not**
  switch it, though it rustles. The "bump" state does not count as in trees. The clip is "walk through trees" (speed scale `WalkSpeedTrees` = 1.0, times 1.1
  when running; Park Ranger 1.3, Lumberjack 1.15); the measured result of the clip is 35 percent of the free walking speed walking and 26 percent
  running (earlier G8). **Data (class A, the tile-definition dump `.local/golden/tiles_dump/20261103T142501Z-3cfcf1`, 60,874 tile definitions):** `Movement` =
  `HedgeLow` on 64 tiles of the tilesets `f_bushes_1`, `f_bushes_2`, `vegetation_farm_01` and `vegetation_ornamental_01`, `HedgeHigh` on 14 tiles
  (`f_bushes_2`, `vegetation_ornamental_01`); every one of them also has `Bush`, `BlocksPlacement` and `IsLow` (low) and is not solid. The tree size comes
  from the tile property `tree` (1 to 8; counts of tiles: 24, 31, 22, 23, 54, 54, 107, 106 for sizes 1 to 8). **This settles the "bushes" of client-rates G8 and I1:**
  the three objects on the east-arm squares 7, 8 and 9 (`f_bushes_1_9`, `f_bushes_1_11`, `f_bushes_1_15`) are all `HedgeLow` hedges (checked in the dump), and the
  grass objects beside them (`e_newgrass_1_49`, `e_newgrass_1_68`, `d_generic_1_17`) have no `Movement` value; so the slow walk and the sprint falls there are the
  hedge rule, not a rule about bushes in general. Source for the rule, data for the tiles, earlier G8 and I1 for the effect.
- **PL-S2 Floors.** Same speed on every floor tileset measured (see the table once the run is read).
- **PL-S3 Scratches from walking through trees.** On the server (and in a solo game, not on a client), a player that is moving, not invulnerable and not
  seated in a vehicle, and stands on a tree or hedge square (not a bush), adds `f x thirtyFPSMultiplier x 0.0333` to a timer every update, where
  `f` is the in-trees speed factor (1.0; 1.3 for a Park Ranger; 1.15 for a Lumberjack; times 1.1 when running); the timer is cleared whenever the
  condition fails. When the timer reaches 1.33 it is cleared and one roll is made: pick one of the body parts at random; the chance of a result is one in
  `r` with `r` = 50 (30 when running), +50 for Outdoorsman, plus the clothing defense of that part (0 to 100); on a result the part's clothing gets a
  hole, and, if the part's defense is below 100, a second roll of one in 6 (13 for Thick Skinned, 3 for Thin Skinned) scratches the part. About one
  roll every 1.33 / f / 1 seconds of walking (a roll about every 1.3 s of walking at the 30-per-second multiplier). Source only; **unconfirmed**: the falls
  of client-rates I1 are the measured wound source, the per-walk timer is not.
- **PL-S4 Water.** There is no water walking rule in the player update: shallow water, rivers and the lake are map tiles; deep water is not
  walkable because the tile blocks (a map property), so it is collision data (player-collision PK2), not a speed. Source only (nothing found) and not
  observed.

## Rules: bare feet

- **PL-F1 Barefoot walking wounds the feet.** For a character on the server or in a solo game (not on a client), not invulnerable and not seated in a vehicle, whose
  Shoes location is empty or holds an item of condition 0 or below:
  1. **Broken glass** on the character's square: every update, pick one of the two feet at random; unless that foot already has a deep wound with glass in it,
     it gets a deep shard wound (and a glass-cut pain voice).
  2. **The ground factor `k`**: 2 when the floor sprite's name contains the natural-ground tileset (`blends_natural_01`) and the square is in a zone whose type
     ends with `Forest`; 1 when the floor is not that tileset and the square is not in a building; 0 otherwise (grass and dirt outside forests, and every indoor floor).
     With `k` = 0 nothing below happens.
  3. **The timer** (starts 0) rises each update by `k x 2m` when walking (not running or sprinting), by `k + 4m` when running, by `k + 10m` when sprinting
     (`m` the thirty-per-second frame multiplier, 0.5 at 60 updates per second); when the character is standing or doing something else it falls by `2m / 3` per update
     (not below 0); the sprint and run branches do not decrease it.
  4. **The roll**: each update a draw of one chance in `floor(c)` where `c = (8500 - floor(timer)) x f`, `f` = `frame rate lock / 30` on a client or solo (2 at 60),
     `1/3` on the server (10 per second server loop); a success (draw 0) resets the timer to 0, picks a foot at random and wounds it: if the foot's scratch time is above 30
     it becomes a cut (cut time +1 to 3, new cut at 1 to 3), otherwise it is scratched (scratch time 1 to 3, or +1 to 3 if already scratched, and a bleeding time of 3 to 10 if
     the scratch time passes 20 and it was not bleeding).
  The wounds then slow the character through the leg-injury variable (movement-combat V6, feet divisors 35 / 45 / 10 / 15). Source only; the barefoot character of the
  oracle walked on grass and indoors in all earlier runs (k = 0), which agrees with no foot wounds in the goldens; a long barefoot walk on a road is the check (not run: the
  expected time to the first wound is minutes of game time). **Unconfirmed.**

## Rules: drunkenness

- **PL-D1 Drunkenness does not scramble the move direction and does not trip a sprinter in this build.** The source has a routine that, with the drunk
  moodle above level 1, repeats the previous move direction for a few update-units, turns the key direction left or right by one or two of the eight steps
  with chance `intoxication / 160` per decision, and trips a runner with chance `intoxication x drunk level / 2000` per decision, but **no code calls it**.
  The drunk moodle's remaining movement effect is the bump-fall term of player-collision PK13 (minus 2 per level) and the swing and aim penalties
  (combat). Source (the absence of a caller by search over the whole tree); the track recorded by `locomotion_drunk.lua` at intoxication 90 is the
  oracle check (marker PL-D1 in the Coverage ledger).

## Rules: walk-to and paths

- **PL-P1 Walk-to is a timed action over the path behaviour.** The shipped `ISWalkToTimedAction` (class A, Lua) starts the path behaviour toward the target
  square and each update asks it to move; it fails (and stops) on a failed path, completes on arrival (or when its optional test says so), and is
  stopped **at once by any movement key or the cancel key**, and is invalid while in a vehicle or when the game speed is above 2. Holding the run
  key while the action runs makes the player run on the path (the gait is read from the keys as usual); with a path the target facing is the
  path direction and a running character uses a turn delta of at least 2 (source only). The measured timeline, arrival and end of the walk are PL-P2 to PL-P6.
- **PL-P2 Timeline of a walk (measured, 2026-11-15, `tests/oracle/motion/walkto.lua`, runs `walkto3`, `walkto5`, stock client, solo world, open field; every number below is a count of
  updates after the update `n0` in which the action was queued, the update that calls the path behaviour's `pathToLocation(x, y, z)` for the square, which the behaviour keeps as the
  square's middle: `getTargetX` 10634.5 for the square 10634).** `shouldBeMoving` is true and `getPathLength` is the straight distance at the first call of the action's update (n0 + 1);
  the character has a path (`hasPath`) from n0 + 2; its action state is the movement state and `isMoving` is true from n0 + 3 (a start-up of three updates, the path finder's answer delay of
  [navigation](navigation.md) N2); `hasStartedMoving` is true from n0 + 4, the facing is the direction of the first leg (the `isTurning` flag is up while the body turns) from n0 + 4; the first
  step is made in n0 + 5, and the steps climb as those of a key walk from rest (0.00098, 0.00195, 0.00391, 0.00586, 0.00781, 0.01074, 0.01465, 0.01856 squares in an update, 0.03613 from about
  the 30th: the walk of the speed variables 0.8, a run held on 0.07031, a sprint 0.08789). The path length falls with the steps. A walk to the square the character stands on succeeds at n0 + 2 with
  no step (the path result of the finder is "arrived", navigation N15), and `isStrafing` is true for it (player-aiming AIM-S0: a path of under half a square). A route that does not exist
  (the finder's failed answer) makes the action's update answer failed at n0 + 3, the action stops and the queue goes on.
- **PL-P3 Arrival (measured, same runs, 5 walks of 1 to 10 squares, a walk, a run and a sprint, straight and diagonal).** At the start of each update the follower looks at the distance left
  to the end of the route; when it is **no more than 0.05 squares** (the walk and the run stopped between 0.0483 and 0.0527) the character is no longer moving (`shouldBeMoving` false,
  `isMoving` false, the state falls to idle one update later) and the last of the way is made at a **creep of about 0.004 squares an update** (steps of 0.00391 along an axis and 0.00414 along
  a diagonal, whole steps of the float grid at the coordinates measured) **until the character stands exactly on the middle of the square** (every one of 21 walks ended at the target
  middle to the last digit, also from a start off the middle of its square and after a stop by a movement key). A character that arrives exactly (the sprint) makes no creep.
- **PL-P4 When the action ends (measured).** The path result is "working" until **19 updates after the character stopped** for a walk (five walks of 1, 1.5, 6 and 10 squares: 19 in each),
  43 for a run and 58 for a sprint (single walks of 6 squares with the shift or the alt key held, which the character keeps held: `isRunning` stays up), and then "succeeded": the action
  ends and the character's path is cleared (`hasPath` false). The next action of the queue starts then, not at the stop.
- **PL-P5 A closed door on the route is opened by the walk (measured, `walkto_door.lua`, runs `walkto_door`, `walkto_door2`, a plain unlocked door of the real map, from 6 squares and from
  half a square).** The door is toggled **one update after the character's distance to the door's plane fell under 0.5 squares**: from 6 squares away the door stood open at the update in which the
  character was 0.431 from the plane (0.467 the update before); from the middle of the square beside the door (0.5 from the plane) the door opened one update after the first step. The character does
  not stop or slow for it (steady steps 0.0127 on a one-square walk, which the turning from the earlier facing limits, as in the open field). An open door is walked through as open ground.
  Not measured: a locked or barricaded door, a window, a low fence or a wall on the route, the walk of a character that holds a key (the stock's walk to a one-square room of player-built walls
  with a door answered failed, with no path at all, for a reason not found: the walls of player-built kind are climbed over by the walk in one run (`ClimbOverWallState`) and refused in another).
- **PL-P6 Stopping from outside (measured).** A movement key pressed during the walk stops the action at once and the character moves by the key from that update (`walkto3`, tag
  `cancel_key`: the facing took the key's direction in the same update). Clearing the action queue while the character walks ends the walk (`cancel`, the character's path cleared) and the
  character carries on for two updates at the walking steps and then slows down as after a released key (0.0352 down to 0.00098 in 15 updates), as for any stop of the keys.
- **PL-P7 The direction of a walk along a route (measured, `walkto_route.lua`, run `walkto_route`: six walks of 8 to 25 squares over the real map near the field's middle, with 1 to 4 corners
  each).** The character moves along the **direction of the route's leg**, not along the angle its body has turned to: the position's direction changes **at the update the route's corner
  is reached** (to within one step of 0.036 squares: the turns of the direction angle were at (10635.5, 9279.5), (10637.5, 9279.5) and (10639.5, 9278.5), each the middle of a square), with no
  arc, while the body (the facing and the `isTurning` flag) turns at its own rate and the turn clips carry the speed (a 45 degree turn at a corner slowed the steps for a few updates only). The
  first leg of a walk from rest leaves in the direction of the route at once (the facing is the leg's direction from n0 + 4, PL-P2). The routes themselves, as far as seen, are the path
  finder's (one round something that stands between, of length 10.485 for 10 squares).
- **Harness caveat (not a rule).** After a walk that answered failed, a walk after a harness teleport and a walk begun while the character stood in a climb state, the behaviour of the
  stock client answered failed for every later request of the run (no path, length 0, at the 3rd to 8th update); the walks above were therefore chained from where the last one ended,
  with no teleport between them and every failing case last.

## Rules: remote players and the server

- **PL-R1 A client moves only its own player.** The position the server holds is the one the owning client reports (movement-combat M1,
  [anti-cheat](../protocol/anti-cheat.md)); the server computes the speed variables for every player each update only to send them in packet 170
  every 2 s. On a client the variables of a remote player are those received. The server's own `isMoving` for a player is "its reported position
  differs from the previous one by more than 0.2 in x or y". Source and earlier.
- **PL-R3 In a multiplayer game the client does not compute its own speed variables.** The client's `WalkSpeed` (for the gait it is in: the received run
  value when running or sprinting, the received walk value otherwise) and the sneak/limp scale (computed locally from the received `WalkInjury` size and the
  near-wall pose) come from the walk and run numbers the server computes for that player and sends in the player-variables packet every 2 s
  (movement-combat intro, packet 170). A solo game and the server compute them from the body. Between packets the client keeps the last pair. Source only
  (**unconfirmed** by the oracle: needs two processes); so a client's top speed lags a change of load, injury or endurance by up to 2 s.
  A player that leads attached animals has `WalkSpeed` forced to 0 by the same routine (the animals set the pace); not investigated.
- **PL-R2 Trespass.** On a multiplayer server a player cannot step onto a square of a safehouse that the player may not enter: the square's edge
  test refuses (as for a wall) for the local player on the client and for the player on the server. Source only (safehouse specs are separate).

## Quirks

- Q-loco-1: The sprint stop reads the **signed** walk-injury variable (PL-G4), so a wound on the other leg lets the player keep sprinting. Candidate
  quirk for `docs/parity/fixes.md`: the registry row is a task for the owner (no row is added by this spec; the implementer copies the original).
- Q-loco-2: The multiplier of PL-V7 is dead code in this build; mods that rely on Athletic making sprints faster do not work in vanilla either.
- Q-loco-3: The sneak speed numbers of client-rates G7 were taken at endurance level 2 (PL-V1).

## Ranges and edge cases

Speed variables are not clamped below (V2). A character that stands still has `isMoving` false and plays the idle clips at the idle variable. A character
that is climbing, bumped, knocked down or lying takes no movement keys (the player update returns before reading them while "ignore movement" or
"block movement" is set, and in the sleeping state). Teleporting the player (admin, `setX`) does not set `isMoving`.

## Lua-visible API

`IsoPlayer:isRunning/isSprinting/isSneaking/setSneaking/isAiming/isMoving/isStrafing/isAnimatingBackwards/isAutoWalk/setAutoWalk/isForceRun/setForceRun/
isForceSprint/setForceSprint/pressedMovement/pressedCancelAction/isInTrees/isInTreesNoBush/getVariableFloat/getVariableBoolean/setVariable/calculateBaseSpeed/
getMoveSpeed/getTurnDelta/setTurnDelta/getMoveDelta/setMoveDelta/getForwardDirection/getAnimAngle/getDirectionAngle/getDir/getTargetTwist/getPathFindBehavior2/
setPath2/hasPath/isNearWallCrouching/isNoClip/setNoClip/isGhostMode/setGhostMode/setIgnoreMovement/isBlockMovement/setBlockMovement/getMoodles`,
`IsoGridSquare:HasStairs/HasTree/getTree/hasBush/isOutside/hasNaturalFloor/hasSand/getApparentZ`, `IsoTree:getSize`, `IsoPuddles.getInstance():getWetGroundFinalValue/getPuddlesFloat`,
`ISWalkToTimedAction`, `ISTimedActionQueue`, `Events.OnPlayerMove/OnPlayerUpdate/OnPressWalkTo`.

## Harness

`tests/oracle/player/locomotion_suite.lua` (parts: `locomotion_collide`, `locomotion_sneak`, `locomotion_trees`, `locomotion_ground`, `locomotion_stairs`,
`locomotion_walkto`, `locomotion_surfaces`) run by `tools/oracle/client_motion.py`; checker `tests/oracle/player/check_locomotion.py` (reads the run's `mod_output.jsonl`
and prints the numbers cited above). Goldens under `.local/golden/player/`.

### Runs written and not run (client run pending / server run pending)

The stock-client lock (`.local/client.lock`) was held by the camera job's 90-minute REPL client for the whole time box, the three guard slots were full, and the server queue was long; none of the runs below was
executed. The scripts pass `luac -p`; the checkers were exercised on an older golden only. Exact commands (from the repository root; the guard and the player-oracle lock as in the job rules):

```
# client run pending: all locomotion and collision probes in one client (about 25 minutes; Pz.quick shortens the long parts)
flock .local/player-oracle.lock python3 tools/oracle/resource_guard.py run --role motion --label player-loco -- \
  python3 tools/oracle/client_motion.py --accept-tos --label player-loco --seconds 3300 --lock-wait 7000 --script tests/oracle/player/locomotion_suite.lua
python3 tests/oracle/player/check_locomotion.py .local/motion/player-loco-*/mod_output.jsonl            # all parts, or: collide sneak trees ground stairs walkto toggle drunk surfaces
# a single part alone: --script tests/oracle/player/locomotion_<part>.lua (collide, sneak, trees, stairs, ground, toggle, walkto, surfaces, drunk)

# server run pending: collision matrix (side and diagonal neighbours of two 22 x 22 areas)
flock .local/player-oracle.lock python3 tools/oracle/resource_guard.py run --role player --label loco-matrix -- \
  python3 tools/oracle/sim.py --bot --port 27812 --script tests/oracle/player/probes/collide_matrix.lua --id player_collide_matrix --timeout 400
python3 tests/oracle/player/check_collide_matrix.py
```

A queued job for each (`player-loco`, `loco-matrix`) was left waiting when this pass closed; if their goldens exist (`.local/motion/player-loco-*`, `.local/golden/sim/player_collide_matrix/`), run the checkers and
replace each "P" in the Coverage ledger by the measured number. Rows whose only evidence is a pending probe are `specified` in the ledger with the note "client run pending" or "server run pending".

## Coverage ledger (locomotion slice)

How each rule is known. **M** = measured by the client oracle in this pass, **E** = measured earlier (client-rates, movement-combat), **D** = shipped data read as class A,
**S** = source only, **P** = probe written and queued, number not yet read (the stock client lock was held by another job for the whole time box; see "Open").

| Rule | Known by | Rule | Known by |
|---|---|---|---|
| PL-I1 eight directions | E (G3) + S | PL-V1 sneak variables (correction) | E (golden explore-suite7 re-read) + P (`locomotion_sneak`) |
| PL-I2 key vector size | S | PL-V2 wet ground, sand | S + P (`locomotion_ground`) |
| PL-I3 sneak toggle | E (flag) + S | PL-V3 signed injury variable | S |
| PL-I4 toggle-to-sprint, double tap | S + P (`locomotion_toggle`) | PL-V4 tree factor | S + P (`locomotion_trees`) |
| PL-I5 auto-walk | S + P | PL-V5 slow timer | S |
| PL-I6 mouse is aim | S | PL-V6 tutorial | S |
| PL-G1 isMoving and states | D + E | PL-V7 dead trait multiplier | S + P (Athletic sprint speed in `locomotion_toggle`) |
| PL-G2 run refused at endurance 3 | E (G9) | PL-V8 idle variable | E (V12) |
| PL-G3 sprint conditions | E (endurance) + D (umbrellas) + P (umbrella) | PL-V9 thermoregulator steps | S |
| PL-G4 sprint forced to run | E (trees, injury 1.586) + S (sign) | PL-M1 step = clip travel | E (G2) + D |
| PL-G5 ghost, noclip, fast-move | S | PL-M2 frame-rate independence | E (G1) |
| PL-T1 target facing | S + E (T1) | PL-M3 stairs 0.75 | S + P (`locomotion_stairs`) |
| PL-T2 body angle step | S (constants) + E (206 deg/s) | PL-M4 stair height | M (4 points, golden clean-terrain) |
| PL-T3 turn clips | D + S + E | PL-M5 remote players | S |
| PL-T4 twist | S | PL-M6 slopes | S |
| PL-T5 aim facing continuous | S + M ([player-aiming](player-aiming.md) AIM-F2 to AIM-F4, 2026-11-09) | PL-A1 to A4 aiming, strafe | moved to [player-aiming](player-aiming.md): M (aiming grid, 494 cells, `aim-a`) |
| PL-T6 forward vector at once | M (golden clean-20261105T080005Z-f14431) | PL-S0, PL-S2 no floor term | S + P (`locomotion_surfaces`) |
| PL-S1 in-trees classification | D (tile dump) + S + E (G8, I1) | PL-S3 tree scratches | S |
| PL-S4 water | S | PL-F1 barefoot wounds | S |
| PL-D1 drunk routine unused | S (no caller) + P (`locomotion_drunk`) | PL-P1 walk-to | D (Lua) + S |
| PL-P2 to PL-P6 walk-to timeline, arrival, door, stops | M (`motion/walkto.lua`, `walkto_door.lua`, 2026-11-15) | | |
| PL-R1 to PL-R3 multiplayer | S + E (R1) | | |

## Searches run (source, data, Lua API), by rule

The source tree is `../pzr-reference/pz/out/zombie/`; paths are in `.local/class-e-reads/player-locomotion-2026-11-07.txt`. Each line: what was searched, where, what it gave.
- PL-I*: the input component's move-vector, key-down and toggle routines; the player's input-state routine (`UpdateInputState`); the shipped key table `keyBinding.lua`; the option table
  `spec/data/client-options.tsv` for `toggle*`, `dblTap*`, `autoWalk*`; `setAutoWalk` in the shipped Lua (only the gamepad radial menu); `setSneaking` over the whole tree (three callers:
  the sneak key, the network copy, the input replay).
- PL-G*: `canSprint`, `isRunning`, `isSprinting`, `setAllowSprint`/`setAllowRun` over the tree; `EquippedNoSprint` in the item scripts (5 umbrellas); the player action group's `to_*.xml` transitions
  for idle, movement, run, sprint, strafe; `setMoodleCantSprint`.
- PL-V*: `calculateBaseSpeed`, `calculateWalkSpeed`, `updateSpeedModifiers`, `calcRunSpeedModByBag`, `getSprintMod`, `getNimbleMod`, the delta/`d` variables of the player update (the only uses of
  `delta` are the discarded multiplier and `isWalking`), `getMovementModifier` of the thermoregulator, `getSlowFactor`/`slowTimer`, `getWetGroundFinalValue` (`IsoPuddles`).
- PL-T*: `getTurnDelta`, `turnDeltaNormal/Running/Sprinting`, `applyDeltas`, `shouldBeTurning*`, the animation player's angle interpolation, `setForwardDirection` and its callers; the golden turn rows.
- PL-S*, PL-F1: `isInTrees2`, `isInTreesNoBush`, `calculateInTreesSpeed`, `damageWhileInTrees`, `updateInTreesInjuries`, `getSlowFactor` of the tree, the tile dump (`Movement`, `tree`, `Bush`), `updateFootInjuries`,
  `AdjustForFramerate`; the animation sets `inTrees*` (speed scale `WalkSpeedTrees`).
- PL-M*: `doDeferredMovement`, `getGlobalMovementMod`, `doStairs`, `getApparentZ`, `handleSlopedSurface`, `getSlopedSurfaceHeight`, `moveUnmodded`; all `m_SpeedScale` values in `media/AnimSets/player`.
- PL-D1: `adjustMovementForDrunks` and `randomizeDrunkenMovement` (no caller found by a search of the whole tree).
- PL-P*: `ISWalkToTimedAction` (shipped Lua), `checkWalkTo`, `OnPressWalkTo`.
- PL-R*: `calculateWalkSpeed` client branch, `NetworkPlayerAI` walk/run fields, `isJustMoved` server branch, `isSafehouseAllowTrepass`.
- Lua API: the `zombie.characters.IsoPlayer` class line of `.local/lua-api/surface.txt` (2,050 member names; 464 match locomotion, collision, turning, aiming, climbing or path words; every
  one of the movement-state getters and setters is in the Lua-visible API section above or in player-collision; climbing/falling/ladder members belong to the states slice).

## Not covered here, and why

Aiming, strafing and the speeds while the aim input is held: [player-aiming](player-aiming.md) (2026-11-09).

Climbing and vaulting mechanics, falls, ladders and ropes, vehicles, sitting, sleeping, being grabbed (the states slice, `player-states.md`); stamina cost while moving (the existing client-rates E1 to E4 and movement-combat E1 to E4
stand); noise made by footsteps and the zombies' reaction (the noise slice); the camera (the camera job). The remaining open items are in `spec/QUESTIONS.md`: `sim.player.*` entries of this pass.
