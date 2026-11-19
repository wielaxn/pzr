//! The members of an item that read and write its plain fields and say where it is (spec: sim/inventory-engine.md CR4, CO10).

use pz_items::inventory::ItemClass;
use pz_lua::Return;

use crate::support::builder::{ClassBuilder, object_or_nil};
use crate::support::container_args::owner_of_inventory;
use crate::support::container_remove_members::remove_item;
use crate::support::floor_members::world_item;
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT, nothing};
use crate::support::target::Target;

/// Adds the stack count, the favourite mark, the job progress, the hotbar slot fields and the container the item sits in.
pub fn field_members(b: ClassBuilder) -> ClassBuilder {
	let b = count_and_marks(b);
	let b = slot_members(b);
	place_members(b)
}

fn count_and_marks(b: ClassBuilder) -> ClassBuilder {
	b.method("getCount", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.fields().count())?)))
	})
	.method("isFavorite", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.fields().is_favorite())?))
	})
	.method("setFavorite", &[BOOLEAN], "void", |c| {
		let item = this_item(c)?;
		let favorite = c.bool(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_favorite(favorite);
		nothing()
	})
	.method("isRequiresEquippedBothHands", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.fields().requires_both_hands())?))
	})
	.method("getJobDelta", &[], "float", |c| {
		Ok(Return::Float(read_item(c, |item| item.fields().job_delta())?))
	})
	.method("setJobDelta", &[FLOAT], "void", |c| {
		let item = this_item(c)?;
		let delta = c.float32(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_job_delta(delta);
		nothing()
	})
}

/// The hotbar fields are plain storage: they keep their value after the item is detached (CE4).
fn slot_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getAttachedSlot", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.fields().attached_slot())?)))
	})
	.method("setAttachedSlot", &[INT], "void", |c| {
		let item = this_item(c)?;
		let slot = c.int32(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_attached_slot(slot);
		nothing()
	})
	.method("getAttachedSlotType", &[], "String", |c| {
		read_item(c, |item| text_or_nil(item.fields().attached_slot_type()))
	})
	.method("setAttachedSlotType", &[TEXT], "void", |c| {
		let item = this_item(c)?;
		let slot_type = c.text(0)?.to_owned();
		let mut world = c.host.world_mut()?;
		world.items_mut().item_mut(item).fields_mut().set_attached_slot_type(Some(slot_type));
		nothing()
	})
	.method("getAttachedToModel", &[], "String", |c| {
		read_item(c, |item| text_or_nil(item.fields().attached_to_model()))
	})
	.method("setAttachedToModel", &[TEXT], "void", |c| {
		let item = this_item(c)?;
		let model = c.text(0)?.to_owned();
		let mut world = c.host.world_mut()?;
		world.items_mut().item_mut(item).fields_mut().set_attached_to_model(Some(model));
		nothing()
	})
}

/// Where the item is: the container whose list holds it, the item on the floor, held or worn.
fn place_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getContainer", &[], "ItemContainer", |c| {
		let container = read_item(c, |item| item.container())?;
		let world = c.host.world()?;
		Ok(container.map_or(Return::Null, |id| c.host.object(&world, Target::Container(id))))
	})
	.method("isInPlayerInventory", &[], "boolean", |c| {
		let item = this_item(c)?;
		Ok(Return::Bool(c.host.world()?.items().is_in_any_character_inventory(item)))
	})
	.method("Remove", &[], "void", |c| {
		let item = this_item(c)?;
		match read_item(c, |item| item.container())? {
			Some(container) => remove_item(c, container, item),
			None => nothing(),
		}
	})
	.method("getOutermostContainer", &[], "ItemContainer", |c| {
		let item = this_item(c)?;
		let world = c.host.world()?;
		let outermost = world.items().outermost_container_of_item(item);
		Ok(outermost.map_or(Return::Null, |id| c.host.object(&world, Target::Container(id))))
	})
	.method("getWorldItem", &[], "IsoWorldInventoryObject", |c| world_item(c, this_item(c)?))
	.method("getEquipParent", &[], "IsoGameCharacter", |c| {
		let item = this_item(c)?;
		let holder = c.host.world()?.items().equip_holder(item);
		let Some(inventory) = holder else {
			return Ok(Return::Null);
		};
		let owner = owner_of_inventory(c, inventory)?;
		object_or_nil(c.host, owner.map(Target::Player))
	})
	.method("isEquipped", &[], "boolean", |c| {
		let item = this_item(c)?;
		Ok(Return::Bool(c.host.world()?.items().is_equipped(item)))
	})
	.method("isWorn", &[], "boolean", |c| {
		let item = this_item(c)?;
		let world = c.host.world()?;
		let items = world.items();
		// a bag on the back is worn but not "worn" in this sense: only clothing answers true (measured on the stock: a worn duffel bag and school bag false, a worn T-shirt true)
		Ok(Return::Bool(items.item(item).class() != ItemClass::Container && items.is_worn_by_anyone(item)))
	})
}
