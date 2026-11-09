//! A hand-built level for the tests of the rules.

use std::collections::HashSet;

use crate::types::{Blocker, Cell, CollisionView};

/// A hand-built level: walls on the edges between squares and squares that cannot be entered.
#[derive(Default)]
pub struct Grid {
	edges: HashSet<(Cell, Cell)>,
	squares: HashSet<Cell>,
}

impl Grid {
	/// A wall on the edge between two neighbours.
	pub fn wall_between(
		mut self,
		a: Cell,
		b: Cell,
	) -> Grid {
		self.edges.insert((a, b));
		self.edges.insert((b, a));
		self
	}

	/// A wall along the whole west face of column `x` from row `first` to row `last`.
	pub fn west_face(
		mut self,
		x: i32,
		first: i32,
		last: i32,
	) -> Grid {
		for y in first..=last {
			self = self.wall_between((x - 1, y), (x, y));
		}
		self
	}

	pub fn solid(
		mut self,
		at: Cell,
	) -> Grid {
		self.squares.insert(at);
		self
	}
}

impl CollisionView for Grid {
	fn edge_blocker(
		&self,
		from: Cell,
		to: Cell,
	) -> Option<Blocker> {
		self.edges.contains(&(from, to)).then_some(Blocker::Wall)
	}

	fn square_blocked(
		&self,
		at: Cell,
	) -> bool {
		self.squares.contains(&at)
	}
}
