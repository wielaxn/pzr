//! The Lua class `zombie.pathfind.PathFindBehavior2`: the walk a character was told to make (spec timed-actions TA26, player-locomotion PL-P1). The calls
//! give the character a goal and read how it stands; the route and the steering are the path follower of the player plugin's.

use std::rc::Rc;

use pz_actors::{PathProgress, PathTarget};
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};
use crate::support::path_calls::{
	cancel, character_of, forget, goal_of, progress_of, walk_to_character, walk_to_location,
};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.pathfind.PathFindBehavior2";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "PathFindBehavior2", LONG_NAME);
	let b = asking(b);
	let b = answering(b);
	questions(b).build()
}

// pzr:dev D702 only the walks to a place (`pathToLocation`, `pathToLocationF`, taken as the square the place lies in) and to a character (`pathToCharacter`, to the square it stands on when asked) give a walk; the calls to the nearest of a list, a sound, a corpse, a seat or a vehicle are not built
/// The calls that give the character a walk.
fn asking(b: ClassBuilder) -> ClassBuilder {
	b.method("pathToLocation", &[INT, INT, INT], "void", |c| {
		let place = [c.int(0) as f64, c.int(1) as f64, c.int(2) as f64];
		walk_to_location(c.host, c.this_character()?, place)?;
		nothing()
	})
	.method("pathToLocationF", &[FLOAT, FLOAT, FLOAT], "void", |c| {
		walk_to_location(c.host, c.this_character()?, [c.float(0), c.float(1), c.float(2)])?;
		nothing()
	})
	.method("pathToCharacter", &[class("IsoGameCharacter")], "void", |c| {
		walk_to_character(c.host, c.this_character()?, character_of(c.target_arg(0)?)?)?;
		nothing()
	})
	.method("cancel", &[], "void", |c| {
		cancel(c.host, c.this_character()?)?;
		nothing()
	})
	.method("reset", &[], "void", |c| {
		forget(c.host, c.this_character()?)?;
		nothing()
	})
}

/// `update()`: how the walk stands now.
fn answering(b: ClassBuilder) -> ClassBuilder {
	b.method("update", &[], "BehaviorResult", |c| {
		let progress = progress_of(c.host, c.this_character()?)?;
		member(c, progress)
	})
}

fn member(
	c: &Ctx<'_, '_>,
	progress: PathProgress,
) -> Result<Return, Exception> {
	let name = match progress {
		PathProgress::Working => "Working",
		PathProgress::Succeeded => "Succeeded",
		PathProgress::Failed => "Failed",
	};
	let value = EnumValue::named(EnumClass::BehaviorResult, name)
		.ok_or_else(|| crate::support::host::fail("BehaviorResult has no such member"))?;
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Enum(value)))
}

/// The questions about the target and the walk.
fn questions(b: ClassBuilder) -> ClassBuilder {
	b.method("getTargetX", &[], "float", |c| Ok(Return::Float(target_axis(c, 0)?)))
		.method("getTargetY", &[], "float", |c| Ok(Return::Float(target_axis(c, 1)?)))
		.method("getTargetZ", &[], "float", |c| Ok(Return::Float(target_axis(c, 2)?)))
		.method("getIsCancelled", &[], "boolean", |c| {
			Ok(Return::Bool(goal_of(c.host, c.this_character()?)?.is_some_and(|goal| goal.cancelled)))
		})
		.method("hasStartedMoving", &[], "boolean", |c| {
			Ok(Return::Bool(goal_of(c.host, c.this_character()?)?.is_some_and(|goal| goal.started_moving)))
		})
		.method("shouldBeMoving", &[], "boolean", |c| Ok(Return::Bool(walking(c)?)))
		.method("isMovingUsingPathFind", &[], "boolean", |c| Ok(Return::Bool(walking(c)?)))
		.method("getPathLength", &[], "float", |c| {
			let length = goal_of(c.host, c.this_character()?)?.map_or(0.0, |goal| goal.length);
			Ok(Return::Float(length as f32))
		})
		.method("isGoalLocation", &[], "boolean", |c| Ok(Return::Bool(goal_is_location(c)?)))
		.method("isGoalCharacter", &[], "boolean", |c| Ok(Return::Bool(goal_is_character(c)?)))
		.method("isGoalNone", &[], "boolean", |c| {
			Ok(Return::Bool(goal_of(c.host, c.this_character()?)?.is_none()))
		})
		.method("allowTurnAnimation", &[BOOLEAN], "void", |_| nothing())
}

/// A walk is on (measured: from the first update of the action, before the route is back, until it is over).
fn walking(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	Ok(goal_of(c.host, c.this_character()?)?.is_some_and(|goal| goal.is_active()))
}

fn goal_is_location(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let goal = goal_of(c.host, c.this_character()?)?;
	Ok(goal.is_some_and(|goal| matches!(goal.target, PathTarget::Location { .. })))
}

fn goal_is_character(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let goal = goal_of(c.host, c.this_character()?)?;
	Ok(goal.is_some_and(|goal| matches!(goal.target, PathTarget::Character(_))))
}

/// One axis of the place the walk goes to; 0 with no walk or a walk to a character.
fn target_axis(
	c: &Ctx<'_, '_>,
	axis: usize,
) -> Result<f32, Exception> {
	let place = goal_of(c.host, c.this_character()?)?.and_then(|goal| crate::support::path_calls::target_place(&goal));
	Ok(place.map_or(0.0, |place| place[axis] as f32))
}
