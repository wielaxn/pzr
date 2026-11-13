# Line of sight: what blocks vision, could-see and can-see, seen memory

Ledger ids: render.visibility.los.001 (what blocks), render.visibility.cone.001 (see `visibility.md` F1), render.visibility.seen.001
Tier: the blocking rules are exact for walls, solid squares and the special objects as stated and measured as a model fit (93 to 95
percent of squares agree with the game's flags, below); the native part (the exact line geometry and the cone) is only measured
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Second pass 2026-11-06 (spec writer): rules V10 to V22 below answer R-los-state, narrow R-los-native and fix the cone, the circle and the seen memory; the sim side is `spec/sim/vision.md`.

## Behaviour

For the player the game keeps three flags per square (`visibility.md`: 2 can see, 4 could see, 8 seen before). **Could see** means a line
from the player to the square is not blocked; **can see** adds the field of view (the cone and the near radius of `visibility.md` F1);
**seen** is a memory: a square that was can-see at any time since its chunk loaded stays seen, and a square that is not seen is
black (`lighting.md` Li3). Provenance: `spec/PROVENANCE.md`, entry `spec/render/vision.md`.

The part of the game that traces the lines and sets the flags is native code that the oracle can only observe through the flags; what
the game's own code supplies to it (which edges between squares let sight through) is specified below, and the result was compared
with the flags of 22 listings.

## Inputs

The tile properties of both squares of an edge (`WallN`, `WallW`, `WallNW` and their `Trans` forms, `DoorWallN`, `DoorWallW`,
`WindowN`, `WindowW`, `solid`, `blocksight`, `trans`, `solidfloor`, `transparentFloor`, `noStart`), the special objects on the squares
(doors, windows, curtains, barricades, thumpable doors and windows), the player's position and facing.

## Rules

**What lets sight pass between two neighbouring squares A to B (the eight neighbours; levels equal)**

V1. Sight is blocked from A to B when any of these holds; otherwise it passes:
    - B is north of A (B.y < A.y) and A has a north wall piece that is not transparent and not a door piece (`WallN`, `WallNW`,
      collide north without `WallNTrans`, `transparentN` or `doorN`); B west of A and A has the same for the west edge; B south of A
      and B has the north wall; B east of A and B has the west wall. (A wall belongs to the square it is drawn on and lies on its
      north or west edge.)
    - B holds a solid object (`solid`) or one that blocks sight (`blocksight`), unless B or A has the flag `trans`.
    - For a diagonal step (B differs from A in x and y) the step is blocked when any of the four edges A to the two squares that
      touch both, or those squares to B, is blocked by the rules above.
    - On a level step: B above A and B has a solid floor (not `transparentFloor`), or A has `noStart`.
    Source: class E read; oracle: model fit below.
V2. Special objects on A or B act on the edge they stand on (north or west edge of their square):
    - A closed door blocks the edge unless its tile has `doorTrans` (glass door), or it is a garage door that is open; an open door lets
      sight through and turns: an open door is treated as standing on the other axis (a north door seen as a west edge).
    - A window lets sight through (the result is "clear through window"; no blocking by the window piece, which carries `transparentN`
      or `transparentW`). A smashed or open window the same. A window with a closed curtain blocks, an open curtain does not; a
      curtain on the far side of a door counts like a closed door.
    - A barricade on a window or door blocks; a thumpable (player-built) window blocks, a thumpable door blocks unless it is open.
    Source: class E read; oracle: partial (the model that treats walls, window pieces and door-wall pieces as blocking and windows
    and doors as open has the numbers below; the open or closed state of doors and curtains is not in the listings, so the remaining
    differences are the windows and doors of which the state is unknown: 659 squares seen through openings in the indoor runs).
V3. Along a line the sight is blocked when any step is blocked by V1 and V2. The steps of a line from square P to square T are the squares
    on the line P to T, taken with the major axis in whole squares and the minor coordinate rounded down from the line through the
    centres (start 0.5): the same stepping as the game's own line function that Lua can call (`LosUtil.lineClear`, used for zombies' sight and the shooting
    test). Whether the native visibility test steps the same way is not known (it is not exposed); as a model it separates the squares
    of the listings with the agreement given below.
V4. Distance limits and other levels: not measured. Sight across levels needs a transparent floor or stairs; the oracle scenes stay on
    level 0 (and level 1 for roofs).

**Could see and can see**

V5. A square has the could-see flag when the line from the player's square to it is not blocked (V1 to V3) and the square exists; the
    player's own square always has it. It does not depend on the facing. Measured: `cut-g1`, `cut-g3a`, `cut-g4` listings
    (flags 4 or 2 set): model agreement 95.5 percent of 11,000 squares outdoors (`cut-g4`), 92.7 percent indoors (`cut-g3a`), 91.4
    percent in `cut-g1`; the disagreements are mostly squares the game sees through doors and curtains that the model treats as
    closed, and squares behind doors the model treats as open (V2).
V6. A square has the can-see flag when it has the could-see flag and it is inside the field of view (`visibility.md` F1: within the cone
    of about 150 degrees round the facing, or within about 3.2 to 3.5 tiles). The can-see flag implies could-see. Measured on the
    open scenes (`r_light_*`), and on the listings above (every can-see square is also could-see; the scenes with the player in a room show the
    could-see only region, flag 4 without 2, outside the cone).
V7. The player's own square counts as can see and could see.

**Seen memory**

V8. A square gets the seen flag (8) when it is can-see in a frame, and keeps it until its chunk unloads; the lighting treats seen squares
    as fully lit by day: in the open scenes `r_light_N`, `_W`, `_E`, `_dark`, `_full` of `rend-g3` every square with flags seen and could-see
    (12 or 14) has light 1.0 (all 2,613 squares with a light reading). Squares that were never seen (flag 0 or 4 without 8) have light 0
    when fewer than two of their eight neighbours are can-see, and 0.47, 0.5, 0.67 or 0.75 otherwise: for flag 4 with two neighbours
    can-see 0.5 (15 of 18 squares), with three 0.5 (21 of 29), with four or five 0.67 (all 9); for flag 0 with three neighbours 0.47 or 0.5 (24
    of 40) and with four 0.67. These are the edge values of `lighting.md` Li2 (averages over the vertices of neighbouring squares); the
    exact function is not derived (the counts above are the oracle's, the rest is a fit by eye).
V9. A hidden player turned through N, E, S and W for 70 frames each shows no black squares near it, and a dwell at the place with the camera at
    zoom 2.5 (screens.py `--dwell`) removes the black from the window (0.15 to 0.35 percent black pixels left in the interior scenes); see
    `lighting.md` Li5.

## Ranges and edge cases

- Trees, vehicles, furniture: trees are objects with a solid footprint (`solid`), furniture is blocking only when its tile sets `solid`
  or `blocksight`; objects only have a height for the cut-away and fade rules, not for sight (no object is "short enough to see
  over", sight is not blocked by height). Vehicles: source only (a vehicle's squares count as solid for sight when the vehicle is
  there; not measured).
- Level changes: not measured.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:isCanSee(playerIndex)`, `isCouldSee(playerIndex)`, `getSeen(playerIndex)`, `getLightInfo(playerIndex)`, `IsoGridSquare:getVisionMatrix(dx, dy, dz)`
(the game's own bit for one edge: true when blocked), `LosUtil.lineClear(cell, x0, y0, z0, x1, y1, z1, ignoreDoors)`.

## Harness

Our version: the model of rule V1 to V3 on the squares and objects of `cut-g1` to `cut-g4` compared with the listing flags (flags 4 or 2)
reaches at least the measured agreement; `tests/oracle/render/check_cutaway.py` holds the square listing reader.
The exact comparison needs the state of doors and curtains in the listing (scene key to add: per object `open`) and the native line
geometry; both are left open (questions R-los-state, R-los-native).


## Second pass (2026-11-06): state of objects, the line rule, the cone, the circle, seen memory

Evidence base: the `vis` listings of 36 scenes on level 0 (runs `cut-g4`, `cut-g5a`, `cut-g5b`, `rend-g3`; 31,478 squares in the 29 by 29 boxes; the player's facing N, E, S or W; the
walls, doors, windows, curtains, a fence and trees of seven buildings) and the checker `tests/oracle/vision/check_vision.py` (reference model `tests/oracle/vision/model.py`).
Where this pass and the first pass disagree, this pass holds.

**What the listing already tells (answers R-los-state)**

V10. The state of the objects that matter is in the sprite name of the listing, so no extra client probe is needed. An open door is a door sprite whose tile definition carries the flag
     `open` (the closed and open pictures are two tiles of one door, `fixtures_doors_01_0` closed and `_2` open); a curtain sprite whose tile definition has the property `IsClosedState` is
     closed, one without is open (the closed and open pictures of a curtain are different tiles of the same sheet); windows let sight through in every state (closed, open, smashed). Census in
     the 34 cut-away frames (level 0): doors 319 closed and 50 open, windows 360, curtains 268 open and 9 closed (counted per frame, buildings repeat). Ablation with the line rule V12:
     the listed states give 547 differing squares of 28,594; all doors open 841; no doors 841; all doors closed 555 (only 50 of 369 doors are open); all curtains closed 1,040; all curtains
     open or no curtains 547 (the nine closed curtains decide no square). So doors and curtains are needed and are read correctly from the sprite. Source: oracle, tile dump (class A) and
     the listings. This replaces the sentence of V2 that the state is not in the listings.
V11. An open door lets sight through on both edges whatever its direction; a closed door blocks the edge it stands on (north or west edge of its square) unless its tile has `doorTrans` (glass),
     in which case it lets sight through; a closed door with a closed curtain blocks even when glass. (class E read, rules as V2; the glass case and the garage door have no scene: 0 squares
     in the listings are decided by them; open.) A player-built door or window behaves like the stock ones (class E read, source only).

**The line rule (answers R-los-native in part)**

V12. Reference rule (model `corner_low`). For a target square T and the player's square P on the same level: the target is could-see when P equals T, or when the walk from T to P is not blocked.
     The walk visits the squares of the line from T to P: along the major axis one square per step, the minor coordinate is `floor(start + slope * steps)` with start 0.5 above the square's
     coordinate (the centre of the square), computed exactly (no rounding noise), and where the line lands exactly on a square corner the lower (north or west) of the two squares is taken.
     Every step from the square nearer to the player (A) to the square before it (B) is tested with V1 and V2 for the edge A to B, including the diagonal rule of V1 (a diagonal step is blocked when
     any of its two orthogonal steps is blocked, tested from A to B and again from B to A) and with the target (the first B) tested too, so a solid or sight-blocking target is not could-see
     itself. Squares that do not exist are skipped. Which level: only the player's level is measured.
     Result: 98.09 percent of 28,594 squares agree (547 differ: 307 ours only, 240 game only); the game's flags set: 9,843 squares agree, 310 ours only, 260 game only (`check_vision.py`
     table). The game's own stepping with float arithmetic gives 677 differences, a line from the player to the target the same way 686, a full supercover walk (every square the exact line crosses)
     1,584 (it lets sight slip through wall corners), both directions required 582. The first pass's 91 to 95 percent is now 97.9 to 99.6 per scene (the corrections: exact arithmetic,
     the corner square, doors and curtains read from V10, the fixed target test).
V13. What is still unexplained (R-los-native, narrowed): the 547 differences sit on the edges of shadows (squares next to the line from the player past a wall end), 1 to 3 squares wide, in
     both directions, so the game's own rule differs from V12 only in which boundary squares it keeps. Two clean facts: (a) with the player in a doorway or at a window, the squares on the
     exact diagonal and other exact corner lines through the window's end post are not seen by the game, those just inside are (a window at the player's west side shows a wedge whose edges
     are slopes of one half, boundary excluded, `cut-g5a` `r_cut_a_1`); (b) the three squares (10692, 9388), (10692, 9389), (10692, 9390) of `r_light_N`, `r_light_E`, `r_light_W` are seen by the
     game and not by V12 (the only differences of the three open scenes). An implementer starts with V12; the checker's agreement is the gate, and a better boundary rule is a task for a spec writer
     with more scenes (list at the end).
V14. Downstream proof (answers C24a of `cutaway.md`): the cut-away flags C1 to C7 computed with the could-see flags of the line rule instead of the stock's. Flagged squares of the stock reproduced / squares
     predicted that the stock does not flag, over `cut-g5a`, `cut-g5b`, `cut-g4`: with the exact-arithmetic rule V12: 171 of 172 / 2 extra, 183 of 184 / 4 extra, 539 of 540 / 2 extra; with the game's own
     float stepping (model `java`): 171 of 172 / 0 extra, 183 of 184 / 0 extra, 539 of 540 / 4 extra. With the stock's own flags: 172 / 0, 184 / 0, 540 / 2 (the earlier numbers). The 20 extra
     squares of `r_cut_off_3` (the wooden fence at x = 10641) are gone with either rule: 23 of 23 flagged squares exactly; `r_cut_a_3`, `r_cut_off_1`, `r_cutout_s2` lose one flag each.
     Run: `python3 tests/oracle/render/check_cutaway.py RUN --sight corner_low|java|stock`. With the cone and no line rule the first renderer had 20, 6, 2, 2 extra squares in four frames.
     So the two rules are equal for the picture (at most 4 squares of 896 differ); an implementer may use either, V12 is the one with the fewer could-see differences (547 against 677).

**The cone and the circle (can-see)**

V15. Can-see = could-see and (inside the cone or inside the near circle). The cone is measured at the squares' centres: with the player's position (x + 0.5, y + 0.5 in the scenes) and the
     facing axis, a square is inside when the angle between the facing and the direction to the square's centre is at most about 74.7 degrees for the default cone value of 144 degrees. Measured
     on all could-see squares at 3.7 tiles or more from the player in the outdoor scenes (13 scenes of `cut-g4`, `r_light_N`, `_E`, `_W`; facings N, E, S, W): 2,895 seen squares have an angle of at most 74.67 degrees and
     4,742 unseen ones at least 74.74, no overlap (a corner or edge test has an overlap). No dependence on the distance (3.7 to 14.9 tiles). The near circle: every square within 3.45 tiles is
     seen and every square beyond 3.54 is not (centre distance, behind the player), so the radius is 3.5. Result of V15 with V12 on the three open scenes: can-see exact, 0 differences in 1,757
     squares; on all 36 scenes 97.6 percent of the game's could-see squares (the indoor scenes have narrower cones, V16).
V16. The cone value depends on the player's state (the angle that the cone's half is derived from: half = value / 2 + 2.7 degrees, measured at the values 144 and about 133; unconfirmed outside
     this range). Value in degrees, on foot, in the order that matters: 144 at the start; reduced by 72 times the tiredness (the stat 0 to 1, never raised above 144) and by another 36 at maximal tiredness;
     by 0.36 times the intoxication when the drunk moodle is at level 2 or more; by 36 at the highest panic moodle level; by 126 times a darkness term L (a number from 0 to 1: in a room L is 1 minus the larger of the
     light brightness of the player's square and of the square in front of him; outside it is the smaller of that number and the share of the night); the result is held between 18 and 180; the Eagle Eyed trait
     adds 36 times the share of daylight, the Night Vision trait 36 times the share of night; the whole is multiplied by the worn items' vision factor (one over the product of the items'
     vision modifiers: glasses, masks and helmets that narrow sight make it smaller) and held between 18 and 360. In a vehicle the value starts at 324, loses 540 times the share of night, loses 36 at maximal
     tiredness, 0.36 times the intoxication when drunk level 2 or more, 36 at panic level 4 and gains 36 times the share of night with Night Vision; with headlights on it is at least 36; the same worn factor and bounds.
     Source: class E read (the formulas), oracle for the default (144, 72.0 plus 2.7) and for the indoor scenes (below); every other term is source only and marked `unconfirmed`.
     Oracle for the darkness term: in the indoor scenes the boundary angle is 69.0 to 69.4 degrees (`r_cut_b3_2`), 63.4 to 66.8 (`r_cut_b2_2`) and 68.2 to 71.6 (`r_cut_b4_1`), which are
     values of 133, 121 to 128 and 130 to 138 degrees: that is L of 0.09, 0.13 to 0.18 and 0.05 to 0.11 where the formula's target L is 0.19, 0.25 and 0.26 (from the listed square brightness):
     the smoothing of V17 explains the first two (L stops about a tenth short of its target, and the first two values are inside that range); the third is lower than the smoothing alone gives (the square in front changes while the look-around turns the player, so L's target moves; not modelled). The brightness used is the one of the lighting at that moment; indoors in daylight it is
     0.62 to 0.94 in these scenes.
V17. Smoothing and the start (the wake-up delay): the cone value (in degrees) is not set but moves each update by 3.3 percent of its distance to the target and stops moving once it is within
     0.033 degrees; the darkness term L moves by 10 percent of its distance and stops once it is within 0.1 of its target. Both start at 0 when the game starts (the cone value therefore starts
     at 0, the narrowest, and opens over a few hundred updates: a start of 144 takes about 250 updates to come within 0.033 of it) and the stored value is kept while the player stays (a
     second player or a vehicle seat change does not reset them). The scenes' look-around and dwell (70 frames per facing, 420 frames of settle) is long enough for this. Source: class E read (the two
     smoothings); oracle: the final cone of every scene; the opening time is not measured (R-vision-wake).
V18. The near circle's radius (squares, centre distance from the player's exact place to the square's centre) is the detection range D times one minus the **effective fatigue** e (measured 2026-11-11, `circle-20261111T085709Z-3d9366`).
     D: 3.5 for the default player, minus the tiredness (fatigue) stat f (0 to 1), minus 0.01 times the intoxication, 3 more with Keen Hearing, 1 less with Hard of Hearing, Deaf 2.0 instead of 3.5 before the other terms; the part above 2 is multiplied by
     the worn items' hearing factor (earmuffs and similar make it shorter); never below 2 before the tiredness and drink terms. e = 2.5 times the larger of 0 and f minus 0.6: the factor is 1 up to f = 0.6, so the radius is 3.5 - f there, and it falls
     to 0 at f = 1, where only the player's own square is inside. The player's own square is always can-see. The circle uses the same could-see flags (a square behind a wall inside the circle is not seen).
     Measurement: the fatigue stat held at 16 levels (set at every update, 400 updates before each sample), the pointer at two directions, the player at nine places inside a square (so that the neighbouring squares' centre distances take many values), 288 samples of the can-see
     flags of a 19 by 19 block, daylight, an open field. Per level the largest centre distance of a seen square and the smallest of an unseen one, among the could-see squares outside the cone (more than the cone's half angle plus 3 degrees from the look vector), and D x (1 - e):
         f      seen up to - unseen from    D x (1 - e)         f      unseen from (radius at most)   D x (1 - e)
         0.000  3.482 - 3.538               3.500               0.775  1.600                          1.533
         0.500  2.953 - 3.000               3.000               0.800  1.400                          1.350
         0.600  2.885 - 2.953               2.900               0.825  1.275                          1.170
         0.650  2.475 - 2.561               2.494               0.850  1.000                          0.994
         0.675  2.264 - 2.372               2.295               0.875  0.848                          0.820
         0.700  2.088 - 2.126               2.100               0.900  0.721                          0.650
         0.725  1.904 - 1.980               1.908               0.950  0.600                          0.319
         0.750  (seen up to 1.768 are in the cone's near part) - 1.721   1.719      1.000  0.600                          0.000
     Every bracket holds the product form; an additive form D - 2.75 e fits the same brackets within 0.03 squares up to f = 0.8 (and gives 0.54 against 0.65 at f = 0.9), so the product form is the rule and the table is the test. The two facings give the same brackets
     (no direction dependence). Not measured: whether e multiplies the other terms of D (traits, worn items) too (source only: the native routine is given D and e as separate inputs), the smoothing of the circle after a change of f (none seen at 400 updates; the first updates were not
     sampled), and the cone width, which follows V16 alone (V38). Source: class E read for the two inputs (detection range and effective fatigue); the rule above is measured. Answers QUESTIONS `render.vision.circle.001`.
V19. The facing: the cone's axis is the direction the character looks (the body direction with the twist of the upper body when aiming or looking around, in a vehicle the driver's look, reversed by
     180 degrees when the driver reverses without aiming or looking). For the hidden scene player it is the cardinal direction set (N is minus y); the half-angle is symmetric about the axis in all four facings.
     The could-see flags do not depend on the facing (V5, confirmed: the same player square facing N, E and W, `r_cut_a_n`, `r_cut_a_e`, `r_cut_a_w`, in three runs each, nine listings: 126 could-see squares each and 0 squares
     differ between any two; the same scenes are repeatable across runs). Free look and aiming at diagonal angles: source only, no scene.

**Seen memory and the black**

V20. A square is seen from the first frame it is can-see, per player (up to four bits: split screen) and per level. It stays seen until its chunk unloads. In single player the seen bits are saved
     with the chunk (the trailing byte of each square record, `spec/save/chunk-files.md` C13) and restored when the chunk loads again, so the memory survives leaving the area and a restart; on a dedicated
     server the byte is written as 0 and in multiplayer the client does not keep the map, so the memory is lost when its chunks unload. There is no timer and no fading of the memory
     (the dim of a seen square that is not in view is lighting, `lighting.md`). Rooms have a separate explored mark (a room seen once from within 10 squares, or 50 in the same building, on the player's
     level, is explored for good; ghost mode players do not set it on the server); that mark drives only game logic (loot, meta events), not the picture. A player's own death or a reanimated
     corpse view shows everything (every square seen, could-see, can-see). Source: class E read; oracle: V8 (every could-see square with the seen flag is lit; all 36 scenes hold squares with flag 8 outside the cone after the look-around, and squares with flag 4 without 8 only at the border
     of the cone). The save and restore of the seen byte: `spec/save/chunk-files.md` C13 (server files hold 0 in all golden chunk files); restore on load is source only.
V21. The black: a square never seen and not could-see has light 0 and is drawn black (V8, Li3); a seen square that is not could-see and not in view is drawn dim (the values of V8). Four effects each
     leave the frame different from the flags: (a) squares seen only at the edge of the cone stay lit after the player turns (this is why the scenes need the look-around); (b) the frame of the
     scenes with the vision-polygon debug option off and on is the same (the indoor scene `r_indoor_fullvis` against `r_indoor_full`: 0 differing pixels of 921,600), so the polygon path of the client (class E: a
     geometric visibility polygon drawn from the player's exact position against wall segments with a blur ramp, added in this build) does not change a frame of the oracle runs; whether the polygon
     draws in a normal (non debug) client is not tested (R-vispoly, below); (c) black squares from chunks that are not loaded (F3); (d) trees: standing inside a tree's square blacks the whole screen
     (class E, source only, `unconfirmed`).
V22. The edge gradient of the cone (the light of the squares at the border of the view) is the lighting rule of `lighting.md` Li2 (averages over the vertices of neighbouring squares): the
     could-see and can-see flags of this spec are its input and are exact for the open scenes, so the gradient needs nothing more from vision than the flags. Not derived here: Li2's function.

## Test scenes and the checker (second pass)

`python3 tests/oracle/vision/check_vision.py [--model corner_low|java] [--ours DIR] [--show] [--list] [--strict]` prints per scene, on the player's level, the could-see and can-see
counts of the game against the model (or against `<scene>.sight.json` of an implementation: `{"could_see": [[x, y, z]...], "can_see": [...]}`), false positives and negatives, and the agreement.
`--list` gives the 36 scenes (`r_cutout_*` 13 outside a house; `r_cut_a_*`, `r_cut_b*_*` and `r_cut_off_*` 21 inside seven buildings; `r_light_N`, `_E`, `_W` and `r_house_out` in the open, facing
N, E, W, W). Reference model result (V12): could-see 98.19 percent of 31,478 squares (the table above, 310 ours only, 260 game only), can-see 97.58 percent of 10,103 could-see squares (V15 with the default cone;
exact in the open scenes, off by the indoor cone elsewhere). Targets for the implementation (`--strict`): could-see at least 98.0, can-see at least 97.5, `check_cutaway.py RUN --sight ours` at least
the numbers of V14 (needs the squares file of the implementation). The per-scene expected sets are the listings themselves (flags 2 and 4 of `visibility.squares`).

Scenes still to capture, status after the third pass (2026-11-07): see "Third pass" below. Captured: `r_vis_doors`, `r_vis_fence`, `r_vis_levels`, `r_vis_state` and the traits part of `r_vis_night`, `r_vis_diag`, the server scene (S1 of
`spec/sim/vision.md`). Not captured: `r_vis_vehicle` (the scene machinery has no vehicle placer and no way to seat the player), the darkness term of `r_vis_night` (the climate override does not darken the squares, so the term stays 0), basements.

## Third pass (2026-11-07, harness author and spec writer, Track C; oracle only, no class E read): doors, fences, levels, state and traits, the boundary, the server

Evidence: client runs `vis-g1` (isolated obstacles, 81 phases; its door scenes are superseded), `vis-g4` (doors 22 phases, fences 20, the server scenes, 12 state scenes, 6 night and trait scenes) and `vis-g8` (levels 0 and 2), all valid
(scene files `tools/oracle/screen_scenes/make_vision_scenes.py`, run with `--dwell`; client lock, silent, scratch dirs; no Lua error from our mods, no error box). Objects are drawn on the client only (a client-only object
changes the client's own flags: measured). The checkers are `tests/oracle/vision/` (`check_vision.py` with phases as `scene__phase`, `diag_report.py`, `doors_report.py`, `cone_angle.py`, `levels_report.py`, `check_server_sight.py`).

**Doors, windows and curtains (answers V11, glass and garage doors; scenes `r_vis_doors_near`, `r_vis_doors_far`)**

V23. A closed wooden door and a closed garage door block sight through their opening (0 of 66 squares seen behind the five openings of the kind, at each of the two distances); an open wooden door, an open garage door, a
     glass door (tile property `doorTrans`) in either state and a window (any state) let it through (22 of 66 behind the five openings of a kind at 6 squares from the wall, 14 of 66 at 2); a window or a glass door with a closed curtain blocks (0 of 66), with an open
     curtain it lets through. The state is the one the game holds for the object (`IsOpen`, listed per object as `op=` in the new listings), which equals the state shown by the sprite for doors and windows. The reference model reads all
     of this correctly: in the 22 phases (18,502 squares) 97.89 percent agree (198 ours only, 193 game only), every difference is a boundary square of an opening that lets sight through (6 ours only and 8 game only behind the five openings of a kind at 6 squares, 5 and 4 at 2);
     the kinds that let sight through disagree alike, the kinds that block not at all. So V11 holds for the glass door (`doorTrans`: closed glass door lets sight through, a closed curtain over it blocks) and the garage door (closed blocks, open lets through).
V24. Low fences and low obstacles do not block sight, tall ones do (scene `r_vis_fence`, 20 phases, rows of 13 pieces at 2 and 4 squares, north row and east column): a low chain fence (`fencing_01_24`, `_27`), a low wooden fence (`_32`, `_34`), a metal gate fence (`_1`)
     (all with the tile flag `WallNTrans` / `WallWTrans`, transparent), a row of hedge bushes (`f_bushes_1_8`, no collision flags) and a row of counters (`fixtures_counters_01_0`, flag `solidtrans`) leave the could-see set of an empty field unchanged (828 squares, the same
     as with nothing there); a tall wooden fence (`fencing_01_8`, `_10`, flags `WallN`, `WallW`, not transparent) cuts it to 494 and 568 (north row at 2 and 4) and 469 and 541 (east column), and a row of trees to 460 and 537. `solidtrans` therefore means a solid thing that is
     see-through (the model needs nothing for it: it only reads `solid` and `blocksight`). The model agrees on 99.26 percent of 16,820 squares (53 ours only, 72 game only), per phase 98.7 to 99.4.

**Levels (scene `r_vis_levels_0`, `_1`, `_2`: the stair tower of the map at 12115, 1445, levels 0 to 3, the player on level 0, 1 and 2; there is no house with an upper floor near the other scenes)**

V25. Run `vis-g8` (levels 0 and 2; the level 1 scene failed the validity check each time, see below). Own level: the reference model (V12 on the player's level) agrees on 99.2 percent of 841 squares for the player on level 0 and 98.6 for the player on level 2 (could-see
     727 and 313 squares; can-see 287 and 85, the model 284 and 83), so V12 to V15 hold on an upper level of a structure. Other levels: the listing carries the flags of levels 0 to 3 (841, 414, 399, 176 squares exist for the player on level 0; 841, 447, 440, 255 for the player on level 2). A square on another level is could-see
     in nearly every case when the square of the same column on the player's level is could-see and mostly not when it is not: player on level 0, level 1: 283 of 300 (94 percent) against 6 of 114 (5 percent); level 2: 251 of 285 (88) against 26 of 114 (23); level 3: 55 of 83 (66) against 36 of 93 (39); player on level 2: level 0: 311 of 313 (99.4) against 21 of 127 (17);
     level 1: 311 of 312 against 3 of 119 (3); level 3: 128 of 128 against 21 of 127 (17). The tower has stairs and railings and no floor tiles on its levels, so this is sight across open air between levels; floors (`solidfloor`), transparent floors and roofs of a house with an upper floor are NOT measured, the level rules of V1
     (a level step blocked by a solid floor or by `noStart`) are still source only. Not captured: the player on level 1 (`r_vis_levels_1`, tried in four runs: the game's camera does not come to rest on level 1 of the tower, offset drifting 0.25 pixels a
     frame after a jump of 186 at the start of the hold, at two different squares, so the run fails the `camera_still` check each time; levels 0 and 2 are still), basements (the coordinates of a basement were not tried), a player inside a house on an upper floor (no house near the scene places has rooms upstairs).

**The cone value and its half angle (scenes `r_vis_state_*`, `r_vis_night_*`; corrects V15 and V16)**

V26. The terms of the cone value of V16 are confirmed, with the hidden scene player and the scene's stat set every frame: tiredness 0.25, 0.5, 0.75, 1.0 give 126, 108, 90 and 36 (144 minus 72 times the stat, and a further 36 at 1.0); intoxication 40, 80, 100 give
     129.6, 115.2 and 108 (144 minus 0.36 times the stat); panic 100 gives 108 and panic 50 leaves 144 (the term applies at the highest panic level only); Eagle Eyed adds 36 times the daylight strength (consistent with 174.6 at 0.851, 162 at 0.5, 180 at 1.0, nothing at night strength 1) and Night Vision 36 times the night
     strength (162 at 0.5, 180 at 1.0; not measured by day). Three independent routes to 108 (tiredness 0.5, intoxication 100, panic 100) give the same boundary bracket (61.70 to 63.43 degrees). The terms come from the source (V16, class E read in the second pass); here they are checked jointly with V27: the law of V27, fitted with two parameters, reproduces all 18 measured brackets from those values, and three independent routes to 108 land on one bracket.
V27. **The boundary is a dot-product threshold, not an angle that is linear in the cone value.** A square is inside the cone when the cosine of the angle between the facing and the direction to the square's centre is at least `1.0688 - value / 180` (value in degrees; 1.0683 to 1.0693 at the slope 1/180; the
     whole fit of A in 1.0685 to 1.075 and the slope in 0.00555 to 0.00562 per degree holds all 10 distinct values measured from 36 to 180). Half angle in degrees by value (measured bracket midpoint, law): 29.4 and 29.5 at 36, 55.8 and 55.2 at 90, 62.6 and 61.9 at 108, 64.3 and 64.5 at 115.2, 68.6 and 68.3 at 126, 69.7 and 69.5 at 129.6, 74.4 and 74.3 at 144, 80.1 and 80.2 at 162, 84.6 and 84.2 at 174.6, 88.0 (bracket 85.9 to 90) and 86.0 at 180. This replaces
     "half = value / 2 + 2.7" of V15 and V16, which fits only 133 to 144 (it is 6 degrees off at 108 and 9 at 36). The circle of V18 is unchanged (not remeasured). Counts: 343 seen and 440 unseen could-see squares beyond 3.7 tiles in the base scene, 111 and 672 at the narrowest.
V28. The darkness term of V16 is not reached by the oracle's night: in `r_vis_night_full` (night strength 1, daylight 0) and `_half` the cone stays at 144 with no trait, because the climate override changes the strengths but not the brightness of the squares (every square reads 1, 1, 1), so the term (one minus the brightness, held to the night
     share) is 0. The game clock hour alone (0, 5, 22) does not move the climate strengths either (daylight 0.851 and night 0 at every hour tried). Measuring the term needs a real night (the server advancing the climate) or an unlit room; open (R-vision-cone).
     Update 2026-11-06 (lighting third pass): the term is measured with the ambient value and colour overridden (lighting.md Li22): in steady light `L = min(1 - b, 0.9 - D)`, b the brightness of the player's square, D the daylight strength (0.398 at D 0.5, the old plateau; D = 1 widens the cone to about 156); after a jump from bright light the reading is latched lower (history, mechanism open). The V16 sentence 'outside it is the smaller of that number and the share of the night' therefore reads: the share of the night is 0.9 minus the daylight strength. **Superseded the same day by V16b to V16g below (class E read): the cap is one minus the daylight strength, the 'latch' is a dead band, and the 0.9 and the 0.0688 of V27 are the rest value of the smoothed darkness.**

**The darkness term: what is sampled, how it is smoothed, what it reads (spec writer, class E read 2026-11-05; V16b to V16g; confirmed by the oracle runs listed in V16g; replaces the latch and the 0.9 of the update above and explains the offset of V27)**

V16b. **What is sampled.** The brightness of a square is 0.299 times its red light plus 0.587 times its green plus 0.114 times its blue, each light as a fraction (the byte over 255) of the light the lighting engine holds for that square and that player. The player looks at two squares: the one he stands on and the one next to
     him in the direction he faces (one of the eight directions); the larger of the two brightnesses counts, and a square for which no light has been stored yet counts as black (0). The **target** of the darkness term is one minus that brightness: 0 in full white, 1 in black. Nothing else is read: not the climate numbers, not the clock, not the worn items
     (a torch or a lamp counts only through the light it puts into the squares). Worked numbers: white ground of byte 163 gives brightness 0.639 and target 0.361; the pure green byte 249 gives 0.573 and target 0.427; red and green 249 together give 0.865 and target 0.135 (the weights are the usual ones for a grey picture; they explain why a lone blue-listed or
     red-listed light is a plateau and a green one is not, V16g). Source: class E read; oracle for white light (206 of 210 phases, V16g), partly for coloured light.
V16c. **What is kept, and the dead band (the latch).** The game keeps one number S, the smoothed darkness: one number for the whole session (not one per player; a split screen shares it), not saved, and it starts at 0. At every update it compares S with the target: **if they differ by less than 0.1, S does not move at all; otherwise S moves
     one tenth of the way to the target.** The update runs several times per frame (once per lighting update of the player and again whenever the cone is drawn or the visibility outline is checked), so within a second S has finished moving and sits where the dead band stops it: **0.09 to 0.1 short of the target on the side it came from** after a move of more than 0.1,
     anywhere within 0.1 of the target after a smaller one. There is no event that makes the game read the brightness again; S simply does not move until the target is 0.1 or more away from it. That is the latch: identical phases, ambient changes of a tenth or less, the clock, the player's moves, the colour's alpha and the night strength change the target by
     less than 0.1 or not at all (a step of the ambient value from 0.2 to 0.19 moves the target by 0.02), so S stays. The number of updates per second does not matter for the rest value, only for how long the move takes (about ten to twenty updates for a jump).
     Rest in full white: S falls from a high value and stops at the first value below 0.1, so after a game that started in the dark (S rises to nearly 1 while no light is stored yet, then falls with every update by a tenth of itself) it rests at 0.9 to the power 22 = **0.0985** (V27's fit gives 0.0976 to 0.0990 independently); any other history rests between 0.09 and 0.1.
     Worked example, a jump from bright light: ambient 0.5 (white, rest 0.0985) to ambient 0.2 (ground 163, target 0.361): S rises by a tenth of the gap at each update: 0.0985, 0.1247, 0.1483, 0.1696, 0.1887, 0.2059, 0.2214, 0.2353, 0.2479, 0.2592, 0.2693; after those ten updates the gap is 0.0915, below 0.1, so S stops at 0.2693. The oracle prints 0.172 for this state (run lt-r14,
     five times in one run) where the steady target 0.361 would suggest 0.358; the printed number is S minus the rest value, 0.2693 - 0.0985 = 0.171. A later step to ambient 0.19 (ground 158, target 0.380) is 0.111 from S, so S moves one update to 0.2804 and stops (printed 0.182, measured 0.187, inside the bracket); a return to ambient 0.2 (target 0.361) or a step to 0.3 (ground 206, target 0.192) is
     less than 0.1 from S and changes nothing, as measured.
     Slow change (natural dusk and dawn): S trails the target by 0.09 to 0.1, above it when the light brightens and below it when it darkens; the steady law of Li22 ('1 minus the brightness') is the brightening trail seen through the offset of V16e.
V16d. **How S enters the cone value.** Indoors (the player is in a room) the darkness term of V16 is S. Outdoors it is the smaller of S and one minus the climate's daylight strength D (0 to 1; the strength itself, not the night share and not 0.9 minus it). The cone value is 144 minus 126 times the term minus the other terms of V16 (tiredness, drink, panic), held between 18 and
     180, then plus 36 times D for the Eagle Eyed trait and plus 36 times one minus D for the Night Vision trait (the source reads one minus the daylight strength for Night Vision; V16 and V26 wrote the night strength, and the oracle's trait scenes keep D at 0.5 while the night strength varies, so which of the two is right is open, V16g), times the worn items' factor. In a vehicle S is neither updated nor
     used (V16's vehicle rule). A player who has just started and stands in bright daylight therefore has the value 144 - 126 x min(S, 1 - D): 131.6 for D up to 0.90 (S = 0.0985 is the smaller), 140.2 at D = 0.97 and 144 at D = 1; **the 144 of V15 and V16 is the value at S = 0**, which no measured scene had.
V16e. **The printed values of V15 to V28 and Li22 carry a fixed 12.4 degrees.** The oracle's tools turn the can-see boundary into a value with the cosine law of V27, whose offset 1.0688 was fitted in scenes whose S was at rest in white light (0.0985, V16c). The source's own relation is that a square is inside the cone when the cosine of its angle from the facing is at least 1 minus value/180
     for the game's real value, and an offset of 126 x 0.0985 / 180 = 0.0689 is exactly what the rest value produces (1.0689 against the fitted 1.0683 to 1.0693). So every printed cone value (the 144 of the stat scenes, 93.8 for the cap of V28, 155.9 at D = 1) is the real value plus 12.4, every printed darkness term (the tools' `L = (144 - value) / 126`) is the real term
     minus 0.0985, and the cap 0.9 - D of Li22 is the real cap 1 - D less that same 0.0985. Check at D = 1: the real value is 144 (term 0), printed 156.4, measured bracket centre 155.9 (half angle 78.30 inside the bracket). The terms of V26 (tiredness, drink, panic, traits) are unchanged because they add to the real value.
     The boundary law of V27 stays the right one for turning printed numbers into can-see squares as long as S rests at 0.0985; a Rust cone should use the real value and the cosine 1 - value/180 (the closed native part of the game was not read: that it is exactly this is inferred from the agreement above, not seen).
V16f. **The three plateaus at daylight 0 (Li22) are three runs of the dead band, not three laws.** Each scene starts in bright light (S = 0.0985); its first phase moves S to 0.09 to 0.1 short of the first target; the following phases keep S while their targets stay within 0.1 of it. Printed reading = S - 0.0985.
     | scene (first phase) | first target | printed after the first phase (model) | held while the target is within 0.1 of S | measured |
     | grounds 11 to 58 (`r_lt_ce_g`, first ground 11) | 0.957 | 0.765 | grounds 11 to 58 (targets 0.957 to 0.773; the last is 0.09 from S, just inside) | 0.765 in every daylight-0 phase of the series |
     | ground 76 (`r_lt_ce_d`) | 0.702 | 0.513 | ground 76 | 0.515 |
     | grounds 119 to 163 (`r_lt_ce_a`, first ground 119) | 0.533 | 0.345 | grounds 119, 141, 163 (targets 0.533, 0.447, 0.361); at 184 (target 0.278) S moves down and the printed value is 0.277 | 0.343 for the three, 0.274 at 184 |
     S after the first phase is the rest value plus a rise that stops 0.09 to 0.1 short of the target (about 0.86, 0.61 and 0.44); the model starts each scene from where S rested before it, which is why its printed numbers differ in the third decimal from a simple rise from 0.0985 (0.765, 0.513 and 0.336).
     The same rule gives the other history values of Li22: bright to ambient 0.15 (ground 141, target 0.447): S 0.349, printed 0.250 (printed 0.274 in run lt-r8 phase s30, whose bracket is wide, 61.70 to 63.43 degrees, and holds the model's 63.28); bright to 0.1 (ground 119): S 0.434, printed 0.336 (0.330 to 0.343 measured); bright to 0 (ground 76): S 0.611, outdoors held to the cap 0.5 at D = 0.5, printed 0.402 (0.398 measured).
V16g. **Check against the oracle (model `tests/oracle/render/cone_darkness_model.py`; the constants of V16b to V16d only, nothing fitted; the check is whether the half angle the model gives lies inside the bracket the can-see flags allow).** All runs on disk: 237 of 280 informative phases agree (242 with one degree of slack; 6 phases with a bracket wider than 5 degrees are left out). By kind: white light without a trait 206 of 210 (every steady and every
     history phase of the runs lt-r5 (99 of 99), lt-r14 (25 of 25), lt-r17 (24 of 24, two game hours of free clock), lt-e16 (15 of 15), lt-r8 (31 of 31), and the ambient and night grids of lt-e11; the misses are three phases listed below and the dawn phase of lt-e9, 0.03 degrees outside); coloured light 21 of 28; Eagle Eyed scenes 9 of 13 and Night Vision scenes 1 of 14; scenes with placed objects, a room or the natural clock 0 of 15. **Not explained:**
     - Three phases of the grid in `r_lt_vc_plain` (ambient 0 with night strength 0.25, 0.5 and 1) and the same three of the Eagle Eyed grid (six in all) print the previous phase's value although their own target is far outside the dead band (the Eagle Eyed grid has one more miss, 0.08 degrees outside its bracket). Candidate: the larger of the two sampled squares; the square in front is brighter or still holds the light of the earlier phase while the player's own square already shows the new one. Not tested; the test is to read the light of the
       square in front in the same phase.
     - Coloured light: seven phases (`c100_m2`, `c100_m6`, `c080_m7` and `perm0` to `perm3` of run lt-r6) differ from the model by 0.02 to 0.12 in the term; in `c100_m2` and `c100_m6` S ends 0.1 closer to the target than the dead band allows. A search over the three weights in steps of 0.05 on this run found none that agrees on more than the 21 phases the stated weights give, so the weights are not the cause (candidate: as above).
     - Night Vision: the squares are lifted by the trait (Li23) and the cone reads differently from the model in 13 of 14 phases; the trait's amount (36 x D versus 36 x night strength) and which light the sample sees are open.
     - Scenes with a fire, a generator, a vehicle or the natural clock (`r_lt_fp`, `r_lt_gen`, `r_lt_machine`, `r_lt_nw`): the player may stand in a room, where there is no cap and the square in front may be lit differently; not modelled. In the generator and natural-clock scenes the bracket is too wide to tell.
     Evidence lines added by the lighting oracle (2026-11-06, run lt-r22 and tool `tests/oracle/render/cone_cadence.py`; the spec writer's rules above are not changed):
     - **Update cadence (V16c 'several times per frame' is too fast).** With the listing of the 25 by 25 squares written every 3 frames (scene `r_lt_cad`, 60 frames a second, white light to black light and back, four swings) the cone boundary gives the smoothed darkness frame by frame. It
       starts to move on the very frame the stored light of the player's square changes (no delay), the first updates come about every 4 frames (ten of them in the first 40 frames), and then they slow to one in 6 to 8 frames; the full swing of 21 updates (0.0985 to 0.903 with black light, 0.8735
       to 0.1155 back to white light) takes 120 to 190 frames, 2 to 3 seconds. That is about 0.14 updates per frame on average (one tenth of the way each: the positions between the time samples agree with S_k = target - gap x 0.9^k, k counted from 0), not several per frame. A Rust cone moving S once per 7 frames
       (about 8.5 a second at 60 frames a second) reproduces the oracle's rise and fall; the oracle's phases are all longer than 190 frames, so the rest values of the table above do not depend on the cadence.
     - **Stale reads (the six phases of `r_lt_vc_plain` and the Eagle Eyed grid): not the square in front, a read taken before the swing was over.** In every one of those phases the listing shows the square in front with the same light as the player's square (own and front 0.4118, 0.3529 and 0.3255 in the three plain phases), so the larger-of-two rule
       does not separate them. The same transitions repeated (run lt-r20, scenes `r_lt_st` and `r_lt_stlong`: ambient 0.4 to 0 with night strength 1, 0.5 and 0.25, each with identical phases after it, and with a phase of 900 frames) read the model's value every time (all 28 phases of the two scenes are inside the model's brackets; the three that were stale now read 0.398). The stale readings are
       phases whose read came before the move had run: the stored light of the square changes up to about 100 frames after the climate value (lighting.md Li10) and the swing of S then takes up to 190 frames (the cadence line above), more than the 240 frames of those phases when the machine was loaded. A phase is trustworthy only when it is at least 400 frames long or its reading is repeated.
       Run lt-r20 (168 phases) also shows the one remaining kind of miss of 0.01 in the reading (0.5 degrees) in about ten phases that were read a few frames short of the last update.
     - **Brightness weights, measured directly (run lt-r20, scene `r_lt_cw`: daylight strength 0 so there is no cap, 20 test lights each after a bright reset and after a dark reset, so the dead band leaves S 0.09 to 0.1 under or over the target).** Single channels of the listing at the byte 249 give the brightness 0.571 to 0.58
       for green (weight 0.585 to 0.595; 0.587 expected), 0.29 for red (0.298; 0.299), about 0.11 for blue from the rise (0.117; 0.114; the fall cannot show it because the target is within the band of S there), red and green together 0.853 to 0.863 (0.865), green and blue 0.678 to 0.684 (0.684), red and blue 0.403 to 0.413 (0.403),
       greys 99, 149, 199 and 249 give 0.383 to 0.394, 0.567 to 0.603, 0.78 to 0.79 and 0.975 to 0.985 (0.388, 0.583, 0.780, 0.976). The weights 0.299, 0.587 and 0.114 hold to about a hundredth in the up and the down pass wherever the pass can show the target (differences of 0.01 to 0.02 in a few); a search over the weights on run lt-r6 (28 phases) finds nothing better, so the seven misses of lt-r6
       are not weights (their S ends 0.01 to 0.1 off the band: reads cut short or the history before the first phase).
     - **Night Vision adds 36 x (1 - D), not 36 x the night strength (run lt-r21, scene `r_lt_tn_nv`: daylight strength 0, 0.25, 0.5, 0.75, 1 against night strength 0, 0.5, 1 at ambient 0, each after a bright reset).** The model with 36 x (1 - D) puts 27 of 30 half angles inside the bracket (30 of 30 within one degree); with 36 x the night strength 5 of 30. The value does not change
       with the night strength at a fixed D except through the squares' own light, which the trait lifts (Li23). Eagle Eyed (run lt-r20, scene `r_lt_tn_ee`, 30 phases): 36 x D confirmed (bright rest phases read -0.071, -0.139, -0.217 at D 0.25, 0.5, 0.75 against -0.071, -0.143, -0.214 expected; one phase read before its swing was over). The old grid `r_lt_vc_nv` of run lt-e12 (1 of 13) differs because its smoothed darkness before the first phase is not known
       (the history of the run, not the trait).
     - **Scenes with placed objects (`r_lt_fp`, `r_lt_machine`): the dead band explains them without a history.** The door square of `r_lt_fp` (own 212/166/133, in front 169/133/106, outdoors) has the target 0.31 and the oracle reads S 0.2615; the vehicle scene at night (ground 32, target 0.875) reads S 0.9095: both are within 0.1 of their targets, so S need not have moved
       whatever it was before. The listing level fix: the oracle's tool took the square of level 1 for the player's square in listings of two levels (the repeated x, y); the model now reads the player's level.
     Implementer's input (this text, not the source): keep S as one number per session, update it once per tick with the dead band of V16c, sample the larger brightness of the player's square and the square in front, cap outdoors with 1 - D, and use the real value with the cosine 1 - value/180; a Rust cone that does this reproduces 206 of 210 white-light phases of the oracle.

**The boundary rule at shadow edges (answers R-los-native in part; scenes `r_vis_diag_s`, `_n`, `_w`, `_c`, 81 phases, 68,121 squares)**

V29. Setup: a solid one-square object (`industry_02_129`), a north wall piece, a west wall piece or a north-west corner piece stands at the offset (a, b), a from 1 (2 for pieces) to 6 (5), b from 0 to a, and at its three quarter turns about the player (four obstacles per phase), the player at the centre of a
     square of an empty field. Result of the reference model (V12, `corner_low`) against the game's could-see: solid 405 ours only and 397 game only of 22,707 squares (3.5 percent), north walls 325 and 208, west walls 300 and 254, corner pieces 298 and 232 (15,138 squares each); together 96.45 percent of 68,121 squares agree (1,328 ours only, 1,091 game only), can-see 98.41 percent.
     The variants tried do worse or trade one kind of error for the other: corner on the higher square (523+516 solid, 418+295 north walls, 363+353 west walls, 385+328 corner pieces), the game's own float stepping (493+501 solid), both lines required (342+566 solid), either line allowed (586+347 solid). The diagonal rule matters: without it 5,063 differences on the solid scene (4,978 ours only);
     with solid neighbours ignored in the diagonal test 3,425; testing the diagonal from one side only changes nothing there. Geometric ray tests against the obstacle squares (rays from the player's centre to the target's centre, corners, inner points, or a share of nine to 36 points) are all worse (1,130 at best for the solid scene against 802).
V30. What the data shows about the game's rule (not yet a rule): (a) the game is not invariant under a turn of 90 degrees about the player: comparing every square with the square turned by a quarter, 1,278 of 22,707 differ in the game against 706 in the model (which has its own asymmetry from the lower corner), so the rule has an orientation bias; for example an obstacle at (5, 0) leaves (11, 1) seen and hides the mirror square (11, -1) in the same frame
     (both at the same depth into the obstacle's shadow). (b) The share of squares the game sees rises smoothly, not in a step, with the clearance of the centre line from the obstacle's nearest corner: 0 below minus 0.15, 5 percent at 0, 25 percent at 0.15, 60 percent at 0.25, 77 percent at 0.45 and 95 percent from 0.5 (clearance in squares, the 27 solid phases; the obstacle on the other side of the line gives 16, 22, 40, 74 and 96 percent at 0, 0.15, 0.25, 0.45 and 0.55, within 20 points), so the decision depends on more than the centre line (the target's own extent, the player's exact place or the line geometry).
     (c) A line drawn from the player's centre to a point of the target 0.2 in from its west edge and 0.4 down from its north edge lowers the mismatches of four solid phases (3_1, 5_0, 5_2, 6_1) from 116 to 76, not to 0. An implementer uses V12; its gate is the checker and the numbers of V29. Remaining to try: the same obstacles with the player off the square centre (`ox`, `oy` are scene keys) to test whether the line starts at the exact position, and obstacles two apart.


## Fourth pass (2026-11-05, spec writer): how the tile flags of one square are combined (answers `render.vision.los.walls.001`)

Evidence: oracle run `walls-g3` (client lock, silent, scratch dirs, port 18793; all checks valid): scenes `r_vis_walls_n` (37 phases), `r_vis_walls_w` (24) and `r_vis_walls_cut` (15) of
`tools/oracle/screen_scenes/make_vision_scenes.py`. Every phase puts the tile objects of one combination on each of 17 squares of a straight row 3 squares north of the player (north edge) or
column 3 squares east (west edge), in an empty field, and reads the game's could-see flags of the 49 squares 4 to 10 squares behind the row (within 3 squares of the player's line). In all 58
single-edge phases the share is 0 of 49 (the row blocks) or 49 of 49 (it passes), never in between. The checker is `tests/oracle/vision/walls_report.py RUN`; the measured rows as
flag-level cases are `tests/oracle/vision/walls_cases.tsv`. (An earlier run `walls-g1`, discarded for a camera check at its last phase, gave the same 42 of 42 on the phases it had; not cited.)

V31. **A square's edge is decided from the combined flags of all its objects, not object by object, with one exception for the transparent flag.** For the north edge (the west edge the same
     with W for N): take the union of the tile flags of every object on the square (floor tiles, walls, doors, windows, curtains, furniture, anything with a tile). The square's
     transparent-north flag is then removed when at least one of its objects has the cut-north flag (`cutN`, a wall piece) and does not itself have the transparent-north flag and does not
     have the corner-post flag (`WallSE`). The edge blocks sight when the resulting flags hold the collide flag of the edge and neither the transparent flag of the edge nor the door flag of
     the edge (V1 as before). Other edges are not touched (a west cut piece does not remove the north transparent flag; a north cut piece does not remove the west one).
     Measured (58 of 58 phases right; the other readings: per object with any blocking object blocking 35, the plain union without the exception 38, first object only 34, last only 41; order of
     the objects never mattered: B+T and T+B, B+X and X+B, B+C and C+B, B+D and D+B give the same result):
     - one object alone: a collide-only tile (no cut flag) blocks, a wall piece with collide (`WallN`) blocks, a transparent piece, a bare window tile, a collide-and-transparent tile, a door-flag tile and a
       collide-plus-door tile (garage piece) all pass;
     - a `WallN` wall plus any transparent tile (a transparent wall piece `T`, a window tile `X`, a collide-and-transparent tile `C`) blocks (the wall removes the transparency); the same wall plus a door tile passes
       (the door flag is not removed); the wall plus a collide-only tile blocks;
     - a collide-only tile (no cut flag, e.g. a railing or a counter edge) plus `T`, `X`, `C` or a door tile passes (nothing removes the transparency; two collide-only railing tiles of the stair tower, one of them
       also transparent, pass: this is the square of `r_vis_levels_2` that the engine blocked);
     - a collide-only tile plus a transparent tile plus a bare cut piece (a wall piece with only the cut flag, no collide, no transparent, no door) blocks; plus a bare cut piece of the other edge passes (north row with a
       west cut piece: passes); plus the corner post (cut-west and `WallSE`) passes on a west column; plus the corner post and the bare west cut piece blocks; plus the bare cut piece and a door tile passes;
     - a collide-and-transparent tile plus a bare cut piece blocks, a transparent piece plus a bare cut piece passes (no collide);
     - a north wall plus a transparent west piece on the same square still blocks the north edge (3 phases, `cross_*`).
     So a window or a low transparent wall that shares a square with a full wall piece does not let sight through its edge. Source: oracle (`walls-g3`), class E read afterwards for the form of the rule
     (see `spec/PROVENANCE.md`); the rule of this item equals the reading above in all 58 phases.
V32. The rest of V1 uses the same combined flags of the square: the solid, blocksight and trans flags, the solid floor and transparent floor flags, `noStart` are unions over the objects too (the
     transparent-floor flag is removed when another object is a solid floor that is not transparent; this is the same kind of exception, not measured). An object that carries the `blueprint` flag adds nothing
     to the square (source only; no tile in the install's tile dump has it). The squares are recalculated when an object is added or removed. This changes only squares that hold several wall-like tiles on one
     edge; in the 36 old scenes it changes 2 squares of 31,478, both in the game's favour (squares the model saw and the game did not: 310 to 308; could-see 98.19 to 98.20 percent, can-see 97.58 to 97.60 for the reference model) and in `r_vis_levels_2` none, so the stated rule for the tower's railings was already the union.
V33. **The cut-away: the wall-like test is per square, from the combined objects, as the world already does it.** `r_vis_walls_cut`: two rows of seven squares, 3 south and 3 north of the player, the same tile
     objects on every square of a row; the game's cut flag of the squares (`cutflag`, bit 1) and the sprite cut flag over the objects (`cutprops`) were read. A square is part of a cut wall run when it holds an object with
     the cut-north flag (not the corner post) and its combined properties hold one of `WallN`, `WallNW`, `DoorWallN` or `WindowN`; the two conditions may come from different objects. Measured on the south row
     (the side where a wall is cut by the player's square, C5): `WallN` wall (cut flag and property in one tile): flagged; `WallNTrans` tile `C` alone, `DoorWallNTrans` tile `T` alone: not flagged (cut flag, no wall-like
     property); window tile `X` alone (property, no cut flag): not flagged; `C` + `X`, `X` + `C`, `T` + `X`, `X` + `T` (cut flag from one object, property from the other): flagged (4 of 4, all 7 squares each, on both
     rows); a collide-only tile `K` with or without `X`: not flagged (no cut flag). Per object the four combined squares would not be wall-like; per square they are. So a bare window property does not make a
     free-standing square wall-like: it needs a tile with the cut flag on the square. (Correction of the Terms line of `cutaway.md`, "or a window piece WindowN": a window tile alone does not count in these runs;
     7 squares in each of three phases, 0 flagged.)
     Not explained (observation only, `spec/QUESTIONS.md` `render.cutaway.sides.001`): squares whose pieces are all see-through or door frames (`C`+`X`, `T`+`X`, a bare `DoorWallN` piece `U`, `U`+`X`) got the flag on the north
     row (the player is south of it) as well as on the south row; squares with a collide wall (`B`, `B`+`X`, `B`+`C`, `C`+`U`) only on the south row, as C5 says.

V34. **What the native part sees.** The could-see flags are produced by the game's native lighting routine from, per square, the eight "vision is not blocked towards this neighbour" bits that V1, V2 and V31
     define (and the up and down bits), not from the objects. So the shadow-edge rule of V13, V29, V30 cannot depend on object types, only on those bits and the player's position, and a boundary
     rule must be fitted by oracle (the routine is not in the game's Java). Not derived in this pass: `render.vision.boundary.002` stays open (the walls scenes add no shadow-edge data: a straight row has
     no free end inside the box, and the row's ends at x = -8 and +8 were not analysed).


## Note of 2026-11-08 (spec writer)

V21 (b): the vision polygon is drawn in a normal client; the equal frames of the hidden-player indoor scene hid a darkening of black floor. With a visible player the polygon darkens its shadow (behind sight-blocking walls and solids, outside the cone) to 0.922 of the picture: `vision-darkening.md` VD7. V21: the black of squares never seen, the memory without fade, the edge fractions and the black-out of far collapsed buildings are in `vision-darkening.md` VD2 to VD9. V8's "seen squares fully lit by day" holds at night too (VD3).

## Fourth pass (2026-11-11): sight across levels, the look angle (audit of the window, roof and level cases; class E read for V37 and V38, oracle runs `ca-g1`, `ca-g3`, `ca-g4`)

V35. **Could-see and can-see on other levels are not zero (measured).** The listing of the stock lists the flags of every square of levels -1 to 3 within 14 squares of the player. Counts of squares that could be seen (can-see in brackets), over all
     squares of the level that hold an object, player's level first (`ca-g1`, `ca-g3`, `ca-g4`; lighting off, scene facing as named in the scene; the could-see flags do not depend on the facing, V19):
     - **Standing on a roof**, level 1 over house_a, three places: the player's own level 67 to 108 could-see squares (the roof's); the ground (level 0, 841 squares in the listing): 542 (152), 623 (332) and 532 (287). Every ground square north, north-west,
       north-east and east of the house inside the listing could be seen; the ground under the roof (1 or 2 of the 67 to 108 squares of the footprint) and a band south of the house (every square from the house's west edge eastwards, from the row of its south wall on) could not. Our renderer
       lights nothing of the ground there (it works out sight on the player's level only): the whole yard is black in a lit picture where the stock's is lit (`ca_L_up1_S`: mean luma 56 in the stock, 16 in ours).
     - **On the ground floor inside a building** (`ca_m1_z0`, `ca_m2_z0`, `ca_b1_z0`, `ca_m5_z0`): the squares of the levels above: 0 of 146 and 322 (3-storey building), 0 of 171 and 176, 0 of 111, 7 of 152 and 0 of 42 (the 2-storey house at (10739, 9449): a stair flight in view); the basement level below: 0.
     - **On a stair square** whose flight climbs (`ca_m2_stairs_z0`, a stair square of level 0): level 0 32 (32), level 1 above 23 (23), level 2 0.
     - **Upstairs inside a warehouse with open catwalks** (`ca_m1_z1`, level 1 of the 3-storey building at (10609, 9305)): level 1 itself 65 (56); the ground floor below 249 (118); level 2 above 59 (59); level 3 0. Upstairs in a two-storey building with solid floor
       (`ca_m2_z1`): own level 94 (83), ground floor 83 (38), level 2 above 0. At level 2 of the warehouse (`ca_m1_z2`): own level 11 (11), level 1 below 2 (2), level 3 above 12 (12) (the roof structure). On the roof level above the warehouse (`ca_m1_z3`): level 3 12 (12), level 2 below
       142 (84).
     - **In a basement** (`ca_b1_zm1`, `ca_m5_zm1`): own level 42 (28) and 64 (30); every square above: 0.
     So sight passes down through open air and through floors that are open (grating, the edge of a roof) and up through stairwells and open atriums; a closed floor blocks (V1: a level step is blocked by a solid floor of the square entered, or by the property `noStart`). The geometry of the native
     routine across levels is not derived: take the counts and the rule "ground in view from a roof except under and behind the roof's footprint" as the test (`.local/audit/cut-2026-11-11/` has the listings; the reference listing is the sidecar `visibility.squares`).
     Consequence for our renderer: `world/player_sight.rs` answers could-see and can-see for the player's level only (`z == level`), so on a roof nothing below is lit, on a mezzanine nothing of the floor below, on a stair nothing above.
V36. The seen flag, the memory and the light of the other levels follow the same flags (the light of a square is the ground light only when it was seen, `vision-darkening.md` VD2, VD3): a roof player sees the yard, a basement player sees only the basement.
V37. **The cone's axis is the character's look angle: the animation's body angle plus its twist angle, seen about 6.4 updates late. It is not the pointer, not the keyed direction and not the head as drawn (measured 2026-11-11 with the bone agent: runs `coneface-20261111T205415Z-144bbf`, `conefaceb-20261111T210340Z-50370b`, `conefacec-20261111T211202Z-9b6ab7` and, for the drawn picture, `coneshots-20261111T210805Z-d46f0f`).**
     Question (owner, 2026-11-11): does the cone follow the face, the head as drawn, instead of the mouse? Probe `tests/oracle/motion/cone_face.lua`, checker `cone_face_report.py`: the stock client unpaused in its own world (open ground by day, no population), a sampler that logs at every update (60 a second) the exact place, the can-see and could-see flags of the 19 by 19 squares round the player, the look vector and the aim vector (Lua calls `getLookVector`, `getAimVector`) and the motion row (`getAnimAngle`, `getDirectionAngle`, the forward direction); and a java agent that only reads (hook table in `docs/parity/oracle.md`, "Bone dumps"; local, not committed) and, every 0.5 ms while the script says so, writes the animation player's angles (body angle, wanted angle, twist, shoulder twist, maximum twist, the step variables) and the rotation of the pelvis, spine, shoulders (`Bip01_Spine1`), neck and head bones; each line carries the number of the update the script had set, and the pose of an update is the one that then stayed for at least 4 ms. The cone's axis of an update is fitted to the flags (the axis with the fewest wrong could-see squares 5.0 to 9.3 squares away at the half angle 74.4 degrees; ties: the middle) and compared, per case and over lags of 0 to 20 updates, with: the look vector; the body angle; the head's world heading (body angle plus the head bone's heading of AC19b, with the constant offset that fits best); the shoulders' world heading likewise; the keyed forward direction; the pointer's direction. Cases (31, about 12,700 updates): key turns of 45, 90 and 180 degrees (and 90 the other way) at a walk, run and sprint, and from standing (14); the aim button held with the pointer stepped through the eight directions about the player (steps of 180, 90 and 45 degrees: east, west, south, north, north-west, south-east, north-east, south-west), standing, strafing with a key held, and with run keys held (3); the pointer moved round the player at 1.5 and 3 degrees an update, both senses, standing and strafing (5); the aim button released after the pointer had settled, standing, walking and with run keys (5), and 14 and 30 updates after a swing of 90 or 180 degrees (4).
     a. **The look vector is the body angle plus the twist angle, exactly.** At every update where the pose was read (9,177 of 9,505 in the first run; for the rest the pose of the update is missing) the Lua look vector equals the animation player's body angle plus its twist angle within 0.02 degrees. The twist angle is the one of AC19, not the shoulder twist (which drives the bones and follows the twist at 0.55 of its speed, AC19). Nothing else enters (the head's look-around, which the source adds when that mode is on, was not probed). So the cone's axis needs one number from the animated pose of the character: the body angle plus the twist angle.
     b. **The axis equals that angle at a lag of 6 to 7 updates, with a root mean square of 1.8 to 5.5 degrees per case (the flags resolve the axis to 1 to 3 degrees while it turns).** Pooled over the cases, the root mean square of the axis against each candidate at its best lag (degrees at lag; the head and the shoulders with their best constant offset):
       | group (cases / updates) | look angle | head as drawn | body angle | shoulders | keyed forward | pointer |
       |---|---|---|---|---|---|---|
       | key turns, walk, run, sprint (11 / 3,196) | 3.3 at 6 | 3.0 at 6 | 4.5 at 4 | 16.1 at 6 | 19.3 | - |
       | key turns from standing (3 / 674) | 3.5 at 6 | 3.1 at 6 | 4.1 at 5 | 4.4 at 6 | 16.6 | - |
       | aim held, standing, eight pointer directions (1 / 952) | 4.1 at 7 | 7.9 at 6 | 17.2 | 6.3 at 5 (offset -21) | 21.2 | 20.2 |
       | aim held, strafing, walk or run keys (2 / 1,198) | 4.0 at 6 | 5.4 at 7 | 5.0 at 2 | 6.7 at 6 (offset -21) | 38.5 | 37.9 |
       | pointer circle, standing (3 / 1,319) | 2.9 at 6 | 7.6 at 9 | 22.6 | 6.5 at 7 (offset -20) | 16.0 | 15.7 |
       | pointer circle, strafing (2 / 885) | 1.8 at 7 | 3.4 at 7 | 2.5 at 7 | 6.1 at 7 (offset -20) | 1.8 at 7 | 1.9 at 7 |
       | aim released after settling (5 / 1,866) | 2.9 at 7 | 4.5 at 7 | 8.0 at 2 | 11.9 at 7 (offset -11) | 21.0 | 27.2 |
       The best lag of the look angle is 6 or 7 in every one of the 31 cases; the fractional lag with the least error is 6.25 to 6.5 (key turns: 3.27 degrees at 6.25, 3.35 at 6, 3.73 at 7; aiming: 3.20 at 6.5, 3.46 at 6, 3.40 at 7), so a lag of 6 updates, or 7, is within 0.4 degrees of the best. A group where the look angle, the body angle and the pointer coincide (strafing round a slow circle: the body keeps up and the twist is near 0) cannot tell them apart; every group where they differ picks the look angle. A second test that does not use the fit: with the lagged candidate as the axis, the flags of an update are consistent with one half angle (the widest seen square is not wider than the narrowest unseen one; the place is the lagged place too) in this share of the updates: look angle 87 percent (key turns), 84 (from standing), 85 (standing aim), 65 (strafing aim), 68 (circle), 88 and 83 (released after settling, and released mid-swing); head 74, 80, 35, 13, 18, 52 and 61; body 71, 75, 22, 44, 31, 72 and 60; shoulders 16, 50, 3, 5, 5, 29 and 49. The half angle bracket they give with the look angle is 72.8 to 74.9 degrees in every group (V27: 74.4 at the value 144).
     c. **The head as drawn is not the axis; it looks like the axis only in plain turns, because there it follows the twist.** In key turns the head's heading is 94 percent of the shoulder twist (AC19b: five steps of a quarter of the weight 0.75 each, from the head's own pose offset of about 0), the shoulder twist follows the twist, and the twist reaches its cap in 3 to 5 updates, so the head is within 0.9 to 2.2 degrees (root mean square; at most 6 to 14 degrees in the first 3 updates of a turn, where the twist has run ahead) of the look angle of the same update and fits the axis as well as it does (3.0 against 3.3 degrees): no test with keys can tell them apart. While aiming they separate: the aim twist is 45 degrees at most (standing), the head is turned by 1.25 times the shoulder twist on top of the aim stance (AC19b, AC19c), so during a 180 degree swing the head's world heading runs 15.5 to 17.6 degrees ahead of the look angle (look 133.7, head 151.1 at the 24th update of a swing; look 171.8, head 188.8 at the 34th), passes the pointer by 16 degrees and settles 1 to 3 degrees behind it when the body has caught up, while the cone's axis reaches the pointer without overshoot, 6 to 7 updates after the look angle does. The head fits the axis at 5.4 to 7.9 degrees (standing aim, circle) against the look angle's 2.9 to 4.1, and its flags are consistent in 13 to 35 percent of the updates against 65 to 85. **So "the cone follows the drawn face" is false as a rule (the aiming cases decide it) and true as an appearance (in plain turns the face and the look angle are the same to 1 or 2 degrees).** The 6 to 7 updates are not the head's own lag: the head's best lag against the axis is the same 6 in key turns (7 in the aiming groups) and the head and the look angle are within an update of each other.
     d. **The twist is the animation's (AC19), not a rule of the cone.** The twist follows the wanted twist (the angle from the body angle to the wanted facing, the keyed direction or the pointer's direction, which the body angle is still turning toward) held to the maximum twist, at **6.19 degrees an update** (0.15 x 0.8 x 0.9 radians at 60 updates a second; 193 ramp steps, 10th to 90th percentile 6.187 to 6.188; 12.4 in the update that follows a pause of the world), and it follows the falling wanted twist at the body's own step (3.44, 2.75 and 2.58 degrees an update walking, running, sprinting: AC19) while the body catches up. **The maximum is the one of AC19: 15 degrees walking, running, sprinting and strafing with the aim held (the largest twist seen strafing with the aim held is 15.0; 39.8 only in the first updates before the key), 45 degrees only in the standing aim stance, and 5 degrees during the turning clips: after a key turn from standing or walking the maximum falls within 5 to 8 updates to 5.0 and the twist with it, stays there 10 to 30 updates while the body turns, and returns to 15 when it stops (walking turn, east to west: twist 14.4, 12.8, 6.6 ... 5.0 from the 5th to the 30th update; standing: 5.0 from the 11th to the 22nd).** When the aim button is released during a swing the maximum falls from 45 (42.8, 25.0 and 5.0 in 6 updates) and the twist is held to it, so the look angle drops from body minus 45 to body minus 5 within 8 updates while the body keeps turning to the last wanted facing (look 241.3, 229.9, 229.2, 230.1, 234.6, 225.5, 213.3 at updates 2 to 14 after the release, standing, swing east to west released 14 updates after it); the axis follows 6 to 7 updates later (3.0 to 4.0 degrees). Running with the aim held is not a run: the stock strafes at the walking pace (the strafe state, the running flag false) and the look angle is that of the strafe.
     e. **The flags are the picture of 6.4 updates ago, position and cone value included** (run `cone-20261111T084300Z-3afa0d`, the first probe of the same flags without the bones: 11 key and pointer scripts). With the position of the same lag the pooled half angle of the cone is 74.3, 74.3 and 74.4 degrees walking, running and sprinting (lag 6) against 73.9 aiming (a standing player) and 74.4 in V27 (value 144); with the current position the same flags give 76.0, 77.6 and 78.7 (the player moved between the two). So the native pass works from the position, the look angle and the cone value of 6 to 7 updates (0.10 to 0.12 s) earlier. At a standing player (the scenes of the oracle) it makes no difference.
     f. **The drawn cone is the look angle of the same frame, not 6 updates old** (`coneshots`: the world paused at 14 moments of three turns, three pictures of each paused frame, with the lighting off and the vision polygon on and off; the polygon's shadow, 7 to 8 percent darker, is outside the cone, `vision-darkening.md` VD7; tool `cone_face_picture.py`, which finds the axis of a 74.4 degree sector that agrees best with the shadowed and lit pixels of the ring 3 to 11 squares round the player): the lit sector's axis equals the Lua look vector of that update within 1 degree at 10 of 10 moments of the aim swing and the 90 degree walking turn (-0.2, -0.9, 0.6, -0.2, -0.3, -0.4 and 0.3, -0.4, -0.1, 0.5 degrees) and within 3 degrees at 3 of 4 moments of the 180 degree run (the fourth, 6 updates in, is 35 degrees off in a picture where a tree's and a house's shadow cover the sector). The could-see flags of the same moments have their axis 13 to 46 degrees (6 updates) behind the picture's while turning (aim swing: flags 6.2, 52.5, 67.2, 104.5, 147.5, 172.0 against the drawn 52.5, 66.5, 94.5, 133.5, 171.5, 171.5). **So the player sees two cones in one frame: the shadow outside the cone (the vision polygon) is the look angle of the frame, the lit and dimmed squares, the fading characters and the seen memory follow the flags, 6 to 7 updates behind it; neither is the pointer or the head.** The head's drawn heading is 15 to 18 degrees past the drawn cone's axis during the aim swing and 1 to 3 degrees behind it at rest.
     g. **The cut-away takes the forward direction, not the look vector** (C1's dot product with a continuous vector, C8's eight sectors): source only (class E read of the cell's peek and the cut-away module), not measured. Ours gives both the keyed direction (eight-way) at once; our body needs 25 updates (0.4 s) to turn 90 degrees, so our cone leads the stock's by up to 25 updates when it follows the keys.
     h. **The can-see and could-see flags are refreshed only every fourth update, from the view of 5 updates earlier; they hold between refreshes (measured 2026-11-11 on the three face runs, reproduced by the spec writer on the sampler's rows and the agent's traces).** The block of flags (could-see and can-see of the 19 by 19 squares) changes at an update only when a refresh lands there. Gaps between two changes of the block, in the 31 cases (about 12,700 updates, 2,074 gaps): **4 updates in 1,286 gaps (62 percent)**, 3 in 255, 1 in 133, 2 in 133, 5 in 119, 8 in 64, 9 in 14, 12 in 12, 6 in 11, 7 in 10 and a few longer (16 and 64: a still player, where a refresh changes nothing); a whole multiple of 4 in 1,385. The gaps of 1 to 3 (521 of 2,074) are not explained by this rule (a change of the player's own square or a pause may change the block between refreshes; not checked). So the flags are a staircase: the pass runs at one update in 4 and the flags of the three updates after it are its answer. The age of the flags (the number of updates between the look, place and cone value they were made from and the update that reads them) then runs 5, 6, 7, 8 and back to 5 (mean 6.5: the fractional best lag of V37 b is this mean). Test of the model on the 35 case records of the three runs (the 31 cases of V37 b and four repeats), the root mean square of the fitted axis against the look angle (body angle plus twist angle, V37 a) of the source update, with a fixed lag of 6 updates at every update **2.77 degrees mean over the cases (median 3.05)**, with a fixed lag of 7 3.02, and with the refresh every 4th update from the look 5 updates before the refresh update (phase per run) **1.60 degrees mean (median 1.44)**; the best lag of the refresh is 5 in 31 of the 35 records (4 in one; 3, 6 and 7 in three where the player stands still and every lag fits within 0.4 degrees); the phase (which update of four refreshes) is the same in a whole run and moves by one or two between two runs and once inside the first run (between the key-turn cases and the aim sequences), so it is the pass's own count of calls or of time, not the update number's remainder modulo 4 (the cases' first update numbers fall on all four remainders and the best phase does not follow them). Fitted, not held out: the lag of 5 and the 4 updates were chosen on these runs; the half angle bracket of V37 b (72.8 to 74.9) is not affected.
     **What a clean implementation must do.** Keep the viewer's look angle, place and cone value of the last 8 updates (not the single lagged value of V37 b/e); every fourth update (a counter of its own that starts at the first update of the viewer, any phase) recompute could-see and can-see from the look angle, place and cone value of 5 updates before that update and keep those flags unchanged for the next 3 updates; the seen memory, the lit and dimmed squares and the fading characters read these flags (V37 f). The cadence was measured at 60 updates a second only: whether it is every fourth update at any frame rate or about every 66 ms is open (QUESTIONS `render.vision.lookangle.003`); until measured, count updates. Source: oracle (reproduced); the mechanism (a native pass that is not run every update) is not read.
     Not probed: sneaking, climbing, vehicles, the look-around (free look) and the head's look-around term, a character whose twist switch is off (attacking, knocked down, a timed action: AC19a; the twist angles are kept then, so the look angle is the body angle plus the held twist; not checked against the flags). A pointer press over the left part of the 1280 wide window did not aim (4 of 4 tries, pointer at 345 pixels: the game's own windows take the click); the probe puts the pointer on the right side before the press. Answers QUESTIONS `render.vision.lookangle.001` and `render.vision.lookangle.002`.
V38. **No cone term for sprinting, walking or aiming; the tiredness terms are exactly V16's and V18's (measured 2026-11-11).** The cone value has the terms of V16 only and no term for a gait or a stance: the pooled half angle is 73.9 (aiming), 74.3 (walking), 74.3 (running) and 74.4 degrees (sprinting) against 74.4 for value 144 (V37 e; sneaking not probed, source only), and with the look angle of V37 as the axis the half angle bracket of the flags is 72.8 to 74.9 degrees in the key turns, the aim swings, the pointer circles and the releases alike (V37 b). Aiming changes where the cone points (V37), not its width.
     Tiredness: with the fatigue held at 11 levels (`cone-...`: 0, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0; 500 updates before each sample) the cone's half angle is 74.4, 62.2, 58.7, 58.7, 56.3, 54.8, 54.8, 52.0, 50.6, 48.9 and 29.3 degrees, and the law of V27 with the value 144 minus 72 times the stat (minus 36 at 1.0) gives
     74.4, 62.0, 59.4, 58.1, 56.7, 55.3, 53.9, 52.5, 51.0, 49.5 and 29.7: within 1 degree everywhere. So the cone does not use the effective fatigue; **the effective fatigue (the stat above 0.6, times 2.5) is a factor of the near circle's radius only** (V18, confirmed: the circle shrinks faster than linearly above a stat of 0.6, at the stat 0.75 to at most 1.72 squares). Source: V16 (class E read), oracle as above.
