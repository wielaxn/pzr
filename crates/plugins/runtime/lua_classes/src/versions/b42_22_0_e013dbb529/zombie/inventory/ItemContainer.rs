//! The Lua class `zombie.inventory.ItemContainer`.
//!
//! `ItemContainer` (a character's inventory, a bag's contents, a free container) and the `ArrayList` its `getItems`
//! returns (spec items-containers: capacity C, room R, transfer W).

use std::rc::Rc;

use pz_items::inventory::CharacterTraits;
use pz_lua::{ClassDef, Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_accept::is_item_allowed;
use crate::support::container_accept_members::accept_members;
use crate::support::container_action_members::action_members;
use crate::support::container_add_members::add_members;
use crate::support::container_args::this_container;
use crate::support::container_constructors::constructors;
use crate::support::container_find_members::find_members;
use crate::support::container_finders::finder_members;
use crate::support::container_place_members::place_members;
use crate::support::container_remove_members::remove_members;
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, INT, class, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.inventory.ItemContainer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = constructors(ClassBuilder::new(host, "ItemContainer", LONG_NAME));
	let b = reads(b);
	let b = capacity_reads(b);
	let b = changes(b);
	let b = action_members(b);
	let b = accept_members(b);
	let b = add_members(b);
	let b = remove_members(b);
	let b = place_members(b);
	let b = find_members(b);
	finder_members(b).build()
}

/// The capacity traits of the character in argument `index`: a player's own, none for any other character.
fn traits_of_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<CharacterTraits, Exception> {
	match c.character_arg(index)? {
		Target::Player(handle) => c.host.world()?.capacity_traits(handle).map_err(fail),
		_ => Ok(CharacterTraits::default()),
	}
}

/// Plain reads of the container.
fn reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getCapacity", &[], "int", |c| {
		let world = c.host.world()?;
		let capacity = world.items().container_capacity(this_container(c)?);
		Ok(Return::Int(i64::from(capacity)))
	})
	.method("getCapacityWeight", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.items().capacity_weight(this_container(c)?)))
	})
	.method("getContentsWeight", &[], "float", |c| {
		let world = c.host.world()?;
		let weight = world.items().container_contents_weight(this_container(c)?);
		Ok(Return::Float(weight))
	})
	.method("getMaxWeight", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.items().max_weight(this_container(c)?)))
	})
	.method("getWeightReduction", &[], "int", |c| {
		let world = c.host.world()?;
		let reduction = world.items().container(this_container(c)?).weight_reduction();
		Ok(Return::Int(i64::from(reduction)))
	})
	.method("isFridge", &[], "boolean", |c| {
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().container(this_container(c)?).is_fridge()))
	})
	.method("isFreezer", &[], "boolean", |c| {
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().container(this_container(c)?).is_freezer()))
	})
	.method("getItems", &[], "ArrayList", |c| {
		Ok(c.host.container_lists().list_of(c.host, this_container(c)?))
	})
}

/// The reads that depend on who holds the container (the organized and disorganized traits, spec C3) and the room
/// questions (spec R).
fn capacity_reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getEffectiveCapacity", &[class("IsoGameCharacter")], "int", |c| {
		let traits = traits_of_arg(c, 0)?;
		let world = c.host.world()?;
		let capacity = world.items().container_effective_capacity(this_container(c)?, &traits);
		Ok(Return::Int(i64::from(capacity)))
	})
	.method("getFreeCapacity", &[class("IsoGameCharacter")], "float", |c| {
		let traits = traits_of_arg(c, 0)?;
		let world = c.host.world()?;
		Ok(Return::Float(world.items().free_capacity(this_container(c)?, &traits)))
	})
	.method("isFull", &[class("IsoGameCharacter")], "boolean", |c| {
		let traits = traits_of_arg(c, 0)?;
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().is_full(this_container(c)?, &traits)))
	})
	.method("hasRoomFor", &[class("IsoGameCharacter"), FLOAT], "boolean", |c| {
		let traits = traits_of_arg(c, 0)?;
		let world = c.host.world()?;
		let room = world.items().has_room_for_weight(this_container(c)?, &traits, c.float32(1));
		Ok(Return::Bool(room))
	})
	// pzr:dev D549 room for two weights asked together is room for their sum: the stock's meaning of the second weight is not measured (spec/QUESTIONS.md ui.inventory.hasroomfor.001)
	.method("hasRoomFor", &[class("IsoGameCharacter"), FLOAT, FLOAT], "boolean", |c| {
		let traits = traits_of_arg(c, 0)?;
		let world = c.host.world()?;
		let wanted = c.float32(1) + c.float32(2);
		Ok(Return::Bool(world.items().has_room_for_weight(this_container(c)?, &traits, wanted)))
	})
	.method("hasWorldItem", &[], "boolean", |c| {
		let world = c.host.world()?;
		let items = world.items();
		let bag = items.containing_item(this_container(c)?);
		Ok(Return::Bool(bag.is_some_and(|bag| items.floor_square_of(bag).is_some())))
	})
	.method("hasRoomFor", &[class("IsoGameCharacter"), class("InventoryItem")], "boolean", |c| {
		let traits = traits_of_arg(c, 0)?;
		let item = c.item_arg(1)?;
		let container = this_container(c)?;
		if !is_item_allowed(c, container, item)? {
			return Ok(Return::Bool(false));
		}
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().has_room_for_allowed_item(container, &traits, item)))
	})
}

/// The calls that change the container or what is in it.
fn changes(b: ClassBuilder) -> ClassBuilder {
	b.method("setCapacity", &[INT], "void", |c| {
		let container = this_container(c)?;
		let capacity = c.int32(0);
		c.host.world_mut()?.items_mut().set_container_capacity(container, capacity);
		nothing()
	})
	.method("setWeightReduction", &[INT], "void", |c| {
		let container = this_container(c)?;
		let percent = c.int32(0);
		c.host.world_mut()?.items_mut().set_container_weight_reduction(container, percent);
		nothing()
	})
	.method("setType", &[ParamType::Text], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().set_container_type(container, c.text(0)?);
		nothing()
	})
}
