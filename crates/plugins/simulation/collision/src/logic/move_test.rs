//! Whether a character may move from one square to a neighbour (spec player-collision PK2, PK5).

use crate::types::{Blocker, Cell, CollisionView};

fn edge_or_square_blocker(
	view: &dyn CollisionView,
	from: Cell,
	to: Cell,
) -> Option<Blocker> {
	view.edge_blocker(from, to).or_else(|| view.square_blocked(to).then_some(Blocker::Square))
}

/// PK2, PK5: what blocks the move from one square to a neighbour. A diagonal move needs all four edges around the 2 x 2 block and the
/// squares between to be open, so the player cannot cut a corner or slip between two diagonal walls.
pub fn blocked_move(
	view: &dyn CollisionView,
	from: Cell,
	to: Cell,
) -> Option<Blocker> {
	let (dx, dy) = (to.0 - from.0, to.1 - from.1);
	if dx == 0 && dy == 0 {
		return None;
	}
	if dx == 0 || dy == 0 {
		return edge_or_square_blocker(view, from, to);
	}
	let across = (from.0 + dx.signum(), from.1);
	let down = (from.0, from.1 + dy.signum());
	let to = (from.0 + dx.signum(), from.1 + dy.signum());
	edge_or_square_blocker(view, from, across)
		.or_else(|| edge_or_square_blocker(view, from, down))
		.or_else(|| edge_or_square_blocker(view, across, to))
		.or_else(|| edge_or_square_blocker(view, down, to))
		.or_else(|| edge_or_square_blocker(view, from, to))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_grid::Grid;

	/// PK5: the end of a wall is one of the four edges of the 2 x 2 block, so the player cannot cut the corner. The wall runs along
	/// the west face of column 10 up to row 4; a diagonal step from (9, 5) to (10, 4) crosses that edge's end.
	#[test]
	fn a_diagonal_step_cannot_cut_the_end_of_a_wall() {
		let view = Grid::default().west_face(10, 0, 4);
		assert!(blocked_move(&view, (9, 5), (10, 4)).is_some());
		assert!(blocked_move(&view, (9, 5), (10, 5)).is_none());
		assert!(blocked_move(&view, (9, 5), (9, 4)).is_none());
		assert!(blocked_move(&view, (10, 5), (9, 4)).is_some());
	}

	/// PK5: two walls that meet at a point do not let the player slip between them.
	#[test]
	fn the_player_cannot_slip_between_two_diagonal_walls() {
		let corner = Grid::default().wall_between((4, 5), (5, 5)).wall_between((5, 4), (5, 5));
		assert!(blocked_move(&corner, (4, 4), (5, 5)).is_some());
	}

	/// PK2: a square that cannot be entered (solid, furniture, not loaded) stops the step like a wall, and a diagonal step cannot pass
	/// beside it.
	#[test]
	fn a_blocked_square_stops_the_step_and_a_diagonal_cannot_pass_beside_it() {
		let view = Grid::default().solid((6, 3));
		assert_eq!(blocked_move(&view, (5, 3), (6, 3)), Some(Blocker::Square));
		assert!(blocked_move(&view, (5, 2), (6, 3)).is_some());
		assert!(blocked_move(&view, (5, 2), (6, 2)).is_none());
	}
}
