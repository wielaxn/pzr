//! Which single steps between neighbouring squares a character may take, and what they cost (spec N3, N9, N12, N13).

use crate::logic::squares::Squares;
use crate::logic::tunables::{Passage, Tunables};
use crate::logic::view::{Actor, BesideDiagonal, EdgePiece, NavSquare, Obstacle};

/// A square of the search: x, y and level.
pub type Cell = (i32, i32, i32);

/// The eight neighbours in the order the search tries them: rows from the north, west to east (spec N10, tie order).
pub const NEIGHBOUR_ORDER: [(i32, i32); 8] =
	[(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

/// What a legal step costs beyond its length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
	/// Extra route cost for the pieces crossed.
	pub extra_cost: f64,
	/// Whether the step crosses something that has to be opened, broken or climbed.
	pub crossing: bool,
}

/// The rules of one request: who walks, what the goal is.
pub struct StepRules<'a> {
	/// The numbers.
	pub tunables: &'a Tunables,
	/// Who walks.
	pub actor: Actor,
	/// The goal square, which may be entered even when it is blocked on the way (spec N15).
	pub goal: Cell,
}

/// The squares round one square, read once for all the steps taken from it.
pub struct Neighbourhood {
	/// Indexed by (dy + 1, dx + 1); the square itself is in the middle.
	cells: [[Option<NavSquare>; 3]; 3],
}

impl Neighbourhood {
	/// Reads the nine squares round `centre`.
	pub fn read(
		squares: &mut impl Squares,
		centre: Cell,
	) -> Neighbourhood {
		let mut cells = [[None; 3]; 3];
		for (row, line) in cells.iter_mut().enumerate() {
			for (column, cell) in line.iter_mut().enumerate() {
				*cell = squares.square(
					centre.0 + column as i32 - 1,
					centre.1 + row as i32 - 1,
					centre.2,
				);
			}
		}
		Neighbourhood {
			cells,
		}
	}

	fn at(
		&self,
		dx: i32,
		dy: i32,
	) -> Option<NavSquare> {
		self.cells[(dy + 1) as usize][(dx + 1) as usize]
	}

	fn obstacle_at(
		&self,
		dx: i32,
		dy: i32,
	) -> Obstacle {
		self.at(dx, dy).map_or(Obstacle::None, |square| square.obstacle)
	}

	/// The piece on the edge between two squares of the neighbourhood that touch along a side.
	fn edge_between(
		&self,
		a: (i32, i32),
		b: (i32, i32),
	) -> EdgePiece {
		let (owner, west_edge) = match (b.0 - a.0, b.1 - a.1) {
			(1, 0) => (b, true),
			(-1, 0) => (a, true),
			(0, 1) => (b, false),
			_ => (a, false),
		};
		match self.at(owner.0, owner.1) {
			Some(square) if west_edge => square.west,
			Some(square) => square.north,
			None => EdgePiece::None,
		}
	}
}

impl StepRules<'_> {
	/// The step from the middle of `around` by (`dx`, `dy`) on the same level, or `None` when it is refused.
	pub fn flat_step(
		&self,
		around: &Neighbourhood,
		from: Cell,
		dx: i32,
		dy: i32,
	) -> Option<Step> {
		let target_square = around.at(dx, dy)?;
		let target = (from.0 + dx, from.1 + dy, from.2);
		let entering = self.entering(&target_square, target)?;
		if dx == 0 || dy == 0 {
			let crossed = self.cross_edge(around, dx, dy)?;
			return Some(combine(entering, crossed));
		}
		self.diagonal_is_allowed(around, dx, dy).then_some(entering)
	}

	/// The step up or down a stairs link from `from` to the landing, or `None` when there is no such link or it is refused.
	pub fn stairs_step(
		&self,
		squares: &mut impl Squares,
		from: Cell,
		up: bool,
	) -> Option<(Cell, Step)> {
		let here = squares.square(from.0, from.1, from.2)?;
		let link = if up {
			here.stairs.up?
		} else {
			here.stairs.down?
		};
		let landing = (
			from.0 + i32::from(link.0),
			from.1 + i32::from(link.1),
			from.2
				+ if up {
					1
				} else {
					-1
				},
		);
		let landing_square = squares.square(landing.0, landing.1, landing.2)?;
		let entering = self.entering(&landing_square, landing)?;
		let stairs = Step {
			extra_cost: self.tunables.stairs_extra_cost,
			crossing: false,
		};
		Some((landing, combine(entering, stairs)))
	}

	/// Whether the character may step onto the square at all (a link from a vehicle outline lands on one).
	pub fn can_enter(
		&self,
		square: &NavSquare,
		cell: Cell,
	) -> bool {
		self.entering(square, cell).is_some()
	}

	/// Stepping onto the square: refused when it is blocked (unless it is the goal and may be one).
	fn entering(
		&self,
		square: &NavSquare,
		cell: Cell,
	) -> Option<Step> {
		match self.tunables.square_passage(square.obstacle, self.actor) {
			Passage::Free => Some(Step {
				extra_cost: 0.0,
				crossing: false,
			}),
			Passage::Cost(cost) => Some(Step {
				extra_cost: cost,
				crossing: square.obstacle == Obstacle::ThumpBlock,
			}),
			Passage::Blocked => {
				let may_end =
					cell == self.goal && self.tunables.may_end_on(square.obstacle, self.actor);
				may_end.then_some(Step {
					extra_cost: 0.0,
					crossing: false,
				})
			}
		}
	}

	/// Crossing the edge between the middle square and its neighbour by (`dx`, `dy`), a step along a side.
	fn cross_edge(
		&self,
		around: &Neighbourhood,
		dx: i32,
		dy: i32,
	) -> Option<Step> {
		let piece = around.edge_between((0, 0), (dx, dy));
		match self.tunables.edge_passage(piece, self.actor) {
			Passage::Free => Some(Step {
				extra_cost: 0.0,
				crossing: piece != EdgePiece::None,
			}),
			Passage::Cost(cost) => Some(Step {
				extra_cost: cost,
				crossing: true,
			}),
			Passage::Blocked => None,
		}
	}

	/// A diagonal step needs both side squares free of solid objects and the four edges at its corner clear (spec N9).
	fn diagonal_is_allowed(
		&self,
		around: &Neighbourhood,
		dx: i32,
		dy: i32,
	) -> bool {
		let side_x = around.obstacle_at(dx, 0);
		let side_y = around.obstacle_at(0, dy);
		if !self.sides_let_it_pass(dx, dy, side_x, side_y) {
			return false;
		}
		!self
			.corner_edges(around, dx, dy)
			.into_iter()
			.any(|piece| self.tunables.refuses_diagonal(piece))
	}

	/// The side squares of a diagonal step, with the one quirk of the zombie and the full-square pieces (spec N9, Q1): it cuts past
	/// one such piece when the piece is east of a north-east step or south of a south-west step.
	fn sides_let_it_pass(
		&self,
		dx: i32,
		dy: i32,
		side_x: Obstacle,
		side_y: Obstacle,
	) -> bool {
		let (beside_x, beside_y) = (side_x.beside_diagonal_step(), side_y.beside_diagonal_step());
		if beside_x == BesideDiagonal::Refuses || beside_y == BesideDiagonal::Refuses {
			return false;
		}
		let piece_x = beside_x == BesideDiagonal::PieceQuirk;
		let piece_y = beside_y == BesideDiagonal::PieceQuirk;
		if !(piece_x || piece_y) {
			return true;
		}
		if self.actor == Actor::Player {
			return false;
		}
		let north_east_past_east_piece = dx == 1 && dy == -1 && piece_x && !piece_y;
		let south_west_past_south_piece = dx == -1 && dy == 1 && piece_y && !piece_x;
		north_east_past_east_piece || south_west_past_south_piece
	}

	fn corner_edges(
		&self,
		around: &Neighbourhood,
		dx: i32,
		dy: i32,
	) -> [EdgePiece; 4] {
		[
			around.edge_between((0, 0), (dx, 0)),
			around.edge_between((dx, 0), (dx, dy)),
			around.edge_between((0, 0), (0, dy)),
			around.edge_between((0, dy), (dx, dy)),
		]
	}
}

fn combine(
	first: Step,
	second: Step,
) -> Step {
	Step {
		extra_cost: first.extra_cost + second.extra_cost,
		crossing: first.crossing || second.crossing,
	}
}
