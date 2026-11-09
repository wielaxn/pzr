# Player collision: what stops the player, sliding, wall hits, bumping and pushing

Ledger ids: sim.player.collide.* (rows in `spec/ledger/player.tsv`, merged from the locomotion pass)          Tier: exact for the edge rules and the push law,
statistical for the fall chance of a bump
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-collision.md". Companions: [player-locomotion](player-locomotion.md) (how the step is made),
[movement-combat](movement-combat.md) (W1 to W5: the exact edge rules of the squares, which this file uses and does not repeat),
[client-rates](client-rates.md) (O1 to O4: stop distances, hops, the wall fall), [doors-windows](doors-windows.md), [zombie-behaviour](zombie-behaviour.md).

Written by a spec writer who read the decompiled source (class E) and then reproduced what the stock client can show (`tests/oracle/player/locomotion_collide.lua`).
Each rule says how it is known: **measured**, **data**, **earlier** (an existing spec's measured rule) or **source only**.

## Behaviour

The player is a point with a short "feeler", not a disc. Each update the engine adds the animation's step to the position, asks the grid of squares
whether the step crosses a blocked square edge (walls, windows, closed doors, solid and some see-through objects, deep water, the map border), cancels
the part of the step on the blocked axis (so the player slides along a wall on the other axis), and then pushes overlapping characters apart. Vehicles
are the only obstacles with a real shape: a polygon with a margin.

## Inputs

The step of the update (client-rates G1), the player's square and the eight squares around it (their edge flags, objects, doors, windows), the
characters and vehicles near, the gait (sprinting), the facing, the strength of the bump (Fitness, Strength, drunkenness, traits, torso pain).

## Rules: the square grid

- **PK1 Two tests per update, then axis cancel.** After the step is added, the engine tests (a) whether the new position lies in another square
  than the last position and the edge between the two is blocked, and (b) when it does not leave the square, whether a feeler point 0.5 tile ahead of
  the **current** position, along the unit vector of this update's step, lies in another square whose shared edge is blocked. A blocked test sets the
  collided flag of that side (north, south, west, east). If both an x side and a y side are blocked the test is repeated favouring each axis in turn;
  an axis that is blocked has its step cancelled (the new coordinate becomes the old one) so the other axis still moves: the player slides. Three passes
  run per update and alternate which axis is favoured update by update, and the result with the most movement left is kept. Source (the edge
  rules themselves are movement-combat W1 and W5, measured).
- **PK2 What blocks an edge.** The same relation as the reachability rules: a wall piece on the edge, a window (open or closed, for the walking
  player), a closed door across the edge (a door blocks only the crossing perpendicular to its own wall line; an open door does not), a solid square, a
  see-through solid square (glass wall, certain objects) unless a hoppable piece or window is adjacent to it, a square with the `water` flag unless the
  floor is over the water, a stair piece entered from the wrong side, the border of the loaded map, and (multiplayer) a safehouse the player may not
  enter. A stairway's own squares are walkable from their open ends. Data (the flags) and earlier W1 to W5; water and glass source only.
- **PK3 Stop distance = the feeler.** Because of PK1(b), a character that moves straight at a wall stops when its position is 0.5 tile
  times the cosine of the angle between the step and the wall normal away from the edge, plus up to one step. The measured stops of client-rates O4 are
  this: walking east/west/north/south against walls and furniture at 0.444 to 0.499 short (steps 0.036), running 0.30 to 0.35 short (the run
  drifts along the face so the step is not along the normal; the cosine is about 0.6 to 0.7), 0.14 short against one piece of furniture. **An
  implementation must store the last position, the step and the feeler and apply the rule per update, not a disc radius.** The new probes
  (marker PK3 in the Coverage ledger) measure the stop distance by lateral offset, gait and approach angle.
- **PK4 Sliding.** Because only the blocked axis is cancelled, a step at an angle to a wall keeps its component along the wall; at 45 degrees the player
  moves at 0.707 of its step along the wall. The slide ends when the along-wall axis is blocked too (corner) or the keys change. Source; measured
  by the angle probes (`wallA_*` tags, marker PK4).
- **PK5 Diagonal steps.** A step from one square to a diagonal neighbour (both coordinates change square in one update) is blocked when **any of the
  four edges around the 2 x 2 block is blocked or either of the two squares between them is solid or otherwise not enterable** (start to each between square and each
  between square to the target, by the edge rules of PK2), and also by a window pair across the diagonal. So a character cannot cut the corner of a wall,
  slip between two diagonal walls, or step diagonally past the end of a wall through the point where four squares meet: the wall end's edge is one
  of the four. Source (the diagonal test of the collide matrix); the matrix is what the per-update test of PK1 reads for a step into a diagonal square;
  measured by the corner probe (marker PK5: `corner_sw_*`, `corner_ne_*`).
- **PK6 No collision when on the floor.** A character lying on the ground (not "on floor" false), a ragdoll, one inside a vehicle, or in a state that
  ignores collisions between two squares (the climbing states between the hop's squares, the stairs' own entry) skips the grid test. Source only.
- **PK7 Hopping triggers.** A run or sprint (not a walk) into a hoppable edge (a low fence) with the other axis not blocked starts the climb-over-fence
  state when the hop is allowed and safe; the player must be moving roughly along the cardinal direction of the hop (the diagonal sectors NW, N, NE
  map to north for a north edge, and similarly), and a walking player never auto-hops (earlier O1: measured). A corner of two hoppable edges
  entered diagonally (SE) never hops. Source and earlier.
- **PK8 The collide-with-wall fall.** A **sprinting** local player whose step is blocked on one side while it faces exactly that cardinal direction
  (north, south, west or east: the 8-direction facing), against a wall (wall bits of the square), or against a closed door whose line is across the
  step, and who is not vaulting, enters the "collide with wall" state: movement is disabled, the facing is set to the blocked side, a flag stops a
  second trigger for 70 update-units, and the clip throws the character back about 1.07 tile and lays it down (earlier O4: 77 updates, then 113 updates of
  getting up, 3.2 s in all). Running and walking never trigger it; furniture and fences do not (they are not walls in this test). Source and earlier O4;
  the closed door case is new (marker PK8, `door_closed_sprint`).
- **PK9 Position correction, vehicles and the margin.** After PK1 the position is also resolved against vehicles on the same floor: each vehicle's
  floor polygon grown by 0.15 tile (0.15 minus 0.3 inside a garage-storage room) is an obstacle and the character is pushed to the nearest point at
  a distance of 0.3 tile (the character radius) from it, sliding along; on stairs the correction is skipped. Source only (**unconfirmed**; vehicles are
  not driven here). Cars stop a walking player at about 0.45 tile from the body (0.15 + 0.3) by that rule.

## Rules: characters against characters

- **PK10 Widths.** Each moving object has a width: player 0.24, zombie 0.3 (animals 0.24 unless set). Two characters are "touching" when the distance
  between their next positions is below the sum (0.54 for a player and a zombie, 0.48 for two players, 0.6 for two zombies) and their heights differ by
  at most 0.3. Source; **measured**: the stationary-zombie probe `zoverlap_*` (marker PK10).
- **PK11 Separation.** Every update, for each solid and pushable character, each character in its own square or in the eight squares around it that is not
  behind a blocked edge pushes it: its next position moves directly away from the other by `(sum of widths - distance) / 8` (so overlaps shrink by
  about an eighth per update per partner; the other one is moved by its own call). A character that is not solid (a ghost-mode player, a character lying on
  the floor, a zombie that is falling, down, getting up, fake-dead, sitting against a wall or in a ragdoll) neither pushes nor is pushed. A character is
  not pushable while it is in the hit-reaction or the swipe (melee swing) state (player), or thumping, attacking, eating a body or facing its
  target (zombie). A player standing still is not pushed by an attacking zombie. In multiplayer the local player is pushed only while it moves. Source;
  the `zoverlap` probe measures the per-update decay (marker PK11).
- **PK12 Bump on contact.** A player that touches another character (not a standing-still contact) bumps it when its `WalkSpeed` variable is above 0.2
  **and** it has been running or sprinting with the animation moving it for more than half a thirtieth of a second (the running-time counter adds the frame multiplier each update, so this is true from the first or second update of a run) and that character was not the last one it bumped.
  In multiplayer the bump of player by player needs the server option `PlayerBumpPlayer`. Spear-armed players sprinting for 70 update-units and
  facing away from the touched character (angle > 150 degrees) start a charge attack instead. Source only.
- **PK13 Does the bump make the player fall?** After the bump flag is set, the player "was bumped" when it is not on the floor and (it has a bumped
  character, or the last bump was less than 1.5 s before, or it is sprinting); then `n` (a counter of consecutive bumps) rises, and the chance
  of falling is one in `c` with `c = 10 - 3 n + Fitness + Strength - 2 x drunk moodle level - 5 (Clumsy) + 5 (Graceful) - 8 (Very Underweight) - 4
  (Underweight) - 8 (Obese) - 4 (Overweight) - (torso lower pain - 20) / 20`, clamped to 1 through 80, **and a sprinting player always falls**. A fall is the
  bumped state with the fall flag and the obstacle type "zombie". When the bump was not a "was bumped" the counter `n` resets to 0. The bump type
  (left or right stagger) is chosen by the side the other character is on relative to the facing; the bumped zombie gets the mirrored type, and
  "hit from behind" is set from the geometry. Source only; the sprint case is expected from `zbump_sprint` (marker PK13).
- **PK14 Zombies do not stop the player.** Because PK11 only pushes by an eighth of the overlap, a walking player is pushed back to the sum of the widths
  at 0.54 tile in a few updates and cannot walk through a zombie; but a running or sprinting player keeps moving into the overlap faster than it is
  pushed (step 0.07 to 0.09 against a push of at most 0.07 at an overlap of 0.54). Source; marker PK14 in the Coverage ledger.
- **PK15 The player blocks zombies the same way** (a zombie is pushed by the player by the same rule), except that a zombie in the attack, thump, eat or
  face-target state is not pushed by anyone, and a zombie that is pushed is moved within its next position only. Source only.

## Rules: placement and rounding

- **PK16 The grid square of a position is its floor** (`floor(x)`, `floor(y)`, `floor(z)`); the centre of a square is at +0.5. A position exactly on an
  edge belongs to the larger square. The position is a 32-bit float (client-rates G1). The player's square is recomputed after every update, and if no
  square exists there the previous square's centre is used. A spawn or a teleport puts the character at the square centre (+0.5, +0.5) if it was
  not on a square. Source and earlier G1.
- **PK17 The position update granularity** is the frame (60 per second by default); the server sees the position only through the client's reports
  every 0.2 to 0.8 s and applies it without checking collisions (movement-combat M1, [anti-cheat](../protocol/anti-cheat.md)). Earlier.

## Quirks

- Q-coll-1: the stop distance depends on the direction of the step, not on a fixed radius (PK3): a diagonal approach stops at 0.35 tile from the wall,
  a perpendicular approach at 0.5.
- Q-coll-2: a sprinting player always falls on contact with a zombie, whatever its skills (PK13).
- Q-coll-3: the closed door and the wall are the only things that make a sprinter fall at a hit; a fence is hopped or slid along (PK7, PK8).

## Randomness

The bump fall of a non-sprinting player is a one-in-c draw (PK13); the oracle can show the sprint certainty and the draw's rate only with many bumps
(not run). Everything else is exact.

## Lua-visible API

`IsoPlayer:isCollidedN/isCollidedS/isCollidedE/isCollidedW/isCollidedThisFrame/isCollidedWithDoor/getCollidedObject/getCollideType/setCollideType/getBumpedChr/
getBumpType/setBumpType/isBumpFall/setBumpFall/getBumpFallType/isBumped/isOnFloor/setOnFloor/isNoClip/setNoClip/isGhostMode/isSolid/setSolid/getWidth/setWidth/
setCollidable/isCollidable/getFeelerSize/setFeelersize/getCurrentSquare/getLastX/getLastY/getNextX/getNextY`, `IsoGridSquare:testCollideAdjacent/isBlockedTo/isFree/
CalculateCollide/isSolid/isSolidTrans/HasStairs/getWindow/getDoor/isHoppableTo/isPlayerAbleToHopWallTo`, `IsoZombie:setUseless/setCanWalk`, `Events.OnPlayerUpdate`.

## Harness

`tests/oracle/player/locomotion_collide.lua` (wall stops by lateral offset and gait, approach angles, wall end, closed door, zombie bump, overlap), report
`tests/oracle/player/check_locomotion.py collide`. Earlier harness: `tests/oracle/motion/terrain2.lua`.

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

## Coverage ledger (collision slice)

**M** measured in this pass, **E** earlier measurement, **D** data, **S** source only, **P** probe written and queued (number not read: see locomotion "Open").

| Rule | Known by | Rule | Known by |
|---|---|---|---|
| PK1 two tests, axis cancel | S + E (O4 stops) + P (`wallE_*`, `wallA_*`) | PK10 widths | S + P (`zoverlap_*`) |
| PK2 what blocks an edge | E (W1, W5) + S (water, glass) + P (collide matrix probe, side neighbours) | PK11 separation 1/8 | S + P |
| PK3 stop distance = feeler | E (13 stops of golden clean-terrain re-read: 0.453 = 0.5 x cos with the walk-cycle sway) + P | PK12 bump on contact | S |
| PK4 sliding | S + P (`wallA_*`) | PK13 fall chance | S + P (sprint case `zbump_sprint`) |
| PK5 diagonal 2 x 2 rule | S + P (collide matrix probe: diagonal neighbours; `corner_*`) | PK14 zombies against the player | S + P (`zbump_*`) |
| PK6 no collision on the floor | S | PK15 the player against zombies | S |
| PK7 hop triggers | E (O1) + S | PK16 placement and rounding | S + E (G1) |
| PK8 wall fall | E (O4) + S + P (`door_closed_sprint`) | PK17 update granularity | E (movement-combat M1) |
| PK9 vehicle margin | S | | |

## Searches run (source), by rule

- PK1, PK3, PK4: the moving object's post-update (the three collision passes, `DoCollide`, `getFeelerTile`, the `feelersize` field 0.5); the golden wall rows (`wall_*`, `furniture_*`, `tall_fence_*` of `.local/motion/clean-terrain`).
- PK2, PK5: the grid square's `testCollideAdjacent`, `CalculateCollide` (the 2 x 2 block at its end), `testCollideSpecialObjects`, the door's `TestCollide`; the safehouse trespass test.
- PK7, PK8: `checkVaultOver`, `checkHitWall`, `checkHitHoppable`, the collide-with-wall state; `getWallType` use.
- PK9: the vehicle polygon plus radius (0.15) and the obstacle resolver's `RADIUS` 0.3; `slideAwayFromWalls` callers (ragdoll start 0.5, vehicle hit 0.25).
- PK10 to PK15: `separate`, `isSolidForSeparate`, `isPushableForSeparate`, `isPushedByForSeparate` (moving object, player, zombie, character), widths (`width = 0.24` default, zombie `setWidth(0.3)`), the bump-type routine, the bumped state.
- PK16: `findCurrentGridSquare`, `ensureOnTile`, `snapZToCurrentSquare` in the moving object.
- Lua API: the same IsoPlayer member list as the locomotion spec (collided flags, bump members, `getFeelersize/setFeelersize`, `getWidth/setWidth`, `isCollidable`, `separate`, `testCollideWithVehicles`).

## Not covered here, and why

Pushable objects (`IsoPushableObject`: `DoCollideNorS/WorE` overrides, `isCollidedWithPushableThisFrame`) were seen, not read: no pushable object is in the stock map near the spawn (not investigated); animals as obstacles; ragdoll
collision; the exact obstacle-resolver geometry for vehicles; player against player (needs two processes).
