//! What the path finder reads of the world: the read-only view of squares, and the plain facts it needs of each one.
//!
//! The finder never asks the world for objects. A [`NavView`] answers, for one square, what stands on it ([`Obstacle`]),
//! which piece sits on its north and west edges ([`EdgePiece`]) and where its stairs lead ([`Stairs`]). How those facts
//! are worked out from tile properties is the view's business (`pz-world` will provide the adapter once the tile
//! properties are specified); the hand-built [`Arena`](crate::logic::arena::Arena) answers them for tests and probes.

use pz_world::view::SquarePos;

/// The kind of character that asks for a route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Actor {
	/// A zombie: plans a shortest route of single steps (spec N10).
	Zombie,
	/// A player: the zombie's route with its corners smoothed once (spec N11).
	Player,
}

/// What stands on a square, as far as a route is concerned (spec N12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Obstacle {
	/// Nothing that matters: bare ground, water, an unlit campfire, flames, characters (N12, N14).
	#[default]
	None,
	/// A solid container, a solid tree: nobody walks onto it, nobody starts or ends a route on it, and a diagonal step cannot pass it.
	Solid,
	/// Furniture that fills the square but is not solid (a bed, a table, a sofa): nobody walks across it and a diagonal step cannot
	/// pass it, but a route may start on it (spec N12; a route from a square holding a bench was found in the map openings of N12).
	Furniture,
	/// A full-square piece built by a player.
	ThumpBlock,
	/// A lit campfire: blocked on the way, but a zombie may start or end a route on it.
	LitFire,
	/// A bush, a hedge or a small tree that is not solid.
	Vegetation,
	/// A farming plant.
	Plant,
}

/// What an obstacle on a side square does to a diagonal step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BesideDiagonal {
	/// The step is refused.
	Refuses,
	/// The step is allowed.
	Allows,
	/// A full-square piece: refused for the player, and for the zombie in two of the four directions only (Q1).
	PieceQuirk,
}

impl Obstacle {
	/// How a diagonal step passes beside a square with this obstacle (spec N9, Q1).
	pub fn beside_diagonal_step(self) -> BesideDiagonal {
		match self {
			Obstacle::Solid | Obstacle::Furniture => BesideDiagonal::Refuses,
			Obstacle::ThumpBlock | Obstacle::LitFire => BesideDiagonal::PieceQuirk,
			Obstacle::None | Obstacle::Vegetation | Obstacle::Plant => BesideDiagonal::Allows,
		}
	}
}

/// A piece on the north or west edge of a square (spec N12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgePiece {
	/// Nothing on the edge.
	#[default]
	None,
	/// A wall of the map.
	Wall,
	/// A wall piece built by a player.
	ThumpWall,
	/// A door in any state, or a bare door frame.
	Door,
	/// A window as the map builds it (the wall with a hole and the window on it).
	Window {
		/// Whether the window is open.
		open: bool,
	},
	/// The hole of a window with no window on it.
	WindowHole,
	/// A window object alone on an edge, with no hole and no wall: nobody crosses it.
	BareSash,
	/// A low fence or a broken low fence (a low office partition is not an obstacle at all, spec N12).
	LowFence,
	/// A tall fence.
	TallFence,
}

/// Where a square's stairs lead: one flat step to a landing on another level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stairs {
	/// The landing one level up, as a flat step from this square, when this is the top square of a stairs going up.
	pub up: Option<(i8, i8)>,
	/// The landing one level down, as a flat step from this square, when this is the bottom landing above a stairs.
	pub down: Option<(i8, i8)>,
}

/// Everything the path finder knows about one square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NavSquare {
	/// What stands on the square.
	pub obstacle: Obstacle,
	/// The piece on the square's north edge.
	pub north: EdgePiece,
	/// The piece on the square's west edge.
	pub west: EdgePiece,
	/// Where the square's stairs lead.
	pub stairs: Stairs,
}

/// A vehicle's hull seen from above: the corners of its outline, in square units, in order round the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VehicleHull {
	/// The four corners of the hull.
	pub corners: [(f64, f64); 4],
	/// The level the vehicle stands on.
	pub level: i32,
}

impl VehicleHull {
	/// The hull of a vehicle `width` wide and `length` long, centred on `centre`, facing along `forward` (x east, y south; any non-zero length).
	pub fn rectangle(
		centre: (f64, f64),
		forward: (f64, f64),
		width: f64,
		length: f64,
		level: i32,
	) -> VehicleHull {
		let norm = forward.0.hypot(forward.1);
		let (forward_x, forward_y) = (forward.0 / norm, forward.1 / norm);
		let (right_x, right_y) = (-forward_y, forward_x);
		let (half_width, half_length) = (width / 2.0, length / 2.0);
		let corner = |across: f64, along: f64| {
			(
				centre.0 + across * right_x * half_width + along * forward_x * half_length,
				centre.1 + across * right_y * half_width + along * forward_y * half_length,
			)
		};
		VehicleHull {
			corners: [corner(1.0, 1.0), corner(1.0, -1.0), corner(-1.0, -1.0), corner(-1.0, 1.0)],
			level,
		}
	}
}

/// The read-only view of the squares a route is planned over.
pub trait NavView {
	/// The square, or `None` when it is not loaded or does not exist (a route does not enter it, but a straight run may cross
	/// ground that is not loaded: spec N15).
	fn nav_square(
		&self,
		pos: SquarePos,
	) -> Option<NavSquare>;

	/// Adds to `out` the hulls of the vehicles whose outline comes within the given squares (low corner included, high corner not).
	/// The default has no vehicles.
	fn vehicle_hulls(
		&self,
		_low: (i32, i32),
		_high: (i32, i32),
		_out: &mut Vec<VehicleHull>,
	) {
	}
}
