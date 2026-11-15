//! The members of a container that say where it is and what state it is in: its type, its parent, its bag, its outermost container, the character
//! whose inventory it is, its source square, the two flags (spec: sim/inventory-engine.md CO6, CO10, CO11).

use pz_items::inventory::{ContainerId, Holder};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_args::{owner_of_inventory, this_container};
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, TEXT, class, nothing};
use crate::support::target::Target;

/// Adds `getType`, `getParent`, `getCharacter`, `getContainingItem`, `getOutermostContainer`, `getSourceGrid`, `isInCharacterInventory`,
/// `isInside` and the flag members.
pub fn place_members(b: ClassBuilder) -> ClassBuilder {
	let b = ownership_members(b);
	let b = chain_members(b);
	flag_members(b)
}

/// The object the container belongs to: the character for a character's own inventory, otherwise what the script that made it said.
fn parent_target(
	c: &Ctx<'_, '_>,
	container: ContainerId,
) -> Result<Option<Target>, Exception> {
	let is_inventory =
		matches!(c.host.world()?.items().container(container).holder(), Holder::Character(_));
	if is_inventory {
		return Ok(owner_of_inventory(c, container)?.map(Target::Player));
	}
	Ok(c.host.container_places().parent(container))
}

fn object_or_nil(
	c: &Ctx<'_, '_>,
	target: Option<Target>,
) -> Result<Return, Exception> {
	match target {
		Some(target) => {
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		}
		None => Ok(Return::Null),
	}
}

fn ownership_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getType", &[], "String", |c| {
		let world = c.host.world()?;
		Ok(Return::Text(world.items().container(this_container(c)?).container_type().to_owned()))
	})
	.method("getParent", &[], "IsoObject", |c| {
		let parent = parent_target(c, this_container(c)?)?;
		object_or_nil(c, parent)
	})
	.method("getCharacter", &[], "IsoGameCharacter", |c| {
		let parent = parent_target(c, this_container(c)?)?;
		object_or_nil(c, parent.filter(|target| matches!(target, Target::Player(_))))
	})
	.method("getSourceGrid", &[], "IsoGridSquare", |c| {
		let square = c.host.container_places().square(this_container(c)?);
		object_or_nil(c, square.map(Target::Square))
	})
}

fn chain_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getContainingItem", &[], "InventoryItem", |c| {
		let bag = c.host.world()?.items().containing_item(this_container(c)?);
		object_or_nil(c, bag.map(Target::Item))
	})
	.method("getOutermostContainer", &[], "ItemContainer", |c| {
		let outermost = c.host.world()?.items().outermost_container(this_container(c)?);
		object_or_nil(c, Some(Target::Container(outermost)))
	})
	.method("isInCharacterInventory", &[class("IsoGameCharacter")], "boolean", |c| {
		let container = this_container(c)?;
		let Target::Player(character) = c.character_arg(0)? else {
			return Ok(Return::Bool(false));
		};
		let world = c.host.world()?;
		let inventory = world.inventory_of(character).map_err(fail)?;
		Ok(Return::Bool(world.items().is_in_inventory(container, inventory)))
	})
	.method("isInside", &[class("InventoryItem")], "boolean", |c| {
		let container = this_container(c)?;
		let item = c.item_arg(0)?;
		Ok(Return::Bool(c.host.world()?.items().is_inside(container, item)))
	})
}

fn flag_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isDrawDirty", &[], "boolean", |c| {
		Ok(Return::Bool(c.host.world()?.items().container(this_container(c)?).is_draw_dirty()))
	})
	.method("setDrawDirty", &[BOOLEAN], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().set_draw_dirty(container, c.bool(0));
		nothing()
	})
	.method("isDirty", &[], "boolean", |c| {
		Ok(Return::Bool(c.host.world()?.items().container(this_container(c)?).is_dirty()))
	})
	.method("setDirty", &[BOOLEAN], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().set_dirty(container, c.bool(0));
		nothing()
	})
	.method("isExplored", &[], "boolean", |c| {
		Ok(Return::Bool(c.host.world()?.items().container(this_container(c)?).is_explored()))
	})
	.method("setExplored", &[BOOLEAN], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().set_explored(container, c.bool(0));
		nothing()
	})
	.method("getCustomName", &[], "String", |c| {
		let world = c.host.world()?;
		let name = world.items().container(this_container(c)?).custom_name().map(str::to_owned);
		Ok(name.map_or(Return::Null, Return::Text))
	})
	.method("setCustomName", &[TEXT], "void", |c| {
		let container = this_container(c)?;
		let name = c.text(0)?.to_owned();
		c.host.world_mut()?.items_mut().set_container_custom_name(container, Some(name));
		nothing()
	})
	// pzr:dev D436 no vehicle exists yet, so no container is a vehicle's part or an occupied seat
	.method("getVehiclePart", &[], "VehiclePart", |_| Ok(Return::Null))
	.method("isOccupiedVehicleSeat", &[], "boolean", |_| Ok(Return::Bool(false)))
	// pzr:dev D438 no container is locked to a character: the locks of built containers belong to the building rules, which do not exist yet
	.method("isLockedToCharacter", &[class("IsoGameCharacter")], "boolean", |_| {
		Ok(Return::Bool(false))
	})
	// pzr:dev D439 a container is empty or unwanted exactly when it holds nothing: the stock's filter of unwanted items is not specified
	.method("isEmptyOrUnwanted", &[class("IsoPlayer")], "boolean", |c| {
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().container(this_container(c)?).items().is_empty()))
	})
	// pzr:dev D440 containers are not processed as they are in the stock (cooking and similar), so there is nothing to take the items out of
	.method("removeItemsFromProcessItems", &[], "void", |_| nothing())
	// pzr:dev D434 a single-player game has no server to ask for the items of a container, so the call does nothing
	.method("requestServerItemsForContainer", &[], "void", |_| nothing())
}
