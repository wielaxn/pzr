//! Hand-built squares for tests and probes: a [`NavView`] that needs no map.
//!
//! An [`Arena`] is a block of squares from (0, 0) with a ring of free squares one square wide round it (the world goes on
//! outside a built block, spec "Ranges and edge cases"); beyond the ring squares do not exist. [`OpenGround`] is endless
//! bare ground.

use pz_world::view::SquarePos;

use crate::logic::view::{EdgePiece, NavSquare, NavView, Obstacle, Stairs, VehicleHull};

/// Squares of free ground round an arena that a route may use.
pub const RING_SQUARES: i32 = 3;

/// Which edge of a square a piece sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	/// The edge on the square's north side.
	North,
	/// The edge on the square's west side.
	West,
}

/// A block of hand-built squares on one or more levels.
#[derive(Debug, Clone)]
pub struct Arena {
	width: i32,
	height: i32,
	levels: i32,
	squares: Vec<NavSquare>,
	hulls: Vec<VehicleHull>,
}

impl Arena {
	/// An arena of free squares, `width` by `height`, on one level.
	pub fn new(
		width: i32,
		height: i32,
	) -> Arena {
		Arena::with_levels(width, height, 1)
	}

	/// An arena with the given number of levels (0 up).
	pub fn with_levels(
		width: i32,
		height: i32,
		levels: i32,
	) -> Arena {
		let columns = (width + 2 * RING_SQUARES) as usize;
		let rows = (height + 2 * RING_SQUARES) as usize;
		Arena {
			width,
			height,
			levels,
			squares: vec![NavSquare::default(); columns * rows * levels as usize],
			hulls: Vec::new(),
		}
	}

	/// Puts an obstacle on the square.
	pub fn set_obstacle(
		&mut self,
		x: i32,
		y: i32,
		obstacle: Obstacle,
	) {
		self.square_mut(x, y, 0).obstacle = obstacle;
	}

	/// Puts a piece on the north or west edge of the square.
	pub fn set_edge(
		&mut self,
		x: i32,
		y: i32,
		side: Side,
		piece: EdgePiece,
	) {
		let square = self.square_mut(x, y, 0);
		match side {
			Side::North => square.north = piece,
			Side::West => square.west = piece,
		}
	}

	/// Makes the square on `level` the top of a stairs going up: one flat step by (`dx`, `dy`) leads to the landing a level up,
	/// and the landing leads back down.
	pub fn set_stairs_top(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
		dx: i8,
		dy: i8,
	) {
		self.square_mut(x, y, level).stairs.up = Some((dx, dy));
		let (landing_x, landing_y) = (x + i32::from(dx), y + i32::from(dy));
		self.square_mut(landing_x, landing_y, level + 1).stairs.down = Some((-dx, -dy));
	}

	/// Sets everything about a square at once.
	pub fn set_square(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
		square: NavSquare,
	) {
		*self.square_mut(x, y, level) = square;
	}

	/// Adds a vehicle hull.
	pub fn add_hull(
		&mut self,
		hull: VehicleHull,
	) {
		self.hulls.push(hull);
	}

	/// The width of the built block in squares.
	pub fn width(&self) -> i32 {
		self.width
	}

	/// The height of the built block in squares.
	pub fn height(&self) -> i32 {
		self.height
	}

	fn index(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> Option<usize> {
		let in_x = (-RING_SQUARES..self.width + RING_SQUARES).contains(&x);
		let in_y = (-RING_SQUARES..self.height + RING_SQUARES).contains(&y);
		if !in_x || !in_y || !(0..self.levels).contains(&level) {
			return None;
		}
		let columns = self.width + 2 * RING_SQUARES;
		let rows = self.height + 2 * RING_SQUARES;
		let cell = (y + RING_SQUARES) * columns + (x + RING_SQUARES);
		Some((level * columns * rows + cell) as usize)
	}

	fn square_mut(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
	) -> &mut NavSquare {
		let index = self
			.index(x, y, level)
			.unwrap_or_else(|| panic!("square ({x}, {y}, {level}) is outside the arena"));
		&mut self.squares[index]
	}
}

impl NavView for Arena {
	fn nav_square(
		&self,
		pos: SquarePos,
	) -> Option<NavSquare> {
		self.index(pos.x, pos.y, pos.z).map(|index| self.squares[index])
	}

	fn vehicle_hulls(
		&self,
		_low: (i32, i32),
		_high: (i32, i32),
		out: &mut Vec<VehicleHull>,
	) {
		out.extend_from_slice(&self.hulls);
	}
}

/// Endless bare ground on every level.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenGround;

impl NavView for OpenGround {
	fn nav_square(
		&self,
		_pos: SquarePos,
	) -> Option<NavSquare> {
		Some(NavSquare {
			obstacle: Obstacle::None,
			north: EdgePiece::None,
			west: EdgePiece::None,
			stairs: Stairs::default(),
		})
	}
}
