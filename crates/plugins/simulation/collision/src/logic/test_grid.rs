//! A hand-built level for the tests of the rules.

use std::collections::{HashMap, HashSet};

use crate::types::{Blocker, Cell, CollisionView, FarSquare};

/// A hand-built level: walls on the edges between squares and squares that cannot be entered.
#[derive(Default)]
pub struct Grid {
	edges: HashSet<(Cell, Cell)>,
	low_fences: HashSet<(Cell, Cell)>,
	squares: HashSet<Cell>,
	far_squares: HashMap<Cell, FarSquare>,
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

	/// A low fence on the edge between two neighbours.
	pub fn low_fence_between(
		mut self,
		a: Cell,
		b: Cell,
	) -> Grid {
		self.low_fences.insert((a, b));
		self.low_fences.insert((b, a));
		self
	}

	/// What lies on a square for a character that lands on it.
	pub fn far_square_of(
		mut self,
		at: Cell,
		far: FarSquare,
	) -> Grid {
		self.far_squares.insert(at, far);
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
		if self.low_fences.contains(&(from, to)) {
			return Some(Blocker::LowFence);
		}
		self.edges.contains(&(from, to)).then_some(Blocker::Wall)
	}

	fn square_blocked(
		&self,
		at: Cell,
	) -> bool {
		self.squares.contains(&at)
	}

	fn far_square(
		&self,
		at: Cell,
	) -> FarSquare {
		self.far_squares.get(&at).copied().unwrap_or(FarSquare::OPEN_GROUND)
	}
}
