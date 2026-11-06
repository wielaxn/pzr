# Navigation: the path a character is given

**Status: DRAFT, extended until the end of 2026-11-05 (spec writer).** Rules N1 to N15 (routes) are complete for what the oracle can reach (open items in Quirks and in the list at the end); rules N16 to N22 (how a zombie follows a route, stock client) are measured with the open items at the end. Working notes for whoever continues: `tests/oracle/zombies/NOTES.md`.

Ledger ids: sim.pathfinding.paths.001 (rules N1 to N15, `spec/ledger/gameplay.tsv`), sim.pathfinding.follow.001 (rules N16 on, how a zombie walks a route)          Tier: exact for the route rules (N1 to N15, the path finder is deterministic; two named exceptions in Quirks); statistical for how a zombie follows a route (N16 on)
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/navigation.md". Companions: [oracle-capabilities](oracle-capabilities.md) (what a server script can do), [scenario-format](scenario-format.md)
(the arena extension is defined below), [simulation-ownership](../protocol/simulation-ownership.md) (who moves zombies), `docs/design/native-subsystems.md` (the path finder is a closed native library).

## Behaviour

When a character (a zombie, a player, an animal) is told to go to a place, the game asks its path finder for a route. The path finder runs on its own thread, answers a few updates later, and the
character then follows the route. This spec is about the route: how long it is, where its corners are, which obstacles it goes round, which it goes through and what that costs it. It is measured on
the stock dedicated server (run in its debug mode, which lets a probe read the route's corner points) by asking for the route of a character that stands in a purpose-built arena, in a real building
of the map or in open ground, and reading the answer. The server never walks a zombie (the owner's client does), so *following* a route (speed, turning, breaking a door, climbing) is measured with the
stock client in rules N16 on; the routes are the same ones the owner's client asks for, because the same path finder is used (source only; the client walks the routes in N16 on that match the server's).

## Inputs

The squares of the arena (walls on square edges, blocked squares, doors, windows), the character kind (zombie or player), the start point (centre of a square) and the goal (centre of a
square). The path finder reads each square's obstacles from the world as they are when the route is asked for; objects added by a script a moment earlier are seen (measured: every arena of
the runs below was built by a script in the same update that asked for the route).

## Outputs

For each request: the result (a route was found, or the request failed, or start and goal are the same square), the number of server updates the answer took, the route's length from the character's
position to the goal, and **the route's corner points**: a list of (x, y, level, flag word), the first being the character's own square centre. The length is the sum of the straight pieces between
the corner points (a change of level adds nothing). The corner points can be read from a script only when the server runs in debug mode (a reflection helper reads the private route list; the route
object itself has no public reader). After a failed request the length and the corner points that can be read are left over from an earlier request and mean nothing.

## Rules

Evidence: 39 requests, one per case line of `tests/sim/cases/navigation/arena_*.jsonl` (12 open ground, 10 walls, 5 blocks, 12 rooms), measured in 2 server runs (24 cases) or 3 (15 cases) with identical
answers in every repeat (the first walls run lost nine cases to a full arena spot; the later runs remove the objects after each case); goldens `.local/golden/zombies/NAV_open|walls|blocks|rooms-*`. Checker: `python3 tests/oracle/sim/check_paths.py` (model `tests/oracle/sim/model_paths.py`).

- **N1 Open ground: the route is the straight line.** Starting at a square centre and ending at another with nothing between, the length is the straight distance to 0.001 for both a zombie and
  a player: 2.000, 8.000, 11.000, 11.314 (a diagonal of 8 squares), 11.402 (a shallow angle, 9 across and 7 down: the straight distance, not a stair-step) in 10 of 10 requests. Start and goal in
  the same square: the answer is "arrived" at once (length 0, two updates) in 2 of 2.
- **N2 The answer arrives three updates after the request** in 37 of 37 requests that were not the trivial one (zombie and player alike); the script polled once per server update. So the path
  finder's latency is a fixed small number of updates in a quiet world (one request in flight); the thread's busy time is not measured.
- **N3 Round an edge wall, a zombie's route is a shortest route of square-to-square steps.** With a straight wall of 3, 5, 7 or 9 edges between start and goal, a north-edge wall of 7, and an
  L-shaped wall, the zombie's length equals the shortest route made of steps to the eight neighbouring squares (1 for a straight step, the square root of 2 for a diagonal step), where a step is
  refused when it crosses a wall edge and a diagonal step is refused when a wall edge lies on either of the two ways round its corner (so a route never cuts across the tip of a wall), in 7 of
  7 requests with a wall: 7.657, 9.071, 11.071, 13.071, 11.071 (north wall), 10.657 (L). Model: `model_paths.octile`. The lengths are all of the form a + b times the square root of 2.
- **N4 A player's route round the same walls is shorter than the zombie's** and still longer than the zero-width shortest path: 7.434, 8.848, 10.472, 12.216 against the zombie's 7.657, 9.071,
  11.071, 13.071 (ratios 0.971, 0.975, 0.946, 0.935) and the zero-width bounds 6.723, 7.837, 9.251, 10.849. One of the player's routes (wall of 7 edges) equals the length of the polyline through the
  centres of the two squares beside the tip of the wall (5.5,1.5 and 6.5,1.5): 4.472 + 1 + 5 = 10.472. That was the only shape rule known for the player in the first pass; **answered in N11** (the player's route is the zombie's grid route with its corners smoothed once, 355 of 360 random routes exact).
- **N5 Blocked squares.** A single blocked square between start and goal: the zombie's length is 6.828 and equals the model of N3 (4 + 2 root 2). A gap of one square in a line of blocked squares is
  used: 6.000 for both kinds (straight through the gap). Two cases do **not** follow the model of N3 and are recorded as measured: a line of five blocked squares gave 9.071 (the model with
  "blocked squares do not stop a diagonal step" gives 8.485, the model with "they do" 9.657), and two blocked squares touching at one corner (a diagonal gap) gave 4.828, a route that avoids the
  gap (a model that allows the squeeze gives 3.414, a model that forbids a diagonal past one blocked square gives 5.414). The rule for a diagonal step past a blocked square was therefore unknown in the first pass; **answered in N9**: the blocked squares of those two arenas were full-square player-built thumpables, which a zombie
  steps past diagonally in two of the four directions (a quirk of that piece, N9), while every natural solid square forbids the diagonal step. Exact cases `nav.block.row.zombie` and `nav.block.diagonal_gap.zombie` hold the numbers.
- **N6 Player-built (thumpable) walls, doors and windows, in a sealed room 5 by 5.**

  | Opening in the west wall | Zombie | Player |
  |---|---|---|
  | none (sealed) | route found, 5.000 = straight through the wall | request fails |
  | closed door, not locked | 5.000 (through the door) | 5.000 |
  | open door | 5.000 | 5.000 |
  | closed locked door | 5.000 | 5.000 |
  | closed window | 5.828 | request fails |
  | closed door, from inside to outside | 5.000 | 5.000 |

  So (a) a zombie plans a route straight through a wall the player built (it will have to break it: thumping is the owner's, unmeasured), (b) doors, open, closed or locked, never lengthen a
  route for either kind, (c) a player's route never passes a wall or a closed window, (d) a zombie avoids a closed window by a little (0.828) and goes through a wall or a door instead.
  Cases `nav.room.*`. Walls of the map itself and windows as the map builds them were measured in N12: the windows of this table were bare sashes (an object with no wall tile and no hole), which neither kind crosses; a window as
  the map builds it is crossed by every zombie in every state and by the player only as a last resort.

Evidence of rules N7 to N15 (second pass, 2026-11-05): 5,589 route requests in 22 case files (`tests/sim/cases/navigation/arena_*.jsonl`, `map_*.jsonl`), each a golden `.local/golden/zombies/NAV2_<file>-*`, plus
exploration runs of the same builder; every case was repeated on a fresh server or a second arena with identical answers where noted. Checker: `python3 tests/oracle/sim/check_paths.py` (0 of 4,809 checked routes differ; the model is
`tests/oracle/sim/model_paths.py`, the measured tables `tests/oracle/sim/path_tables.json`). Square coordinates are whole numbers, a square's centre is at + 0.5.

- **N7 Corner points.** A route is a list of corner points that starts at the character's square centre and ends at the goal square's centre. Over the 5,556 routes found, 17,737 corner points: 17,104 have flag 0,
  **541 have flag 65536 and 92 have flag 8**. Flag 65536 is on the point where the route has just stepped across something that has to be opened, broken or climbed (a door in any state, a window, a window or door frame,
  a low or broken fence, a thumpable wall); the point before it is the centre of the square on the near side, the flagged point the centre of the square on the far side (door at the west edge of x = 4, going east: points
  3.5 and 4.5, the second flagged; going west, 4.5 then 3.5 flagged). Flag 8 is on the points where a detour round a vehicle leaves and rejoins the way (N12; all 92 are on vehicle routes). Every other corner point lies on a square centre, except the
  points round a vehicle. Points are placed only where the route turns: steps in a straight line are merged (10 across and 10 down is one piece).
- **N8 A straight run needs 0.3 of clear room on each side.** A run from one square centre to another is taken (the route is the one straight piece, length = distance) exactly when a box of half width 0.3 swept
  along it overlaps no solid square and comes no nearer than 0.3 to any edge wall (distance measured along either axis, the larger of the two offsets; touching at exactly 0.3 is clear). Measured with one obstacle:
  984 requests with one solid container near the line (13 offsets of the goal, every square of the box), 2,072 with one edge wall (north or west side of every square), 38 with the clearance tuned to 0.27 to 0.33:
  **3,094 of 3,094 equal the rule**, zombie and player alike. Blocked at the clearances 0.2700, 0.2780, 0.2862 and 0.2900 and clear at 0.3000 (five different shapes), 0.3007, 0.3100, 0.3125, 0.3182, 0.3245, 0.3335, so the half
  width lies in (0.290, 0.300] and 0.3 fits every row. A disc of any radius does not fit (2 contradictions at the best radius); the box does.
- **N9 A diagonal step needs both side squares free and the four edges at its corner clear.** A step from a square to a neighbour on the diagonal is allowed only if neither of the two squares that touch both of them holds a solid
  object (a container, a bed, a table, a wardrobe, a tree) and none of the four edges that meet at the corner they share carries a wall; otherwise the route goes round by the free sides (or farther). 256 arenas of one diagonal
  step (4 directions, 4 combinations of blocked side squares, 16 combinations of walls on the four edges), zombie and player: with walls only (64 combinations in each of 4 directions) the diagonal is used (1.414) in the one combination with no wall, and
  never otherwise, **128 of 128 routes agree in all four directions**; 24 requests with solid containers beside the step (one or both) all go round (2.000 with one blocked side, 6.000 with both); a bush beside the step does not stop it.
  **Exception, player-built full-square thumpable pieces** (the kind that blocks a whole square): for the player the rule above holds; for the zombie the diagonal step is allowed in two of the four directions when only
  one side square holds the piece (north-east when the piece is east of the start, south-west when it is south of the start) and the route of two pieces (both sides) is 5.414 in every direction (6.000 for the player). 384 routes; table in
  `path_tables.json` (`thump_block_corner`). This explains the two puzzling arenas of N5 (a row of five pieces: 9.071; two pieces touching at a corner: 4.828).
- **N10 The zombie's route is the straight run when it is clear, otherwise the shortest route of single steps to the eight neighbours** (1 for a straight step, 1.414 for a diagonal step, steps by N9, a step into a solid
  square or across an edge wall refused, the world outside the built block usable one square beyond it), with collinear steps merged into one piece. 120 random fields (8 to 26 solid squares and 6 to 20 runs of
  edge walls, three random start and goal pairs each): **360 of 360 zombie lengths equal the model to 0.002**, in an open field. Which of several routes of equal length is given is not fixed by this spec: the best order found
  (an A* search guided by the straight-line distance, equal-cost routes kept in the order found, neighbours tried by rows) reproduces 276 of the 293 corner lists of the random fields that are not a single run and 21 of 24 on arenas built to have two equal routes (a single solid square or a wall of three edges halfway; start and goal in eight directions, both ways: the three
  misses are the wall arenas where the start is west or north of the wall: the oracle goes round the south or east tip and the model round the north or west tip, while the reverse trips agree); the rest are other routes of the same length. Local search over the neighbour order and the tie rule found nothing better (297 of 317). It is in `model_paths.grid_route`. The first-pass numbers (N3) are this rule. One route in the town block of the stock map was longer than the rule (Quirks Q2).
- **N11 The player's route is the grid route of N10 smoothed once.** Take the corner points of the grid route; going along them, drop a corner when the run from the last kept point to the corner after it is clear by N8;
  start by trying the straight run from start to goal. 360 random routes: **355 equal** (0.002), the 5 others are 0.044, 0.157 and 0.178 (three times) longer or shorter than the model (the grid route had a tie broken the other way); no player route is shorter than the shortest
  polyline through square centres whose runs are all clear (0 of 360). The player's route is never longer than the zombie's (0 of 360 longer). So a player's route round a wall tip passes through the centres of the two squares beside the tip
  (N4: 4.472 + 1 + 5 = 10.472) and not through the zero-width bound.
- **N12 What a route crosses, avoids or cannot cross.** Measured with lines of one kind of piece across the straight way (half lengths 0 to 6, extra length of the detour 0.8 to 11), rooms with one opening, corridors that wind round a piece
  (extra length 4 to 26 in a loop, a hairpin and a spiral up to 40) and 22 real openings of the map (the same answers). A piece is *free* when the route goes through at the shortest length whatever the detour, *a cost c* when it goes
  through exactly when the detour is longer than c, *a last resort* when it is avoided at every detour measured but crossed in a room that has no other way, *blocked* when even then the request fails.

  | Piece | Zombie | Player |
  |---|---|---|
  | Door, any state: open, closed, locked, barricaded; also the frame alone | free | free |
  | Window as the map builds it (the wall tile with a hole and the window on it), closed, locked, smashed or barricaded | free | last resort (not crossed at a detour of 40) |
  | The same window open | free | **cost 20** (avoided at detour 18, crossed at 20) |
  | Window frame (the hole tile) with no window on it | free | last resort |
  | A window object alone on an edge (no hole tile, no wall) | blocked | blocked |
  | Low fence, broken low fence, low office partition | free | free |
  | Tall fence | blocked (a ring of tall fence: no route) | blocked |
  | Wall piece built by a player (thumpable) | **cost 20** | blocked (a ring of them: no route) |
  | Wall of the map | blocked | blocked |
  | Square with a solid container, furniture (bed, table, wardrobe), a tree that is solid | blocked | blocked |
  | Square with a bush or a small tree that is not solid | free | **cost 5** (avoided at detour 4.08, crossed at 5.88) |
  | Square with a farming plant | free | avoided up to a detour of 9.48 (the longest tried) |
  | Unlit campfire; flames; water floor | free | free |
  | Lit campfire | blocked | blocked |
  | Vehicle | avoided: the route runs round its body with corner points off the square centres | same |
  | Standing zombies, other players, fire | ignored (N14) | ignored |

  Cost 20 means: the route crosses the piece when the other way is at least 20 longer, and goes round when it is 18 or less longer (thump wall by the zombie: corridors of 5 to 19 squares round it are used, 21 to 27 are not,
  in 8 loop and 7 hairpin lengths used and 4 and 3 not; a room with a far door is gone round at every size to a detour of 19.4). Windows with their hole in the wall are crossed by the zombie in the sealed room and in every other test, locked or not.
  Vehicles (4 kinds, 2 facings, 14 straight ways each past the square (6, 6), 112 routes in `arena_vehicles`): the route runs along the vehicle's outline with its corner points off the square centres, about 0.3 outside the hull; the detour is 0 to 1.43 longer than the way
  without the vehicle. A car facing east on the square (6, 6): the way above runs along y = 5.0 to 5.07 from x = 3.5 to 8.5 and the way below along y = 6.93 to 7.0; facing north the points are (5.5, 3.35), (6.45, 3.52), (7.39, 3.69) at the north end and (4.61, 8.31), (5.55, 8.48),
  (6.5, 8.65) at the south end, so the parked vehicle stands a few degrees off its axis (the debug spawn places it so). The hull outline is not in the square list; it comes from the vehicle's own data (open: sim.nav.vehicle.001).
  Two readings need care. (1) A lit campfire is seen by the path finder only a few updates after it is lit (the first request in the same update still went through it; from 5 updates later it was blocked in 12 of 12). (2)
  A winding corridor of width one that fills 12 by 12 squares or more of the field arena gave the zombie the thump wall at a corridor length of 19 or 15, earlier than the 21 of the loops (Quirks Q3).
- **N13 Levels and stairs.** Routes between levels exist; the level of a corner point is the level the character stands on at that point, and the level changes at the stairs (stairs of 3 squares going up: the top square's own centre still reads the lower level and the next point reads the upper level). The length counts the flat distance only (7 squares up a stairs: 7.000). Tried at two stairs of the map (ground to upper floor and back, zombie and player; at one of them the player's way is 10 longer than the zombie's, 24.243 against 14.243, because it avoids a piece that the zombie crosses). A solid object on the square before the foot of the stairs makes the request fail (the zombie after 2 updates, the player after 3). 11 requests; no cost of
  stairs and no upper-level obstacle other than that was varied (open: sim.nav.levels.001).
- **N14 Characters and fire do not change a route.** Lines of 1, 3 and 7 standing zombies, of script-made players, of burning squares (two ways of lighting them) across the way: the route goes straight through them, zombie and player, 24 of 24
  requests (90 updates after they were placed).
- **N15 Limits, failures and time.**
  - *Distance:* there is none. Routes of 5 to 90 squares in a clear line, of 120 to 500, and of 700, 1,000, 2,000, 5,000, 10,000, 30,000 and 126,000 squares were all found, in 3 updates, the zombie's and the
    player's; the part over ground that is not loaded is a straight run (11 corner points for 30,000 squares, most of them round the buildings near the start).
  - *Answer time:* 3 updates for a found route (a single request) whatever the length; a request that fails is answered after 2 updates for a zombie and 3 for a player. With many requests at once the first 8 or so are
    answered at the third update and 4 more at each update after: 1 and 5 requests 3 updates, 10 requests 4, 20 requests 6, 40 requests 11, 80 requests 22 (the same at 30 and 80 squares).
  - *Failure cases:* the goal or the start on a solid square (container, big tree) fails (zombie and player); the goal on a bush or a water floor succeeds; the goal on a full-square thumpable succeeds for the zombie and
    fails for the player; a goal on a lit campfire succeeds for the zombie and fails for the player; a goal inside a ring of map wall or tall fence fails for both; inside a ring of thumpable wall it succeeds for the zombie (the
    route crosses the wall) and fails for the player; 20 requests.

### How a zombie follows a route (rules N16 on, stock client)

Evidence: client oracle runs of `tests/oracle/motion/zfollow.lua` and `zfollow_repath.lua` (stock client in its own solo world, silenced, scratch profile, the client lock; a zombie of the stock speed option 3 is
made 7 to 12 squares from the standing player in a built arena, made to notice it, and recorded at every update). Run A (`zfollow-20261105T202550Z-e04fa7`, valid, 0 Lua errors) and run B (`zfollow-20261105T211907Z-326c6c`; the runner flags it
invalid because the player died in its last trial, a re-path trial that is not used from it; every trial quoted from it ended before that) and run C (`zrepath-*`, valid). Positions are updated every 5 updates, so speeds are taken over one second or longer. The state names are those the game
reports for the zombie. Report: `python3 tests/oracle/motion/zfollow_report.py <run>/mod_output.jsonl`.

- **N16 A zombie walks a route at its ordinary walking speed and does not slow at a corner.** One shambler per trial: straight to the player 0.466 tiles per second (run B; 0.463 in run A; 18 one-second windows median 0.462, quartiles 0.459 and
  0.470); along a corridor of 15 squares with one right-angle corner 0.42 (run A) and 0.63 (run B), and the speed in the 3 squares before, around and after the corner 0.39, 0.44, 0.42 and 0.61, 0.65, 0.65; round the end of a wall 0.36 and 0.62.
  The zombies differ among themselves (0.35 to 0.65 among the shamblers on a route; the sprinter option gives 2.8, 4.4 and 3.9 before, at and after the same corner, 3.2 overall; the fast-shambler option 1.3, 1.6, 1.5, 1.4 overall); none of the three options
  slows at the corner. The state is `walk toward` on a clear straight line and `path find` on every route that has a turn or something to cross.
- **N17 A zombie does not open a closed door, and a lone zombie does not hit one.** A closed unlocked door and a locked one in a wall that spans the arena (so the door is the only way): the zombie walked to the door (to 0.3 short
  of it) and stood in the idle state for the whole trial, with a 0.25 s step of the walk state about every 10.4 s; the door stayed closed with health 500 and no thump target was ever set. Trials: stock option 40 s (closed, unlocked) and 150 s and 60 s (locked);
  cognition option 1 ("navigates and uses doors", read back as 1 in run C) 60 s and 60 s (closed), 120 s (locked); option 2, 40 s. 8 trials, 0 doors opened or hit. An open door is walked through without a pause. Whether more zombies together open or break a door is in [zombie-behaviour](zombie-behaviour.md) B5 (needs two thumpers for damage) and is not re-measured.
- **N18 A zombie breaks a closed window by hitting it, then climbs through; it climbs an open or broken one directly.** Window as the map builds it, the zombie arriving from the outside: closed 42.0 s of the hit state (glass health 50 to 0 as logged every 15 updates) then the climb
  through state 3.9 to 4.0 s; locked 40.1 s then 3.9 s (the lock changes nothing); open 4.0 s of the climb (after 5.4 s of path-find to the window); already smashed 4.0 s. The hit period is 40 to 42 s for 17 hits of 3 (about 2.5 s a hit; zombie-behaviour B5: window 3 per hit,
  2.67 s per thump). After the climb the zombie stands 1.2 squares beyond the window and lunges.
- **N19 A zombie hops a low fence, and goes round a tall one.** Low fence 4.33 s and broken low fence 4.37 s in the climb-over-fence state, after 3.2 to 6.0 s of path-find. A tall fence across the whole arena width (14 squares): the zombie went round its end (14.8 s of path-find, 9 squares
  of walking) and never climbed it; the path finder's rule N12 (tall fences are not crossed) is what the client's zombie obeys.
- **N20 With no route the zombie stands still and asks again about every 1.45 s.** In a ring of map wall (3 by 3) and in a ring of tall fence around the player the zombie did not move from where it was made (7 squares away): it alternated the path-find state for 0.52 s with the idle
  state for 0.4 to 1.07 s (mean 0.93), 30 times in 45 s, in both rings. In a ring of player-built thumpable wall (a route exists on the server, N12, at cost 20) the zombie walked to the wall (0.5 short of it) and did the same for 150 s (95 cycles; path-find 0.8 s, idle 0.7 s)
  without ever hitting the wall: **the client's zombie does not take the thumpable-wall route that the server's path finder gives** (open: QUESTIONS sim.nav.follow.thumpwall.001; the sandbox options named in zombie-behaviour B8 have not been varied).
- **N21 A target that moves out of reach is dropped at about 17 squares.** (Run A.) The player walked away in a straight line at 1.2 tiles per second (2.6 times the zombie's speed) in open ground: the zombie kept the target, with the target visible, to a distance of 16.9 squares; the target was gone at 17.8 squares
  (21 s after the start); the location was no longer known from 15.9 squares on. After the loss the zombie kept walking in the walk state in the old direction for the 20 s that were recorded (the distance still grew to 32 squares). The memory option is not involved (client-rates Z6: the target goes at
  1,000 updates when it is out of sight at 15 to 18 squares for every memory option).
- **N22 The route is asked for once and walked to its next corner; it is not renewed while the target moves.** Run C (`zrepath-20261105T214551Z-071f1f`, valid): while the player walked up and down at 1.2 tiles per second behind a wall, the zombie's path target changed at 561 of 561 updates in which
  the player moved and at none while it stood, but the remaining route length read from the zombie changes every 5 or 16 updates both with the target moving and still (so it is not a re-path signature). Run D (`zrepath2-20261105T235255Z-d49a7e`, valid, 0 Lua errors): a wall from row 1 to row 12, the zombie on the
  west side going round its north end, the player put on the west side far to the south after 300 + 7 j updates (j = 0 to 7), where the straight way from the zombie is clear: in **8 of 8 trials the zombie kept walking north to the end of the wall** (to the corner point of its route at row 0.5) for 50 to 293 updates (0.8 to 4.9 s,
  the distance still to go divided by its speed) and turned only there. So no timer renews the route (the longest wait seen is 4.9 s with the new target 8 squares off); the route is asked again when the zombie reaches the corner it was walking to. Zombies on a clear line walk straight at the target all the time (walk state, N16).
  Open: whether a long straight piece of a route is cut short by a timer (the pieces tried were 2 to 3 squares long).

### Source-only items from the first pass and what became of them

The first pass listed what the square list holds (solid object, edge walls, stairs of six kinds, low and tall fences, windows and doors, thumpable walls and whole-square pieces, a lit campfire, a farming plant, bent fences, a
cost of 5 for a tree or bush) from the source. The oracle has now confirmed, with the numbers of N12: the solid object (blocked), edge walls (blocked), the fences (low free, tall blocked), windows and doors (crossed, with the player's
extra cost), thumpable pieces (zombie cost 20), the lit campfire (blocked), the farming plant (player avoids), the cost 5 for the player on vegetation (the zombie pays nothing), stairs (N13). Not yet confirmed by the oracle: bent fences
(none found in the loaded area), the barricade of a window as a separate rule (a barricaded window is a window, N12), animals (open: sim.nav.animals.001), the cost of a stairs, and the
meaning of flag 8 beyond the vehicle detour.

## Quirks

Candidates, none registered as a bug (the owner decides whether to keep or fix them behind a switch, `docs/design/parity-policy.md`):

- **Q1 A full-square player-built thumpable piece lets a zombie step diagonally past it in two directions, and a natural solid square never does** (N9): the rule for a diagonal step differs by the kind of blocking object.
- **Q2 Some long routes come out longer than the rule, and which ones depends on where in the world the arena stands** (N10): the random field `nav.random.s1.013` (from (0, 2) to (13, 4)) is 22.899 at the town block (10626, 9412) and 17.828 (the rule) at the field (10584, 9264). Minimal arena: four obstacles (edge walls on the
  west side of (13, 4), (13, 5), (13, 6) and a solid square at (13, 3)) with the start moved along y = 2: of 27 arenas of 15 by 8 squares at 27 places of the field and the town (10 starts each), 6 gave a longer route for 1 to 6 of their starts (5 of 110 routes in the field arenas, 8 of 160 in the town arenas; the one measured at length is 1.07 longer), the others none. The same arena gave the same answer twice at the places repeated, also on a fresh server. At the town arena the anomaly follows the absolute place of the objects: with the whole pattern moved 1 or 2 squares west it is gone (30 of 30 routes follow the rule), moved 1 north or south it stays
  (starts 0 to 5) and moved 2 south it is gone; the goal at x = 10639 is the last column of a chunk, the way round runs in the next chunk (x = 10640). The places with the anomaly (arena corners (10616, 9266), (10618, 9266), (10628, 9282), (10626, 9412), (10620, 9404), (10622, 9406) (6 arenas)) do not
  share a chunk phase. The random-field golden is recorded where it gives the rule on all 360 routes (the field arena); a Rust path finder should match the length in about 95 percent of long routes and never be shorter than the rule. The cause is not found (sim.nav.townblock.001).
- **Q3 A thumpable wall is crossed by the zombie earlier in a large winding corridor, and how early depends on where the arena is** (N12): a spiral corridor of width one that fills 13 by 13 squares gives the zombie the thump wall at a corridor length of 15 when the
  arena's north-west corner is at (10584, 9264), 9265 or 9266, at 17 for 9267, at 21 (the rule, cost 20) for 9268 to 9270 and 9263, at 13 for (10585, 9288), and at 21 at the town arena (10626, 9412) and at (10520, 9516); a spiral filling 12 by 12 crosses at 19 at (10584, 9264) and at
  21 at the town arena; spirals of 7 to 11 squares cross at 21 everywhere tried. Loops, hairpins and rooms cross at 21 everywhere tried. 108 spiral cases, 6 places. The corner of the arena against the 8 by 8 chunk grid seems to decide (the early crossings are the arenas whose
  corner row is 0 to 3 squares past a chunk row), like Q2; the cause is not found (sim.nav.spiral.001). `arena_spiral` is recorded in the field arena (10584, 9264).
- **Q4 The zombie pays nothing for bushes and plants and the player pays 5 and more** (N12), and the zombie crosses windows the player will not.
- A zombie's route through a sealed player-built wall is the same length as through a door in the same wall when nothing else is open (N6); the planner then does not prefer the door, because crossing a door is free and a wall costs 20 only against a detour.

## Ranges and edge cases

Start equal to goal: arrived at once, length 0. Arenas of 14 squares (a block of 16 by 16 is checked clear), routes of up to 41 squares inside them, the spiral and loops up to 41, open ground to 126,000 squares (N15). The goal
or the start inside a solid square fails (N15). Squares one beyond the built block are usable (a route may leave the arena by one square; two beyond are not guaranteed clear). Upper levels were routed in real
buildings only (N13). Animals were not measured (the animals the probe could make had no definition and broke the server's update; QUESTIONS sim.nav.animals.001).

## Randomness

None: the same arena gave the same result, length and corner points in every repeat (the corner, random-field and opening arenas on two servers, the first runs of N1 to N6 three times; 0 differences except Q2), and a lit campfire and anything else
that the world updates only on its next update is seen a few updates after it is placed (N12).

## Lua-visible API

The characters' route requests, the route's length, corner points and result, and the construction of the pieces are done by the probes `tests/oracle/zombies/navlib.lua` and `tests/oracle/zombies/arena.lua` (call names are in those
files, not here). The engine side needs: ask for a route for a character from a place to a place at a level, answer "working", "found" or "failed" after the delays of N15, and give the route as the corner points of N7.

## Harness

Server side: `python3 tests/oracle/zombies/navgolden.py` starts one scratch stock server in debug mode behind the resource guard (`tests/oracle/zombies/navrun.py serve`), runs every file of `tests/sim/cases/navigation/` through
`tests/oracle/zombies/navq.py` with the builder `tests/oracle/zombies/navlib.lua` (finds a clear 16 by 16 outdoor block near the bot, builds the pieces, asks each route, reads length and corner points, removes the pieces
and tells the path finder the squares changed) and writes `.local/golden/zombies/NAV2_<file>-<run>/lines.jsonl`. The scenario line is `pzr-sim-scenario/1` with `setup.arena {size, walls [[x, y, "N"|"W"]], blocks [[x, y]], doors
[[x, y, "N"|"W", open, locked]], windows [[x, y, "N"|"W", state]], things [{kind, x, y, dir, ...}]}` (kinds in `navlib.lua`: wall, block, door, window, solid, bush, tree, bigtree, lowfence, tallfence, brokenfence, mapwall, mapwindow,
mapdoorframe, windowfull, doorfull, cubicle, water, fire, plant, campfire, campfire_lit, vehicle, zombie_at, player_at) or `setup.map {mods [{x, y, cls, north, op}], things}` for the map's own buildings in absolute
coordinates, and steps `{"op":"path","from":[x,y],"to":[x,y],"actor":"zombie"|"player","level":0,"to_level":1}`; `settle` (updates to wait after building) and `ticks` (updates to wait for the answer) are optional. The generator is
`tests/sim/gen_navigation.py` (with `gen_spiral.py`). Checker `python3 tests/oracle/sim/check_paths.py`; `python3 tests/oracle/sim/path_expectations.py learn` rewrites the measured tables after a deliberate change of a case file.
Tools that found the rules: `fit_random.py` (models against a random-field golden), `astar_fit.py` (tie order of the grid route), `tests/oracle/zombies/navmin.py` (shrinks an arena that a model gets wrong). Engine side: the
same lines on the Rust path finder once `pz-nav` exists; the comparison is exact for N7 to N15 except the two named ties (N10, N11) where the engine may differ in the choice among equal routes and must match the length of the
zombie's route (always) and of the player's (in 98 percent of random fields).

## Open items (2026-11-05, draft)

Each has a QUESTIONS entry (`spec/QUESTIONS.md`): the choice among routes of equal length and the player's 5 of 360 differing lengths (sim.nav.tiebreak.001); the one longer route in the town block (sim.nav.townblock.001); the thumpable wall crossed
early in a spiral corridor (sim.nav.spiral.001); the full-square thumpable's two diagonal directions (sim.nav.thumpblock.001); the shape of the route round a vehicle (sim.nav.vehicle.001); the cost of stairs and the six stairs kinds
(sim.nav.levels.001); animals (sim.nav.animals.001); costs above 40 for the player's closed window and the zombie's tall fence; the client's zombie not taking the thumpable-wall route (sim.nav.follow.thumpwall.001); doors that a zombie opens
(sim.nav.follow.door.001); the re-path period (sim.nav.follow.repath.001); the spread of route speeds (sim.nav.follow.speed.001).
