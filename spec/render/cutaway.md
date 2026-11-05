# Cut-away walls, collapsed buildings, door and window fades

Ledger ids: render.visibility.cutaway.001 (selection), render.visibility.cutaway.002 (drawing), render.visibility.collapse.001 (buildings
in front of the player), render.objects.fade.001 (door, window and object targets)
Tier: exact for the selection of cut squares (a flag per square, compared exactly with the game's own listing), exact for the target
alphas, the drawing of the cut shapes is checked by picture
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

When the player stands in a room, the walls that stand between the camera and the rooms the player can see are not drawn whole: each
square of such a wall is drawn as a low stub (a band along the bottom of the wall, with a short full-height post at an end where the
cut run stops), so the player sees into the room from the south-east. Doors and windows in those walls become see-through. When the player
stands outside, every building that is in front of the player (between the camera and the player, within a few squares) is
"collapsed": its roof and upper floors are not drawn and every wall of it is cut. Free-standing walls and fences between the camera and
the player are cut too. Provenance: `spec/PROVENANCE.md`, entry `spec/render/cutaway.md`.

Terms. North is minus y, west is minus x; the north edge of a square is its upper-right edge on screen, the west edge its upper-left edge
(`spec/render/projection.md`). A **north wall piece** is a tile whose definition sets one of `WallN`, `WallNTrans`, `WallNW`, `WallNWTrans`,
`DoorWallN`, `DoorWallNTrans` (the game gives such a sprite the flag `cutN`), or a window piece `WindowN`; the west pieces are the same
with W. A **wall-like square** (north) has a north wall piece and one of the flags `WallN`, `WallNW`, `DoorWallN`, `WindowN`, or holds a
north garage door; the south-east corner post (`WallSE`) never counts. A **wall run** is a maximal row of wall-like squares for north
walls (a column for west walls) inside one chunk (8 by 8 squares aligned to multiples of 8) on one level; a run never crosses a chunk
border. A square's **cut flags** for the player are two bits: 1 north wall cut, 2 west wall cut. The oracle reads them from the game
(`IsoGridSquare:getPlayerCutawayFlag(0, 0)`, sidecar `visibility.cuts`, field `cutflag`).

## Inputs

The player's square, place inside it and facing (N, E, S, W; the vector of N is (0, -1)), the squares' room ids, building rectangles,
objects and could-see / can-see flags (`spec/render/visibility.md`), the tile properties above.

## Outputs

The cut flags of every square of the player's level, the target alpha of every object, the set of squares and levels drawn.

## Rules

**Selection when the player is in a room**

C1. The player's **cut-away rooms** R: when the player's own square has no room (and is not a roof room), R is empty. Otherwise R holds the
    room of the player's own square and the room of every other square of the block from floor(px - 1.5) to floor(px + 1.5) in x and in y
    (px, py the player's position; three or four squares per axis) on the player's level that has a room, is in the field of view
    (can-see flag) and lies in front of the player (the vector from the player to the square's centre has a positive dot product with the
    facing vector; N is (0, -1), E (1, 0), S (0, 1), W (-1, 0)). A room is named by itself, not by a number a client script can read exactly
    (two neighbouring rooms differ by 1 in a 64 bit id). Source: class E read; oracle: 21 scenes of `cut-g5a` and `cut-g5b` (seven buildings, one to three rooms each), 356 of 356
    flagged squares reproduced and no extra square predicted; the four facings N, E, S, W in one room give the same 23 flags (the facing only matters
    at room borders, where the dot product decides which room joins R).
C2. Every wall run has a set of **occluded rooms**: for each square (x, y) of a north run the room ids of the six squares
    (x - 1, y - 1), (x - 2, y - 2), (x - 3, y - 3), (x, y - 1), (x - 1, y - 2), (x - 2, y - 3); for a west run the squares
    (x - 1, y - 1), (x - 2, y - 2), (x - 3, y - 3), (x - 1, y), (x - 2, y - 1), (x - 3, y - 2). These are the squares the wall's picture
    covers on screen. Squares without a room add nothing.
C3. A wall run is **cut** when its occluded rooms and R have a room in common. Then a square of the run gets the flag (1 for a north run,
    2 for a west run) when it holds at least one object and one of its six squares of C2 holds at least one object, could be seen by the
    player (could-see flag, not can-see) and has a room that is in R. All other squares of the run get no flag. A square that is on a north
    run and a west run gets both bits. The flags are replaced as a whole whenever they are worked out: a wall that no longer qualifies
    loses its flag at once (no delay).
C4. When the selection is worked out (source only; the oracle scenes always show a settled state, with and without the scene key `wiggle`
    that steps the player aside and back, and the two agree): the set R and the per-square test are worked out again when the player's
    square changes, when R changes, when a chunk of the loaded area changes and when a wall run is rebuilt; the could-see test of C3 uses
    the flags of that moment. A renderer that works them out every frame gets the settled result, which is what the oracle shows. Only
    chunks that are on screen are worked out (C4b).
C4b. Only squares of chunks whose picture reaches the window get flags: a chunk (8 by 8 squares) counts when its screen box, from the leftmost
    to the rightmost corner of its floor diamond widened by 32 pixels, and from 320 pixels above its highest corner to its lowest corner
    plus 64 pixels, overlaps the window. Measured: with these margins all 540 flagged squares of the 13 outside scenes are reproduced, and
    without them the flags of chunks beyond the left edge are predicted that the game leaves unset (11 squares in `r_cutout_s1r`); the
    exact bounds of the game's own test are between 0 and 51 pixels horizontally and at least 304 vertically (measured bracket).
C5. **Fences and free walls.** A run whose squares and the squares beyond them (north of a north run, west of a west run) belong to no
    building is cut when a **point of interest** is 1 to 6 squares north (a north run: its y is smaller than the run's y and at least the
    run's y minus 6; a west run the same on x) of it and that point's square is in the field of view (can-see). The player's own square
    uses range 6, the other points of interest range 3. The other points of interest are the squares of a band south-east of the player
    (the squares x, y of the 10 by 10 block starting at floor(px - 4), floor(py - 4) with x >= floor(px) or y >= floor(py), not the
    player's square, whose offset from the player has |dy - dx| < 4.5) that could be seen and are outside buildings or in the
    player's building. No x range is tested for a north run (a fence at the right distance south is cut along the whole run, to the
    ends of its chunk). Source: class E read; oracle: the fence at y = 9390 of `r_cut_a_3`, `_a_e`, `_a_n`, `_a_w` (rows 9390, x = 10702
    to 10712, all cut, fence rows at 6 squares and more not cut).

**Selection when the player is outside every room**

C6. (collapsed buildings) The buildings **in front of** the player collapse. For the player's square and for each point of interest of C5
    the game collects buildings by a fixed pattern of squares: for a square S = (x, y, z) the *screen line* of a square (a, b, z) holds the
    squares (a + 3 j, b + 3 j, z + j), j = 0, 1, 2, ... (the same place one level up is drawn three squares further north-west... that is, one level
    up shifts the picture by 192 pixels, which is three squares along the diagonal); a building is found when it has a square on the line
    or a square under such a square on any lower level. The lines used are those of (x + k, y + k), k = 0..3 ("all" set), plus, for the left half
    of S, (x, y + 1), (x + 1, y + 2), (x + 2, y + 3), and for the right half (x + 1, y), (x + 2, y + 1), (x + 3, y + 2) ("side" set). The half is
    the right one when the player's fraction in x is larger than in y (for a point of interest other than the player, the left half is tried first). In
    addition the same collection is made at the squares one level above S: at (x + 2, y + 2, z + 1) and (x + 1, y + 1, z + 1) with the same
    half, and at (x + 3, y + 2, z + 1), (x + 2, y + 1, z + 1) (right half) or (x + 2, y + 3, z + 1), (x + 1, y + 2, z + 1) (left half) with
    the other half (when a square of those does not exist the one three squares further, one level higher, is used). The union over S and the points of
    interest, taking for each point the left list and only when it is empty the right list, is the set of collapsed buildings. The building
    the player stands in is in it (its own square is on the line j = 0). A collapsed building: no roof, no upper floors (C15), every wall cut (C7). Source: class E read;
    oracle: the table below, 13 outside scenes at 540 of 540 flagged squares (`cut-g4`): the player 3 and 6 squares north of house_a (`n1`, `n2`) and north-west
    (`nw`), and west of it (`w1`, `w2`): house_a is collapsed; north-east (`ne`): nothing collapses (0 flagged squares); east (`e1`, `e2`): only the small
    building south-east (10708, 9392); south (`s1`, `s1l`, `s1r`, `s3`): the building to the south (10692, 9391). The buildings east or south of the
    player (towards the camera) collapse, buildings north or west of him do not: a house behind the player is whole with its roof.
    **R-roofhistory answered**: the stock draws the house south of the player at 10690, 9377 without its roof in every run, old or fresh,
    because it is in front of the player by this rule (the player's screen column and the three columns beside it reach the house's
    squares); the roof sprites of that house keep alpha 1 and target 1 in the listing, they are simply not drawn (C15). The roof alpha
    0.06 in the old `r_doorway` golden is the other effect (roof pieces that faded when the player stood inside the house earlier in that run;
    the fade measurement C16 shows the roof coming back at once once it is drawn again, so an object that is not drawn probably keeps
    its old alpha); `fresh-doorway` has the roof at 1.0 because no player stood inside before.
C7. (cut walls of collapsed buildings) When R is empty, every square of every wall run of the player's level that belongs to a collapsed
    building (Terms: wall runs), that holds an object and that lies in the building rectangle grown by one square on every side (x from the
    building's x minus 1 to its x plus its width, y likewise), gets the flag of its run, unless the square's tile sets `forceRender`. A run
    belongs to the building when its row (column) lies from the building's first row (column) to its last, and one of its squares or the square
    beyond it (north of a north run, west of a west run) is in the building. A square with a corner post (`WallSE`) gets both bits. Source: class E read;
    oracle: `cut-g4` (540 of 540; 2 squares predicted that the game does not flag: the fence run at x 10712 and 10713 in `r_cutout_s3`, at the edge
    of the window).
C8. (a player in a doorway or looking in) A player standing next to a window or in an open doorway that faces into a building: the
    room behind the window counts as the player's room for the cut (the building collapses, rooms of the peeked square join R).
    Source only, not measured (the oracle scenes never put the player at a window): the player's square is outside, the square in the
    facing direction (N, S, E or W by the facing) is in a building and the line to it is not blocked.

**Drawing of a cut wall (render pass of the walls)**

C9. A wall piece on a flagged square (north piece with bit 1, west piece with bit 2) that is not a door, window or transparent wall
    (a `WallNTrans` or `WallWTrans` piece that is not exterior and has no window flag is drawn whole) is drawn through a mask: only the part of its
    picture where the mask has colour is drawn. The masks are 66 by 226 pixel blocks (rows 0 to 225) of `media/wallcutaways.png` of the install
    (data file, class A) laid over the 66 by 226 pixel trimmed wall picture (north pieces, picture offset x 60; west pieces, offset 0; the 126
    pixel wide corner pieces use both: the north block over the right half and the west block over the left half; the 6 or 7 by 196 pixel `WallSE` post uses
    the blocks at x 1084 (whole post) and 1212 (only a short end)). Colour in the mask is alpha 255 and red 255 (anti-aliased edge pixels red 77); the rest is alpha 0.
    North blocks by their left edge x: 700 (a band along the lower edge, about 28 pixels high, following the edge's slope), 444 (the band and a
    full-height post at its right end), 956 (the band and a post at its left end), 828 (whole piece). West blocks: 512 (the band), 768 (band and a post at the left end),
    256 (band and a post at the right end), 896 (whole piece). Choice for a north piece on a square with bit 1: 700; but 444 when the east neighbour
    has no bit 1 and has a cut-capable north wall; then 956 when the west neighbour has no bit 1 and has a cut-capable north wall, or else when the
    north neighbour has no bit 2 and has a cut-capable west wall (the last rule that applies wins). Choice for a west piece on a square with
    bit 2, first match wins: when the south neighbour has bit 2: 768 if the north neighbour has no bit 2 and has a cut-capable west wall, else 768
    if the west neighbour has no bit 1 and has a cut-capable north wall, else 768 if the square itself has no bit 1 and has a cut-capable north
    wall, else 512; when the south neighbour has no bit 2: 768 if the north neighbour has no bit 2 and has a cut-capable west wall, else 256
    if the south neighbour has a cut-capable west wall, else 768 if the west neighbour has no bit 1 and has a cut-capable north wall, else 512. For the
    corner post: 1212 when the west neighbour has no bit 1 and has a cut-capable north wall, or else when the north neighbour has no bit 2 and has a
    cut-capable west wall; otherwise 1084. A cut-capable north (west) wall is a square with a wall-like north (west) square (Terms,
    garage doors count) that has no corner post. Source: class E read for the block choice; oracle: the block that fits the frame best
    (pixel colours of the sprite against the frame, tolerance 14 of 255, 66 by 226 pieces on flagged squares of `cut-g1`) is the chosen block in 48
    of 59 pieces and tied or hidden behind other objects in the 11 others (no piece prefers another block clearly); two squares were checked by eye
    (`r_cut_a_3`: the end post at the left of the south wall and the low lip of the interior wall). Not exact to the pixel: the colour test cannot
    separate blocks when the picture behind has similar colours (R-cutaway-pixels).
C10. The edge of the mask is drawn with a dark outline of about one pixel (seen in every cut wall of the stock frames; the colour is the
    wall's own colour darkened by the outline channel of the mask block). A door frame, a window frame and the attached sprites of a
    cut wall use the same mask. Not measured per pixel: R-cutaway-outline.

**Targets of objects on cut squares** (field `target alpha` of the object listing, exact in all cases)

C11. A **door** (sprite of `fixtures_doors_*` or `fixtures_doors_frames_*`) on a square that has the flag bit of its wall's direction has
     target alpha 0.4 when the square or the square beyond its wall (north of a north door, west of a west door) could be seen by the
     player, otherwise 0. Oracle: 24 of 24 (`cut-g1`). A door that is open and not a garage door has target 0.6 when it is not cut
     (source only). The wall piece that holds the door (`DoorWallN` / `DoorWallW` tiles) has target 1 and is drawn through the mask.
C12. A **window** or window frame on a cut square has target max(0.1, 0.1 + 0.65 (1 - min(d2, 25) / 25)) where d2 is the squared distance
     in squares from the player's position to the window's square centre (x + 0.5, y + 0.5). A window on a square that is not cut has target 1
     (or, when its own alpha is 0 and the square beyond it has been seen, twice the darkness multiplier of that square, which is 1 in daylight).
     Oracle: every window of `cut-g1` and `cut-g3*` (targets 0.1, 0.23, 0.516, 0.62, 0.646 equal the formula).
C13. Any other object (furniture, plants, fixtures, curtains) that is not itself a wall, door or window piece, that lies on a square
     where some object has `cutN` or `cutW` and the square has a matching cut flag (any bit when the square has both pieces, bit 1 for a
     north piece only, bit 2 for a west piece only), and that stands in a room other than the player's room (or in no room) has target
     0.25 when the square is in the field of view (can-see) and 0 otherwise; objects of the player's own room keep 1. Objects in the
     floor layer keep 1. Oracle: 60 of 62 sprites (`cut-g1`; the two others are railway sleepers of the floor layer).
C14. Furniture and attached objects that cover the player's picture (the 128 by 256 pixel box above the player's feet) get target 0.66
     (0.25 for ceiling attachments, 0.5 for stairs): the squares tested are the player's square and the squares on the south-east
     diagonals (x + i, y + i), (x - 1 + i, y + i), (x + i, y - 1 + i), (x - 1 + i, y + 1 + i), (x + 1 + i, y - 1 + i), i = 1..3; an object counts when its
     sprite's drawn rectangle overlaps the box and it is solid (or `solidtrans`, attached to east or south walls, a container, a
     ceiling attachment, or a stair that the player is not on); multi-square pieces fade whole. Oracle: 22 objects at 0.66 in
     `cut-g1` (beds, sofas, bathroom pieces in the near corner); the exact overlap test is class E read only.

**Levels above**

C15. Squares of a collapsed building above the player's level are not drawn (no roof, no upper floor), except pieces whose sprite grid
     reaches down to the player's level. Squares of other buildings on levels above the player are drawn whole. Roof pieces of the
     level of the player that overhang (the west-facing roof tile types, not part of a building) and could occlude the
     player's building rectangle get target 0.05. Source: class E read; oracle for the collapsed building (the roofless house of
     `r_cam`, `cut-g4`).

**Fade speeds**

C16. Measured per frame in `fade-g1` (scene `r_fade_house_a`: the player stands outside, then inside, then outside again; each frame of
     the two later phases lists alpha and target of the objects of ten squares; the frame's game-time multiplier m was about 0.8):
     - A window's alpha moves toward its target by 0.07 m per frame when rising (seven steps of exactly 0.056 from 0.646 to 1.0) and by 0.02 m
       per frame when falling (first step 0.016 from 1.0, the next steps 0.0245 as the frame time varied; 24 distinct values from 1.0 to the target 0.646),
       m being the multiplier. The rising step is doubled for objects whose square is in a room. These are the constants 0.28 x 0.25 and
       0.28 / 14 of the game; the 0.28 m is per frame, not per second.
     - The roof pieces at the walls (`roofs_accents_01_22`, level 0) fall from 1.0 to 0.05 in about 60 frames (61 distinct values; the same 0.02 m
       step) when the player goes inside and are back at 1.0 in the next frame when the player goes out (not a fade). Roof pieces on level 1
       (`roofs_02_3`) go from 0.056 to 1.0 in one frame.
     - A cut door and its frame keep alpha 1.0 in the listing while the target is 0.4 (no fade is visible in the listing; the picture shows them
       see-through at once), and the target changes in the first frame after the player moves.
     - A cut wall piece of a door or window has its own alpha at 0.35 (door piece) or 0 (window piece) while cut and 1 again in the frame after.
     Trees: source only, a tree fades by 0.045 per thirtieth of a second down to 0.05 (twice as fast when the player is in a vehicle)
     while it is in front of the player and back up at the same speed (question R-tree, not measured).

## Checks

`python3 tests/oracle/render/check_cutaway.py RUN [SCENE...] [--show]` reproduces C1 to C7 and compares with the sidecar flags square by square.
Measured with the final rules: `cut-g5a` (11 inside scenes) 172 of 172 flagged squares and no extra; `cut-g5b` (10 inside scenes) 184 of 184;
`cut-g4` (13 outside scenes) 540 of 540 flagged squares, 2 extra; `cut-g1` (7 scenes, older format) 127 of 127. The corner post `WallSE` is the `walls_*` sprite without wall properties that is 196 pixels high and 6 or 7 wide; it gets both bits. `check_cutaway.py` needs the sidecars of the newer
runs (room named by its rectangle; the older runs name rooms by a 64 bit number in a double and their neighbouring rooms merge).

## Ranges and edge cases

- Levels other than 0 and the stairs cases: not measured.
- Players climbing, aiming (a second point of interest at the mouse, range 6 for fences) and splitscreen: source only.

## Randomness

None.

## Lua-visible API

`IsoGridSquare:getPlayerCutawayFlag(playerIndex, time)`, `isCanSee(playerIndex)`, `isCouldSee(playerIndex)`, `getRoomID()`,
`getBuilding():getDef()` (`getX`, `getY`, `getW`, `getH`), `IsoObject:getAlpha(playerIndex)`, `getTargetAlpha(playerIndex)`.

## Harness

Our renderer's version: for each scene `r_cut_*` and `r_cutout_*` compute the flags of C1 to C7 from the scene's squares and compare with
the golden flags, all equal; draw the walls through the masks and compare the picture over the wall boxes with the golden frame by
the colour test of `maskfit` (to be written as a harness check by the harness author).
