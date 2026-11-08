//! A route request and its answer.

use pz_world::view::SquarePos;

use crate::logic::view::Actor;

/// A request for a route: a character of a kind goes from one square centre to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathRequest {
	/// The kind of character that asks.
	pub actor: Actor,
	/// The square the character stands on.
	pub start: SquarePos,
	/// The square it wants to reach.
	pub goal: SquarePos,
}

/// Marks on a corner point (spec N7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CornerFlags(pub u32);

impl CornerFlags {
	/// The route has just stepped across something that has to be opened, broken or climbed.
	pub const CROSSING: CornerFlags = CornerFlags(65536);
	/// The point is on a detour round a vehicle.
	pub const VEHICLE_DETOUR: CornerFlags = CornerFlags(8);

	/// Whether every bit of `other` is set.
	pub fn contains(
		self,
		other: CornerFlags,
	) -> bool {
		self.0 & other.0 == other.0 && other.0 != 0
	}
}

/// One corner of a route.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerPoint {
	/// East-west position, in squares.
	pub x: f32,
	/// North-south position, in squares.
	pub y: f32,
	/// The level the character stands on at this point.
	pub level: i32,
	/// Marks on the point.
	pub flags: CornerFlags,
}

/// A route: the corner points from the character's own square centre to the goal square centre, and its length.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Route {
	/// The corner points; the first is the start square's centre.
	pub points: Vec<CornerPoint>,
	/// The sum of the straight pieces between the points (a change of level adds nothing).
	pub length: f64,
}

impl Route {
	/// Empties the route, keeping its memory.
	pub fn clear(&mut self) {
		self.points.clear();
		self.length = 0.0;
	}
}

/// How a request ended, with the route left in the buffer the caller gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathStatus {
	/// A route was found.
	Found,
	/// No route exists, or the start or goal cannot be used.
	Failed,
	/// The start and the goal are the same square.
	Arrived,
}

/// The answer to a request, owning its route.
#[derive(Debug, Clone, PartialEq)]
pub enum PathAnswer {
	/// A route was found.
	Found(Route),
	/// No route exists, or the start or goal cannot be used.
	Failed,
	/// The start and the goal are the same square.
	Arrived,
}

impl PathAnswer {
	/// How the request ended.
	pub fn status(&self) -> PathStatus {
		match self {
			PathAnswer::Found(_) => PathStatus::Found,
			PathAnswer::Failed => PathStatus::Failed,
			PathAnswer::Arrived => PathStatus::Arrived,
		}
	}
}
