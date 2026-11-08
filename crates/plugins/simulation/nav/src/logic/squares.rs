//! A snapshot window of squares: each square is read from the view once per request, and the straight-run tests and the
//! search work on the copy.

use pz_world::view::SquarePos;

use crate::logic::clearance::Point;
use crate::logic::hull::Hull;
use crate::logic::view::{NavSquare, NavView, Obstacle};

/// Where the path finder gets squares from.
pub trait Squares {
	/// The square, or `None` when it is not loaded or does not exist.
	fn square(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
	) -> Option<NavSquare>;

	/// Whether a vehicle's hull, grown by the swept box, is in the way of the straight run (none, unless the source knows vehicles).
	fn run_enters_hull(
		&self,
		_level: i32,
		_a: Point,
		_b: Point,
	) -> bool {
		false
	}
}

/// Squares read straight from the view, with no cache (for the long straight runs outside any window).
pub struct DirectSquares<'a>(pub &'a dyn NavView);

impl Squares for DirectSquares<'_> {
	fn square(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
	) -> Option<NavSquare> {
		self.0.nav_square(SquarePos::new(x, y, level))
	}
}

/// A cached slot: the generation that filled it and what the view said.
#[derive(Clone, Copy)]
struct Slot {
	generation: u32,
	square: Option<NavSquare>,
}

/// A box of squares over some levels, read lazily from the view and kept for the length of one request.
///
/// The buffers are reused between requests: a new request bumps the generation, so nothing is cleared.
pub struct Window<'a> {
	view: &'a dyn NavView,
	cache: &'a mut WindowCache,
	hulls: &'a [Hull],
	/// Whether the squares a hull's outline box covers read as solid (the route round a vehicle), or as they are (the straight-run tests).
	block_hull_squares: bool,
}

/// The reusable memory behind a [`Window`].
#[derive(Default)]
pub struct WindowCache {
	slots: Vec<Slot>,
	generation: u32,
	bounds: Bounds,
}

/// The box a window covers: squares from `low` (included) to `high` (not included), and the levels from `first_level`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bounds {
	low: (i32, i32),
	high: (i32, i32),
	first_level: i32,
	level_count: i32,
	width: usize,
	area: usize,
}

impl Bounds {
	/// A box of squares from `low` (included) to `high` (not included) over `level_count` levels from `first_level`.
	pub fn new(
		low: (i32, i32),
		high: (i32, i32),
		first_level: i32,
		level_count: i32,
	) -> Bounds {
		let width = (high.0 - low.0).max(0) as usize;
		let height = (high.1 - low.1).max(0) as usize;
		Bounds {
			low,
			high,
			first_level,
			level_count,
			width,
			area: width * height,
		}
	}

	/// The lowest x and y.
	pub fn low(&self) -> (i32, i32) {
		self.low
	}

	/// One past the highest x and y.
	pub fn high(&self) -> (i32, i32) {
		self.high
	}

	/// The number of squares in the box.
	pub fn volume(&self) -> usize {
		self.area * self.level_count.max(0) as usize
	}

	/// Whether the square is inside the box.
	pub fn contains(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		self.index(x, y, level).is_some()
	}

	/// The place of the square in a flat array of the box, row by row, level by level; `None` outside the box.
	pub fn index(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> Option<usize> {
		let column = x.wrapping_sub(self.low.0) as u32 as usize;
		let row = y.wrapping_sub(self.low.1) as u32 as usize;
		let depth = level.wrapping_sub(self.first_level) as u32;
		let in_box =
			column < self.width && row * self.width < self.area && depth < self.level_count as u32;
		in_box.then(|| depth as usize * self.area + row * self.width + column)
	}

	/// The square at a place of the flat array.
	pub fn position(
		&self,
		index: usize,
	) -> (i32, i32, i32) {
		let level = index / self.area;
		let rest = index % self.area;
		(
			self.low.0 + (rest % self.width) as i32,
			self.low.1 + (rest / self.width) as i32,
			self.first_level + level as i32,
		)
	}
}

impl WindowCache {
	/// Starts a request over `bounds`: all slots become empty without being cleared.
	pub fn begin(
		&mut self,
		bounds: Bounds,
	) {
		self.bounds = bounds;
		self.generation = self.generation.wrapping_add(1);
		if self.generation == 0 {
			self.slots.fill(Slot {
				generation: 0,
				square: None,
			});
			self.generation = 1;
		}
		if self.slots.len() < bounds.volume() {
			self.slots.resize(
				bounds.volume(),
				Slot {
					generation: 0,
					square: None,
				},
			);
		}
	}

	/// The box of the current request.
	pub fn bounds(&self) -> Bounds {
		self.bounds
	}

	/// A window over the view that uses this cache; the squares read as they are.
	pub fn over<'a>(
		&'a mut self,
		view: &'a dyn NavView,
		hulls: &'a [Hull],
	) -> Window<'a> {
		Window {
			view,
			cache: self,
			hulls,
			block_hull_squares: false,
		}
	}

	/// A window for the search: the squares the vehicles' outline boxes cover read as solid.
	pub fn over_for_search<'a>(
		&'a mut self,
		view: &'a dyn NavView,
		hulls: &'a [Hull],
	) -> Window<'a> {
		Window {
			block_hull_squares: true,
			..self.over(view, hulls)
		}
	}
}

impl Squares for Window<'_> {
	fn square(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
	) -> Option<NavSquare> {
		let index = self.cache.bounds.index(x, y, level)?;
		let slot = &mut self.cache.slots[index];
		if slot.generation != self.cache.generation {
			slot.square = self.view.nav_square(SquarePos::new(x, y, level));
			slot.generation = self.cache.generation;
		}
		let read = slot.square;
		match read {
			Some(square) if self.is_covered_by_a_hull(x, y, level) => Some(NavSquare {
				obstacle: Obstacle::Solid,
				..square
			}),
			other => other,
		}
	}

	fn run_enters_hull(
		&self,
		level: i32,
		a: Point,
		b: Point,
	) -> bool {
		self.hulls.iter().any(|hull| hull.level == level && hull.blocks_run(a, b))
	}
}

impl Window<'_> {
	fn is_covered_by_a_hull(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		self.block_hull_squares
			&& self.hulls.iter().any(|hull| hull.level == level && hull.covers_square(x, y))
	}
}
