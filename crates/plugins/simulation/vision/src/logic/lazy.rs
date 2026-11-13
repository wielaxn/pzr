//! Sight answered square by square: the same flags as [`could_see_field`](crate::logic::could_see_field) and
//! [`SightField::apply_view`](crate::logic::SightField::apply_view), worked out for the squares a caller asks about.
//!
//! The cut-away rules ask could-see and can-see of a few hundred squares near the viewer, not of every square of a window, and a
//! line of sight costs more the longer it is. [`LazySight`] runs a line only when its square is asked for and remembers the answer;
//! the answer for an asked square is the one the eager field holds. [`LazyBlock`] is a source of squares that reads each square from
//! the world the first time a line steps on it.

use std::cell::{Cell, OnceCell};

use pz_world::{Level, SquareArea, SquarePos, WorldView};

use crate::logic::block::{BlockLayout, SightSquares};
use crate::logic::cone::ViewShape;
use crate::logic::line::{LineOptions, line_between_levels};
use crate::logic::objects::SightSquare;
use crate::logic::tunables::ConeTunables;
use crate::logic::viewer::ViewerState;

/// The squares of an area on one level or more, each read from the world when first asked for. A chunk that is not loaded, or a position
/// without a square, reads as absent, as in a [`SightBlock`](crate::logic::SightBlock) read from the same world.
pub struct LazyBlock<'w> {
	world: &'w dyn WorldView,
	layout: BlockLayout,
	squares: Vec<OnceCell<Option<SightSquare>>>,
}

impl<'w> LazyBlock<'w> {
	/// A block over `area` and `levels` of a world; nothing is read yet.
	pub fn new(
		world: &'w dyn WorldView,
		area: SquareArea,
		levels: std::ops::RangeInclusive<Level>,
	) -> LazyBlock<'w> {
		let layout = BlockLayout::new(area, levels);
		LazyBlock {
			world,
			layout,
			squares: std::iter::repeat_with(OnceCell::new).take(layout.slot_count()).collect(),
		}
	}

	/// Replaces a square (the square's own position says where): the doors a picture shows open, for example.
	pub fn insert(
		&mut self,
		square: SightSquare,
	) {
		if let Some(slot) = self.layout.slot(square.pos) {
			self.squares[slot] = OnceCell::from(Some(square));
		}
	}

	fn read(
		&self,
		pos: SquarePos,
	) -> Option<SightSquare> {
		let square = self.world.square(pos)?;
		Some(SightSquare::of_square(self.world, square))
	}
}

impl SightSquares for LazyBlock<'_> {
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		let slot = self.layout.slot(pos)?;
		self.squares[slot].get_or_init(|| self.read(pos)).as_ref()
	}
}

/// How the viewer's field of view cuts the could-see squares down to the can-see ones.
struct FieldOfView {
	own: SquarePos,
	shape: ViewShape,
	tunables: ConeTunables,
}

const NOT_WORKED_OUT: u8 = 0;
const SEEN: u8 = 1;
const HIDDEN: u8 = 2;

/// Could-see and can-see for one viewer of the squares of one level, each worked out when asked: the viewer's level, or one next to it
/// (V35). The source of squares is owned (a reference to a block works too, as a block is a source and so is a reference to one).
pub struct LazySight<B: SightSquares> {
	block: B,
	area: SquareArea,
	viewer: SquarePos,
	/// The level of the squares the flags are for.
	level: Level,
	options: LineOptions,
	view: Option<FieldOfView>,
	could_see: Vec<Cell<u8>>,
}

impl<B: SightSquares> LazySight<B> {
	/// The flags of the squares of `area` on the viewer's level, as [`could_see_field`](crate::logic::could_see_field) would set them.
	pub fn new(
		block: B,
		viewer: SquarePos,
		area: SquareArea,
		options: LineOptions,
	) -> LazySight<B> {
		let width = (area.high.0 - area.low.0).max(0) as usize;
		let height = (area.high.1 - area.low.1).max(0) as usize;
		LazySight {
			block,
			area,
			viewer,
			level: viewer.z,
			options,
			view: None,
			could_see: vec![Cell::new(NOT_WORKED_OUT); width * height],
		}
	}

	/// Adds the field of view, as [`SightField::apply_view`](crate::logic::SightField::apply_view) does: can-see is could-see inside the near
	/// circle or the cone, and the viewer's own square is both.
	pub fn with_view(
		mut self,
		viewer: &ViewerState,
		shape: &ViewShape,
		tunables: &ConeTunables,
	) -> LazySight<B> {
		self.view = Some(FieldOfView {
			own: viewer.square(),
			shape: *shape,
			tunables: tunables.clone(),
		});
		self
	}

	/// The flags of the squares of `level` instead of the viewer's own: the level above or below him (V35).
	pub fn on_level(
		mut self,
		level: Level,
	) -> LazySight<B> {
		self.level = level;
		self
	}

	/// The level the flags are for.
	pub fn level(&self) -> Level {
		self.level
	}

	/// Whether a line from the viewer to the square is clear (false outside the area).
	pub fn could_see(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let Some(slot) = self.slot(x, y) else {
			return false;
		};
		if self.is_viewer_or_own_square(x, y) {
			return true;
		}
		let cell = &self.could_see[slot];
		if cell.get() == NOT_WORKED_OUT {
			cell.set(if self.line_is_clear(x, y) {
				SEEN
			} else {
				HIDDEN
			});
		}
		cell.get() == SEEN
	}

	/// Whether the square is could-see and inside the field of view (false outside the area, and without a field of view).
	pub fn can_see(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let Some(view) = &self.view else {
			return false;
		};
		if self.slot(x, y).is_none() {
			return false;
		}
		if view.own.z == self.level && (view.own.x, view.own.y) == (x, y) {
			return true;
		}
		// the cone first: it costs a few comparisons, the line costs a walk over the squares between (the result is the same either way)
		view.shape.contains_centre_of(x, y, &view.tunables) && self.could_see(x, y)
	}

	fn slot(
		&self,
		x: i32,
		y: i32,
	) -> Option<usize> {
		if !self.area.contains(x, y) {
			return None;
		}
		let width = (self.area.high.0 - self.area.low.0) as usize;
		Some((y - self.area.low.1) as usize * width + (x - self.area.low.0) as usize)
	}

	/// The viewer's own square is always could-see, and so is the square the field of view says is his.
	fn is_viewer_or_own_square(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		self.level == self.viewer.z
			&& ((x, y) == (self.viewer.x, self.viewer.y)
				|| self.view.as_ref().is_some_and(|view| (view.own.x, view.own.y) == (x, y)))
	}

	fn line_is_clear(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let target = SquarePos::new(x, y, self.level);
		if self.block.square(target).is_none() {
			return false;
		}
		!line_between_levels(&self.block, target, self.viewer, self.options).is_blocked()
	}
}
