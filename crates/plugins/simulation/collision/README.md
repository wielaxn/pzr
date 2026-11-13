# pz-collision

The collision of characters against the squares and against each other, as pure rules that every mover can share (spec
`spec/sim/player-collision.md`, PK1 to PK16). Owner decision of 2026-11-08: the rules are a crate of their own, not part of the player.

## What is in it

- **Rules** (`src/logic/`, one topic to a file):
  - `cells`: the square a position lies on (the floor of each coordinate).
  - `move_test`: `blocked_move`, whether a character may move from a square to a neighbour. A side move reads the edge and the target square.
    A diagonal move needs the four edges around the 2 x 2 block and the squares between to be open.
  - `step`: `resolve_step`, a step against the edges and squares. A feeler point 0.5 tile ahead is tested as well as the landing square, a
    blocked side cancels the step on its axis, and when both axes are blocked the axis that moves further wins (a tie goes to the favoured
    axis, which alternates each update).
  - `separation`: `touches` and `pushed_by`, characters pushing each other apart (widths 0.24 for a player and 0.3 for a zombie, an eighth of
    the overlap per update).
  - `wall_hit`: `wall_fall`, when a sprint into a wall or a shut door that the character faces throws it down.
- **Types** (`src/types/`, one to a file): `Cell`, `Side`, `Blocker`, `CollidedSides`, `Axis`, `StepOutcome`, `Body`, `WallHitInputs` and the
  `CollisionView` trait.
- **Parts for an app** (`src/ecs/`): the `Collided` component (the sides and the blocker of the last step) and `TerrainCollision`, the
  `CollisionView` over the world's squares on one level (it keeps nothing between queries: `TerrainCollision::new(world, level)`).

The crate has no plugin and no system. The plugin that moves a character owns the systems and calls the rules; today that
is `pz-player` (`player_collision`, `character_separation`).

## The `CollisionView` trait

All the rules read the world through this trait, for one level, in whole square coordinates:

- `edge_blocker(from, to) -> Option<Blocker>`: what blocks walking across the edge between two side-neighbouring squares (a wall, a
  window, a shut door). The edge is the same from both sides.
- `square_blocked(at) -> bool`: whether the square cannot be entered at all (not loaded, solid, or filled by furniture; a see-through solid square is entered where a low fence or a window sits on it or beside it, `logic::square_entry`, OB2).

`TerrainCollision` is the view over the world plugin's squares (a wall, window or door edge through the nav plugin's `edge_contents`, a square's solidity from its own objects). A test builds a view by hand; the
`collide_matrix` test and the unit tests do.

## Who uses it

`pz-player` (the player's step and the separation of characters). Zombies, animals and vehicles are meant to move onto it where their rules
are the same (a follow-up of the owner decision); any difference in their behaviour then gets a `pzr:` tag and a registry row.

## Dependencies

`pz-world` and `pz-nav` only (the squares and their facts), and nothing above them: no player, no actors. `pz-core` and `serde_json` are
dev-dependencies of the matrix test. The allowed list is the row of `pz-collision` in `xtask/src/allowed.rs`.

## Tests

`cargo test --release -p pz-collision`: 15 unit tests (the stop distance at a wall, the cosine at 45 degrees, the diagonal rule, the
separation decay, the sprint fall) and `tests/collide_matrix.rs`, the rule against the oracle's matrix of 7,744 neighbour pairs (57 of
3,872 side pairs and 5 of 3,872 diagonal pairs differ, recorded in `spec/QUESTIONS.md`); it skips with a message when the golden run is not
on the machine.
