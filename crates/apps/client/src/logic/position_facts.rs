//! What the squares around a player say about where it can go: the pure rules of the position log.

use pz_collision::{Blocker, Cell, CollisionView, blocked_move};

use crate::types::position_sample::{BlockedMove, Neighbour};

/// The cell a neighbour is in.
fn neighbour_cell(
	square: Cell,
	towards: Neighbour,
) -> Cell {
	let (east, south) = towards.step();
	(square.0 + east, square.1 + south)
}

/// How far a place is from one edge of its square, in squares; a corner has none (zero).
pub fn gap_to_edge(
	place: (f64, f64),
	square: Cell,
	towards: Neighbour,
) -> f64 {
	let (east, south) = (place.0 - f64::from(square.0), place.1 - f64::from(square.1));
	match towards {
		Neighbour::North => south,
		Neighbour::South => 1.0 - south,
		Neighbour::West => east,
		Neighbour::East => 1.0 - east,
		_ => 0.0,
	}
}

/// The moves from `square` to its eight neighbours that the squares forbid, with what forbids them and, for a side, how far the player
/// stands from that edge.
pub fn blocked_moves(
	view: &dyn CollisionView,
	square: Cell,
	place: (f64, f64),
) -> Vec<BlockedMove> {
	Neighbour::ALL
		.into_iter()
		.filter_map(|towards| {
			let blocker: Blocker = blocked_move(view, square, neighbour_cell(square, towards))?;
			Some(BlockedMove {
				towards,
				blocker,
				gap: gap_to_edge(place, square, towards),
			})
		})
		.collect()
}

/// The word the log uses for what blocks.
pub fn blocker_name(blocker: Blocker) -> &'static str {
	match blocker {
		Blocker::Wall => "wall",
		Blocker::TallFence => "tallfence",
		Blocker::Window => "window",
		Blocker::ClosedDoor => "door",
		Blocker::Square => "square",
		Blocker::LowFence => "fence",
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A world of open squares with one wall on the east edge of square (5, 5).
	struct WallEast;

	impl CollisionView for WallEast {
		fn edge_blocker(
			&self,
			from: Cell,
			to: Cell,
		) -> Option<Blocker> {
			let across = [from, to].contains(&(5, 5)) && [from, to].contains(&(6, 5));
			across.then_some(Blocker::Wall)
		}

		fn square_blocked(
			&self,
			_: Cell,
		) -> bool {
			false
		}
	}

	#[test]
	fn the_gap_is_the_distance_to_the_edge_of_the_square() {
		let place = (5.25, 5.9);
		assert!((gap_to_edge(place, (5, 5), Neighbour::West) - 0.25).abs() < 1e-12);
		assert!((gap_to_edge(place, (5, 5), Neighbour::East) - 0.75).abs() < 1e-12);
		assert!((gap_to_edge(place, (5, 5), Neighbour::North) - 0.9).abs() < 1e-12);
		assert!((gap_to_edge(place, (5, 5), Neighbour::South) - 0.1).abs() < 1e-12);
		assert_eq!(gap_to_edge(place, (5, 5), Neighbour::NorthEast), 0.0);
	}

	#[test]
	fn a_wall_blocks_the_side_and_the_two_corners_beyond_it() {
		let blocked = blocked_moves(&WallEast, (5, 5), (5.5, 5.5));
		let towards: Vec<_> = blocked.iter().map(|m| m.towards).collect();
		assert_eq!(towards, [Neighbour::East, Neighbour::NorthEast, Neighbour::SouthEast]);
		assert!(blocked.iter().all(|m| m.blocker == Blocker::Wall));
		assert!((blocked[0].gap - 0.5).abs() < 1e-12);
	}

	#[test]
	fn open_ground_blocks_nothing() {
		assert!(blocked_moves(&WallEast, (9, 9), (9.5, 9.5)).is_empty());
	}
}
