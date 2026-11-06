//! The route a zombie walks, and what it needs from the simulation to get one (spec `sim/navigation.md` N7, N16 to N22).
//!
//! The simulation owns the path finder and the delay of its answers; the zombies ask through a [`RouteDesk`]. An answer comes back
//! a few updates later as a [`WalkedRoute`]: the corner points, and for each point just after something to cross, what that is.

use pz_entities::Handle;
use pz_nav::{CornerFlags, EdgePiece, NavSquare, NavView, PathAnswer, Route};
use pz_world::SquarePos;

/// The name of one request in flight, given back when it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteTicket(pub u64);

/// How the zombies ask for routes. `pz-sim` implements it over its path service.
pub trait RouteDesk {
	/// Asks for a route from the centre of `from` to the centre of `to`; `None` when the asker cannot be given routes.
	fn ask(&mut self, who: Handle, from: SquarePos, to: SquarePos) -> Option<RouteTicket>;

	/// The answer of a request once it is due, taken from the desk.
	fn take_answer(&mut self, ticket: RouteTicket) -> Option<PathAnswer>;

	/// The piece on the edge between two squares that touch (orthogonally), as the world shows it.
	fn edge_piece_between(&mut self, from: SquarePos, to: SquarePos) -> Option<EdgePiece>;

	/// Whether the door on the edge between two squares is open, as the world shows it. The default, for a desk with no world, is that
	/// every door is shut.
	fn door_is_open(&self, _from: SquarePos, _to: SquarePos) -> bool {
		false
	}
}

/// What lies across the edge a route steps over at a crossing point (spec N17 to N20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossingKind {
	/// An open door: walked through without a pause.
	OpenDoor,
	/// A closed door: the zombie does not open it and a lone zombie does not hit it (N17).
	ClosedDoor,
	/// A closed window: hit until the glass breaks, then climbed (N18).
	ClosedWindow,
	/// An open, broken or smashed window: climbed (N18).
	ClimbableWindow,
	/// A low fence: hopped (N19).
	LowFence,
	/// A wall piece a player built: the client's zombie walks up to it and asks again, never crossing (N20).
	ThumpWall,
}

/// What a crossing is, from the piece on the edge and the door's state.
pub fn classify_crossing(piece: EdgePiece, door_open: bool) -> Option<CrossingKind> {
	match piece {
		EdgePiece::Door if door_open => Some(CrossingKind::OpenDoor),
		EdgePiece::Door => Some(CrossingKind::ClosedDoor),
		EdgePiece::Window { open: false } => Some(CrossingKind::ClosedWindow),
		EdgePiece::Window { open: true } | EdgePiece::WindowHole | EdgePiece::BareSash => {
			Some(CrossingKind::ClimbableWindow)
		}
		EdgePiece::LowFence => Some(CrossingKind::LowFence),
		EdgePiece::ThumpWall => Some(CrossingKind::ThumpWall),
		EdgePiece::None | EdgePiece::Wall | EdgePiece::TallFence => None,
	}
}

/// The piece on the edge between two squares that touch, read from a navigation view: the west edge belongs to the square east of it
/// and the north edge to the square south of it. Squares that do not touch orthogonally have no edge between them.
pub fn piece_between(view: &dyn NavView, from: SquarePos, to: SquarePos) -> Option<EdgePiece> {
	let (dx, dy) = (to.x - from.x, to.y - from.y);
	let piece = match (dx, dy) {
		(1, 0) => view.nav_square(to).map(|square: NavSquare| square.west),
		(-1, 0) => view.nav_square(from).map(|square| square.west),
		(0, 1) => view.nav_square(to).map(|square| square.north),
		(0, -1) => view.nav_square(from).map(|square| square.north),
		_ => None,
	};
	piece.filter(|piece| *piece != EdgePiece::None)
}

/// One corner of a route being walked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoutePoint {
	/// East-west position in squares.
	pub x: f64,
	/// North-south position in squares.
	pub y: f64,
	/// The level.
	pub level: i32,
	/// What lies between the previous point and this one, for a point flagged as just after a crossing.
	pub crossing: Option<CrossingKind>,
}

/// A route being walked: its points and the index of the one the zombie is heading to.
#[derive(Debug, Clone, PartialEq)]
pub struct WalkedRoute {
	/// The corner points; the first is the square the zombie asked from.
	pub points: Vec<RoutePoint>,
	/// The point being walked to.
	pub next: usize,
}

impl WalkedRoute {
	/// Reads what lies at each crossing point of an answered route, through the desk.
	pub fn from_route(route: &Route, desk: &mut dyn RouteDesk) -> WalkedRoute {
		let mut points: Vec<RoutePoint> = Vec::with_capacity(route.points.len());
		for point in &route.points {
			let crossing = if point.flags.contains(CornerFlags::CROSSING) {
				points.last().and_then(|before| {
					crossing_between(desk, before, point.x, point.y, point.level)
				})
			} else {
				None
			};
			points.push(RoutePoint {
				x: f64::from(point.x),
				y: f64::from(point.y),
				level: point.level,
				crossing,
			});
		}
		WalkedRoute { points, next: 1 }
	}

	/// The last point of the route.
	pub fn end(&self) -> Option<&RoutePoint> {
		self.points.last()
	}

	/// The point being walked to, if the route is not finished.
	pub fn next_point(&self) -> Option<&RoutePoint> {
		self.points.get(self.next)
	}

	/// Whether the route is only a straight run from the start to the end, with nothing to cross.
	pub fn is_straight_run(&self) -> bool {
		self.points.len() == 2 && self.points[1].crossing.is_none()
	}
}

fn crossing_between(
	desk: &mut dyn RouteDesk,
	before: &RoutePoint,
	x: f32,
	y: f32,
	level: i32,
) -> Option<CrossingKind> {
	let from = SquarePos::new(
		before.x.floor() as i32,
		before.y.floor() as i32,
		before.level,
	);
	let to = SquarePos::new(x.floor() as i32, y.floor() as i32, level);
	let piece = desk.edge_piece_between(from, to)?;
	classify_crossing(piece, desk.door_is_open(from, to))
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec: navigation N17 to N20: what a zombie does depends on the kind of crossing.
	#[test]
	fn each_edge_piece_is_a_kind_of_crossing() {
		assert_eq!(
			classify_crossing(EdgePiece::Door, false),
			Some(CrossingKind::ClosedDoor)
		);
		assert_eq!(
			classify_crossing(EdgePiece::Door, true),
			Some(CrossingKind::OpenDoor)
		);
		assert_eq!(
			classify_crossing(EdgePiece::Window { open: false }, false),
			Some(CrossingKind::ClosedWindow)
		);
		for climbable in [
			EdgePiece::Window { open: true },
			EdgePiece::WindowHole,
			EdgePiece::BareSash,
		] {
			assert_eq!(
				classify_crossing(climbable, false),
				Some(CrossingKind::ClimbableWindow)
			);
		}
		assert_eq!(
			classify_crossing(EdgePiece::LowFence, false),
			Some(CrossingKind::LowFence)
		);
		assert_eq!(
			classify_crossing(EdgePiece::ThumpWall, false),
			Some(CrossingKind::ThumpWall)
		);
		assert_eq!(classify_crossing(EdgePiece::TallFence, false), None);
	}
}
