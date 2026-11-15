//! Whether one square can be reached from another, from the map's edges (spec: movement-combat.md W1, W5; world-containers.md WC4; timed-actions.md TA37).
//!
//! A square is blocked to a side neighbour exactly when the edge between them carries a wall piece, a window nobody can walk through or a closed door;
//! the query is symmetric and reaching is its exact inverse (W5, measured). A diagonal neighbour is blocked when any of the four edges at the corner is.

use pz_nav::collision::{can_step, edge_contents};
use pz_world::{SquarePos, WorldView};

/// Whether `from` is blocked to `to`. Squares on different levels are not judged here (stairs are the stairs rules'), and a square is never blocked to itself.
pub fn is_blocked_to(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	if from.z != to.z || from == to {
		return false;
	}
	let (dx, dy) = (to.x - from.x, to.y - from.y);
	if dx.abs() > 1 || dy.abs() > 1 {
		return true;
	}
	if dx == 0 || dy == 0 {
		return !can_step(world, from, to);
	}
	!diagonal_edges_open(world, from, to)
}

/// Whether a window lies on the edge between the two side neighbours.
pub fn is_window_to(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	edge_contents(world, from, to).window
}

/// A diagonal step passes the corner of four edges: the two it would cross by way of either neighbour square.
// pzr:dev D441 a diagonal neighbour is blocked when any of the four edges at the corner is blocked: the stock's rule for diagonals is not measured
fn diagonal_edges_open(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	let across_x = SquarePos::new(to.x, from.y, from.z);
	let across_y = SquarePos::new(from.x, to.y, from.z);
	[(from, across_x), (across_x, to), (from, across_y), (across_y, to)]
		.into_iter()
		.all(|(a, b)| can_step(world, a, b))
}

#[cfg(test)]
mod tests {
	use pz_world::ObjectKind;
	use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};

	use super::*;

	fn world() -> FlatWorld {
		let catalog = flat_catalog(&[
			("floor_0", &["solidfloor"], &[]),
			("wall_n_0", &["collideN", "cutN"], &["WallN"]),
			("window_n_0", &["transparentN"], &["WindowN"]),
		]);
		let floor = || FlatObject::plain("floor_0");
		let mut world = FlatWorld::new(catalog);
		for y in 0..3 {
			for x in 0..3 {
				let mut objects = vec![floor()];
				if (x, y) == (1, 1) {
					objects.push(FlatObject::plain("wall_n_0"));
				}
				if (x, y) == (2, 2) {
					objects.push(FlatObject::of_kind("window_n_0", ObjectKind::Window));
				}
				world = world.with_square((x, y, 0), &objects);
			}
		}
		world
	}

	fn at(
		x: i32,
		y: i32,
	) -> SquarePos {
		SquarePos::new(x, y, 0)
	}

	// W5: the wall on the north edge of (1,1) blocks both ways and not the open edges beside it.
	#[test]
	fn a_wall_on_the_edge_blocks_both_ways_and_an_open_edge_does_not() {
		let world = world();
		assert!(is_blocked_to(&world, at(1, 1), at(1, 0)));
		assert!(is_blocked_to(&world, at(1, 0), at(1, 1)));
		assert!(!is_blocked_to(&world, at(1, 1), at(2, 1)));
		assert!(!is_blocked_to(&world, at(0, 0), at(0, 1)));
	}

	// N9: a piece on any of the four edges at a corner refuses the diagonal step.
	#[test]
	fn a_diagonal_step_is_refused_when_any_edge_at_the_corner_is_blocked() {
		let world = world();
		assert!(is_blocked_to(&world, at(0, 0), at(1, 1)));
		assert!(is_blocked_to(&world, at(2, 0), at(1, 1)));
		assert!(!is_blocked_to(&world, at(0, 1), at(1, 2)));
		assert!(!is_blocked_to(&world, at(0, 0), at(1, 0)));
	}

	#[test]
	fn a_window_on_the_edge_is_a_window_to_and_blocks_walking() {
		let world = world();
		assert!(is_window_to(&world, at(2, 2), at(2, 1)));
		assert!(is_window_to(&world, at(2, 1), at(2, 2)));
		assert!(is_blocked_to(&world, at(2, 2), at(2, 1)));
		assert!(!is_window_to(&world, at(1, 1), at(1, 0)));
	}

	#[test]
	fn another_level_and_the_square_itself_are_not_judged_and_far_squares_are_blocked() {
		let world = world();
		assert!(!is_blocked_to(&world, at(1, 1), at(1, 1)));
		assert!(!is_blocked_to(&world, at(1, 1), SquarePos::new(1, 1, 1)));
		assert!(is_blocked_to(&world, at(0, 0), at(2, 0)));
	}
}
