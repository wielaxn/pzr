//! The walk a character was told to make: the calls of the path-find behaviour (`getPathFindBehavior2()`) over the character's [`PathGoal`] (spec
//! timed-actions TA26, player-locomotion PL-P1). The route and the steering are the player plugin's path follower's; these calls only give it the
//! goal, read how it stands and cancel it.

use pz_actors::{PathGoal, PathProgress, PathTarget};
use pz_entities::hecs::Entity;
use pz_lua::Exception;

use crate::support::host::{Host, fail};
use crate::support::target::Target;

/// Gives the character a walk to a place (the start of `pathToLocation`): any earlier walk of it is replaced.
pub fn walk_to_location(
	host: &Host,
	character: Entity,
	place: [f64; 3],
) -> Result<(), Exception> {
	let goal = PathGoal::to_location(place[0], place[1], place[2].floor() as i32);
	host.world_mut()?.insert_part(character, goal).map_err(fail)
}

/// Gives the character a walk to another character (`pathToCharacter`).
pub fn walk_to_character(
	host: &Host,
	character: Entity,
	target: Entity,
) -> Result<(), Exception> {
	host.world_mut()?.insert_part(character, PathGoal::to_character(target)).map_err(fail)
}

/// The walk of the character, when it has one.
pub fn goal_of(
	host: &Host,
	character: Entity,
) -> Result<Option<PathGoal>, Exception> {
	Ok(host.world()?.part::<PathGoal>(character).ok())
}

/// How the character's walk stands, as `update()` answers it: a character with no walk has nothing to wait for, so it answers `Failed`.
pub fn progress_of(
	host: &Host,
	character: Entity,
) -> Result<PathProgress, Exception> {
	Ok(goal_of(host, character)?.map_or(PathProgress::Failed, |goal| {
		if goal.cancelled {
			PathProgress::Failed
		} else {
			goal.progress
		}
	}))
}

/// Cancels the character's walk: nothing steers it any more (`cancel`).
pub fn cancel(
	host: &Host,
	character: Entity,
) -> Result<(), Exception> {
	let mut world = host.world_mut()?;
	let _ = world.change_part(character, |goal: &mut PathGoal| goal.cancelled = true);
	Ok(())
}

/// Forgets the character's walk altogether (`reset`, and the character's own `setPath2(nil)`).
pub fn forget(
	host: &Host,
	character: Entity,
) -> Result<(), Exception> {
	let _ = host.world_mut()?.runner.world.remove_one::<PathGoal>(character);
	Ok(())
}

/// The place the walk's target is kept at, when it is a place: the middle of its square (measured: the target of a walk to the square 10634 is 10634.5).
pub fn target_place(goal: &PathGoal) -> Option<[f64; 3]> {
	match goal.target {
		PathTarget::Location {
			x,
			y,
			z,
		} => Some([x.floor() + 0.5, y.floor() + 0.5, f64::from(z)]),
		PathTarget::Character(_) => None,
	}
}

/// The character the Lua object `target` names, for a `pathToCharacter` argument.
pub fn character_of(target: Option<Target>) -> Result<Entity, Exception> {
	match target {
		Some(Target::Player(entity)) => Ok(entity),
		_ => Err(fail("the target is not a character of the world")),
	}
}
