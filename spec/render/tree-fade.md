# Tree fade: which trees fade, where, how fast, and how a tall tree is cut

Ledger ids: render.treefade.* (spec/ledger/treefade.tsv); replaces render.edges.tree.001 for the fade (the outline E5 stays in edges-and-shadows.md)
Tier: exact; every rule below says whether it was read from the stock's own numbers at each frame, from its picture, or from its source only
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry `spec/render/tree-fade.md`.

**STATUS (2026-11-08, spec writer; this line is kept current).**
Confirmed by the oracle (the stock's own numbers at every frame, or its pictures): TF1 (which objects, data), TF3 (the flag: floor of the
character's float place, aim key, vehicle), TF4 (the screen box, positive ends of both axes, all zooms), TF5 and TF6 (the see-through picture, its
scale = the zoom, and the per-pixel rule: 0.9988 of 48,235 pixels at zoom 1), TF8 to TF10 (the time rule: three game speeds, both directions, the
vehicle's double step, not frozen by the pause), TF11 (a new object starts at crown 0; a recycled one at 1), TF12 (the picture half way through a fade:
alpha equals the fade value, the outline at full strength), TF13 (a, b, c and one case of d), TF15 (the end of a cut: trunk and crown at the same alpha),
TF17.
Partly confirmed: TF2's drawing margins (the top margin of 64 units fits at zooms 2 and 2.5; the sides and bottom are source only), TF14 (the
end state is measured, E6 c; the pieces' names are source).
Source only (not run; each says so): TF7 (the cursor's picture and the pan), the negative ends of TF4's box, the numbers of TF13 d beyond one case,
TF18, Q-T13 (split screen).

## Behaviour

Trees near the player fade through a fixed picture of the stock's own, drawn on the middle of the window: an ellipse of 1,656 by 912 units
with a speckled edge. Three layers decide what the player sees:

1. **A flag per tree, the whole object.** Each frame, for each tree it draws, the game decides whether the tree is *flagged*: it stands east
   and south of the player (or the player aims, or sits in a vehicle) and its square lies inside a screen box. Flagging has no shape and no
   radius: it is yes or no, with no memory.
2. **A fade value per tree, moving with time.** A flagged tree's fade value goes down from 1 to 0.05, an unflagged one's goes up to 1, by a
   fixed step per drawn frame, at the same speed both ways, and does not move while the tree is not drawn.
3. **A picture on the screen.** A tree whose fade value is below 1 is drawn in two parts: where the see-through picture is set the tree
   is drawn at its fade value with a dark outline over it, elsewhere at full strength. **So a tree can be drawn partly faded:** any tree
   that crosses the edge of the picture shows both. No tree is cut or faded by a rule of its own shape (no half-tree, no line across the crown):
   the line between the faded and the whole part is the picture's speckled edge.

The tall trees (sprites with `XL` in their name: the JUMBOXL and JUMBOXXL pictures) have a second number, the *crown value*, that takes their
crown from full to nothing while the player is near or inside a building (and while aiming at them or driving past them): the player then
sees the trunk only (TF13 to TF15). Every tree object also starts with a crown value of 0 when the object is made new, so a new tree appears
by a fade-in (TF11).

## Inputs

- Per tree object: its square (x, y, z), its sprite name, and the three numbers it keeps (TF2).
- The camera character's real position (floats), its square, whether it is in a room, whether it is in a vehicle (and the vehicle's heading
  and speed), whether the aim key is held; the number of rooms of the map within 20 squares of it (TF13).
- The picture `media/mask_transparency_player.png` of the install (class A: 1,024 by 1,024 texels, alpha 0 or 255, 217,366 set, all between
  columns 98 and 925 and rows 285 and 740) and, while aiming, `media/mask_transparency_cursor.png` (512 by 512, 105,729 set, columns 9 to 503,
  rows 9 to 501).
- The 30-frame multiplier of the game's clock (TF8), the zoom factor, the window size.

## Outputs

Per tree and frame: the alpha of each of its pieces (whole, trunk piece, crown piece) and whether the dark outline is drawn. State kept: the
three numbers per tree.

## Rules

### Which objects

**TF1. Tree objects.** An object takes part when the tile of its picture has the object type `tree` in the tile definitions. The pinned
build has 421 such pictures: the erosion trees `e_<kind>_1_<n>` (88), the jumbo trees `e_<kind>JUMBO_1_<n>` (108), `e_<kind>JUMBOXL_1_<n>`
(107), `e_<kind>JUMBOXXL_1_<n>` (106), `jumbo_tree_01_0` (1) and the 11 `vegetation_trees_01_<n>`. A tree object made from a picture that is
not of that type (a scene that adds a jumbo picture as a plain object) never fades and is drawn whole. Bushes, shrubs, hedges, plants,
fences, walls and furniture take part in no rule of this file (their near-player fades are in `cutaway.md` and `cutout-audit.md`). Source:
data (the `tiles_dump` golden: 421 pictures of tile type tree), oracle (the implementer's scene objects of plain type stay whole,
2026-11-08, QUESTIONS R-tree item 1).

**TF2. State of a tree.** Every tree object keeps, from the moment it is made until it is removed with its chunk: the **fade value**, the
**crown value** and the **flag** of the last frame it was drawn. A tree made new has fade 1 and crown 0 (TF11). The numbers are the object's own,
not the player's: with two local players both passes change the same ones (source only, Q-T7). **A tree that is not drawn** (its square off
the window by more than the margins below, its square not drawn, hidden) **keeps all three numbers and its flag is not recomputed**. The tree
is drawn when its square's screen place (units of the zoom's own picture, so the margins are in units, not window pixels) is inside the window
enlarged by about 384 units left and right, 64 above and 960 below (source; measured: the 64 above, by the trees on the north-west diagonal, which are
drawn and flagged out to 14 squares at zoom 2.5 and 12 at zoom 2 and not beyond, as 64 predicts; the sides only to within a few squares:
trees west and north of the character are drawn out to 14 squares at zoom 1 and 17 at the larger zooms; `F_far`: a tree 40 squares away: fade 1.0, crown 0.0, flag 0, unchanged
for 120 frames, and the trees west of the player 17 squares out in `D_beside_far` kept the crown value of the last frame they were drawn in).
Nothing resets the numbers: not a teleport, a level change, a zoom change, a window resize or a pause.

### The trigger

**TF3. The flag.** On every frame in which a tree is drawn, it is flagged when the camera character has a square **and** the screen box of
TF4 holds **and** at least one of: (a) the aim key is down; (b) the character is in a vehicle; (c) the tree's square x is not less than the floor
of the character's x **and** its square y is not less than the floor of the character's y. The test uses the character's real position
(floats), nothing else: not the level (a tree below a player on a roof fades the same), the facing, the room the character stands in, the
cut-away state, other players, or the number of squares between. There is **no memory and no dead band**: with the tree at square (fx, fy + 3) it
is flagged at x = fx + 0.02, fx + 0.98 and fx - 0.02, and not flagged at fx + 1.02; the same on y. With the aim key down or in a vehicle,
trees on every side are flagged, behind the player too. Source: oracle (`tf_trace2.lua` section C: flag read at each frame, trees at (fx, fy + 3)
and (fx + 3, fy); section A: aim key, trees north-west and north-east flagged, fade 1.00 to 0.05; `tf_trace3.lua` A: in a vehicle three
trees on the other sides flagged and faded in 20 frames at the double step). Earlier grids `r_tf_ord`, `r_tf_xxl`: tree squares at offsets -6 to 9 on
both axes: faded only for x and y at least 0 (`render.edges.tree.001`).

**TF4. The screen box.** A tree is flagged only when the screen place of its square lies inside a box round the window's middle, in **world
units** (the same units whatever the zoom). With `u = 64 ((x - y) - (px - py))` (the tree's square x, y as integers, the character's float place
(px, py)) and `v = 32 ((x + y) - (px + py)) - 192 (z - pz) + 56` (the 56 is the player's offset below the window's middle): **flagged only if
`-1088 < u < 1088` and `-1088 < v < 1216`** (1,088 is the half width of the see-through picture's rectangle, 1,024, plus 64; 1,216 is 1,024 plus 192).
So a tree 17 or more squares to the side (in `x - y`) is never flagged, however much of it shows in a wide view, and **that is why the XXL tree
21 squares east on the player's row stays whole** (`u = 1,344`) while one 9 squares east is faded in the part the picture covers. Source: oracle, the
flag read at each frame with the aim key held (so only the box decides), trees along the four axes of the screen and the diagonals at zooms 1, 1.5,
2 and 2.5 (`tf_trace3.lua` G, the player at 10628.453, 9278.501): on the positive `u` side 16 squares east flagged (`u` = 1,027) and 17 not (1,091) at all four
zooms; 17 squares south or west flagged (`u` = -1,085); on the south-east diagonal 18 flagged (`v` = 1,177) and 20 not (1,305); north-west diagonal trees are
flagged exactly while they are drawn (TF2: 10 to 14 squares at zoom 2.5, 10 and 12 at zoom 2). Not reached by the runs: the negative end of `u`
(beyond 17 squares) and of `v`: source only, taken as symmetric. The earlier pictures that looked like an unflagged tree 12 squares east (the scenes `r_tf_box*`)
were flagged trees whose pixels lie outside the see-through picture (TF5): the flag is on the tree's own number, not on the picture.

**TF5. The see-through picture.** The stock draws `mask_transparency_player.png` once per frame, at twice its size (2,048 by 2,048
units), **centred on the middle of the window** (width over 2 and height over 2; not on the player's feet, which are 56 pixels lower) and
moved by the whole-number part of the camera's aim pan (source only). It is read with a **bilinear filter and an alpha test of 0.1**: a window
pixel is inside the zone when the weighted share of set texels at its middle is above 0.1 (its own texel, weight about 0.56, or one side
neighbour, 0.19, is enough; a corner neighbour alone, 0.06, is not), so the zone is the set texels dilated by about half a texel. **The zone is fixed in world
units**: a window pixel at `(x, y)` is read at picture position `((x + 0.5 - width/2) zoom / 2 + 512, (y + 0.5 - height/2) zoom / 2 + 512)`:
it covers 828 units each side of the middle across and 456 up and down whatever the zoom factor, so at zoom 2.5 it covers 331 by 182 window
pixels each side and at zoom 0.5 more than the window. While the aim key is down a second picture, `mask_transparency_cursor.png`, is
drawn at twice its size (1,024 by 1,024 units) centred on the aiming cursor, and a pixel is in the zone when it is in either (source only).
Source: oracle. `check_tree_mask.py` on `r_tf_ord` (zoom 1; ordinary trees at 18 places; pixels two or more from the sprite's edge and not under
another object): of **48,235 pixels clearly faded (alpha 0.02 to 0.3) or clearly whole (over 0.7), 0.9988 agree with the prediction**; with the picture
read by nearest 0.9404, moved one pixel 0.986 to 0.990, two pixels 0.978 (a clear peak at the predicted place); at the two places on the zone's edge,
(9, 0) and (9, 1) squares, where a third of the tree's pixels are in the zone, 1.000 and 0.978 agree. Scale: `fit_tree_mask_scale.py` over
the ordinary trees of `r_tf_maskz050`, `r_tf_maskz075`, `r_tf_maskz125`, `r_tf_zoomedge150`, `_200`, `_250` and `r_tf_boxfine`: the best scale is the zoom
factor at every zoom (agreement 1.000, 1.000, 0.999, 0.897, 0.841 and 0.861 at 0.5, 0.75, 1.25, 1.5, 2 and 2.5 against 0.70, 0.96, 0.999, 0.51, 0.37
and 0.43 with the picture fixed in window pixels; the lower values at the large zooms are pixels that mix several picture texels), and a vertical shift of the
picture's middle by 20 units either way lowers the agreement at zooms 1, 1.5, 2 and 2.5 (0.993 to 0.933 or 0.953, 0.897 to 0.803 or 0.844, 0.841 to 0.775 or 0.813, 0.851 to 0.793 or 0.824).

**TF6. The per-pixel rule.** A tree that is flagged, or whose fade value is below its goal (it is fading back in), is drawn in two parts by
the zone: window pixels **inside** it get the fade value as alpha and the dark outline of TF12 on top; pixels **outside** are drawn whole. A
tree that is not flagged and has fade value 1 is drawn whole everywhere with no outline. So a tree can be faded in one part and whole in another;
it can also be flagged, at fade value 0.05, and entirely outside the zone (it shows whole, but the first pixel the zone reaches is at 0.05, at
once). The two parts meet pixel by pixel on the picture's own speckle (a coarse random dither of 2 by 2 unit cells): no ramp, no blend, no
ordered pattern. Source: oracle (as TF5).

**TF7. Aiming and the pan.** While the aim key is down the second picture (the cursor's, TF5) joins the zone; the camera's aim pan moves the
see-through picture by its whole-number part so that it stays on the character, and the flag box moves with it. Source only: none of this was
measured (the oracle's hidden player cannot aim in the screen scenes; the solo traces read the flag, not the zone). The flag itself under aiming
is measured (TF3).

### Values over time

**TF8. The step.** On each frame in which a tree is drawn, the tree's fade value (and its crown value, TF9) moves toward its goal by
`0.045 x m`, with `m` the game's 30-frame multiplier (`getGameTime():getThirtyFPSMultiplier()`: measured 0.5000 at about 60 frames a second and game-speed
multiplier 1, and proportional to the game-speed multiplier; its dependence on the frame time is the game's smoothed frame-time rule, 30 times the
frame time in seconds, `time-and-determinism.md`, not remeasured here) and by **`0.09 x m` while the camera character is in a vehicle**. At speed 1 the fade value moves 1.35 per second
whatever the frame rate: a full fade, 1 to 0.05, takes `0.95 / 1.35 = 0.70` s (43 frames at 60 frames a second, the last step cut short). The step
is **linear and the same in both directions**; there is no easing, no delay and no dead time. **The pause does not stop it**: the game's
multiplier is not zeroed by the pause (it reads 0.8 and `m` 0.5 throughout), the tree's number kept moving at the full step through 90 frames
of a paused game (`tf_trace3.lua` B). Source: oracle, the tree's own numbers at every frame: step 0.022500 at `m` 0.5 (the ratio of the step to
`0.045 m` is 1.000 over the whole steps of every fade of the traces), 0.01125 at `m` 0.25, 0.045 at `m` 1.0 and 0.1125 at `m` 2.5 (game-speed
multipliers 0.5, 2 and 5 set from Lua), 0.045 at `m` 0.5 in a vehicle (ratio 2.000), both directions; `tf_trace.lua`, `tf_trace2.lua`, `tf_trace3.lua`.
(`UIManager.getSpeedControls():SetCurrentGameSpeed(n)` changes the speed index and not the multiplier in a script-driven game, Q214: the multiplier
that counts is the game's own, set by the speed buttons and by the fast-forward of a server.)

**TF9. Goals and bounds.** A flagged tree's fade value goes down to **0.05** and stays; an unflagged tree's goes up to the tree's target
alpha and stays: 1 for a tree that does not stand on a square that covers the character (the cut-away rules of `cutaway.md`: such a square
gives the tree a target below 1, TF17). The last step is cut to land on the goal: a fade from 1 takes 42 whole steps and a short 43rd. The crown value of a tall tree moves by the same step toward 0 while the tree is cut
(TF13) and toward the target alpha otherwise. Source: oracle (every trace: minimum exactly 0.0500000, maximum 1.000000; `A_exit` in a vehicle:
crown 0.0225 to 1.0 at the normal step).

**TF10. When the numbers move.** Only in the drawing of the tree: the flag, the fade value and the crown value of a tree that is not drawn this
frame are not touched (TF2). A tree drawn again after a long absence continues from its numbers. A tree whose flag turns off keeps being drawn in
two parts until its fade value is back at 1 (TF6). Source: oracle (`F_far`, `D_beside_far`, `B_leave`: the trees that left the window kept their numbers).

**TF11. A new tree appears by a fade-in; a recycled one does not.** A tree object **made new** has fade value 1 and crown value 0. Its crown value
goes up by the step each frame it is drawn until it is 1 (0.0225 after the first frame at `m` 0.5, 1.0000 after 44 frames: 0.73 s), and **while the
crown value is below 1 the whole tree is drawn at the lower of the crown value and the fade value, everywhere (also outside the zone), with
no outline.** A flagged new tree is therefore drawn at the crown value for the first 22 frames (the two meet) and at the fade value after. A tree
object that the game **recycles** (the pool that unloaded chunks give their trees back to) starts with both values at 1: the six natural trees of a chunk that was unloaded (the player 850 squares away for 300 frames) and loaded again showed fade 1.0 and crown 1.0 at once (`tf_trace3.lua` F), so trees of reloaded chunks do not fade in, and the first-ever load of a world (the pool empty, every object new) is the case that does (source only; no run starts early enough to see it).
Source: oracle (`A_new`: five trees made at once: crown 0.0225, 0.0450, 0.0675 ... 1.0000; `tf_trace3.lua` F for the recycled trees).

### Drawing

**TF12. What a tree looks like.** With `f` the fade value, `c` the crown value, the tree's picture (its base sprite and the leaf sprite
attached to it, drawn together, both at the same alpha):
- `c = 1`, not flagged, `f = 1`: drawn whole; no outline.
- `c = 1` and (flagged or `f < 1`): inside the zone the picture is drawn at alpha **`f`** and the dark one-pixel outline of E5 over it at
  **full strength (0.8 of grey 0.1) whatever `f` is**; outside the zone the picture is drawn whole. The outline stays at full strength for
  the whole fade-out and the whole fade-in and **vanishes in the one frame in which `f` reaches 1**. The outline comes from the leaf
  picture only (E6 d, edges-and-shadows.md); its strength is the shader's own constant (the file `media/shaders/vboRenderer_Tree.frag`, class A, does not read the
  tree's alpha).
- `c < 1`: the picture is drawn at alpha `min(c, f)` everywhere, with no zone split and **no outline** (the alpha is measured, TF15; that the outline is
  absent in this state is source only).
Source: oracle. `r_tf_slow` (slow motion 1/64, so the fade value is frozen part way; the tree's own numbers read at every frame and at the grab):
the alpha of the tree's pixels inside the zone, in the lit rows, against the number at the instant of the picture: fade-out 0.867/0.842,
0.696/0.673, 0.519/0.501, 0.342/0.329, 0.168/0.161, 0.061/0.050; fade-in 0.216/0.210, 0.382/0.372, 0.560/0.544, 0.738/0.716, 0.911/0.883,
1.004/1.000 (picture alpha / number: a constant +0.006 to +0.025 of the estimate, a linear blend). The outline: mean error of the model
"outline at full strength" 7.3, 6.2, 5.2, 4.7, 4.7, 5.5 against "no outline" 13.7, 22.7, 32.7, 42.8, 52.7, 59.7 and "outline scaled by `f`" 7.9, 10.6,
17.7, 29.1, 44.2, 56.7, at `f` 0.84 down to 0.05, and the same order fading in; at `f = 1` no outline fits (7.9 against 10.8).

**TF13. When a tall tree is cut.** For a tree whose sprite name contains `XL` (JUMBOXL and JUMBOXXL: 213 of the 421; **not** the JUMBO pictures, whose
frame is 384 by 512, and not the ordinary trees) the crown value has a second goal: while the tree is **cut** it falls to 0 by the step (TF8),
otherwise it rises to the target alpha. A tall tree is cut on a frame in which it is drawn when one of these holds:
(a) **near a building, outside it:** the character is not in a room, **at least one room of the map lies within 20 squares of it** (the 40 by 40
square round its floor place meets a room; the count is refreshed about once a second: every 30 units of `m`) and the tree's square is within **9
squares** of the character (`(x - px)^2 + (y - py)^2 <= 81` with the square's integer x, y and the character's float place). Measured at
distances 3.0, 6.0, 7.5, 8.5, 8.51, 8.75, 8.86 (cut) and 9.19, 9.30, 9.51, 10.5, 11.5, 12.0 (not cut), on both sides of the character; one tree
at 9.19 on the north-west was found cut and may have been left out of the drawing (not settled);
(b) **inside a room** (the character's square has a room): the tree's square x is not less than the x of the room's bounding box **and** its y is not less than the box's y, **and** either its square is within 8 squares of the box's far corner (x up to the box's right edge plus 8 and y up to its bottom edge plus 8) or within 24 squares of the character. Measured in the living room at (10692..10700, 9381..9387) with the character at (10697.5, 9383.5): nine trees with x and y at or past the box's origin were cut at distances 2.1, 3.5, 4.5, 7.1, 7.5, 7.5, 11.5, 15.5 and 16.5, and **four trees north or west of the box's origin (x 10691, or y 9377, 9379, 9380) at distances 4.5 to 9.2 were not cut** (`tf_trace3.lua` E);
(c) **aiming:** the aim key is down and the tree's square is **in the character's sight** (the can-see state of the vision cone, vision.md V15), or the
count of seen squares among the tree's own and the 8 round it is 4 or more (source); measured with no room within 20 squares (rooms 0): aiming south-east cut the trees 4 squares south-east
and 7 east-north-east and left the two behind; aiming north-west cut the two on that side and returned the other two to 1;
(d) **in a vehicle:** the tree is cut when it is within 22 squares and at most 100 degrees from the vehicle's heading, or within 64 squares and at
most 30 degrees (squared distances 484 and 4,096; the heading is reversed when the vehicle goes backwards at more than 1 unit of speed) (one case
measured: heading north, a tree 5.7 squares to the north-west: cut, crown value falling 0.045 a frame).
`tf_trace2.lua` D and `tf_trace3.lua` D, C, A, E; source for the shape of (b) to (d). A tall tree anywhere else is not cut.

**TF14. What a cut looks like.** While the crown value is below 1 and the tree is cut (or has just been), a tall tree whose sprite has a trunk piece and
a crown piece (the pictures `_0` to `_5` of a deciduous kind, `_0` and `_1` of an evergreen one) is not drawn as one picture: it is drawn as its
**trunk piece** (the pictures `_12` for `_0`, `_13` for `_1`, `_14` for the others) at alpha 1 through the zone and outline rules of TF12, and its **crown piece**
(`_6` to `_11`, the picture number plus 6) at alpha `min(c, f)` everywhere with no outline; the leaf sprite attached to the tree has its two pieces
the same way. At rest next to a house the player sees the trunk (and, for an XXL tree, only its lowest 220 units: rows 785 to 1,012 of the 1,024-unit
frame) and no crown, with no outline on the crown. Source: oracle for the end state (the first pass E6 c: rows above 804 of 1,024 not drawn,
31 places, 0.97 to 0.98 per place; `check_tree_fade.py`), class E for the piece names. The earlier ellipse of E6 c (centre (75, 25), 880 by 440
units) was the circle of TF13 a seen through the projection: **do not use it**.

**TF15. The end of a cut.** When the cut ends (the character walks out of the circle, leaves the room, stops aiming) the tree is **not drawn as pieces
any more from that frame on**: it is drawn as the **whole picture at alpha `min(c, f)`**, with `c` the crown value at that moment (0 when the cut had
run to its end), rising by the step. So **the trunk, which was at alpha 1 during the cut, drops to `c` in the frame the cut ends and the whole
tree fades in over 0.73 s**; trunk and crown have the same alpha all the way. Source: oracle, pixels, `r_tf_slowcut` (slow motion 1/64; an XL tree
beside a house; the player walks 6 squares away; the tree's crown value read at the picture): alpha of the trunk rows / of the crown rows against the whole tree
at the end: 0.159/0.159 (crown value 0.161), 0.330/0.330 (0.326), 0.493/0.493 (0.489), 0.663/0.664 (0.657), 0.826/0.827 (0.819), 1.000/1.000 (0.989):
**equal to each other and to the crown value within 1 percent**. (The first shot of that scene was taken while the zoom was still settling and is
not counted.)

**TF16. In a vehicle.** The step doubles (TF8) and every tree on every side is flagged inside the box (TF3 b); a tall tree is cut by the angle rule (TF13 d).

### Interactions that are not the fade

**TF17. A tree on a square that covers the character.** A tree on the character's own square (and, by the cut-away rules of `cutaway.md`, the other
squares that cover it) has its target alpha set below 1 (0.66 measured for a tall tree on the character's own square; the cause, the list of squares that cover the
character, is source), and the crown value rises no higher than the target: the tree is then drawn at `min(c, f)` everywhere with no outline (TF12, third case): a tall tree beside the player turns
to 0.66 at once (the crown value is cut to the target in one frame, no step) and back to 1.00 at the normal step when the player steps off
(`B_leave`, `B_return` of `tf_trace.lua`: crown 1.0 to 0.66 in 3 frames, 0.6825 to 1.0 on the way back).

**TF18. The fade is not Lua-visible.** The Lua API of the stock gives nothing of these numbers (no accessor); a script sees a tree's `getAlpha`
of 1 (the object's own alpha, not the fade value). Picking (chopping, clicking) uses the tree's pictures whatever the fade: a faded tree is clicked
on its whole picture (source).

## Other cut-out rules that touch trees or share the picture

The walls, doors, windows, furniture and roofs that fade near the player are specified in `cutaway.md` and listed with their quirks in `cutout-audit.md`; none of
them uses the see-through picture of TF5. What they share with this file: (a) the **target alpha** of an object that covers the character (TF17) reaches
a tree only on the squares that list names; (b) the picking of a tree and of every object ignores the fade (TF18); (c) the **fade step differs by object**:
trees 0.045 `m` both ways, windows and furniture 0.07 `m` up and 0.02 `m` down (`cutaway.md` C16, `draw-order.md` A2); (d) the stock's older renderer (reachable by a debug
key) has its own tree numbers and is not the pinned game's picture: nothing here describes it. Source: class E (the paths of the provenance entry).

## Quirks (rows of `docs/parity/fixes.md`; the faithful profiles reproduce each, `clean` does what is built before)

Each row: the stock's behaviour, where a player sees it, what `clean` does. The rows are Q260 to Q271 of `docs/parity/fixes.md` (Q239 for split screen); the numbers 240 to 259 are left to the cutout audit.

| Id | What the stock does | Where it shows | `clean` |
|---|---|---|---|
| Q-T1 (Q260) | A tree object made new fades in from nothing over 0.73 s the first time it is drawn (TF11) | a chunk's trees at world start and wherever the game makes new objects | whole from the first frame |
| Q-T2 (Q261) | The faded part of a tree is the picture's dithered area on the screen, not the tree's: moving the camera over a flagged tree turns its pixels at once, pixel by pixel, no ramp (TF6) | walking toward a flagged tree whose crown is at the picture's edge | a smooth zone |
| Q-T3 (Q262) | The dark outline is at full strength through the whole fade-out and fade-in and ends in one frame (TF12) | the strokes float over the road while the crown is 0.05; on fade-in the outline vanishes in the last frame | outline follows the fade |
| Q-T4 (Q263) | The flag test uses the floor of the character's float place and nothing else: a step over a square line flips a tree; with the aim key down or in a vehicle every tree on the screen is flagged (TF3) | crossing a square line with a tree on it; aiming | a fade by distance |
| Q-T5 (Q264) | A tree 17 or more squares to the side (x minus y, 1,088 units) is never faded, however wide the view (TF4) | zoomed out to 2 or 2.5, a tree 17 squares to the side stays whole although it is inside the window | by the picture alone |
| Q-T6 (Q265) | A tall tree is cut to its trunk inside a circle of 9 squares of the character near a building, with the building's room count refreshed once a second (TF13 a) | walking round a house past a jumbo tree: the crown vanishes in a hard circle | smooth fade by distance |
| Q-T7 (Q266) | Inside a room a tall tree north or west of the room's bounding box is never cut, whatever its distance; aiming cuts only the tall trees in sight; driving cuts by an angle (TF13 b to d) | a jumbo tree beside the north wall of the house the player is in keeps its crown | symmetric |
| Q-T8 (Q267) | When the cut ends the trunk drops to the crown value and the whole tree fades in (TF15) | stepping out of a house with a jumbo tree beside it | trunk stays whole |
| Q-T9 (Q268) | A tall tree on the character's square is held at 0.66 and drawn at that alpha everywhere with no outline (TF17) | standing next to a jumbo tree's foot | drawn like any tree |
| Q-T10 (Q269) | The pause does not stop the fade (TF8) | opening the menu while a tree fades | frozen |
| Q-T11 (Q270) | A tree that is not drawn keeps its numbers: leaving a faded tree off screen and returning shows it still faded until it is drawn, then fading in (TF2, TF10) | scrolling back | reset by the position |
| Q-T12 (Q271) | A tree whose square is off the window by more than the margins is not drawn at all although its crown may be on screen (source only: TF2) | the left and right edges of the window | drawn whole |
| Q-T13 (Q239) | With split screen both players share each tree's numbers (source only) | two local players | per-player state |

## Open

1. The negative ends of TF4's box, the sides and bottom margins of TF2: source only (the runs reached only the positive ends and the top margin).
2. TF7: the cursor's picture while aiming and the aim pan's shift of the picture: source only (needs an aiming run with a visible player and a
   picture of the frame).
3. TF13 (d): one case measured (heading north, tree to the north-west); the 22-square and 64-square rules and the reversing case are source.
4. The first load of a world: new objects fade in (TF11, source); a recycled object does not (measured).
5. The outline's absence while the crown value is below 1 (TF12, TF14).
6. Split screen and a second local player: source only. No remote player's position enters any rule here: the flag reads the camera character of
   the local viewport only (source).
7. Frame-rate dependence of `m` at other frame rates than 60: by the game's frame-time rule (time-and-determinism.md), not remeasured with trees.

## Harness

`tests/oracle/render/treefade/tf_trace.lua`, `tf_trace2.lua`, `tf_trace3.lua` (solo client, per-frame state; start with
`tools/oracle/client_motion.py --debug`), `tf_report.py`; `tests/oracle/render/check_tree_mask.py`, `fit_tree_mask_scale.py`,
`check_tree_slow.py`, `check_tree_fade.py`; scenes `r_tf_*` of `tools/oracle/screen_scenes/make_render_scenes.py`; goldens `tf-grid-1`,
`tf-conf-2`, `tf-conf-5`, `discarded/tf-conf-4` and `discarded/tf-conf-6` (a failed zoom or camera-still check of one shot, the rest valid),
`.local/motion/tf*`. Our renderer: `check_tree_mask.py` on our frames (agreement at least 0.99 at zoom 1), the replay of a `tf_trace` as
the clock of the fade systems (equal to 1e-5), `check_tree_slow.py` on `r_tf_slow` frames (alpha equal to the fade value within 0.03).
