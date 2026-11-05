# Line of sight: what blocks vision, could-see and can-see, seen memory

Ledger ids: render.visibility.los.001 (what blocks), render.visibility.cone.001 (see `visibility.md` F1), render.visibility.seen.001
Tier: the blocking rules are exact for walls, solid squares and the special objects as stated and measured as a model fit (93 to 95
percent of squares agree with the game's flags, below); the native part (the exact line geometry and the cone) is only measured
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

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
