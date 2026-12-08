# Player aiming: what sets it, which way the player faces, how fast it moves while it aims, and everything that reads the flag

Ledger ids: sim.player.aim.* (rows in `spec/ledger/player.tsv`)          Tier: exact for the rules of the flag and the facing; the speeds are measured lines and tables (the clips' travel)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-aiming.md". Companions: [player-locomotion](player-locomotion.md) (gaits, turning: PL-A1 to PL-A4 and PL-T1, PL-T5 are replaced by this file), [client-rates](client-rates.md)
(G5, corrected here), [movement-combat](movement-combat.md) (V11, the strafe variable), [player-combat](player-combat.md) (the attack that the aim input enables), [player-states](player-states.md)
(the strafe and aim states), [camera](../render/camera.md) (the aim pan reads the same flag: AIM-C1), [anim-sets](../data/anim-sets.md) (the strafe nodes).

Written by a spec writer who **read the decompiled source (class E)** to find the rules (class E read: yes; paths in the gitignored `.local/class-e-reads/player-aiming-2026-11-09.txt`) and then
reproduced the observable ones with the stock client, with real mouse and key events on the hidden display: the aiming grid `tests/oracle/player/aiming/aiming_grid.lua`
(checker `check_aiming.py`; run `aiming-grid-20261109T020140Z-c285c7`, 494 cells, valid, 0 Lua errors, golden `.local/golden/player/aiming/run-20261109T020140Z-c285c7/`; the interface probe `aim_ui_probe.lua`) and, for bare hands, the motion oracle's `aim` group
(`tools/parity/player_motion/scripts.py`, golden `.local/golden/player_motion/aim-a`, run `pmaim-a-20261109T012105Z-a54486`). Each rule says how it is known: **measured** (run id), **data**
(the install's animation sets and action group), **earlier** (an older oracle result) or **source only** (read, not reproduced: unconfirmed). Only Lua-visible names are used.

## The answer in short

1. **Holding the right mouse button (or the aim key) makes the player aim, with any hands, and an aiming player is slow in every direction, not only away from its facing.** Steady speeds with the flag on (bare hands, handgun, a one-handed
   and two-handed melee weapon, a knife, a rifle, an axe: the same numbers for every one, 334 aiming cells): **0.994 tiles per second toward or away from the facing, 0.94 at 45 and 135 degrees, 0.75 across it** (0.71 to 0.75 within 15 degrees of across, 0.82 at 58 degrees), and the
   walk key and the run key give the same (largest difference 0.002 apart from a few cells), against walk 2.17 and run 4.22 without the button. The
   owner's reading (normal speed when the facing is the move direction, slower only when facing away) is **not** what the stock does in any case measured: the aiming player along its facing moves at 46 percent of the walk. See AIM-O for the
   cases that look like it.
2. The speed is the travel of the strafe clips (the aim-walk clips), scaled by the strafe variable (0.72 for a healthy shod player without Nimble; 1.12 at Nimble 5, 1.2 at 10, 0.384 under a heavy load). It depends on the angle between the move
   direction and the facing through the blend of the clips (AIM-S6), not on what is held, not on the gait key and not on sneaking.
3. Without the aim input the player never strafes: it faces its move direction and moves at the walk or run line (AIM-F1). The right button counts as the aim input only after it has been held 0.15 s (AIM-A1), and not while the pointer is over certain
   interface elements (AIM-A8): in both cases the player walks normally, facing its move direction.
4. The only case in which a stock aiming player is slower **only when it moves away from its facing** is an attack swing in progress: during a melee swing the backward clips are replaced by slower ones, so moving away from the facing falls from 0.99 to 0.57
   while moving toward it does not slow (AIM-M4).
5. What client-rates G5 recorded was right for the case it measured (aim key, bare hands, two mouse positions). What was wrong is the reading around it: "fixed values whatever the gait keys" (they are the
   clips' travel at one strafe variable), "toward" for a key that was 16.55 degrees off the facing, and a model of two facings; and the claim of V11 and combat PA21 that a 0.7 aim factor applies (it does not: PL-V7). Details in AIM-S7.

## Behaviour

An **aiming** flag decides everything: when it is set, the player faces the mouse point (not its move direction), the movement keys move it by the strafe clips (a blend by the direction of the keys
in the frame of the body), the run and sprint keys are ignored, and the camera pans toward the mouse. The flag is on while the aim input is held, whatever is in the hands, and also while an attack
animation plays. The attack key means a swing or shot only while the aim input is held.

## Inputs

The aim input is **one action with two default bindings: Left Ctrl and the right mouse button** (data `media/lua/shared/keyBinding.lua`: key 29 with the alternate binding "mouse button 2"; the
owner's saved bindings file reads `Aim=key:29;altCode:10001`). Either one is the input; both together are one input. Game options: `toggleToAim` (default false). The mouse position is the pointer in
window pixels; the screen position of the player's chest is the point the aim direction is taken from. A gamepad aims with the right stick or the precision-aim trigger (AIM-J).

## Rules: what sets the aiming flag

- **AIM-A1 The right mouse button is the aim input, as the key is, but it counts only after it has been held 0.15 seconds of real time; Left Ctrl counts at once.** Same facing and same speeds at the same pointer
  positions for the held button and the held key (the `ctrl` and `rmbwalk` parts of the aiming grid; aim-a used the button; the camera pan of a held button equals the key's, camera P3: 1249 against 1253). The delay is the one
  of [camera](../render/camera.md) P3a: the button must have been down for 0.15 s of real time (counted from the first update that saw it down; about the ninth update at 60 Hz, the twenty-second at 144 Hz) before the aim action reads
  down, and not at all, until the button is released, when the press landed on an interface element that took it. **A click or a short tap never aims, never turns the player to the mouse and never pans** (a click opens the world's context menu).
  Measured here too: the aiming flag came on **10 to 12 updates after the press request of the button** (median 11 in 302 cells; false before, then true with the state `aim`; one cell 6), against 2 updates for the Ctrl key
  (30 of 32 cells 2, two 3; the request reaches the game through the display, so 2 updates of the delay are the route's); the 0.15 s itself is from source and from the camera suite's 10 frames. For the player this means that a script or an implementation that presses the button and moves in the same update moves **normally for the first 0.15 s**
  (facing its move direction at the walk or run line) and then strafes. Data, source and measured.
- **AIM-A2 Nothing in the hands is needed.** The flag is set from the aim input alone: not from the item, its type or its weight. Bare hands, a melee weapon, a firearm, a tool and a
  non-weapon all aim. Source; measured for bare hands (aim-a, 64 runs: state `strafe`, flag `isAiming` true) and for the items of the grid (AIM-A7: 334 aiming cells, every one in the state `strafe` with `isStrafing` true).
- **AIM-A3 Each update the flag is set from the aim input read in that update, unless** any of these: the player is in a bump fall (the variable `BumpFallType` is not
  empty: the flag is off although the key is down); the player is picking up or putting down a body (off); the player is farming (off); the mouse is over an inventory window while the binding in use is a
  mouse button or Ctrl (the input is not down: the same exclusion as the camera's pan, camera P1; AIM-A9; a press that any visible window takes is AIM-A8, measured); the right button's 0.15 s delay of AIM-A1 comes before all of these. Entering the idle state, the collide-with-wall state or the hit-reaction state also clears the flag once; the input sets it again in the next update (so a held key is back on one update later). Source only.
- **AIM-A4 Forced aim.** With the option `toggleToAim` on, a release of the aim key or button flips a "forced aim" flag (the details of which releases count, a click or a hold, were read but are not pinned down: **unconfirmed**), and the
  flag counts as the input held (both the plain and the precision input); a press of the run or sprint key switches it off in the update it is read; a forced aim is also switched off while the toggle's key is muted (the loading screen). Off by default. Source only.
- **AIM-A5 An attack in progress aims.** While a swing, a shot, a shove, a stomp or a grab animation is playing the flag **reads true** even when the aim input has been released (the Lua method
  `isAiming` returns true; `isPerformingHostileAnimation`, `isPerformingAttackAnimation`, `isPerformingShoveAnimation` say which), and a throw (a thrown weapon attack that is not a shove) sets it true and keeps it true for 2 seconds of real time. The press of the attack key itself also sets the flag for that update. The consequences are the same as for a held key except the facing, which only a held aim input sets (AIM-F2). Source only.
- **AIM-A6 What the flag stops.** While it is on, the queue of timed actions is asked to stop the actions that are flagged "stop on aim", the player's `isMoving` (the Lua method) reads false, the run and
  sprint flags read false and the character cannot do the things that need it not to aim (the click handlers of the world do nothing while `isAiming()`). The **animation variable** `isMoving`
  is not the Lua method's: it is true when a movement key is held (so the state machine goes to `strafe`). Source; the flags measured: in every `aim-a` run `isMoving` (method) false, `isAiming` true and the state `strafe` while a key is held.
- **AIM-A7 Equipment (measured).** Items put into the hands by script, aim input the right button (and Ctrl for two): bare hands (animation variable `Weapon` = the empty string), a handgun (`handgun`), a baseball bat in both hands (`2handed`), the same bat in the primary hand only
  (`1handed`), a kitchen knife (`knife`), a hunting rifle in both hands (`firearm`), an axe in both hands (`2handed`). The flag is on in every one, the state is `strafe`, and **the speeds are the same for every kind at the same angle** (bare against handgun 0.002 apart at most; handgun against bat 0.003 on average and 0.04 in three cells of the pointer at the world north-east, the same cells as above; the other kinds against bare hands at one pointer 0.002; 8 move directions each). The aim input is the only condition: an unloaded firearm, a melee weapon and empty hands aim the same. Not run: spear, heavy
  (sledgehammer), chainsaw and thrown weapons (source: they play nodes of the same blend).
- **AIM-A8 A press of the right button that lands on a visible interface window is taken by the window and never aims; the player walks normally.** In the grid the button was held at 12 pointer positions on the 1280 by 720 window and the flag stayed **off** at four of them, for every kind of hands:
  (640, 690), (310, 360), (345, 212) and (354, 195) (102 cells; at the other eight pointers it aimed in every cell). With the flag off the player stayed in the state `movement` or `run`, faced its move direction and moved at **2.17 (walk) or 4.22 (run)**, exactly as without the button, for the 255 updates of the hold.
  The probe (`aim_ui_probe.lua`, run `aiming-ui2-20261109T024907Z-3c6b6d`, which listed the 26 interface elements with their rectangles) names the windows: the **hotbar** (x 529 to 751, y 638 to 720, the bottom centre of the window) holds (640, 690) and the **character-info window** (x 300 to 695, y 100 to 474) holds the other three;
  the probe's world also had the literature window (x 100 to 575, y 50 to 670) and the equipped-item panel (x 10 to 63, y 10 to 529) open. All 13 extra pixels the probe chose inside these windows refused the press (aiming flag false after 16 updates, the pointer over no inventory page: `isMouseOverInventory` false). The pointers
  of the grid outside them aimed; one of them, (345, 508), lies inside the literature window's rectangle of the probe run and aimed in the grid run, which had that window closed (windows differ from run to run: list them in a run before relying on a pixel). The probe's sparse sweep (every 80 pixels, a reading 16 updates after the press, which is
  not always after the 0.15 s of AIM-A1 when the update rate varies) is used only for the rectangles. The inventory and loot pages were collapsed (a 15-pixel title bar at the top, rectangles 427 by 240) and were not the cause, so this is the general capture of camera P3a ("the press landed on an interface element that took it") and not the inventory check of AIM-A3.
  A press taken by a window never aims until the button is released and pressed again elsewhere; whether a button already counted keeps aiming when the pointer moves over a window was not run. Measured. For an implementation: the interface layer decides first; a visible window under the pointer takes the press (the hotbar included, which lies where a player often points to aim at the screen's bottom).
- **AIM-A9 The pages of the inventory and loot:** when they are open (not collapsed) and the pointer is over one, the input is also not down (source: the binding in use is a mouse button or Ctrl and the pointer is over an open inventory or loot page); not reproduced here because the pages were collapsed (see AIM-A8). Source only.

## Rules: the facing

- **AIM-F1 Without the aim input the facing is the move direction and there is no strafe.** The target facing is the move direction at once (PL-I1, PL-T1); the player walks or runs forward along it;
  moving the mouse changes nothing. When the input is released the flag is off at the next update (source: it is rewritten every update); measured: the button's release request at update 15448 of one grid cell, `isAiming` false and the state `idle` at update 15452 (the route's two to four updates), no delay like the press's. Measured: `noaim_*` of the `aim` group (32 runs: speed 2.15 to 2.20 walking, 3.5 to 4.3 running,
  the facing the move direction in every one, move-to-facing angle 0 except while the run's turn lags).
- **AIM-F2 With the aim input held the forward vector is the direction from the player to the mouse point, every update, continuous (not one of eight), at once.** The mouse pixel is turned into a world
  position at the height of the player's chest (the floor level plus the chest height; the Lua methods `getAimOriginPosZ`, `getChestHeight`) and the vector is that position minus the player's x and y, normalised. Its length is
  not used: **the distance of the mouse from the player changes nothing** (AIM-F2a). A zero vector (the pointer on the aim
  origin) keeps the old facing. The facing is set before the movement of the same update, so the move in that update is already toward the new facing. `getForwardDirection` reads it at once; the body angle
  (`getAnimAngle`) follows by the turn step (PL-T2, PL-T6) while `isTurning`. Source; measured (the forward vector gives the direction to the pointer's world point within 0.09 degrees in the 12 distinct pointers of the grid, AIM-F4; the pointer's distance was not varied in the grid: it is not used by the source).
- **AIM-F2a The pointer's distance from the player does not change the facing.** Measured (probe `aiming-ui2`, the pointer in one screen direction at 80, 150, 250 and 330 pixels from the aim origin's row, the camera pan inside its dead zone): facing 4.37, 3.91, 3.94 and 4.01 degrees (the 0.4 degree spread at 80 pixels is the
  half pixel of the aim origin's row; at 20 and 40 pixels the pointer was over a window and refused). In the direction whose pointer leaves the pan's dead zone the facing turned from -118.97 to -120.75 and -122.67 degrees at 150, 250 and 330 pixels: that is the camera pan moving the player on the screen, not the distance (AIM-F4).
- **AIM-F3 The facing does not depend on the move keys at all while aiming.** A key held in any direction moves the player along that direction (AIM-M1) and does not turn it. A key release does not turn
  it. Source; measured: the facing varied by at most 0.36 degrees over the 120 updates of any of the 334 aiming cells (0.28 degrees in aim-a), whatever the key.
- **AIM-F4 The mouse pixel is turned into a direction at the height of the chest, so the direction is not the screen direction of the pixel.** The point under the pixel is taken at the aim origin's height,
  which is above the player's feet on the screen: a pixel level with the player's feet is below the aim origin, so the facing leans toward the south side of the world (toward the viewer) compared with the
  screen direction of the pixel. Measured: a pointer 400 pixels to the screen right at the height of the player (the motion oracle's `aim_e400_*`, pan not building: inside the pan's dead zone) gave a facing of
  -0.347 rad (-19.9 degrees), not the -45 degrees (world north-east) that the pixel's screen direction gives; a pointer straight above gave -135 degrees (north-west) exactly, because a pixel on the
  vertical through the player is on the same vertical at any height. With the camera pan building (the pointer outside the dead zone) the player moves on the screen and the same pixel is a different direction
  from it (camera P3).
  **The pointer convention and the height (answer to the camera job, 2026-11-09).** The pointer the game reads is the integer pair of [camera](../render/camera.md) P10, whose y is **one pixel less** than the window pointer's
  (the logged `getMouseX()`/`getMouseY()` of every grid cell: 970 and 359 for a pointer set to (970, 360), 640 and 29 for (640, 30), in all 12 distinct pointers). This slice's fit used that pair: the facing the stock gave for 12 distinct pointers (334 cells with the
  flag on, the camera pan off, zoom 1, window 1280 by 720, the player on level 0, with the follow offsets of camera F1 and the character's render offset taken as 0) is the direction to the world point under the pair at the height `h` levels above the floor
  with **h = 0.4927** (RMS 0.052 degrees, largest 0.091); read from the screen, the aim origin is at pixel row 321.4 of the pair the game reads, 94.6 pixels above the player's feet (row 416 = 360 + 56, camera F1). The same data fitted with the **unshifted script pointer** gives h = 0.4875 with the same RMS; the earlier fit of 0.49 (`aim_point.rs`, `explore-ex3`, 0.4895 to 0.4905) used the script's unshifted pointer, so it is on that convention and converts to 0.4952 for the game's pair (add 1/192); the two data sets differ by 0.0025 level (half a pixel) on the same convention (0.49 against 0.4875). 
  The facing cannot separate the height from the character's render offset (they enter as one vertical offset), so the rule is the pixel row: **the aim origin is 94.6 pixels (at zoom 1) above the feet's row, in the pair the game reads**.
  Implementation: take the world point under the pair at the player's chest and subtract the player's position (spec/render/projection.md). Measured; source for the idea of a chest height.
- **AIM-F5 Stationary aim.** Aiming without a movement key keeps the body turning to the facing (turn clips above 65 degrees and the aim turn-around clip above 110 degrees: PL-T3, where `isTurning90` is a latch; a standing aimer's flag stayed false at a 40 degree aim turn) and plays the aim
  idle (state `aim`). Data (`turningAim180`, `aim`) and measured (aim-a: state `aim` before and after the key hold; clips `Bob_IdleAim1Hand`).
- **AIM-F5a When a standing aimer turns the body (measured 2026-11-10, run `pmsneak-20261111T031146Z-c54da3`, scenarios `standaim_*`: a standing player facing south-east, the aim input pressed at update 1, the pointer 400 pixels away at an angle round from the facing, 140 updates, no pause).**
  The pointer's offset from the body, as the aim direction reads it (the 93 pixel aim height makes it smaller than the pointer's screen angle): 5.0, 10.3 degrees: **the body does not turn** (the whole offset stays as the target twist, held by the shoulders: the body angle is 45.0 after 140 updates);
  16.1, 22.7, 30.6, 40.7 degrees and more: **the body turns** and **stops past the facing**, by 1.5 to 7 degrees (the body turned too far; final target twist +1.49, +4.94, +7.09 and +5.12 degrees at the offsets 16.1, 22.7, 40.7 and 89.7:
  **The carry-on past the aim, measured on the same rows (stock body angle per update, offsets as above).** The body stops past the aim by 1.4 degrees (offset 16), 4.9 (23), 10.5 (31), 7.1 (41), 5.1 (90), 16.8 (153) and 0 (180). It holds exactly on the aim for 3 to 7 updates after the steady step of 3.44
  degrees ends (`standaim_e30` updates 18 to 23: 28.93 to 28.91; `standaim_e60` updates 28 to 30), then moves on by a share of the aim turn clip's own rotation of that update, 0.25 (`e30`, update 24: -0.80 of the clip's -3.23) to 0.98 (`e60`, update 31: -2.50 of -2.55),
  the share decaying with the clip's fade over 5 to 8 updates. The delay and the share follow neither the clip's time nor its weight alone; the rule behind them is not found. Question: QUESTIONS `sim.player.aim.standturn.001`.
  the body moved by 17.5, 27.6, 47.8 and 94.8 degrees); at 153 degrees it stops 16.8 degrees past, at 180 degrees exactly on it. So the threshold of the turn lies **between 10.3 and 16.1 degrees**, not at the standing aim's 45 degree maximum twist, and the body does not finish exactly at the facing (the aim turn clips end at their own angles). To the other side of the facing the same: offsets 22.6, 30.6 and 89.6 turn the body by 25.0, 39.3 and 93.6 degrees (2.4, 8.7 and 4.0 degrees past). Open: the exact threshold (a pair at 12 and 14 degrees) and the rule that fixes the stopping error.

## Rules: strafing

- **AIM-S0 What `isStrafing` is.** `isStrafing` is true when the player is aiming (AIM-A) **or** when it follows a very short path (a walk-to whose path has two nodes and a length under 0.5 of a square: the
  character side-steps toward the target instead of turning; local players only). It is **not** a function of the angle between the facing and the move direction. Source only for the path case; measured for the aiming case
  (the Lua method `isStrafing` true in every aim cell, false in every no-aim cell).
- **AIM-S1 States.** The player is in the action state `strafe` while it moves and `isStrafing` is true, in `aim` while it aims and stands, and in `movement`, `run` or `sprint` when `isStrafing` is
  false. A held movement key while aiming never gives `run` or `sprint` (the run state's transition to strafe needs `aim` true and `isRunning` false). The no-aim strafe nodes
  (`strafeDefault_NoAim` and the per-weapon ones, conditions `Aim` false) play for the short-path strafe. Data (action group transitions) and measured (state `strafe` while aiming and moving in all 64 aim-a runs; `aim` when not moving).
- **AIM-S2 The strafe variable.** `StrafeSpeed` is written **only while the player aims**: `max(min(0.9 + Nimble / 10, 1.5) x min(2.5 v, 1), 0.48) x 0.8`, with `v` the walk variable, or the run variable when the
  run key is down. Measured (grid, the variable read every update): **0.72** for a healthy shod player at Nimble 0 with the walk key (walk variable 0.8 or 0.5) and with the run key (run variable 0.65: min(2.5 x 0.65, 1) = 1); **1.12 at Nimble 5**
  (0.9 + 0.5 = 1.4, times 0.8) and **1.2 at Nimble 10** (the cap 1.5, times 0.8); **0.63 with the run key down while sneaking and loaded** (run variable 0.35: 0.9 x 0.875 x 0.8); **0.384 under a heavy load** (walk variable 0.2: the floor 0.48 x 0.8; nine axes in the pack).
  It is **not reset** when the aim ends: the variable keeps its last value (measured: the cells without the aim input after an aiming part read 0.72, and 0.384 after the heavy-load part), so a short-path strafe plays at the last aim's value; before the first aim it is
  the variable's default. The speed over the ground follows it closely but not exactly (AIM-S6a).
- **AIM-S3 The strafe clips.** The nodes of the player's strafe set blend nine clips by two variables: `DeltaX` (across, positive to the player's right) and `DeltaY` (ahead), which are the **move direction
  in the frame of the body**: the move direction (the key direction as a unit vector) rotated by minus the body angle, so `DeltaX = sin(a)`, `DeltaY = cos(a)` with `a` the angle from the body angle to the
  move direction. Measured (aim-a, `DeltaX`/`DeltaY` rows; -0.285 and 0.959 for 16.55 degrees; 0 and 1, 1 and 0 at 0 and 90). The nine clip positions are (0, 0) the aim idle, (0, 1) walk, (0, -1) walk backwards, (1, 0) and (-1, 0) strafe
  right and left, and the four diagonals at (+-0.55, +-0.55) (data `strafeDefault.xml`; the clips are named per weapon kind, AIM-S5). Every clip has the node speed scale 0.80 and the node's own scale is `StrafeSpeed`.
- **AIM-S4 The body frame.** The blend uses the body angle the animation shows (the rendered angle), not the forward vector, so while the body still turns toward a new facing the blend
  differs from the one for the facing. Source; consistent with the aim-a rows (DeltaX/DeltaY from the lagging body angle at the start of a hold).

- **AIM-S5 The strafe nodes by what is in the hands.** The node is chosen by the variable `Weapon` (a string the player sets from the hands): `""` (nothing, or something that is not a weapon), `1handed` (a
  one-handed weapon in the primary hand), `2handed` (a two-handed weapon in both hands), `handgun` (a one-handed firearm), `firearm` (a two-handed firearm, rifle and shotgun), `knife`, `spear`, `heavy`, `chainsaw`, `throwing`. Nodes
  exist for default (the empty string and the one-handed weapons, and every kind without a node of its own, `throwing` included), `2handed`, `handgun`, `firearm`, `knife`, `spear`, `heavy` and `chainsaw` (data `strafe/*.xml`); each has a "Slow"
  twin that plays while the variable `SlowingMovement` is true, which an attack animation sets (AIM-M4). Each node blends the same nine positions (AIM-S3) with clips named for the kind (`Bob_WalkAim1Hand`, `Bob_WalkAimHandgun`, ...).
  **The speeds do not depend on the kind** (AIM-A7: bare, handgun, one- and two-handed, knife, firearm measured). The clips differ in pose, not in travel.
- **AIM-S6 Speed against the angle between the move direction and the facing; aim input held, any hands (AIM-A7), Nimble 0, healthy and shod (StrafeSpeed 0.72), walk key or run key (the same).** Steady speed in tiles per second (the last 40
  updates of a 120-update hold; the speed is the distance over the time of the updates' frame multipliers; two cells of the same case differ by at most 0.01 apart from the start-up cells). The angle is between the key direction and the facing (the forward vector). Sources: the aiming grid (the parts `rmbwalk`,
  `rmbrun`, `ctrl`, `fine`; 3 hands kinds, the pointer at 12 directions) and the motion oracle's `aim-a` (pointers at 400 pixels east and north, 8 move directions, bare hands, the right button), which agree within 0.02 at the same angle:

  | angle | 0 | 8 | 13 | 18 | 32 | 38 | 45 | 52 | 58 | 77 | 83 | 90 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|
  | tiles per second | 0.994 | 0.998 | 0.976 | 0.915 | 0.937 | 0.912 | 0.938 | 0.871 | 0.822 | 0.719 | 0.706 | 0.746 |

  | angle | 97 | 103 | 122 | 128 | 135 | 142 | 148 | 167 | 173 | 180 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | tiles per second | 0.706 | 0.712 | 0.822 | 0.871 | 0.937 | 0.912 | 0.938 | 0.956 | 0.998 | 0.994 |

  (The full table by measured angle with the cell counts is `spec/data/aim-speed-by-angle.tsv`.) Facts the tables show: the speed is the same with the walk and the run key (the same cell with the walk and the run key differs by at most 0.002, apart from the cells at the pointer to the world north-east with the key 13 degrees off, where one cell read 0.954 against 0.998 and the 103 degree cell 0.745 against 0.706: the blend is steep there and the body angle rests up to a degree off the facing: the turn stops within a degree, PL-T3, so the cells rested at different angles: `DeltaX` -0.22 against -0.233 for the same key) and with Ctrl instead of the button (0.001); it is **symmetric** about 90
  degrees (58 and 122 degrees: 0.822 both; 45 and 135: 0.938 and 0.937; backwards is as fast as forwards at the same angle); it is highest toward and away (0.99 to 1.0), **dips to 0.706 around 83 to 97 degrees and rises to 0.746 at exactly 90** (the clip positions), and is **not** a straight line between them
  (0.938 at 45 degrees against 0.870 on the line from 0.994 at 0 to 0.746 at 90; the values wiggle by 8 percent between the clip positions 0, 45, 90, 135 and 180 because the weights of the blend change faster than its clips). It is **never** the walk (2.17) or run (4.22) line. The direction the player
  actually travels differs from the key's by up to 5 degrees between the clip positions (the clips' sum) and equals it at 0, 45, 90, 135 and 180 (measured: -3.6 to +4.7 degrees at 20 to 160 degrees in aim-a, 0.0 at the multiples of 45). Measured.
- **AIM-S6b The speed by case** (tiles per second at the angle between the key direction and the facing; healthy, shod, Nimble 0, StrafeSpeed 0.72 where aiming; measured unless marked):

  | case | 0 | 45 | 90 | 135 | 180 |
  |---|---|---|---|---|---|
  | no aim input, walk key (any hands; the facing is the move direction, so only 0 exists) | 2.17 | | | | |
  | no aim input, run key | 4.22 | | | | |
  | no aim input, sprint key (client-rates G2) | 5.27 | | | | |
  | aim input (button or Ctrl), walk key, bare hands | 0.994 | 0.938 | 0.746 | 0.938 | 0.994 |
  | aim input, run key, bare hands | 0.994 | 0.938 | 0.746 | 0.937 | 0.994 |
  | aim input, sprint key (the first cell of its part was stuck against the west obstacle and is void) | 0.998 (180 degrees) | 0.871 to 0.912 (38 to 52) | 0.706 (83 to 97) | 0.871 to 0.912 | 0.998 |
  | aim input, handgun / bat in both hands / bat in one hand / knife / rifle / axe, walk or run key | the same as bare hands (0.002) | | | | |
  | aim input, sneaking (walk key; the variables 0.5 and 0.72 under the load of the pack) | 0.998 (13 degrees) | | 0.706 (103) | | 0.958 (167) |
  | aim input, a melee swing in progress, moving away from the facing | | | | | 0.57 (167) |

- **AIM-S6a The speed against the strafe variable.** Measured at the same pointer and keys (toward-or-away key at 13 degrees, across key at 103 degrees; tiles per second, `StrafeSpeed`): 0.384: 0.540 and 0.414; 0.63: 0.833 and 0.623; 0.72: 0.998 and 0.706; 1.12: 1.494 and 1.130; 1.20: 1.621 and 1.202.
  So the speed is close to proportional to the variable (toward or away from the facing within 5 percent of `0.998 x variable / 0.72`, across it within 3 percent except under the heavy load, 10 percent above). The clips' travel is the source; use the variable as the speed scale of the clips, not the table, away from the variable 0.72.
  A Nimble 10 player aiming moves 1.6 to 1.7 times as fast as a Nimble 0 one; a heavily loaded one at 0.54 of it. Measured; no 0.7 or Nimble factor on top (AIM-M2).
- **AIM-S7 Correction of client-rates G5.** The numbers of G5 are right for what was measured: the aim key (Left Ctrl, not the button), bare hands, the mouse at the screen right (facing -28.45 degrees: the pointer is read at chest height, AIM-F4) and
  at the screen up (-135 degrees): "toward or away" at the screen right was 16.55 and 163.45 degrees off the facing (0.9153, in the table's 0.92 to 0.94 range), at the screen up 0 and 180 degrees (0.9944); across 73.45 and 106.55 degrees (0.7457, 0.7351) and exactly 90 (0.7456). What
  G5 got wrong: (a) "toward the facing" for a key 16.55 degrees off it; (b) "fixed values whatever the gait keys" (they are a function of the angle and the strafe variable); (c) the table had two facings only, so a model built on it
  (a straight line between 16.55 and 73.45 degrees) is 11 percent low at 45 and 135 degrees (0.83 against 0.938). The owner's reading that the stock walks at full speed along the facing is not in any of these runs (the old one, aim-a or the grid's, 334 aiming cells) and the flag was on in all of them.
- **AIM-S8 The step is the clips' sum, with a short start-up and stop.** The speed is not a table: it is the travel of the clips of the node (their root motion) blended by the weights of the 2D blend and scaled by `StrafeSpeed`;
  the table is only what the clips give. Start-up (updates counted from the key event, which reaches the game about 3 updates after the press: the real key goes through the display): 0 for 3 updates, 0.08 at update 3, 0.17 at 5, 0.33 at 7, 0.83 at 8, 0.91 at 9
  and the steady value (0.99 toward or away) at update 10, so the player is at speed about 7 updates (0.12 s) after it starts to move (G4's walk takes 20 updates, the run 50; across the facing 0.75 at update 11). Stop (about 4 updates after the key release): 0.91, 0.83, 0.66,
  0.50, 0.33, 0.25, 0.17, 0.08, 0: 8 updates (0.13 s). Measured (aim-a, the same curve in all 16 `n400` runs, the pointer 400 pixels up; the run key the same; a start-up of the walk clip or the run's does not appear).

## Rules: the step

- **AIM-M1 While aiming the player moves by the clips of the strafe node, not along its facing.** The step of an update is the strafe node's root motion for the update (the blend of the clips by `DeltaX` and `DeltaY`)
  times the node's speed scales and `StrafeSpeed`, along the **body's frame**, then the world check (player-collision) and stairs, as for any move (PL-M1). The direction of the step is the direction of the key only at the clip positions (AIM-S6).
  The step does not depend on the run, sprint or walk key: the gait state is `strafe`. Measured (aim-a, grid).
- **AIM-M2 No 0.7 or Nimble factor on the step.** The player update builds a movement multiplier (0.7 when aiming and moving, the Nimble factor) that is discarded (PL-V7); Nimble acts only through the strafe variable
  (AIM-S2). Source; consistent with the speed tables (0.994 against a clip travel that needs no further factor).
- **AIM-M3 A step against a wall.** Same as walking (player-collision): the strafe step is cut by the same edge tests; an aiming player is not slowed by a wall. Source only.
- **AIM-M4 An attack swing in progress slows the strafe, but only the backward clips.** While the variable `SlowingMovement` is true (the swing's animation sets it while it is under way and clears it at the end; the sandbox option `AttackBlockMovements`, default true, allows it) the "Slow"
  twin of the strafe node plays. The twin replaces **only three of the nine clips: walk backwards and its two diagonals** (data `strafeDefaultSlow.xml` and the twins of the other kinds). Measured (the bat in both hands, the right button held, a left click in the middle of the walk; the swing lasts
  52 updates, the state stays `strafe` and `isAiming` stays true): speed before / during / after the swing: key toward the facing (13 degrees) **1.00 / 1.00 / 0.94**; across (77 and 103 degrees) 0.71 / 0.71 / 0.68 and 0.71 / 0.68 / 0.68; **away from the facing (167 degrees) 0.99 / 0.57 / 0.92**.
  So during a melee swing the player is slower only when it moves away from where it faces (to 57 percent), not when it moves toward it. The handgun cells made no attack (an unloaded pistol: the click did not start one), so firearm swings were not measured. Data, source and measured.

## Rules: the camera and other readers (AIM-C)

- **AIM-C1 The camera's aim pan reads the same flag as the movement.** It is the player's aiming flag (AIM-A) **as the update before left it**: the camera is updated inside the player's own update, before that update reads the input and sets the flag (source; the one-update delay of deviation D057, measured), plus "the mouse is not over the inventory window" and the
  option `panCameraWhileAiming`. So the pan runs while an attack or a shove animation plays, and not while a bump fall is on, even with the input held ([camera](../render/camera.md) P3, P1). A player system and the camera plugin must take
  the input from one place (the aiming flag), not each from the raw key. Source.
- **AIM-C2 The pan key is not aiming.** The camera's `PanCamera` binding (unbound by default) pans the camera and sets no aiming flag: the player keeps its facing and speeds. Measured (run `aiming-pankey-20261109T030045Z-38e1fc`, script `pan_key_walk.lua`: the binding put on the Z key, held with the pointer 330 pixels to the world north-east): in all 16 cells (8 key directions, walk and run key) `isAiming` false, `isStrafing` false, state `movement` or `run`, the facing the move direction, speed **2.17 (walk) and 4.22 (run)**; with the pan key and the right button together the player aimed as with the button alone (4 cells: strafe, 0.998 toward or away, 0.706 across).
- **AIM-C3 The aim marker.** While the flag is on, the mouse's own pointer is hidden (unless `showCursorWhileAiming` is on) and a marker is drawn at the pointer: the ring on the ground for any hands but an aimed firearm, the reticle for an aimed firearm. Measured and specified in [aim-ring](../render/aim-ring.md) (AR1 to AR23; the correction of the earlier text, which kept the normal cursor).
- **AIM-C4 The cut-away and the see-through mask** treat an aiming player's mouse square as a point of interest ([camera](../render/camera.md) V and K, [cutaway](../render/cutaway.md)). Source (cited there).

## Rules: controller and vehicle (source only, no controller or vehicle could be attached)

- **AIM-J1 A gamepad aims with the right stick pushed beyond 0.1** (the "aim" binding) **or the right trigger** (precision aim, beyond -0.8 of its range; the attack is the same trigger beyond 0.93); the stick direction is the aim
  direction (the reticle moves with it), and the movement stick moves the player with the same strafe blend. Running or sprinting clears a forced aim. The camera's pan for a pad is the stick's (camera P6); the keyboard pan is not used for a
  pad player. Not measured.
- **AIM-V1 In a vehicle** the aim key (not the precision key) sets the aiming flag, the player looks out of the window in the aim direction (`isLookingWhileInVehicle`) and the camera's vehicle pan replaces the aim pan
  at speed (camera P7). A driver that aims with a two-handed firearm loses the vehicle's controls while it aims (it cannot steer or brake). Source only.


## The owner's reading, and the cases that could look like it (AIM-O)

The owner's reading from playing the stock: the player moves at normal walk speed when it faces the way it moves and slower only when it faces away. Tested with the stock client, with a real right mouse button, the aim key, bare hands and seven weapon
kinds, walk and run keys, 16 pointer directions, 8 move directions: **the flag-on player is at 0.99 tiles per second at the best angle** (46 percent of the walk), never at 2.17. The cases below are the ones in which a stock player really does walk at the normal speed
while the button is down or the mouse is in use, or in which it is slower in one direction only:

- **AIM-O1 The press has not counted yet.** For the first 0.15 s after the right button goes down (about 10 updates) the player is not aiming: it faces its move direction and walks at 2.17. A short press never aims (AIM-A1).
- **AIM-O2 The pointer is over a visible window of the interface that takes the press** (AIM-A8: the hotbar at the bottom centre, an open info or literature window, the equipped-item panel): the whole press is ignored; the player walks normally, faces its move direction and the mouse changes nothing, even with the button held for seconds. In the grid this
  happened at 4 of 12 pointer positions on a 1280 by 720 window (the hotbar is 222 by 82 pixels at the bottom centre).
- **AIM-O3 The camera pan key** (`PanCamera`, unbound in the stock) pans the camera and sets no aiming flag (AIM-C2, measured): the player walks at 2.17 and faces its move direction, whatever the pointer does. A mod's "free look" or "first person" key (the owner's saved bindings file lists `Free look (hold)` and `First person on or off`, which are not in the pinned build) is neither
  the stock's aim input nor measured here.
- **AIM-O4 A swing in progress** slows only the movement away from the facing (AIM-M4): **this is the one stock case that is "slower only when moving away from where it faces"**; toward the facing the swing does not slow (1.00 both).
- **AIM-O5 A very short walk-to** (under half a square) side-steps without aiming (AIM-S0); it plays the no-aim strafe nodes at the last aim's variable.
- **AIM-O6 The sprint key and the run key do nothing while aiming** (state `strafe`; AIM-S1): a player that sprints to a place and then aims is at 0.99, not at its sprint.

If the owner still sees normal speed with the button held and the flag on in the stock, the stock capture would have to be repeated with his bindings file (`keysB42.ini` of the install in use) and his mods, because the pinned build's data and the
three captures here (the old `clean-20261105T080005Z-f14431`, the motion oracle's `aim-a`, this grid) agree.

## Quirks (copy them; rows proposed for `docs/parity/fixes.md`)

- **AIM-Q1 The Lua method `isMoving` reads false while the player aims and moves** (the animation variable `isMoving` is true: AIM-A6). A mod that reads the method sees a standing player. Copy. Row text: "While the player aims, the Lua method `isMoving` is false although a movement key is held and the player moves (strafes); the animation variable `isMoving` is true. A fix would make mods work here that fail in the stock".
- **AIM-Q2 `StrafeSpeed` is not reset when the aim ends** (AIM-S2): the short-path strafe plays at the last aim's value, so after a Nimble 10 aim the side-steps of a walk-to are 1.67 times as fast. Copy. Row text: "The strafe speed variable keeps the value of the last aim after the aim ends; the no-aim strafe of a short walk-to uses it".
- **AIM-Q3 An attack animation counts as aiming** (AIM-A5): a shove with the melee key and no aim input turns the strafe state on, pans the camera toward the mouse and makes the Lua method `isAiming` true for its duration. Copy. Row text: "A shove, stomp, grab or swing animation sets the aiming flag, so the camera pans toward the mouse and the player moves by the strafe clips during it although the aim input is up".
- **AIM-Q4 The move direction is not the key direction between the clip positions** (up to 5 degrees: AIM-S6). Copy (follows from playing the clips). No row.
- **AIM-Q5 The 0.7 aim multiplier and the Nimble multiplier of the player update are discarded** (PL-V7, Q-loco-2). Copy; already a quirk. Combat PA21 and movement V11 said they applied: corrected here.
- **AIM-Q6 The camera pan uses the aiming flag of the update before** (AIM-C1, D057). Already registered.
- **AIM-Q7 (candidate extension, owner decides, off by default) "aim-walk at the walk or run speed along the facing".** The owner's reading is not the stock: if it is wanted, an optional engine setting could scale the strafe clips' step so that a player that
  moves along its facing moves at the walk line and slows toward the across speed. Row text: "Extension: an optional setting that lets an aiming player move at the walk or run speed along its facing and at 0.75 of the walk across it; off by default (the stock is 0.99 tiles per second along the facing)". It is not a fix of a defect and it must not change what mods read.

## Not built yet in ours

- The flag exclusions of the state machine: a bump fall, carrying a body, farming (AIM-A3), the forced-aim toggle (AIM-A4), the refusal by a window under the pointer (AIM-A8; needs the interface layer). **AIM-A5 is built since 2026-11-23 (BUG-SWING-FIX): a press that was taken and a swing, shove or stomp animation keep the flag on and the strafe going whatever the aim input does (`player_aim`, the animation plugin's `publish_attack_state`; the facing only from a held input); a throw's two seconds are not built.**
- The Lua player methods for the aim (`isMoving`, `isRunning`, `isSprinting`, `isStrafing`, `isAiming`), which belong to the Lua player class.
- The armed kinds (the `Weapon` variable is empty for now) and the swing's slower backward clips (AIM-M4).
- The camera still keeps one update of its own aim memory (D057) where the player's `Aiming` component of the update before could be read.

## Harness

Scripts: `tests/oracle/player/aiming/pan_key_walk.lua` (the pan key with and without the button), `tests/oracle/player/aiming/aiming_grid.lua` (parts `baseline`, `rmbwalk`, `rmbrun`, `ctrl`, `sprint`, `fine`, `types`, `attack`, `nimble`, `load`, `sneak`; `near` and `pan` are skipped in a default run), `aim_ui_probe.lua` (the refused pixels, the interface elements, the pointer distance). Checker `check_aiming.py`
(prints the speed against the angle by hands, aim input and gait, the refused pointers, and per cell with `--cells`). Run (from the repository root, behind the guard and the client lock):

```
python3 tools/oracle/resource_guard.py run --role motion --label aiming -- \
  python3 tools/oracle/client_motion.py --accept-tos --label aiming-grid --script tests/oracle/player/aiming/aiming_grid.lua --seconds 4500
python3 tests/oracle/player/aiming/check_aiming.py .local/motion/aiming-grid-*/mod_output.jsonl [--cells] [--part rmbwalk]
```

Our side: the motion oracle's `aim` group (`tools/parity/player_motion/scripts.py`, table `aim_table.py`) runs the same scenarios on our client; the weapon cases need the `equip` event of the motion oracle (planned).

## Coverage ledger

| Rule | Known by |
|---|---|
| AIM-A1 button 0.15 s, Ctrl at once | M (302 cells, latency 10 to 12 updates against 2) + camera P3a (source, `camsuite3`) |
| AIM-A2, AIM-A7 any hands | M (7 hand kinds, 334 cells) + S |
| AIM-A3, AIM-A4, AIM-A5, AIM-A6 | S (the flags of A6 M: `isMoving` false, `isRunning` false, `isStrafing` true in all 334) |
| AIM-A8 refused pointers | M (4 pointers, 102 cells, 26 interface elements read, 13 extra pixels) |
| AIM-A9 open inventory pages | S |
| AIM-F1 no aim: no strafe | M (58 no-aim grid cells, 32 aim-a) |
| AIM-F2, AIM-F3, AIM-F4 facing, chest height, pointer pair | M (RMS 0.05 degrees over 12 pointers) + S |
| AIM-F5 stationary aim | M (state `aim`) + D |
| AIM-S0 path strafe | S |
| AIM-S1 states | D + M |
| AIM-S2 strafe variable | M (0.72, 1.12, 1.2, 0.63, 0.384; stale value) + S |
| AIM-S3 to AIM-S5 clips and kinds | D + M (clip weights of aim-a; weapon variable of 7 kinds) |
| AIM-S6, AIM-S6a speeds | M |
| AIM-S7 correction of G5 | M (old run `clean-20261105T080005Z-f14431` re-read) |
| AIM-S8 start-up and stop | M (aim-a, 16 runs) |
| AIM-M1 to AIM-M3 | M + S |
| AIM-M4 swing slows backward clips | D + M (4 cells, one weapon) |
| AIM-C1 same flag, one update late | S + camera D057 (M) |
| AIM-C2 pan key is not aiming | M (20 cells, run `aiming-pankey-20261109T030045Z-38e1fc`) |
| AIM-C3, AIM-C4 | S |
| AIM-J1, AIM-V1 | S (no controller, no vehicle) |

M = measured with the stock client, D = shipped data, S = source only.

## Searches run (source, data, Lua), by rule

Source tree `../pzr-reference/pz/out/zombie/`; paths in `.local/class-e-reads/player-aiming-2026-11-09.txt`.
- AIM-A*: the aim-key readers (plain, precision, any, forced), the toggle-to-aim update, the ignore-aiming flag, the aim binding's key test (the world-key test with the interface exclusion, which key of the two is down), the player's input-state update, all 29 assignments of the aiming flag over the whole tree (player, character, six states, the combat manager), the `isAiming` override and its throw timer, the hostile-animation predicate; the shipped Lua: 14 files read `isAiming` (none sets it), none calls `setForceAim`; the key table `keyBinding.lua`; the owner's saved binding line for `Aim`.
- AIM-F*: `getAimVector`, the aim vector computation, the aim origin getters, the reticle readers, the places the forward direction is set while aiming.
- AIM-S*: `isStrafing` (3 callers), the writer of `StrafeSpeed` (1; 6 string occurrences in all), `DeltaX`/`DeltaY` writer, the short-path strafe test, the action group's `to_strafe`, `to_aim`, `to_idle`, `to_movement`, `to_run`, `to_melee`, `to_ranged`, `to_shove*`, `to_stomp` files, all `strafe/*.xml` nodes (23), `SlowingMovement` (2 writers, 8 node files), the weapon-kind enumeration.
- AIM-M*: the movement multiplier of the player update (discarded), the momentum scalar (turn clips only), the deferred-movement path (as PL-M1).
- AIM-C*: the camera's aim reads, the joypad binding class, the in-vehicle update.

## Open

- A button already counted, then the pointer moved over a window (AIM-A8): not run.
- Spear, heavy, chainsaw and thrown-weapon strafes, and a firearm's swing (the pistol did not attack): not run; the data says they play nodes of the same blend.
- The toggle-to-aim option (AIM-A4) and the controller (AIM-J1): not run.
- Whether the owner's stock sees the flag on with the same bindings: AIM-O.
