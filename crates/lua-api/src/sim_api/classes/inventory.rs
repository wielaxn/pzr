//! `ItemContainer` (a character's inventory, a bag's contents, a free container) and the `ArrayList` its `getItems`
//! returns (spec items-containers: capacity C, room R, transfer W).

use std::rc::Rc;

use pz_items::inventory::CharacterTraits;
use pz_lua::{ClassDef, Exception, ParamType, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::{Host, fail};
use super::super::target::Target;

const FLOAT: ParamType = ParamType::Float;
const INT: ParamType = ParamType::Int;

fn class(name: &str) -> ParamType {
	ParamType::Class(name.to_owned())
}

fn nothing() -> Result<Return, Exception> {
	Ok(Return::Void)
}

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![container(host), array_list(host)]
}

/// The container the call was made on.
fn this_container(c: &Ctx<'_, '_>) -> Result<pz_items::inventory::ContainerId, Exception> {
	match c.this()? {
		Target::Container(container) => Ok(container),
		_ => Err(fail("not an item container")),
	}
}

/// The capacity traits of the character in argument `index`: a player's own, none for any other character.
fn traits_of_arg(c: &Ctx<'_, '_>, index: usize) -> Result<CharacterTraits, Exception> {
	match c.character_arg(index)? {
		Target::Player(handle) => c.host.world()?.capacity_traits(handle).map_err(fail),
		_ => Ok(CharacterTraits::default()),
	}
}

fn container(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "ItemContainer", "zombie.inventory.ItemContainer").constructor(
		&[],
		|c| {
			let mut world = c.host.world_mut()?;
			let container = world.items_mut().add_free_container();
			Ok(c.host.object(&world, Target::Container(container)))
		},
	);
	let b = reads(b);
	let b = capacity_reads(b);
	let b = changes(b);
	b.build()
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
		Ok(Return::Float(
			world.items().capacity_weight(this_container(c)?),
		))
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
		let reduction = world
			.items()
			.container(this_container(c)?)
			.weight_reduction();
		Ok(Return::Int(i64::from(reduction)))
	})
	.method("isFridge", &[], "boolean", |c| {
		let world = c.host.world()?;
		Ok(Return::Bool(
			world.items().container(this_container(c)?).is_fridge(),
		))
	})
	.method("isFreezer", &[], "boolean", |c| {
		let world = c.host.world()?;
		Ok(Return::Bool(
			world.items().container(this_container(c)?).is_freezer(),
		))
	})
	.method("getItems", &[], "ArrayList", |c| {
		let target = Target::ItemList(this_container(c)?);
		let world = c.host.world()?;
		Ok(c.host.object(&world, target))
	})
}

/// The reads that depend on who holds the container (the organized and disorganized traits, spec C3) and the room
/// questions (spec R).
fn capacity_reads(b: ClassBuilder) -> ClassBuilder {
	b.method(
		"getEffectiveCapacity",
		&[class("IsoGameCharacter")],
		"int",
		|c| {
			let traits = traits_of_arg(c, 0)?;
			let world = c.host.world()?;
			let capacity = world
				.items()
				.container_effective_capacity(this_container(c)?, &traits);
			Ok(Return::Int(i64::from(capacity)))
		},
	)
	.method(
		"getFreeCapacity",
		&[class("IsoGameCharacter")],
		"float",
		|c| {
			let traits = traits_of_arg(c, 0)?;
			let world = c.host.world()?;
			Ok(Return::Float(
				world.items().free_capacity(this_container(c)?, &traits),
			))
		},
	)
	.method("isFull", &[class("IsoGameCharacter")], "boolean", |c| {
		let traits = traits_of_arg(c, 0)?;
		let world = c.host.world()?;
		Ok(Return::Bool(
			world.items().is_full(this_container(c)?, &traits),
		))
	})
	.method(
		"hasRoomFor",
		&[class("IsoGameCharacter"), FLOAT],
		"boolean",
		|c| {
			let traits = traits_of_arg(c, 0)?;
			let world = c.host.world()?;
			let room = world
				.items()
				.has_room_for_weight(this_container(c)?, &traits, c.float32(1));
			Ok(Return::Bool(room))
		},
	)
	.method(
		"hasRoomFor",
		&[class("IsoGameCharacter"), class("InventoryItem")],
		"boolean",
		|c| {
			let traits = traits_of_arg(c, 0)?;
			let item = c.item_arg(1)?;
			let world = c.host.world()?;
			let room = world.items().has_room_for_item(
				this_container(c)?,
				&traits,
				item,
				world.item_acceptor(),
			);
			Ok(Return::Bool(room))
		},
	)
	.method("isItemAllowed", &[class("InventoryItem")], "boolean", |c| {
		let item = c.item_arg(0)?;
		let world = c.host.world()?;
		let allowed =
			world
				.items()
				.is_item_allowed(this_container(c)?, item, world.item_acceptor());
		Ok(Return::Bool(allowed))
	})
}

/// The calls that change the container or what is in it.
fn changes(b: ClassBuilder) -> ClassBuilder {
	b.method("setCapacity", &[INT], "void", |c| {
		let container = this_container(c)?;
		let capacity = c.int32(0);
		c.host
			.world_mut()?
			.items_mut()
			.set_container_capacity(container, capacity);
		nothing()
	})
	.method("setWeightReduction", &[INT], "void", |c| {
		let container = this_container(c)?;
		let percent = c.int32(0);
		c.host
			.world_mut()?
			.items_mut()
			.set_container_weight_reduction(container, percent);
		nothing()
	})
	.method("setType", &[ParamType::Text], "void", |c| {
		let container = this_container(c)?;
		c.host
			.world_mut()?
			.items_mut()
			.set_container_type(container, c.text(0)?);
		nothing()
	})
	.method("AddItem", &[ParamType::Text], "InventoryItem", |c| {
		let container = this_container(c)?;
		let mut world = c.host.world_mut()?;
		let item = world.instance_item(c.text(0)?).map_err(fail)?;
		world.items_mut().add_item(container, item);
		Ok(c.host.object(&world, Target::Item(item)))
	})
	.method("AddItem", &[class("InventoryItem")], "InventoryItem", |c| {
		let container = this_container(c)?;
		let item = c.item_arg(0)?;
		let mut world = c.host.world_mut()?;
		world.items_mut().add_item(container, item);
		Ok(c.host.object(&world, Target::Item(item)))
	})
}

/// The list objects: the items of a container and the list of professions.
fn array_list(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ArrayList", "java.util.ArrayList")
		.method("size", &[], "int", |c| {
			Ok(Return::Int(list_length(c)? as i64))
		})
		.method("isEmpty", &[], "boolean", |c| {
			Ok(Return::Bool(list_length(c)? == 0))
		})
		.method("get", &[INT], "Object", |c| {
			let at = usize::try_from(c.int(0)).map_err(|_| fail("index out of range"))?;
			let target = list_element(c, at)?;
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		.build()
}

fn list_length(c: &Ctx<'_, '_>) -> Result<usize, Exception> {
	match c.this()? {
		Target::ItemList(container) => {
			Ok(c.host.world()?.items().container(container).items().len())
		}
		Target::ProfessionList => Ok(c.host.professions().len()),
		_ => Err(fail("not a list")),
	}
}

fn list_element(c: &Ctx<'_, '_>, at: usize) -> Result<Target, Exception> {
	let out_of_range = || fail(format!("index {at} out of range"));
	match c.this()? {
		Target::ItemList(container) => {
			let world = c.host.world()?;
			let item = world
				.items()
				.container(container)
				.items()
				.get(at)
				.copied()
				.ok_or_else(out_of_range)?;
			Ok(Target::Item(item))
		}
		Target::ProfessionList if at < c.host.professions().len() => {
			Ok(Target::Profession(at as u32))
		}
		_ => Err(out_of_range()),
	}
}
