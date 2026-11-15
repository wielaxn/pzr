//! The character's worn list: `getWornItems`, `getWornItem`, `setWornItem` and the removals, with the layering and exclusion of the body
//! location group and the drop of what no longer fits (spec: sim/inventory-engine.md CE2, CE3; sim/clothing.md W1 to W4).

use pz_entities::hecs::Entity;
use pz_items::inventory::{BACK_LOCATION, ContainerId, ItemId};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::{floor_square_of, inventory, optional_item_arg, player};
use crate::support::human_wear_rules::HumanWearRules;
use crate::support::item_lists::item_or_nil;
use crate::support::location_book::location_id;
use crate::support::params::{BOOLEAN, class, nothing};
use crate::support::target::Target;

const ITEM: &str = "InventoryItem";
const LOCATION: &str = "ItemBodyLocation";

/// Adds the worn-list members to `IsoGameCharacter`.
pub fn worn_members(b: ClassBuilder) -> ClassBuilder {
	let b = worn_reads(b);
	worn_changes(b)
}

fn worn_reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getWornItems", &[], "WornItems", |c| {
		let target = Target::WornList(player(c)?);
		let world = c.host.world()?;
		Ok(c.host.object(&world, target))
	})
	.method("getWornItem", &[class(LOCATION)], "InventoryItem", |c| {
		let inventory = inventory(c, player(c)?)?;
		let location = location_arg(c, 0)?;
		let item = c.host.world()?.items().worn_at(inventory, &location);
		item_or_nil(c, item)
	})
	.method("getClothingItem_Back", &[], "InventoryItem", |c| {
		let inventory = inventory(c, player(c)?)?;
		let item = c.host.world()?.items().worn_at(inventory, BACK_LOCATION);
		item_or_nil(c, item)
	})
	.method("getBodyLocationGroup", &[], "BodyLocationGroup", |c| Ok(human_group(c)))
}

/// The body location group of the people the player plays: the one a character's worn list and the character itself answer.
pub fn human_group(c: &Ctx<'_, '_>) -> Return {
	let book = c.host.location_book();
	book.borrow_mut().group_object(pz_actors::looks::dressing::location_groups::HUMAN_GROUP)
}

fn worn_changes(b: ClassBuilder) -> ClassBuilder {
	b.method("setWornItem", &[class(LOCATION), class(ITEM)], "void", |c| {
		let character = player(c)?;
		let location = location_arg(c, 0)?;
		match optional_item_arg(c, 1)? {
			Some(item) => wear(c, character, &location, item),
			None => take_off_location(c, character, &location),
		}
		.map(|()| Return::Void)
	})
	.method("removeWornItem", &[class(ITEM)], "void", |c| take_off(c, true))
	.method("removeWornItem", &[class(ITEM), BOOLEAN], "void", |c| take_off(c, c.bool(1)))
	.method("clearWornItems", &[], "void", |c| {
		let inventory = inventory(c, player(c)?)?;
		c.host.world_mut()?.items_mut().clear_worn(inventory);
		nothing()
	})
}

/// The name of the body location given as argument `index`.
pub fn location_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<String, Exception> {
	location_id(c.call(), index).map(|(name, _)| name)
}

/// W2, CE3: wears the item at the location; what it pushes off the worn list and no longer fits the inventory lies on the floor.
pub fn wear(
	c: &Ctx<'_, '_>,
	character: Entity,
	location: &str,
	item: ItemId,
) -> Result<(), Exception> {
	let inventory = inventory(c, character)?;
	let square = floor_square_of(c, character);
	let book = c.host.location_book().borrow();
	let rules = HumanWearRules::new(&book);
	let mut world = c.host.world_mut()?;
	let drop_time = world.clock().age_hours();
	let mut items = world.items_mut();
	let removed = items.wear_item(inventory, location, item, &rules);
	items.drop_what_has_no_room(inventory, &removed, square, drop_time);
	Ok(())
}

fn take_off_location(
	c: &Ctx<'_, '_>,
	character: Entity,
	location: &str,
) -> Result<(), Exception> {
	let inventory = inventory(c, character)?;
	let worn = c.host.world()?.items().worn_at(inventory, location);
	match worn {
		Some(item) => take_off_item(c, character, inventory, item, true),
		None => Ok(()),
	}
}

/// `removeWornItem(item)` and `removeWornItem(item, drop)`: an item that is not worn stays as it is.
fn take_off(
	c: &Ctx<'_, '_>,
	drop_without_room: bool,
) -> Result<Return, Exception> {
	let character = player(c)?;
	let inventory = inventory(c, character)?;
	take_off_item(c, character, inventory, c.item_arg(0)?, drop_without_room)?;
	nothing()
}

fn take_off_item(
	c: &Ctx<'_, '_>,
	character: Entity,
	inventory: ContainerId,
	item: ItemId,
	drop_without_room: bool,
) -> Result<(), Exception> {
	let square = floor_square_of(c, character);
	let mut world = c.host.world_mut()?;
	let drop_time = world.clock().age_hours();
	let mut items = world.items_mut();
	if items.remove_worn(inventory, item) && drop_without_room {
		items.drop_what_has_no_room(inventory, &[item], square, drop_time);
	}
	Ok(())
}
