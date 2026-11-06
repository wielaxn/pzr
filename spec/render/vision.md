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
V18. The near circle's radius (squares, centre distance): 3.5; minus the tiredness stat (0 to 1); minus 0.01 times the intoxication; with the Keen Hearing trait 3 more, with Hard of Hearing 1 less,
     Deaf 2.0 instead of 3.5 before the other terms; the part above 2 is multiplied by the worn items' hearing factor (earmuffs and similar make it shorter); never below 2 before tiredness. Oracle: 3.5 for the default
     player (3.452 to 3.538 bracket); the rest source only, `unconfirmed`. The player's own square is always can-see. The circle uses the same could-see flags (a square behind a wall inside the circle is not seen).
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
