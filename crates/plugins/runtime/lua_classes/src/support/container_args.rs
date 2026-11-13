//! Reading the container a call was made on, and the container arguments of its calls.

use pz_actors::Inventory;
use pz_entities::hecs::Entity;
use pz_items::inventory::ContainerId;
use pz_lua::Exception;

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::target::Target;

/// The container the call was made on.
pub fn this_container(c: &Ctx<'_, '_>) -> Result<ContainerId, Exception> {
	match c.this()? {
		Target::Container(container) => Ok(container),
		_ => Err(fail("not an item container")),
	}
}

/// The character whose own inventory this container is.
pub fn owner_of_inventory(
	c: &Ctx<'_, '_>,
	container: ContainerId,
) -> Result<Option<Entity>, Exception> {
	let world = c.host.world()?;
	let mut inventories = world.runner.world.query::<(Entity, &Inventory)>();
	Ok(inventories
		.iter()
		.find(|(_, inventory)| inventory.container == container)
		.map(|(entity, _)| entity))
}
