//! The route a walking player follows: the corner points of the path finder's answer, walked one after the other (spec player-locomotion PL-P1,
//! timed-actions TA26). The measured rules of the stock's player are in `spec/sim/player-locomotion.md` PL-P2 to PL-P6.

use pz_nav::Route;

/// The player stops moving when no more than this is left to the end of the route at the start of an update (PL-P3, measured: the walk and the run
/// stopped between 0.0483 and 0.0527 squares from the end).
pub const ARRIVAL_DISTANCE: f64 = 0.05;

/// A corner of the route but the last counts as reached, and the player turns to the next, when no more than this is left to it (PL-P4).
pub const CORNER_REACH: f64 = 0.05;

/// A corner counts as passed when the player is beyond it along the way it came and no further from it than this: a player that something pushed off
/// the line (a wall's edge) must not circle a corner it cannot reach to within [`CORNER_REACH`].
// pzr:dev D703 a corner of the route is also left behind when the player is past it by no more than half a square, so a push off the line does not make the walk circle the corner for ever; the stock's follower is not measured for it
pub const CORNER_PASS_DISTANCE: f64 = 0.5;

/// A closed door on the route is opened when the player comes nearer than this to the door's plane (PL-P5, measured: a walk of six squares to a door
/// opened it one update after the player's distance to the plane fell under 0.5; a walk that began 0.5 from the plane opened it one update after the
/// first step).
pub const DOOR_OPEN_DISTANCE: f64 = 0.5;

/// One corner of the course.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
	pub at: (f64, f64),
	/// The route steps across a door, window, frame or fence just before this point (the path finder's crossing mark).
	pub crossing: bool,
}

/// A crossing the player is about to make: the two squares on either side of it, by their corner coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossing {
	pub from: (i32, i32),
	pub to: (i32, i32),
}

/// Where the player is headed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heading {
	/// On towards the next corner along this unit direction (east, south).
	Toward((f64, f64)),
	/// Close enough to the end of the route: the player stops, and the end is the point it settles on.
	Arrived((f64, f64)),
}

/// The corners still to walk.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
	/// The corners of the route, the start first.
	corners: Vec<Corner>,
	/// The corner the player walks to now.
	next: usize,
	/// The last corner whose crossing was handed on (a crossing is handled once).
	crossing_handled: usize,
	/// The last corner whose window was climbed through (a window is climbed once).
	window_handled: usize,
}

impl Course {
	/// The course of a route: the corner points, of which the first is the square the player starts on.
	pub fn of_route(route: &Route) -> Course {
		let corners = route
			.points
			.iter()
			.map(|point| Corner {
				at: (f64::from(point.x), f64::from(point.y)),
				crossing: point.flags.contains(pz_nav::CornerFlags::CROSSING),
			})
			.collect();
		Course {
			corners,
			next: 1,
			crossing_handled: 0,
			window_handled: 0,
		}
	}

	/// The end of the route, when it has one.
	pub fn end(&self) -> Option<(f64, f64)> {
		self.corners.last().map(|corner| corner.at)
	}

	/// The corner the player walks to now.
	pub fn next_corner(&self) -> Option<Corner> {
		self.corners.get(self.next).copied()
	}

	/// The crossing the player is nearer to than [`DOOR_OPEN_DISTANCE`], when it was not handed on yet. A crossing lies between a corner and the one after it
	/// (the one that carries the mark), the middle of the two being the plane of what is crossed.
	pub fn crossing_near(
		&mut self,
		at: (f64, f64),
	) -> Option<Crossing> {
		let marked = (self.next..self.corners.len()).find(|&index| self.corners[index].crossing)?;
		if marked <= self.crossing_handled || marked == 0 {
			return None;
		}
		let (before, after) = (self.corners[marked - 1].at, self.corners[marked].at);
		let plane = ((before.0 + after.0) / 2.0, (before.1 + after.1) / 2.0);
		if distance(at, plane) >= DOOR_OPEN_DISTANCE {
			return None;
		}
		self.crossing_handled = marked;
		Some(Crossing {
			from: (before.0.floor() as i32, before.1.floor() as i32),
			to: (after.0.floor() as i32, after.1.floor() as i32),
		})
	}

	/// The crossing whose near corner (the square centre before it) the player has reached, with that corner, when it was not handed on. A window on the
	/// route is climbed through from there (measured: the walk action stopped on the corner and began the climb in the next update).
	pub fn crossing_at_near_corner(
		&mut self,
		at: (f64, f64),
	) -> Option<(Crossing, (f64, f64))> {
		let marked = (self.next..self.corners.len()).find(|&index| self.corners[index].crossing)?;
		if marked <= self.window_handled || marked == 0 {
			return None;
		}
		let (before, after) = (self.corners[marked - 1].at, self.corners[marked].at);
		if distance(at, before) > CORNER_REACH {
			return None;
		}
		self.window_handled = marked;
		self.next = marked;
		let crossing = Crossing {
			from: (before.0.floor() as i32, before.1.floor() as i32),
			to: (after.0.floor() as i32, after.1.floor() as i32),
		};
		Some((crossing, before))
	}

	/// How far is left along the corners from `at` (what the behaviour's path length reads).
	pub fn remaining(
		&self,
		at: (f64, f64),
	) -> f64 {
		let mut length = 0.0;
		let mut from = at;
		for corner in self.corners.iter().skip(self.next) {
			length += distance(from, corner.at);
			from = corner.at;
		}
		length
	}

	/// The heading from `at`: corners that are reached are left behind, the last one ends the walk.
	pub fn head_from(
		&mut self,
		at: (f64, f64),
	) -> Heading {
		loop {
			let Some(corner) = self.next_corner() else {
				return Heading::Arrived(at);
			};
			let left = distance(at, corner.at);
			let last = self.next + 1 == self.corners.len();
			if last && left <= ARRIVAL_DISTANCE {
				return Heading::Arrived(corner.at);
			}
			if !last && (left <= CORNER_REACH || self.is_past(at, corner)) {
				self.next += 1;
				continue;
			}
			return Heading::Toward(unit(at, corner.at));
		}
	}
}

impl Course {
	/// The player has gone by the corner it walks to: it is on the far side of the plane through the corner square to the way it came, and near it.
	fn is_past(
		&self,
		at: (f64, f64),
		corner: Corner,
	) -> bool {
		let before = self.corners[self.next - 1].at;
		let along = (corner.at.0 - before.0, corner.at.1 - before.1);
		let beyond = (at.0 - corner.at.0, at.1 - corner.at.1);
		along.0 * beyond.0 + along.1 * beyond.1 > 0.0
			&& distance(at, corner.at) <= CORNER_PASS_DISTANCE
	}
}

fn distance(
	from: (f64, f64),
	to: (f64, f64),
) -> f64 {
	(to.0 - from.0).hypot(to.1 - from.1)
}

/// The unit vector from one point to another; east when they are the same.
fn unit(
	from: (f64, f64),
	to: (f64, f64),
) -> (f64, f64) {
	let length = distance(from, to);
	if length == 0.0 {
		return (1.0, 0.0);
	}
	((to.0 - from.0) / length, (to.1 - from.1) / length)
}

#[cfg(test)]
mod tests {
	use pz_nav::{CornerFlags, CornerPoint};

	use super::*;

	fn route(points: &[(f32, f32)]) -> Route {
		Route {
			points: points
				.iter()
				.map(|&(x, y)| CornerPoint {
					x,
					y,
					level: 0,
					flags: CornerFlags::default(),
				})
				.collect(),
			length: 0.0,
		}
	}

	/// A window on the route is handed on once, when the player has reached the corner before it, and the corner comes with it.
	#[test]
	fn a_crossing_is_handed_on_from_the_corner_before_it_once() {
		let mut course =
			Course::of_route(&marked(&[(8.5, 3.5, false), (2.5, 3.5, false), (1.5, 3.5, true)]));
		assert_eq!(course.crossing_at_near_corner((3.5, 3.5)), None);
		assert_eq!(course.crossing_at_near_corner((2.4, 3.5)), None, "not quite on the corner");
		let (crossing, corner) =
			course.crossing_at_near_corner((2.47, 3.5)).expect("at the corner");
		assert_eq!(
			(crossing, corner),
			(
				Crossing {
					from: (2, 3),
					to: (1, 3)
				},
				(2.5, 3.5)
			)
		);
		assert_eq!(course.crossing_at_near_corner((2.5, 3.5)), None, "a window is climbed once");
		assert_eq!(
			course.next_corner().map(|corner| corner.at),
			Some((1.5, 3.5)),
			"the walk goes on to the corner beyond it"
		);
	}

	#[test]
	fn a_straight_route_heads_for_its_end_until_the_player_is_close_enough() {
		let mut course = Course::of_route(&route(&[(1.5, 1.5), (7.5, 1.5)]));
		assert_eq!(course.head_from((1.5, 1.5)), Heading::Toward((1.0, 0.0)));
		assert_eq!(course.head_from((7.45, 1.5)), Heading::Arrived((7.5, 1.5)));
		assert_eq!(course.head_from((7.4, 1.5)), Heading::Toward((1.0, 0.0)));
	}

	#[test]
	fn a_corner_that_is_reached_is_left_behind() {
		let mut course = Course::of_route(&route(&[(0.5, 0.5), (4.5, 0.5), (4.5, 4.5)]));
		assert_eq!(course.head_from((3.0, 0.5)), Heading::Toward((1.0, 0.0)));
		assert_eq!(course.head_from((4.5, 0.5)), Heading::Toward((0.0, 1.0)));
		assert_eq!(course.next_corner().map(|corner| corner.at), Some((4.5, 4.5)));
	}

	#[test]
	fn the_length_left_runs_along_the_corners() {
		let mut course = Course::of_route(&route(&[(0.5, 0.5), (4.5, 0.5), (4.5, 4.5)]));
		assert!((course.remaining((0.5, 0.5)) - 8.0).abs() < 1e-9);
		course.head_from((4.5, 0.5));
		assert!((course.remaining((4.5, 2.5)) - 2.0).abs() < 1e-9);
	}

	fn marked(points: &[(f32, f32, bool)]) -> Route {
		Route {
			points: points
				.iter()
				.map(|&(x, y, crossing)| CornerPoint {
					x,
					y,
					level: 0,
					flags: if crossing {
						CornerFlags::CROSSING
					} else {
						CornerFlags::default()
					},
				})
				.collect(),
			length: 0.0,
		}
	}

	/// PL-P5: the door between the square before and the square after is handed on once, when the player is nearer than half a square to its plane.
	#[test]
	fn a_door_on_the_route_is_handed_on_once_when_the_player_is_near_its_plane() {
		let mut course =
			Course::of_route(&marked(&[(8.5, 3.5, false), (2.5, 3.5, false), (1.5, 3.5, true)]));
		assert_eq!(course.crossing_near((5.0, 3.5)), None);
		assert_eq!(
			course.crossing_near((2.45, 3.5)),
			Some(Crossing {
				from: (2, 3),
				to: (1, 3)
			})
		);
		assert_eq!(course.crossing_near((2.5, 3.5)), None, "a crossing is handled once");
	}
}
