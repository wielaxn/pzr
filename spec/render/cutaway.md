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
    the blocks at x 1212 (whole post, 1172 mask pixels) and 1084 (only a short foot, rows 175 to 195, 120 mask pixels) **[corrected 2026-11-04, was reversed: C21]**). Colour in the mask is alpha 255 and red 255 (anti-aliased edge pixels red 77); the rest is alpha 0.
    North blocks by their left edge x: 700 (a band along the lower edge, about 28 pixels high, following the edge's slope), 444 (the band and a
    full-height post at its right end), 956 (the band and a post at its left end), 828 (whole piece). West blocks: 512 (the band), 768 (band and a post at the left end),
    256 (band and a post at the right end), 896 (whole piece). Choice for a north piece on a square with bit 1: 700; but 444 when the east neighbour
    has no bit 1 and has a cut-capable north wall; then 956 when the west neighbour has no bit 1 and has a cut-capable north wall, or else when the
    north neighbour has no bit 2 and has a cut-capable west wall (the last rule that applies wins). Choice for a west piece on a square with
    bit 2, first match wins: when the south neighbour has bit 2: 768 if the north neighbour has no bit 2 and has a cut-capable west wall, else 768
    if the west neighbour has no bit 1 and has a cut-capable north wall, else 768 if the square itself has no bit 1 and has a cut-capable north
    wall, else 512; when the south neighbour has no bit 2: 768 if the north neighbour has no bit 2 and has a cut-capable west wall, else 256
    if the south neighbour has a cut-capable west wall, else 768 if the west neighbour has no bit 1 and has a cut-capable north wall, else 512. For the
    corner post: 1212 (whole post) when the west neighbour has no bit 1 and has a cut-capable north wall, or else when the north neighbour has no bit 2 and has a
    cut-capable west wall; otherwise 1084 (the foot only) **[corrected, C21: the two blocks were swapped here]**. **Pieces that hold a window or a door use another row of the mask files: C17.** A cut-capable north (west) wall is a square with a wall-like north (west) square (Terms,
    garage doors count) that has no corner post. Source: class E read for the block choice; oracle: the block that fits the frame best
    (pixel colours of the sprite against the frame, tolerance 14 of 255, 66 by 226 pieces on flagged squares of `cut-g1`) is the chosen block in 48
    of 59 pieces and tied or hidden behind other objects in the 11 others (no piece prefers another block clearly); two squares were checked by eye
    (`r_cut_a_3`: the end post at the left of the south wall and the low lip of the interior wall). Not exact to the pixel: the colour test cannot
    separate blocks when the picture behind has similar colours (R-cutaway-pixels).
C10. The edge of the mask is drawn with a dark outline of about one pixel (seen in every cut wall of the stock frames; the colour is the
    wall's own colour darkened by the outline channel of the mask block). A door frame, a window frame and the attached sprites of a
    cut wall use the same mask. Not measured per pixel: R-cutaway-outline (answered in part by C17 and C18: the outline of an opening is the green and blue edge pixels of the mask rows of windows and doors, drawn at the outline alpha of C18).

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
     floor layer keep 1 **[corrected 2026-11-04, C22: rugs (`floors_rugs_*`) are not floor layer, they fade like furniture: 33 of 35 rugs on cut squares have alpha 0, 1 has 0.25; when the player is outside every room, objects that are in no room keep 1 (C24b)]**. Oracle: 60 of 62 sprites (`cut-g1`; the two others are railway sleepers of the floor layer).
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
     - A cut wall piece of a door or window lists an alpha of 0.35 (door piece) or 0 (window piece) while cut and 1 again in the frame after **[corrected 2026-11-04, C18: that alpha is the alpha of the outline drawn round the opening, it is not the alpha of the wall, and it takes the values 0.35, 0 and everything between by a formula; the wall itself is never drawn at that alpha, C17]**.
     Trees: source only, a tree fades by 0.045 per thirtieth of a second down to 0.05 (twice as fast when the player is in a vehicle)
     while it is in front of the player and back up at the same speed (question R-tree, not measured).


**Pieces that hold a window or a door, corner posts, rugs, curtains (2026-11-04 picture analysis; C17 to C24)**

Method: the 34 `cut-g5a`, `cut-g5b` and `cut-g4` frames of the stock against our frames of the first renderer (`.local/engine/render_scene_cut/`, 1280 by 720), every pixel
whose largest channel difference is above 24 of 255 assigned to a cause by the sprites that cover it; the tile listing of the stock frame gives each object's alpha and target.
Where the alpha an object really has on screen is needed, it is solved per pixel: with S the stock pixel, O our pixel, P the same sprite drawn whole elsewhere in the stock and
our alpha known, the stock's alpha is the least-squares fit of (S - B) on (P - B) with the background B = (O - a_ours P) / (1 - a_ours) (`.local/renders/cutaway_bugs/`, scripts not committed).
Counts are objects and pixels of those 34 frames (13 interior frames of 21 scenes, 13 outside frames); crops (stock | ours | heat map | overlay) are in
`.local/renders/cutaway_bugs/`, one per rule, named by the rule.

C17. (wall pieces with a window or a door in them) A wall piece on a cut square (flag bit of its direction set) whose tile has `WindowN` or `WindowW` (a `walls_*` piece with a window
     hole; the window picture itself, `fixtures_windows_*`, is another object) or `DoorWallN` / `DoorWallW` (a piece with a door hole, or a double-door frame) is **never drawn
     whole and never drawn at the alpha it lists**. It is drawn through a mask like any cut wall (C9), but the mask block comes from another row of the mask files:
     - while neither the piece's square nor the square beyond it (north of a north piece, west of a west piece) is could-see (C18's seen test): the ordinary row 0 (the band and the end posts of C9). The
       door or window in it is not outlined. Measured: the 61 unseen door pieces list alpha 1.0; the solved alpha over the exposed area of the piece is 0.00 to 0.10 in 23 of 27 measurable ones (the band is about 12 percent of the area; the bathroom door piece
       at (10697, 9400) solves to 0.23 to 0.25, open), and every unseen window piece shows its band at alpha 1.0.
     - when seen, a **window** piece uses the window row: row offset 226 of the same block columns of `wallcutaways.png` (band of row 0 plus the thin outline of the window's hole), or, for a tile with a
       `WindowShape` property of 1 to 9, row (shape - 1) x 226 of `windowframe_cutaways.png`, 10 to 18 of `windowframe_cutaways_2.png`, 19 to 21 of `windowframe_cutaways_3.png`; `CutawayHint` `DoubleWindowRight` row 452, `DoubleWindowLeft` row 678. **The band stays under the
       window**: in-band stock alpha 1.03 to 1.18 and outside-the-band alpha -0.04 to 0.01 in 10 of 10 unconfounded window pieces (windows at 0.23, 0.1 or 0.62 alike, north and west; seven more have a faded window, curtain or furniture over the piece and solve to 0.09 to 0.47 outside the band), so the
       wall below and beside the window is not drawn but the low band runs on without a gap.
     - when seen, a **door** piece uses the door row: row offset 904 (`CutawayHint` `DoubleDoorLeft` 1130, `DoubleDoorRight` 1356; garage doors row 1808 with block columns 444, 572, 700 for left, middle, right). The door rows
       hold **only the outline of the doorway and two short foot stubs, no band across the door**: the doorway of a seen door is open to the floor. Measured: seen door pieces have a solved stock alpha
       -0.01 to 0.03 over their whole exposed area in 13 of 18 (the other five are covered by other objects or missing from our world).
     Only the first window-like or door-like object of the square on that edge gets the special row (others, like a second window, use row 0). The outline and the mask edge are drawn at the alpha of C18.
     Oracle: 99 door pieces and 87 window pieces on cut squares in the 34 frames. Our first renderer drew the wall piece with a window as a window (at the window's alpha, 0.1 to 0.75, a ghost
     of the whole wall piece over the room: 272,566 differing pixels in 87 pieces) and the wall piece with a door at 0.35 (175,842 pixels in 99 pieces); the band was missing under every window.
     Crops: `window_piece_ghost_*`, `window_piece_ghost_west_*`, `door_piece_ghost_*`, `door_piece_ghost_unseen_*`. Source (class E read): the choice of rows; oracle: rows 0, 226, 904 and the double-door frames (the band alpha above).
     Target for the implementer: `check_cutaway.py RUN --pictures OURS_DIR` rows C17 and C18 at or below 0.10 mean share of differing pixels (now 0.37 to 0.60 and 0.48 to 0.82).
C18. (the alpha a cut piece of C17 lists, and what it means) The alpha of such a piece in the object listing is the alpha of its outline. 1.0 while the opening is not seen. When seen: 0.35 for a door;
     for a window on the same edge clamp(1 - 2 x t, 0, 0.35) with t the window's target alpha of C12 (t 0.62 gives 0, 0.49 gives 0.02, 0.412 gives 0.176, 0.334 gives 0.332, 0.23 and 0.1 give 0.35). Seen means: the could-see flag
     of the piece's square or of the square beyond it (C11's test). Oracle: 189 of 197 listed piece alphas equal this (`check_cutaway.py RUN --pieces`: `cut-g5a` 38 of 38, `cut-g5b` 37 of 39 (a `walls_commercial_02_1` piece lists 0.4), `cut-g4` 114 of 120
     (six pieces of the collapsed-building frames list 1.0 while a neighbour is could-see: first frames after the player moved, open)). The outline is drawn at this alpha.
C19. (doors and windows themselves, unchanged) The door sprites and frames follow C11 (0.4 seen, 0 unseen; they are not part of the wall mask) and the window sprites C12. C11's 24 of 24 holds again on 84 of 84 cut doors listed 0.4 and 74 of 74 listed 0, with
     28 doors on cut squares listed 1.0 and 5 listed 0.6 (open). Double-door frames (`CutawayHint` `DoubleDoorLeft` and `Right`, tiles `fixtures_doors_frames_01_32`, `_33`, `_36` to `_39`) are wall pieces of C17 (they list 0.35 or 1.0 and target 1.0),
     not doors: our first renderer drew them as doors at 0.4 (a pale panel over the doorway: 21,389 pixels in 16 pieces; mean share differing 0.51 to 0.93).
C20. (attached sprites) The sprites attached to a cut wall piece (grime and graffiti overlays, window detailing, shutters, notices drawn as the piece's own attachments) are drawn through the same mask block as the piece, so they disappear with the wall and stay with the band.
     Source only (class E read); the golden listing does not separate attached sprites, so no pixel check. Wall vines (climbing plants on walls) and wall signs: no scene holds one, open (R-cutaway-vines).
C21. (corner posts, correction of C9) The south-east post (`WallSE`) of a square is cut when the west neighbour has flag bit 1, or the north neighbour has bit 2, or its own square has bit 2 (the post's own flags are usually 0). The cut post is drawn through block 1212 (the
     whole post) when the west neighbour has no bit 1 and a cut-capable north wall, or the north neighbour has no bit 2 and a cut-capable west wall (the run of cut walls ends at the post); in every other cut case through block 1084, which is
     **only the 20 pixel foot (rows 175 to 195)**, so where two cut walls meet the post is not drawn and only its foot shows. Oracle: in the 13 post squares of `cut-g5a` and `cut-g5b` with the post's own flag 0 that satisfy the cut test, the stock hides the post above row 175 in the 11 where the rule says foot (7 distinct corners: house_a's
     south-east corner at (10700, 9387) in `r_cut_a_3`, `_a_n`, `_a_e`, `_a_w`, and the corners at (10696, 9355), (10703, 9358), (10697, 9403), (10660, 9395), (10658, 9377), (10634, 9380)) and draws the 2 the rule sends to block 1212 whole (13 of 13). Our first renderer drew a full-height pillar at every one of these corners
     (11,985 pixels over the cut posts; mean share differing 0.97 over the head of the post in the 11 frames). Open: in `cut-g4` (player outside, collapsed building) the interior pillar at (10694, 9383) (neighbours cut) is drawn whole by the stock, four frames, R-post-outside. Crops: `corner_post_drawn_*`.
C22. (objects that fade like furniture although they lie flat, correction of C13) Rugs (`floors_rugs_*`) and every other object that is not a wall, door, window, roof or ground tile fade by C13 on a cut square: 0 when not seen, 0.25 when seen, 1 in the player's room. Measured on rugs: 33 of 35 listed 0, 1 listed 0.25;
     all other kinds in the 34 frames (appliances, bathroom fixtures, counters, lamps and switches, clocks, vents, notices, decals, graffiti, trash, plants, pipes) are listed 0 or 0.25 by the same test except in the player's room (1.0). An object listed alpha 0 is not drawn at all. Our first renderer
     draws rugs and the glow of lamps whose object is at 0 (126,886 differing pixels in the 34 frames, 47,369 of them in the interior ones; `rug_alpha0_drawn_*`, `lamp_alpha0_drawn_*`). Wall-attached kinds (all measured, cut squares only): wall lamps and switches indoors 0 (65 of 67, the two others at 1.0, one of them in the player's room), wall lamps outdoors 0 (9 of 9, player inside),
     clocks 0 (14 of 14), notices 0 (5 of 5), decals `walls_decoration_*` 0 (17 of 17), graffiti 0 (1 of 1), vents 0 (27), 0.25 seen (1), 1.0 in the player's room (2), `industry_02` pipes and the like 0 (21), 0.25 (1). A listed target can be 1.0 while the alpha is 0 for squares never seen (no fade step runs): the picture follows the alpha.
C23. (curtains) A curtain whose window is on the same square takes the target alpha of that window (C12) unless the curtain's square is darker than the window's, then C13 as above: 76 curtains listed below 1 (0.1, 0.412, 0.534, 0.62, 0.646 ...), 74 of them equal to the target of the window on the same wall edge, on their own square or the neighbouring one (the other two, in `r_cutout_n2`, have no window listed beside them). Our first renderer used C13 for curtains (0.25 or 0):
     mean share of differing pixels 0.77 over 17 curtains on cut squares (`check_cutaway.py ... --pictures` row C23).
C24. (what the flags need) (a) The flags of C3 and C5 take the could-see flags of the squares as input. With our own sight (a cone without line-of-sight blocking) the first renderer flags 20 extra squares in `r_cut_off_3` (the 20-square wooden privacy fence at x = 10641 is cut where the stock leaves it solid:
     35,000 differing pixels in one crop, `fence_cut_too_far_*`), 6 in `r_cut_off_1`, 2 each in `r_cutout_s2` and `_s3`: 136,750 differing pixels in the 34 frames; with the stock's flags the reference model has none. 78 and 109 squares that our sight calls could-see are not in the stock's, 5 and 14 the other way. Real line-of-sight (`spec/render/vision.md`) is needed before C3 and C5 can be exact.
     (b) (correction of C13) The test "the object stands in a room other than the player's room" is a test of room identity: when the player is outside every room, objects that are in no room are in the same (empty) room and keep 1; only objects in a room fade. Oracle: `cut-g4`, 5 of 5 outdoor wall lamps and 13 of 13 `industry_02` pieces listed 1.0, indoor lamps 0.
C25. (not cut-away, found on the way, for the world loader) The first renderer's world lacks objects the stock lists: the row y = 9378, x = 10694 to 10698 of house_a (wooden walls `walls_exterior_wooden_01_*`, the back door `fixtures_doors_01_4`, a lamp, roof pieces): 254,805 differing pixels in 34 frames, 49 percent of the listed missing names are world items (`WorldInventoryItem`, 162).
     Furniture at 0.66 (C14) is not drawn faded by the first renderer: 35 objects, one frame (`r_cut_a_2`) 17,528 pixels (`bed_alpha066_not_applied_*`).
C26. (wall-like test, correction of the Terms line, 2026-11-05) A square is wall-like for a run when it holds an object with the cut flag of that edge (not the corner post) and the squares' combined
     properties hold one of the wall-like properties; the two may come from two different objects, and a window property alone (no tile with the cut flag on the square) does not make a square wall-like.
     Oracle `walls-g3` (`r_vis_walls_cut`, 15 phases), details and what stays open in `vision.md` V33 and `spec/QUESTIONS.md` `render.cutaway.sides.001`. Source: oracle, class E read after it.
C27. (outdoor furniture on the square of a cut wall, measured 2026-11-06, Q167) C13 does not look on which side of the wall an object stands: a table, grill or other
     furniture of a porch or yard on a square whose own wall piece is cut is faded like furniture inside. It takes target 0.25 when the square is can-see and 0 when not,
     whatever the player's room is, because it is in no room. Oracle `int-g1`, scene `r_int_house_b2` (player inside, east wall of the bedroom cut, the porch squares x = 10700
     have the wall's west piece): the table halves `furniture_tables_high_01_46` at (10700, 9360) lists alpha and target 0.25 (can-see square: drawn as a pale ghost,
     columns of the table top and two legs over the porch boards, below and right of the curtained window), `furniture_tables_high_01_47` at (10700, 9359) and
     `appliances_cooking_01_37` at (10700, 9361) list 0 (not seen: not drawn). Our frame equals the stock's there (1 of 5,676 pixels of the crop differ by more than 12 of 255
     in `faithful` and `faithful-cosmetic`, which draw the same frame here; 84 in `clean`, whose smoother sampling softens the edges but keeps the ghost; the furniture switch changes nothing at this place); the faint table is stock behaviour, not an error of ours.
     Crops: `.local/renders/cosmetic/porch_ghost/sheet_8x_*`. Checked by the patch `[patches.r_int_house_b2.porch_table_ghost]` of the render_scene harness.
Open questions (spec/QUESTIONS.md): R-cutaway-endpost (ours draws a tall end post on 6 to 15 percent of the plain cut pieces where the stock draws none; examples `walls_interior_house_04_49` at (10698, 9402) in `r_cut_b3_3`), R-post-outside, R-cutaway-vines, R-window-shapes (rows of shapes 1 to 21 other than the plain window not measured by picture).

## Checks

`python3 tests/oracle/render/check_cutaway.py RUN [SCENE...] [--show]` reproduces C1 to C7 and compares with the sidecar flags square by square. `--pieces` checks the listed alpha of the pieces of C17 (C18: 189 of 197), `--pictures OURS_DIR [--strict]` prints for C17, C18, C19, C21, C22 and C23 the mean share of differing pixels of our frames with its target (all missed by the first renderer: 0.37 to 0.97).
Measured with the final rules: `cut-g5a` (11 inside scenes) 172 of 172 flagged squares and no extra; `cut-g5b` (10 inside scenes) 184 of 184;
`cut-g4` (13 outside scenes) 540 of 540 flagged squares, 2 extra; `cut-g1` (7 scenes, older format) 127 of 127. The corner post `WallSE` is the `walls_*` sprite without wall properties that is 196 pixels high and 6 or 7 wide; it gets both bits. `check_cutaway.py` needs the sidecars of the newer
runs (room named by its rectangle; the older runs name rooms by a 64 bit number in a double and their neighbouring rooms merge).

Implementation status (2026-11-06, implementer, render round 3): C14 (whole piece), C17 to C19, C21, C22, C23, C24a and C24b are built in `pz-render-shared` (ledger rows `render.visibility.cutaway.003` to `.005`, `render.objects.cutfade.001`). Measured by `--pictures` pooled over the 34 frames: C17 0.057, C18 0.057, C19 0.111, C21 0.055, C22 0.052, C23 0.120 (targets 0.10; the rest is world content behind the piece). Two findings for the spec writer: (1) the fence of `r_cut_off_3` stays uncut only with the stock's can-see flag; with our own default cone the two shadow-edge squares (10638, 9385) and (10639, 9386) are can-see and cut it again (QUESTIONS `render.vision.boundary.offices`); (2) `walls_commercial_02_1` (storefront glass piece, listed 0.4 on a cut square) is drawn whole by the stock and is not a C17 piece. Not built: garage door row 1808, window shape rows, the outline colour (green and blue marks drawn in the sprite's own colour; the stock's outer line is darker).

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

## Notes of the cutout audit (2026-11-08; nothing above is changed; each note names the rule it corrects or adds to; full text in `spec/render/cutout-audit.md`)

- C1: the block is always four squares per axis (floor(px - 1.5) to floor(px + 1.5)), not "three or four"; the facing is the continuous forward vector, not one of four (CO-W1).
- C4: the stock does not work the flags out every frame: it uses events and shows a could-see change one frame late (CO-W2, quirks Q217, Q218). C4b: the source's margins differ from the measured ones (CO-W4).
- C6: the "half by the player's fractions" belongs to the old renderer; the chunk renderer takes the left list first and the right only when the left finds nothing for every point, the player's own included (CO-W7).
- C8: **measured** (`co-g1`): a player in the doorway of house_a facing the house has the same flags as a player inside at the adjacent square (12 of 12), the building collapses, and the other buildings in front keep their walls (CO-W8, Q219).
- C7: the squares one level above a building belong to it for the collapse test (associated building by the rectangle grown by one on every level), so the parapet of a roof the player stands on is cut though no room is under it (CO-W9, `co-g1` `r_co_roof_a/b/c`).
- C12: the formula applies only when the window's base target is above 0.75; the test of the near-zero base reads the window's own previous target, not its alpha (CO-O2, Q223).
- C14: the box is 128 wide and 224 above and 32 below the feet (not 256 above); the list is per square and is extended to multi-square sprites and stair runs; more kinds can obscure (CO-O7, Q238).
- C15: the rule is by tile type (`WestRoofB`, `WestRoofM`, `WestRoofT`: 70, 24 and 2,160 sprites) on the camera's level, no building, inside a collapsed building's rectangle grown by one on each side; measured: the 21 pieces `roofs_30_09_*` at 0.05 in `r_roof_z1` and all three `r_co_roof_*` (CO-L5, Q226).
- C16: furniture fades by the same step (measured, `r_co_fade_bed`: down 0.016, up 0.112 in a room); `m` is the game multiplier, 0.8 at speed 1 (CO-F1, Q220).
