//! The calls of a character about the walk it was told to make: the behaviour object, and the character's own path (spec timed-actions TA26).

use pz_lua::{ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::character_calls::player;
use crate::support::params::nothing;
use crate::support::path_calls::{forget, goal_of};
use crate::support::target::Target;

// pzr:dev D700 a character's path is not a Lua object: `getPath2` answers nothing and `hasPath` says whether a walk is on, so no script can read the corner points of a route
/// Adds the members to `IsoGameCharacter`.
pub fn path_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getPathFindBehavior2", &[], "PathFindBehavior2", |c| {
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::PathFinding(player(c)?)))
	})
	.method("hasPath", &[], "boolean", |c| {
		Ok(Return::Bool(goal_of(c.host, player(c)?)?.is_some_and(|goal| goal.is_active())))
	})
	.method("getPath2", &[], "Path", |_| Ok(Return::Null))
	.method("setPath2", &[ParamType::Object], "void", |c| {
		forget(c.host, player(c)?)?;
		nothing()
	})
}
