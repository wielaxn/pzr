//! How the methods of `BodyPart` reach the part they were called on: its injuries, to read or to change, and the world's draws for a new wound.

use pz_actors::body_parts::{BodyPart, PartInjury};
use pz_entities::hecs::Entity;
use pz_lua::Exception;

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;
use crate::support::world_calls::WorldCalls;

/// The character and the part the call was made on.
pub fn body_part_of(c: &Ctx<'_, '_>) -> Result<(Entity, BodyPart), Exception> {
	match c.this()? {
		Target::BodyPart(handle, part) => Ok((handle, part)),
		_ => Err(fail("not a body part")),
	}
}

/// What `read` makes of the injuries of the part the call was made on.
pub fn read_injury<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&PartInjury) -> R,
) -> Result<R, Exception> {
	let (handle, part) = body_part_of(c)?;
	let world = c.host.world()?;
	let injuries = world.injuries_mut(handle).map_err(fail)?;
	Ok(read(injuries.part(part)))
}

/// Changes the injuries of the part the call was made on.
pub fn change_injury(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut PartInjury),
) -> Result<(), Exception> {
	let (handle, part) = body_part_of(c)?;
	let world = c.host.world()?;
	let mut injuries = world.injuries_mut(handle).map_err(fail)?;
	change(injuries.part_mut(part));
	Ok(())
}
