# Vision: `pz-vision`

Status: implemented 2026-11-05 (implementer, Track C: built from `spec/render/vision.md`, `spec/sim/vision.md` and the oracle
listings; the decompiled source and the shipped Lua were not opened). Owner decision 2026-11-04: one shared vision implementation
in a simulation-layer crate; fog of war, the cut-away flags, the server's player visibility and later zombie senses read its
results, and render only draws from its output. Crate row: [architecture](architecture.md); harness: `tools/parity/vision/`.

## What it owns and what it reads

`pz-vision` depends on `pz-core` and `pz-world` (and `pz-probe-kit` in its dev dependencies for the probe). It reads the world only
through the `WorldView` trait: `SquareFlags` (wall bits, `SOLID`, `BLOCKS_SIGHT`, `TRANS`, floor bits), the special objects of a
square (doors, windows, curtains, with their sprites for the open flag, the glass property and the side) and `object_state`.
It does not depend on `pz-light`: the brightness of the viewer's square and of the square in front come in as fields of
`ViewerState`. `pz-render-shared` has the edge since 2026-11-05 (step W9): its cut-away flags read `could_see_field` and `apply_view` of this crate over a
`SightBlock` of the picture's area (`world/player_sight.rs`), with the cone settled for the default stats; the doors a golden run had open
are set on the block by the renderer. Since 2026-11-11 the renderer lights squares and lamps from the squares the player has seen: the can-see flags of the cut-away map are added picture by picture to a seen memory (`SeenSquares` in `pz-render-shared`, over this crate's `SeenMemory`; not saved yet), and `pz-light` makes the colour of every square from it (the render-local cone is gone). The vision plugin gained `StepRules::light_passage`, the edge rule of the light flow.

Every per-player value is keyed by `pz_core::LocalPlayerId` (new in `pz-core`, `player.rs`: the player index of the Lua calls;
`LocalPlayerId::FIRST` is the single player).

## Pieces

| Piece | Spec rules | Role |
|---|---|---|
| `SightBlock::read(world, area, levels)` | | The squares of an area read once into `SightSquare` values (flags, edge objects, `noStart`); the rules work on the block, so one line is a few array lookups |
| `EdgeObject`, `EdgeObjectKind`, `EdgeEffect` (`objects.rs`) | V2, V10, V11, V23 | What a door (open or closed, glass), window, curtain (side, closed), barricade, player-built door or window does to a step across its edge. An open door counts as standing on the other axis. State is `WorldView::object_state` alone (since 2026-11-06, [world](world.md) deviation 20: for an untouched object it is the picture's own, the open flag of a door and `IsClosedState` of a curtain; for one the game changed, what the world keeps). A door or window whose barricade stops sight (3 planks or a sheet; spec doors-windows D1b, W1) also makes a second `Barricade` edge object on its edge, which blocks with doors honoured or ignored, open door or not. Tests: `tests/door_states.rs` |
| `StepRules::step(near, far)` (`step.rs`) | V1, V2, S3a | Whether sight passes between neighbouring squares: walls on the north and west edges, solid and sight-blocking squares (unless `trans`), the corner rule of a diagonal step, edge objects. `DiagonalTest::BothSides` is the client, `TargetSideOnly` the dedicated server |
| `line_between(block, from, to, level, options)`, `line_clear(world, from, to, level, options)` (`line.rs`) | V12, S5 | The line from `from` (the target) to `to` (the viewer): exact arithmetic, the lower square at an exact corner, every step tested, the target must not block. Returns `LineResult` (`Blocked`, `Clear`, `ClearThroughWindow`, `ClearThroughOpenDoor`, `ClearThroughClosedDoor`). `LineOptions.ignore_doors` is the Lua `ignoreDoors` |
| `could_see_field(block, viewer_square, area, options)`, `SightField` (`field.rs`) | V5 to V7 | Could-see per square of an area on the viewer's level; `apply_view` adds can-see (cone or near circle, the own square always) |
| `SightSquares` (`block.rs`), `LazyBlock`, `LazySight` (`lazy.rs`) | V5 to V7, V12 | The same flags worked out for the squares a caller asks about (2026-11-05). `SightSquares` is the source a line walk reads squares through (`line_between` and `StepRules` are generic over it); `SightBlock` is one, `LazyBlock` reads each square from the world when a line first steps on it, and a caller may bring its own (the renderer's chunk-kept squares). `LazySight::new(source, viewer, area, options)` answers `could_see(x, y)` with one line walk the first time a square is asked and remembers it; `with_view` adds the cone for `can_see`. For every square, asked in any order, the answers equal the eager field's (`tests/lazy_sight.rs`: 431,520 comparisons on random built-up worlds, all line options). The eager field stays for the server and the harness listings |
| `ConeState`, `target_cone_degrees`, `target_darkness`, `near_circle_radius`, `cone_cosine_threshold`, `ViewShape` (`cone.rs`) | V15 to V19, V26, V27 | The cone value from tiredness, intoxication, panic, the darkness term, Eagle Eyed, Night Vision, worn gear and vehicle; the smoothing (3.3 percent per update from 0, darkness 10 percent with a dead band of 0.1); the cosine law `cos >= 1.0688 - value / 180`; the circle (3.5 squares) |
| `SeenMemory` (`memory.rs`) | V20 | Seen bits per player, level and chunk (`ChunkSeen`, a 64-bit mask); `take_changes()` lists the chunks to save, `restore` gives bits back, `unload_chunk` forgets a chunk and returns unsaved bits. No saving code |
| `ClientVision::update(world, viewer, radius)` (`client.rs`) | S1 | One frame for one local player: moves the cone, reads the block, makes the field, records the seen squares; returns `ViewFrame { field, shape }` |
| `ServerSight::update(world, square, map_loading)` (`server.rs`) | S2, S3 | The server's could-see block per player (96 by 96, centred on the player's square, own level), recalculated only when the player's square or level changed and never while the map loads; `sees(pos)` |
| `ViewerState`, `LookDirection`, `VehicleSeat`, `ViewerTraits`, `WornGear` (`viewer.rs`) | V16 to V20 | The plain viewer: position, level, look, tiredness, intoxication, drunk and panic moodle levels, traits, worn factors, vehicle seat, ghost flag, sees-everything flag, daylight and night shares, in-room flag, brightness here and ahead |
| `VisionTunables` (`tunables.rs`) | | Every constant with its unit, spec rule and whether it is measured or `unconfirmed`. Engine constants (not Lua-table backed); the parity harness runs the defaults |

## Calls

```rust
// Client or single player, once per update per local player:
let frame = vision.update(&world, &viewer, DEFAULT_VIEW_RADIUS_SQUARES);
frame.field.could_see(x, y); frame.field.can_see(x, y); frame.shape.cone_degrees;
vision.seen().is_seen(viewer.player, square);

// Any caller that needs one line (zombie sight, the shooting test, Lua LosUtil.lineClear):
let result = line_clear(&world, (x0, y0), (x1, y1), level, LineOptions { ignore_doors, ..Default::default() });
// Many lines over one area: read the block once and call line_between.

// Dedicated server, per connected player:
server_sight.update(&world, player_square, map_loading); server_sight.sees(thing_square);
```

## What is measured and what is modelled

The line rule is a model. The game's own native rule differs from it at the edges of shadows (spec V13, V29: 3.5 percent of the
squares around isolated obstacles, with an orientation bias and a smooth ramp that no tried geometry reproduces). The crate
implements the best-agreeing model of the spec (V12, called `corner_low`), and says so in `line.rs`. Measured agreement with the
game's could-see flags (harness `vision`; the reference model of the spec writer in brackets):

| Scenes | Could-see | Can-see |
|---|---|---|
| 36 scenes of `cut-g4`, `cut-g5a`, `cut-g5b`, `rend-g3` | 98.20 percent of 31,478 squares (98.19) | 97.82 of 10,103 (97.58; 97.59 when the probe gives full light instead of the listed light of the player's square) |
| doors, `r_vis_doors_near` and `_far` (22 phases) | 97.89 of 18,502 (97.89) | 97.87 (97.87) |
| fences and hedges, `r_vis_fence` (20 phases) | 99.26 of 16,820 (99.26) | 99.87 (99.87) |
| state and night scenes (18, the cone law with the scene's stats and traits) | 99.41 of 15,138 | 99.83 of 14,904 (the model, with the default cone for every scene: 94.70) |
| levels 0 and 2, own level | 98.99 of 1,281 (98.99; 98.59 before the world joined the flags of a square, 2026-11-05) | 99.33 (99.33) |
| isolated obstacles, `r_vis_diag_*` (81 phases) | 96.45 of 68,121 (96.45) | 98.41 (98.41) |
| server rule, three scenes | 0, 26 and 1 differing squares of 841 (spec: 0, 26, 1) | none |

`check_cutaway.py` with the crate's could-see flags for the cut-away rules: 171 of 172, 183 of 184 and 539 of 540 flagged squares
with 2, 4 and 2 extra, the numbers of the reference model (V14).

Measured and implemented as the spec states: the cosine law (V27) and the terms of tiredness, intoxication, panic, Eagle Eyed and
Night Vision (V26), the smoothing start at 0 (V17), the circle of 3.5 squares for the default player.
Source only (`unconfirmed`, marked so in `tunables.rs`): the vehicle terms, the darkness term loss (126 degrees), the bounds 18 to
180 and 18 to 360, the worn factors, and the circle terms of Keen Hearing, Hard of Hearing, Deaf and worn hearing. Contradicted by
the state scenes: the circle's tiredness term above a stat of about 0.5 (spec question `render.vision.circle.001`).

Where the crate departs from the world's data: nothing. Where it differs from the reference model: nowhere on these scenes. The wall bits of
a square come from `SquareFlags`, which decides an edge from the joined tile flags of all the objects of the square (spec `render/vision.md`
V31, settled 2026-11-05 from the oracle run `walls-g3`): the edge blocks when the joined flags collide and are neither transparent nor a
door piece, after the joined transparent flag is dropped when some object is a cut piece of that edge that is not transparent itself (a
wall piece), the corner post excepted; the order of the objects never matters. This is what the stair tower's railings needed (the square
of `r_vis_levels_2` that the old per-object rule blocked). Unit test: all 58 measured cases of `tests/oracle/vision/walls_cases.tsv`,
`world/tests/wall_cases.rs`.

## Not done

- Other levels than the viewer's: `level_step_blocked` (V1, floors and `noStart`) is written and tested but not connected; V25
  measured only open air.
- Room exploration marks (V20) and the events for loot: `ViewerState::sets_explored_marks` only.
- The Short Sighted trait (no rule in the spec), hearing sources, zombie senses.
- Barricades and player-built doors and windows: the rules are in `EdgeObject` and tested; no world produces them yet (agent queue).
- Saving of the seen memory: `SeenMemory::take_changes` and `restore` are the interface for `pz-save`.
