# Visibility: which squares and levels are drawn

Ledger ids: render.visibility.levels.001, render.visibility.building.001, render.visibility.cutaway.001,
render.visibility.cone.001
Tier: exact for the numbers listed as measured; the cone is measured as a geometry, the building rules as observed
outcomes (screenshots plus the game's own object listings), the rest source only
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

## Behaviour

The client draws the squares of the loaded map that fall on screen. Which levels it draws, whether a building shows its
roof and upper floors, which of its walls are cut down, and which squares are black or dark depend on where the player
stands. This first pass specifies what the controlled scenes show (a house entered from its doorway; the same house
from outside; a flat roof on level 1) and the geometry of the player's field of view. Provenance:
`spec/PROVENANCE.md`, entry `spec/render/visibility.md`.

Per-square flags the game reports for the player (field `visibility.squares[].flags` of the sidecars): 1 exists,
2 can see (inside the field of view and not blocked), 4 could see (not blocked), 8 seen before, 16 outside (no room
roofing it), 32 has a room.

## Inputs

The player's square and level, whether that square is outside or in a room, the player's facing, the buildings on the
loaded map and their levels, the sprite flags (`cutN`, `cutW`, and the flags in `spec/data/tile-definitions.md`).

## Outputs

The set of squares and objects drawn, with alpha (rule A in `spec/render/draw-order.md`) and which squares are dark.

## Rules

**Levels**

L1. A player on level z sees the squares of levels 0 to z drawn; squares of levels above z are drawn only as part of a
    building that is not collapsed (rule B1). Standing on a flat roof on level 1 (`r_roof_z1`), the ground level 0
    below is drawn (the street, fences and trees below), the roof's own level 1 is drawn and the picture is centred on
    the player's level (the camera uses the player's z, projection C1), so the ground is 192 units lower on screen per
    level. Source: oracle, rend-g3 `r_roof_z1` (picture and `check_projection.py`). Negative levels (basements):
    source only (a player below ground sees only levels from the player's level down to the lowest; not measured).

**Buildings**

B1. A building is "collapsed" for the player when the player's square is not outside (flag 16 absent, the square has a
    room), or the player is looking through a window of it (source only). A collapsed building draws nothing above
    the player's level: no roof, no upper floors. Measured: in `r_indoor_full` the player stands in a room of the house at
    (10697, 9383) level 0, the house shows no roof and no level 1; the roof sprites in the object listing have alpha
    target 0.05 (rule A1); the sprites of its walls, furniture and floor on level 0 are all drawn. The same house from
    outside (`r_house_out`) and from the doorway square (`r_doorway`, a square with flag 16 set, which counts as
    outside) is drawn whole with its roof. Source: oracle, rend-g3.
B2. Cut-away walls. When a building is collapsed and the player is inside a room, the walls of that room that stand
    between the camera and the player (the walls on the south and the east sides of the room, which are the lower-left and
    lower-right edges on screen) are drawn cut down to a low stub, and the walls on the north and west sides (upper-left
    and upper-right edges) stay at full height; the front walls of a neighbouring room that do not hide the player's
    room stay at full height too (the siding wall of the next room to the east in the picture). A door or a window in a cut wall is drawn at target alpha 0.4, or 0 if the player has not seen that door
    or window (the squares next to it were never in view). Measured: picture `r_indoor_full` (lighting off, so the
    cutaway shows in every wall) and the target 0.4 on the door and door frame of the east wall in `r_indoor`.
    **Superseded for the selection and the drawing by `spec/render/cutaway.md` (C1 to C14: exact per-square flags, 356 of 356 inside and 540 of 540 outside in the oracle).**
    The sentence above states the picture only: the cut wall is a low band with end posts, the walls on the north and west sides of the seen rooms
    stay whole because the rule cuts walls whose six squares behind them hold a seen room, i.e. the walls that stand between the camera and the room.
B3. Standing on a square outside the building next to its wall (the doorway) does not cut any wall; the interior stays
    hidden from outside by the walls and roof as for any outside view. Source: oracle, `r_doorway`.
    Refined by `cutaway.md` C6, C7: a player outside every room collapses the buildings in front of him (south and east) and every wall of them is cut;
    a building behind or beside him stays whole with its roof (the doorway of `r_doorway`: no building is in front).

**Field of view (the black and dark areas)**

F1. The player sees the squares inside a cone of about 150 degrees (74 to 75 degrees either side of the facing
    direction) at any distance with an unobstructed line, and also the squares within about 3.2 to 3.5 tiles in every
    direction (flag 2). Measured in the open (`r_light_N`, `r_light_W`, rend-g3): all 343 squares between 3.5 and 14
    tiles away with an angle to the facing of up to 72.9 degrees are visible, all squares beyond 74.74 degrees are not,
    and within 3.16 tiles every square is visible (the nearest square beyond is 3.61 tiles away). The facing is the
    player's direction (N, E, S, W; north is minus y); with the facings measured the cone is symmetric about the axis.
    The exact threshold angle (between 72.9 and 74.7) and the near radius (between 3.16 and 3.61) depend on the
    player's traits and tiredness (source only: the cone and hearing radius are adjusted by them); the values here are
    for the default scene player (the admin account of the scenes, no traits). Source: oracle (`visibility` listing of
    `r_light_*`, analysis in the roadmap log); the dependence on traits is source only.
F2. A square that is not in the cone but could be seen if the player turned (flag 4) is drawn darker (light about 0.5 to
    0.75 at the edge of the cone, falling to 0 in squares the player has never seen), and a square never seen
    is black. Lighting values are in `spec/render/lighting.md`.
F3. Chunks that are not loaded draw nothing: black. In `r_house_out` a block of squares beside the player is black because
    the chunk is not loaded (the player stands on a chunk border at x = 10704).

**Range**

R1. Squares whose sprite frame (128 by 256 pixels at zoom 1, projection rule S1) intersects the window are drawn; the
    visible range grows with the zoom factor (zoomed out 2.5 shows 2.5 times the width). The count of squares per
    level on screen is limited by the loaded area (a 13 by 13 chunk grid in the original); a renderer must load at
    least the squares whose frames intersect the window. Source: oracle for the first part (`r_cam`, `r_zoom`); the
    loaded-area size is source only.

## Ranges and edge cases

- The scene player is hidden (alpha 0, ghost mode) so the pictures contain no body; the cone is then the one of the
  hidden player's position and facing.
- Hour and weather: the scenes hold a clear sky at noon. Night and dusk need the climate override (see
  `spec/render/lighting.md`).
- A player standing in a doorway square counts as outside (B3). A player inside but looking out through a window:
  source only.

## Randomness

None.

## Lua-visible API

Class D names used by the oracle: `IsoGridSquare:isCanSee(playerIndex)`, `isCouldSee(playerIndex)`, `getSeen(playerIndex)`,
`isOutside()`, `getRoom()`, `getLightInfo(playerIndex)` (colour), `IsoPlayer:setDir(IsoDirections)`.

## Harness

Our renderer's version: the same scene files (`r_indoor_full`, `r_house_out`, `r_doorway`, `r_roof_z1`) rendered with
lighting off, compared with the golden screenshots by the tolerance metric of `draw-order.md` Harness 3 over the mask of
pixels outside the cutaway area; the per-square flags (cone) compared exactly with the golden `visibility` listing for
`r_light_*` (squares in the open). The cutaway region is compared as a set of cut walls (which wall sprites are drawn low),
as in `cutaway.md` (Harness).

## Note of the cutout audit (2026-11-08)

L1 and B1 above are the first pass: negative levels are drawn (unless the occlusion culling skips them), bridges and decks above level 0 are drawn or hidden by the orphan rule, and a building collapses because a line of squares from a point of interest hits it (or because of a peek), not because the player's square has a room; the player's own building is the case j = 0. Roofs of a collapsed building are not drawn except west-roof pieces on the player's level, which go to target 0.05. See `spec/render/cutout-audit.md` CO-L1 to CO-L9.
