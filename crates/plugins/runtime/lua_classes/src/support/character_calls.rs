//! Helpers shared by the class files that were one file in the first sim API (support/sim_character.rs).

use pz_entities::hecs::Entity;
use pz_items::inventory::{ContainerId, FloorSquare, ItemId};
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

/// The inventory of the character the call was made on.
pub(crate) fn inventory(
	ctx: &Ctx<'_, '_>,
	character: Entity,
) -> Result<ContainerId, Exception> {
	ctx.host.world()?.inventory_of(character).map_err(fail)
}

/// Argument `index` as an item, or `None` for nil.
pub(crate) fn optional_item_arg(
	ctx: &Ctx<'_, '_>,
	index: usize,
) -> Result<Option<ItemId>, Exception> {
	match ctx.target_arg(index)? {
		Some(Target::Item(item)) => Ok(Some(item)),
		None => Ok(None),
		Some(_) => Err(fail(format!("argument {} is not an item", index + 1))),
	}
}

/// The square under the character: the one an item it drops lies on.
pub(crate) fn floor_square_of(
	ctx: &Ctx<'_, '_>,
	character: Entity,
) -> FloorSquare {
	let [x, y, z] = ctx.host.position(Target::Player(character));
	FloorSquare {
		x: x.floor() as i32,
		y: y.floor() as i32,
		z: z.floor() as i32,
	}
}
