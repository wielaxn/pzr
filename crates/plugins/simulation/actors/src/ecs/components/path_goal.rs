//! The place a character was told to walk to (spec timed-actions TA26, player-locomotion PL-P1).

use pz_entities::hecs::Entity;

/// What the character walks to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathTarget {
	/// A place on the map: the square it names, by its corner coordinates.
	Location {
		x: f64,
		y: f64,
		z: i32,
	},
	/// Another character, followed to the square it stands on when the route is asked for.
	Character(Entity),
}

/// How the walk stands, as the path-find behaviour's update answers it to the Lua.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathProgress {
	/// The route is being asked for or followed.
	Working,
	/// The character arrived.
	Succeeded,
	/// There is no route, or it cannot be walked.
	Failed,
}

/// The walk a character was told to make (`getPathFindBehavior2():pathToLocation`). The Lua call makes it; the path follower of the player plugin
/// asks for the route, steers the character along it and writes the progress; the Lua's update reads the progress and the call that cancels it
/// ends the walk. A character with none is walking nowhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathGoal {
	pub target: PathTarget,
	pub progress: PathProgress,
	/// The player plugin's path follower has asked the path service for the route (a new goal has not been asked for yet).
	pub asked: bool,
	/// The Lua cancelled the walk: nothing steers the character any more.
	pub cancelled: bool,
	/// The character has taken its first step along the route.
	pub started_moving: bool,
	/// The follower steers the character now: the character is moving because of the route.
	pub steering: bool,
	/// The length of the route in squares, when it is known.
	pub length: f64,
}

impl PathGoal {
	/// A walk to a place, not asked for yet.
	pub fn to_location(
		x: f64,
		y: f64,
		z: i32,
	) -> PathGoal {
		PathGoal::to(PathTarget::Location {
			x,
			y,
			z,
		})
	}

	/// A walk to another character.
	pub fn to_character(character: Entity) -> PathGoal {
		PathGoal::to(PathTarget::Character(character))
	}

	fn to(target: PathTarget) -> PathGoal {
		PathGoal {
			target,
			progress: PathProgress::Working,
			asked: false,
			cancelled: false,
			started_moving: false,
			steering: false,
			length: 0.0,
		}
	}

	/// The walk is on: not cancelled and not over.
	pub fn is_active(&self) -> bool {
		!self.cancelled && self.progress == PathProgress::Working
	}
}
