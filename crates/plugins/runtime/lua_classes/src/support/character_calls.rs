//! Helpers shared by the class files that were one file in the first sim API (support/sim_character.rs).

use pz_lua::Exception;

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;

/// The character the call was made on, when it is an entity of the world.
pub(crate) fn player(ctx: &Ctx<'_, '_>) -> Result<pz_entities::hecs::Entity, Exception> {
	match ctx.this()? {
		Target::Player(handle) => Ok(handle),
		_ => Err(fail("this character is not in the world")),
	}
}
