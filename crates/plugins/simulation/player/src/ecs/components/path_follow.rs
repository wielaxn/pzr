//! The player's walk along a route (spec player-locomotion PL-P1 to PL-P6): where the walk stands between ticks.

use pz_nav::PathTicket;

use crate::logic::path_course::Course;
use crate::logic::path_walk::StuckWatch;

/// Which part of the walk the player is in.
#[derive(Debug, Clone, PartialEq)]
pub enum FollowStage {
	/// The route is asked for and not back yet.
	Waiting(PathTicket),
	/// Walking the corners of the route.
	Walking(Course),
	/// Climbing through a window of the route: the animation plugin runs the climb; when it is over the walk goes on along the course. `waited` counts the
	/// updates the climb was not started: a game with no animation never starts it, and the walk fails.
	Climbing {
		course: Course,
		started: bool,
		waited: u32,
	},
	/// Stopped at the end: the last of the way to the exact point is made at a creep, and the walk is reported as over a while later.
	Settling {
		point: (f64, f64),
		over_at_tick: u64,
	},
	/// The walk was reported as over.
	Over,
}

/// What the walk asks of the player's movement this tick: the direction the keys would give.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Steer {
	/// A unit vector, east and south.
	pub direction: (f64, f64),
	/// The angle the body turns to, radians, single precision.
	pub wanted_angle: f32,
}

/// The state of the walk a [`PathGoal`](pz_actors::PathGoal) asked for. The follower makes it when it asks for the route and takes it away when the goal is gone.
#[derive(Debug, Clone, PartialEq)]
pub struct PathFollow {
	pub stage: FollowStage,
	/// The steering of this tick, when the walk moves the player.
	pub steer: Option<Steer>,
	/// Whether the steering gets the player anywhere.
	pub watch: StuckWatch,
}

impl PathFollow {
	/// A walk that waits for its route.
	pub fn waiting(ticket: PathTicket) -> PathFollow {
		PathFollow {
			stage: FollowStage::Waiting(ticket),
			steer: None,
			watch: StuckWatch::default(),
		}
	}
}
