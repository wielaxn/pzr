# Navigation: `pz-nav`, the path finder

Status: first slice built 2026-11-06, view over the real world and the sim's path service built later the same day (2026-11-06) (implementer, Track C: from `spec/sim/navigation.md`, the research checker and models in `tests/oracle/sim/`, and the oracle goldens only). Rules N1 to N15 and N23, N24, N27 of
the [spec](../../spec/sim/navigation.md) (draft, still being extended by the pathing research); how a zombie *follows* a route (N16 on) is the
zombie crate's, not this one's. The original's path finder is a closed native library ([native-subsystems](native-subsystems.md)), so this
crate is specified from measurements only.

## 1. The API

A route is one pure query over a read-only view of squares. Nothing is stored between requests except reusable search buffers.

```rust
let mut finder = PathFinder::default();                 // Tunables::default(): the vanilla costs
let mut route = Route::default();                       // reused: points + length
let request = PathRequest { actor: Actor::Zombie, start: SquarePos::new(3, 5, 0), goal: SquarePos::new(9, 5, 0) };
match finder.find_into(&view, &request, &mut route) {   // view: &dyn NavView
    PathStatus::Found => { /* route.points: [CornerPoint { x, y, level, flags }], route.length */ }
    PathStatus::Failed => { /* no route, or the start or goal cannot be used */ }
    PathStatus::Arrived => { /* start and goal are the same square */ }
}
let answer = finder.find(&view, &request);              // the same, owning the route: PathAnswer::{Found(Route), Failed, Arrived}
```

- **Request.** `PathRequest { actor, start, goal }`: `Actor::{Zombie, Player}`, squares as `pz_world::view::SquarePos` (the route runs from the
  start square's centre to the goal square's centre; animals are not measured yet, `Actor` grows a variant when they are).
- **Route.** `CornerPoint { x, y, level, flags }` in squares (the centre of square (3, 5) is (3.5, 5.5)); the first point is the start centre;
  points only where the route turns and on both sides of a crossing or a change of level (N7). `CornerFlags::CROSSING` (65536) marks the point
  just after a door, window, frame, fence or thumpable wall; `CornerFlags::VEHICLE_DETOUR` (8) is reserved for the vehicle outline (not set yet).
  `length` is the sum of the flat pieces (a level change adds nothing, N13).
- **The view.** `trait NavView { fn nav_square(&self, SquarePos) -> Option<NavSquare>; fn vehicle_hulls(..) }`. A `NavSquare` is
  `{ obstacle: Obstacle, north: EdgePiece, west: EdgePiece, stairs: Stairs }`: what stands on the square, the piece on each of its two edges
  (the south and east edges belong to the neighbours), and where its stairs lead. `None` means not loaded or not there: a route never enters it,
  but a straight run may cross it (N15: the part over unloaded ground is a straight run). `Obstacle` is `None | Solid | ThumpBlock | LitFire |
  Vegetation | Plant`; `EdgePiece` is `None | Wall | ThumpWall | Door | Window{open} | WindowHole | BareSash | LowFence | TallFence`. Characters
  and fire are not in the view, so they cannot change a route (N14). `None` for the goal means ground that is not loaded: a goal there is reached by a straight run only
  (N15; section 2, step 2 and 5). Two implementations: the hand-built `Arena` (tests and the first harness) and `WorldNavView` over a real world (section 4).
- **Costs as data.** `Tunables` (one struct, `Default` = vanilla, conventions "Gameplay constants") holds the half width of the swept box (0.3),
  and for every piece an `ActorPassage { zombie, player }` of `Passage::{Free, Cost(c), Blocked}`; `edge_passage`, `square_passage` and
  `may_end_on` read it. A cost `c` means the route crosses the piece exactly when the way round is longer by about `c` squares (N12). The numbers are
  engine constants of the original (no Lua table is known to hold them); they are candidates for the engine's own tuning settings.
- **No allocation in the hot path.** `PathFinder` owns the window cache (a generation-stamped box of squares read lazily from the view), the node
  array and the queue; `find_into` writes into the caller's `Route`. After the buffers have grown to the size of the area worked in, a request
  allocates nothing (tested with the counting allocator). The first request in a new area grows them.
- **Deterministic.** No hash map is iterated, no clock or random is read; costs are `f64`, queue keys are rounded to `f32` (the tie rule below). The
  same view and request give the same bytes; a reused finder and a fresh one agree (tested).
- **The answer delay is the simulation's.** `AnswerQueue<T>` (queue.rs) holds the rule of N2 and N15 apart from the search: `submit(token, update,
  status, actor) -> answer_update` and `take_due(update)`. A lone request is answered 3 updates after it was asked (2 for a zombie's failure, 3 for a
  player's, 2 for "arrived"); with many at once the first 8 are answered at the third update and 4 more at each update after (1 and 5 requests 3
  updates, 10 requests 4, 20 requests 6, 40 requests 11: tested; 80 requests give 21 where 22 was measured, the "8 or so" of N15). `pz-sim` will ask the finder
  when the request is made (the result does not depend on when), park the token in the queue and hand the answer back when due.

## 2. How the route is made

1. **Arrived / usable ends.** Same square: `Arrived`. The start and goal must exist and may be stood on (`may_end_on`): a solid square fails for both;
   a bush, a plant, water succeed; a full-square player-built piece or a lit campfire may be a zombie's goal and not a player's (N15).
2. **Straight run (N8).** If the character can walk the straight line between the two centres, the route is those two points. The run is clear when a box
   of half width 0.3 swept along it overlaps no square the character cannot enter at no cost and comes no nearer than 0.3 to any edge piece (touching at 0.3
   is clear). The test visits only the cells near the run (linear in its length), so a run of 126,000 squares over open ground costs a few milliseconds
   and needs no window. Runs on one level only.
3. **Grid route (N10).** Otherwise an A* over the eight neighbours, guided by the straight-line distance to the goal, equal keys kept in the order found,
   neighbours tried by rows (north-west first), the queue key rounded to single precision. A step is refused into a blocked square, across a blocked edge,
   or (diagonals) past a solid side square or any piece on the four edges at its corner; the zombie's one quirk at a full-square player-built piece
   (Q1) is `Obstacle::beside_diagonal_step() == PieceQuirk` and one function, `sides_let_it_pass`. Crossing costs (N12) are added to the step. Vehicles add the outline corners as extra nodes (section 3). Stairs are
   steps to a landing one level up or down (`Stairs`), cost one flat step plus `stairs_extra_cost` (0: unmeasured). Merging collinear steps into corner points
   keeps both sides of a crossing and of a level change.
4. **The player (N11).** The grid route's corner points are smoothed once: a point is dropped when the run from the last kept point to the one after it is
   clear (the same swept-box test), after trying the straight run from start to goal.
5. **Window and legs.** The search stays in the box of start and goal grown by 24 squares (`SEARCH_MARGIN_SQUARES`), at most 512 on a side; a goal farther than
   one leg (212 squares along the larger axis) is reached leg by leg. The original has no distance limit (N15); the legs are the extension point for long routes
   that need a search (a straight run needs none).
6. **Ground that is not loaded (N15).** A goal on a square the view does not have is accepted when the start exists; when the straight run is clear the route is that run.
   When it is not, the grid route is planned to the last loaded square on the straight line towards the goal and ends with one straight piece to the goal's centre
   (`PathFinder::last_loaded_square_towards`). The real map agrees with the oracle's first corner points of the 126,000-square route; the part over ground that is
   not loaded is assumed open, as in the oracle (N15: 11 corner points for 30,000 squares, most round the buildings near the start).

## 3. What was measured, and what is still open (named extension points)

Built from the rules as they stand on 2026-11-06. Each open item has one place in the code to change.

| Open item (spec, QUESTIONS id) | Current behaviour | Where |
|---|---|---|
| Choice among equal routes (N10, N11; sim.nav.tiebreak.001) | fitted A*: row order, first-found, f32 key; the oracle goes round the south or east tip of a symmetric obstacle when walking east or south and the engine the north or west one (the model's miss, 276 of 293 corner lists) | `steps::NEIGHBOUR_ORDER`, `search.rs` |
| Position-dependent long routes (Q2, Q3; sim.nav.townblock.001, sim.nav.spiral.001) | not modelled: the rule's answer everywhere. The golden's early thumpable-wall crossing in the 17-square spiral and one longer far-room route differ | (nothing to change yet) |
| Route round a vehicle (N12, N27 of the research model; sim.nav.vehicle.001) | the research model `vehicle_route_length`: the straight run when the box (0.3) does not enter the hull; else whole free squares outside the bounding box of the outline (hull plus 0.15), with the four outline corners linked to each other and to the free squares that touch the blocked ones. 616 of 616 routes of `arena_vehicle_hulls` have the oracle's length from the recorded pose; the corner points are the outline's four corners (the original also puts points every 0.96 along a side, and flags the rejoining squares with 8: not reproduced). The pose (position, forward vector, script extents, centre of mass) is the caller's; `VehicleHull::rectangle` makes the hull from it. More than one vehicle: segments avoid every outline (untested against the oracle) | `hull.rs`, `VehicleHull` in the view |
| Costs above 40 (the player's closed window, the zombie's tall fence), the plant (N12) | `LAST_RESORT_COST` 1000; plant 20 (any value from 10.5 fits) | `tunables.rs` |
| Stairs: six kinds, cost (N13; sim.nav.levels.001) | one link kind (the top square leads one flat step to the landing, the landing leads back), cost 0; levels searched are those between start and goal. A double-wide stairs: the oracle used one of two links coming down (sim.nav.stairswidth.001) | `Stairs`, `Tunables::stairs_extra_cost`, `world_square.rs` |
| Bushes for the zombie (N12 says free; the real map's grid routes go round hedge squares at a detour of 1.4) | on a straight run a bush costs the zombie nothing (arena lines, 6.000), on a grid route it costs 5 like the player's (only the real-map stairs rows show it: at least 4.83) | `Tunables::vegetation`, `Tunables::stops_straight_run` |
| Furniture (`solidtrans`): blocks in the arena (bed, low table), not park benches and bins of the real map (sim.nav.furniture.001) | blocks, unless the tile has a snow overlay (outdoor furniture); a route may start or end on it | `Obstacle::Furniture`, `Tunables::may_end_on_furniture`, `WalkFacts::outdoor` |
| Erosion trees and the oracle's detours at x 10951 to 10975 (sim.nav.erosiontree.001) | trees of erosion have no `solid` flag and do not block; the oracle's route round two obstacles there (+1.2 on 120 squares) is not reproduced | `world_square.rs` (`ObstacleEvidence`) |
| The state of doors and windows | read from `WorldView::object_state` (world.md deviation 20): a door is a `Door` piece in every state (free), except an open garage door, which is no piece (the oracle sets no crossing flag on one: a fit to the 6 doors of `map_openings`, sim.nav.opengarage.001); a window is `Window { open: true }` only when open with no barricade (the player pays 20), a smashed, locked or barricaded one counts as shut (last resort) | `world_square.rs` (`EdgeEvidence`, `is_open_garage_door`) |
| Which pieces refuse a diagonal (N9 measured walls only) | any piece | `Tunables::diagonal_edge_rule` |
| Animals (sim.nav.animals.001) | not measured | `Actor` |
| Open door and low partition in the straight run | an open door is an obstacle for the swept box (the oracle's run crosses it unflagged when several stand in a line); a partition is not a piece at all | corner-point detail only; lengths agree |

## 4. The view over the real world

`WorldNavView` (world_view.rs, with its `NavCache`; the classification is in world_square.rs) answers `NavView` from any `pz_world::WorldView`. The caller owns a `NavCache` and makes a view for
each request: `cache.view(&world)`.

- **Tile facts.** What a tile says about walking is `pz_world::WalkFacts`, worked out once per sprite by the tile catalog (next to the sight facts, kept up to date by the same guard when a window is
  made): per edge (north, west) collides, low fence (`HoppableN/W`), tall fence (`TallHoppableN/W`), door leaf (`doorN/W`), window (`WindowN/W` as flag or property), wall with a gap for a door
  (`DoorWallN/W` and the transparent variants); for the square solid (`solid`), furniture (`solidtrans`), bush (`vegitation` with `canBeCut`; grass and erosion's ground cover have the first only),
  outdoor (property `SnowTile`), moveable (`IsMoveAble`), and the stairs part (object type `stairsTW/MW/BW/TN/MN/BN`). `SpriteFacts` and `SquareFlags` are untouched, so the world gate is unchanged.
- **Square.** `Solid` if an object has `solid`; else `Furniture` if one has `solidtrans` and is not outdoor furniture; else `Vegetation` if one is a bush or a tree object without a solid tile (a small tree).
  `LitFire`, `ThumpBlock`, `Plant` (the pieces that players and Lua make) are not map tiles and are not produced: the world has no object kind for them yet.
- **Edge.** Per edge the objects of the square are joined (the order of the objects never matters): a door leaf (object kind Door with the door flag) or a gap for a door is a `Door`; a window object
  (kind Window with the window name on the edge) is a `Window` when the same edge has a wall hole (a colliding tile with the window name that is not a window) or the window tile itself collides, else a
  `BareSash`; a hole alone is a `WindowHole`; a colliding tile is a `Wall`, a `TallFence` or a `LowFence`, except that a low fence that is a moveable (an office partition) is nothing (N12).
  Priority: door, window, hole, wall, tall fence, low fence.
- **Stairs.** The top square of a stairs leads one flat step (west or north, by the tile) to the landing one level up; the landing has the link back, read from the squares of the level below
  (east and south neighbours) at each question, never cached.
- **Cache.** One entry per chunk and level (64 `NavSquare`s) made at the chunk's revision; `ChunkRef::revision` rises on every edit, and an entry made at another revision is made again. A chunk that is
  not loaded answers `None` and is not remembered. No hash map is iterated (determinism). Memory: about 1 KB per chunk level touched.
- **Object state.** The state of a door or window is read through `WorldView::object_state` for the objects of the square (only those two kinds are asked): see the open-item table. A state change raises the chunk's revision, so the cache entry is made again. `door_is_open_between(world, from, to)` (world_square.rs) says whether the door on the edge between two squares that touch is open; the zombie desk in `pz-sim` answers `RouteDesk::door_is_open` with it.
- **Not read.** Vehicles (`vehicle_hulls` is empty), characters (N14).

## 5. The path service in `pz-sim`

`pz_sim::PathService` (paths.rs, owned by the world, reached by `PhaseContext::paths` and `World::request_path / path_answer / take_path_answer / take_path_events`):

- `request(world_view, tick, character, start, goal) -> PathTicket`: the actor is the character's kind (player, zombie; other kinds are refused: `SimError::NoRouteRules`; animals are not measured). The finder is
  asked **at once** over the world as it is at that moment (spec "Inputs": the squares are read when the route is asked for; an edit made after the request does not change the answer, tested), the
  answer waits in the `AnswerQueue` for its update: a lone request 3 updates later, a zombie's failure 2, a player's 3, a burst 8 at the third update then 4 more at each (N2, N15).
- An update is one tick. A request made while the world is at tick `T` (between ticks, or in any phase or hook of tick `T`) is handed back in the **Nav phase of tick `T + 3`**, which runs before the
  characters and zombies phases of that tick; a hook `AfterPhase(Nav)` sees it.
- `deliver_due` (the Nav phase) hands back, in the order the requests were made, the answers that are due; the answer of a character that is gone is dropped. `answer(ticket)` reads it, `take_answer`
  removes it, `take_answered()` lists the tickets handed back since the last call (the "event": ticket and character). Nothing is random; the same requests in the same world give the same answers (tested).
- Not decided by the spec: whether the original reads the world at the request or when its thread picks the request up (only "built in the same update" is measured; a lit campfire shows after a few updates,
  N12). The engine reads at the request. Question sim.nav.readtime.001.

## 6. What the zombie follower needs next

- **Built 2026-11-06 ([zombies](zombies.md) section 4):** the follower (N16 on, `pz-zombies`): ask with `ctx.paths.request` from the Zombies phase (the answer comes back in the Nav phase of a later tick), walk the corner points, ask again at the corner it
  walks to (N22), handle `CornerFlags::CROSSING` (break, climb or open), keep the position-dependent routes (Q2, Q3) and the client's refusal of the thump-wall route (N20) in its own module.
- Done 2026-11-06 (world.md deviation 20): a door's and a window's state in the view; an open window costs the player 20 instead of the last-resort cost, and an open garage door has no crossing flag.
- Built 2026-11-07 (ecs.md section 32): one finder and cache per worker (`Searcher`), the requests of a tick accepted with their tickets and searched as one batch, in parallel from two requests; the answers are the serial ones.
- Built 2026-11-15 (player-locomotion PL-P1 to PL-P7): the player's follower, `pz_player::PathFollowPlugin`. It asks `PathService::request` itself (dated one update back, so the answer is due three updates after the Lua's call: a route that does not exist fails in three), keeps its own service and delivery step when the app has no nav plugin, walks the corner points of the answer as if the keys gave the direction (the gait, turning, clips and collision are the key walk's), opens a closed door at a `CornerFlags::CROSSING` corner when the player is within half a square of its plane, and reports the walk to the shipped Lua through the `PathGoal` component and the class `PathFindBehavior2`.
- Player-built pieces, farming plants and a lit campfire as map objects with their own kinds (they are `ThumpWall`, `ThumpBlock`, `Plant`, `LitFire` in the view and nothing produces them yet).

## 7. Verification

- Unit and rule tests: `cargo test -p pz-nav` (`tests/rules.rs`: rules N1 to N15 and N27 on small arenas with the oracle's numbers; the queue in `queue.rs`; determinism; `tests/oracle_routes.rs`:
  the routes of the goldens, exact in thirteen case files and for the zombie in four more; `tests/timing.rs`: time and allocations).
- Differential: `python3 tools/parity.py run nav_paths` (probe `nav/examples/nav_probe`, compare `tools/parity/nav_paths/compare.py`, which
  runs `tests/oracle/sim/check_paths.py` on the engine's rows and compares the rows with the oracle's). Result 2026-11-06 (8,384 rows in 25 case files; 5 case files
  are stand-ins for the real map): the checker's sections have the model's numbers: N1 to N3 39 of 39, N8 3,094 of 3,094, N9 536 of 536, N10 360 of 360 (tolerance 0),
  N11 360 of 360 equal to the model (the oracle itself differs from the model in 5), N12 tables 363 of 364 (the spiral of Q3), N23 1,500 of 1,500, N24 704 of 704, N27 616 of 616,
  limits and failures 47 of 47; against the oracle row by row: result and updates 8,383 of 8,384, length 8,273 (the misses are named in the compare script: the player's ties, Q2 and Q3,
  the vehicles whose pose was not recorded, the stand-ins), corner lists 7,573 (the choice among equal routes and the original's extra points along a vehicle outline are open).
- Real map: `python3 tools/parity.py run nav_map_paths` (probe `nav/examples/nav_map_probe`: the world of the install built by `pz-world` with erosion on, the squares round each request loaded, the case `things`
  put in with the world editor and taken out after, and the case `mods` (open or lock a door, open or smash a window) applied and undone the same way, one `NavCache` for the whole run; compare `tools/parity/nav_map_paths/compare.py`). Result 2026-11-06: 168 rows of `map_openings` (22 doors and windows of real
  buildings), `map_levels` (the stairs of two buildings) and `map_distance` (5 to 126,000 squares): result and updates 168 of 168; lengths `map_openings` 132 of 132, `map_levels` 8 of 9, `map_distance` 14 of 27
  (154 of 168); corner lists 142 (the misses are named in the compare script). With the case `mods` applied (2026-11-06, world.md deviation 20) the 12 corner lists of the open garage doors agree: **corner lists 154 of 168** (`map_openings` 132 of 132), lengths unchanged. What the real map showed that the arena had not: indoor furniture blocks and outdoor furniture does not, hedge squares cost the zombie on a
  grid route, a goal on ground that is not loaded is answered. Tests: `nav/tests/world_view.rs` (20: every kind of tile and object on hand-built squares, the cache following an edit, routes over the view,
  unloaded goals), `tests/real_map.rs` (3, on the install: the stairs of the oracle's case, a solid object put before the foot of the stairs and taken away through the same cache, a bench window), `sim/tests/paths.rs` (11),
  `sim/examples/path_request.rs` (a zombie and a player ask for the way up a stairs of the real map and the answers come back at the third update; same corner points as the oracle).
- Timing (`cargo test -p pz-nav --release --test timing -- --nocapture`, a 120 by 120 square town of walled houses, 2026-11-06, release build, one thread):
  street routes of about 110 squares, 2,300 squares settled, about 260 microseconds each; corner to corner across the town (worst case, 6,000 squares settled),
  about 700 microseconds; a straight run of 120 squares along a street about 2.5 microseconds, 126,000 squares of open ground about 2.9 milliseconds; 0 allocations in all.
  The search settles a square in about 110 nanoseconds; the weak point is the number of squares an A* guided by the straight distance settles in a maze of walls, not the
  work per square. An octile guide would settle fewer but changes the order among equal routes (N23), so it is not used.
