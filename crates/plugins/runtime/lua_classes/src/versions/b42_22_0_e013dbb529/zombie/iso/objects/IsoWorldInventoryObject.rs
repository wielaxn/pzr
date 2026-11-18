//! The Lua class `zombie.iso.objects.IsoWorldInventoryObject`.
//!
//! An item that lies on the floor of a square: the world object that holds it (spec sim/inventory-engine.md CE3, CE5, TR5).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};

use pz_items::inventory::{FloorItem, FloorSquare, ItemId};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::option_special_members::world_item_highlight_colour;
use crate::support::host::{Host, fail};
use crate::support::item_lists::item_or_nil;
use crate::support::item_names::item_name;
use crate::support::object_highlight_members::set_highlighted;
use crate::support::object_highlights::Players;
use crate::support::params::{BOOLEAN, INT, nothing};
use crate::support::world_view::WorldView;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.iso.objects.IsoWorldInventoryObject";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoWorldInventoryObject", LONG_NAME)
		.parent("IsoObject")
		.describe_as_world_item()
		.method("getItem", &[], "InventoryItem", |c| match c.this()? {
			Target::WorldItem(item) => item_or_nil(c, Some(item)),
			_ => Err(fail("not a world item")),
		})
		.method("getSquare", &[], "IsoGridSquare", |c| match c.this()? {
			Target::WorldItem(item) => {
				let world = c.host.world()?;
				let square = world.items().floor_square_of(item);
				Ok(square.map_or(Return::Null, |square| {
					let at = crate::support::target::Square {
						x: square.x,
						y: square.y,
						z: square.z,
					};
					c.host.object(&world, Target::Square(at))
				}))
			}
			_ => Err(fail("not a world item")),
		})
		// spec: render.objects.highlight.worlditem.001 (OC6): the setters that name a player also give that player the floor-item colour and the outline
		.method("setHighlighted", &[BOOLEAN], "void", |c| set_highlighted(c, None, 0, true))
		.method("setHighlighted", &[BOOLEAN, BOOLEAN], "void", |c| {
			set_highlighted(c, None, 0, c.bool(1))
		})
		.method("setHighlighted", &[INT, BOOLEAN], "void", |c| {
			set_highlighted_for_player(c, c.bool(1), true)
		})
		.method("setHighlighted", &[INT, BOOLEAN, BOOLEAN], "void", |c| {
			set_highlighted_for_player(c, c.bool(1), c.bool(2))
		})
		.method("removeFromWorld", &[], "void", take_off_the_floor)
		.method("removeFromSquare", &[], "void", take_off_the_floor)
		.method("setSquare", &[ParamType::Object], "void", |_| nothing())
		.method("getName", &[], "String", |c| {
			let item = this_world_item(c)?;
			let world = c.host.world()?;
			Ok(Return::Text(item_name(c.host, &world, item)))
		})
		.method("getWorldPosX", &[], "float", |c| {
			world_position(c, |lying, square| square.x as f32 + lying.x)
		})
		.method("getWorldPosY", &[], "float", |c| {
			world_position(c, |lying, square| square.y as f32 + lying.y)
		})
		.method("getWorldPosZ", &[], "float", |c| {
			world_position(c, |lying, square| square.z as f32 + lying.z)
		})
		// pzr:dev D652 the screen point of a floor item is that of the window's camera at its live zoom, the neutral one with no window camera (D484), over the item's own place in its square
		.method("getScreenPosX", &[INT], "float", |c| {
			Ok(Return::Float(screen_position(c)?.0))
		})
		.method("getScreenPosY", &[INT], "float", |c| {
			Ok(Return::Float(screen_position(c)?.1))
		})
		.method("isIgnoreRemoveSandbox", &[], "boolean", |c| {
			let item = this_world_item(c)?;
			let ignored = c
				.host
				.world()?
				.items()
				.floor_object(item)
				.is_some_and(|lying| lying.ignore_removal);
			Ok(Return::Bool(ignored))
		})
		.method("setIgnoreRemoveSandbox", &[BOOLEAN], "void", |c| {
			let item = this_world_item(c)?;
			c.host.world_mut()?.items_mut().set_ignore_removal(item, c.bool(0));
			nothing()
		})
		.method("isExtendedPlacement", &[], "boolean", |c| {
			let item = this_world_item(c)?;
			let extended = c
				.host
				.world()?
				.items()
				.floor_object(item)
				.is_some_and(|lying| lying.extended_placement);
			Ok(Return::Bool(extended))
		})
		.method("setExtendedPlacement", &[BOOLEAN], "void", |c| {
			let item = this_world_item(c)?;
			c.host.world_mut()?.items_mut().set_extended_placement(item, c.bool(0));
			nothing()
		})
		// pzr:dev D402 a changed world object is not announced to a network (single player has no one to tell)
		.method("transmitCompleteItemToClients", &[], "void", |_| nothing())
		.build()
}

/// `setHighlighted` of a floor item for one player: the flag, and with it that player's highlight colour, outline flag and outline colour (the floor-item colour,
/// alpha 1). A script that sets a colour afterwards wins.
fn set_highlighted_for_player(
	c: &Ctx<'_, '_>,
	flag: bool,
	for_one_render: bool,
) -> Result<Return, Exception> {
	let item = this_world_item(c)?;
	let target = Target::WorldItem(item);
	let players = Players::of(Some(c.int32(0)));
	let colour = world_item_highlight_colour(c.host.client());
	let held = c.host.object_highlights();
	held.set_highlighted(target, players, flag, for_one_render);
	held.set_colour(target, players, colour);
	held.set_outline(target, players, flag);
	held.set_outline_colour(target, players, colour);
	nothing()
}

fn this_world_item(c: &Ctx<'_, '_>) -> Result<ItemId, Exception> {
	match c.this()? {
		Target::WorldItem(item) => Ok(item),
		_ => Err(fail("not a world item")),
	}
}

/// WC14: a number read from the world object and its square: the square's corner plus the object's offset.
fn world_position(
	c: &Ctx<'_, '_>,
	read: impl Fn(&FloorItem, FloorSquare) -> f32,
) -> Result<Return, Exception> {
	let item = this_world_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let (Some(lying), Some(square)) = (items.floor_object(item), items.floor_square_of(item))
	else {
		return Err(fail("the world object is not on a square"));
	};
	Ok(Return::Float(read(lying, square)))
}

/// The screen point of the item lying on the floor, for the player the call names.
fn screen_position(c: &Ctx<'_, '_>) -> Result<(f32, f32), Exception> {
	let item = this_world_item(c)?;
	let view = WorldView::of_player(c.host, c.int(0)).ok_or_else(|| fail("no camera follows that player"))?;
	let world = c.host.world()?;
	let items = world.items();
	let (Some(lying), Some(square)) = (items.floor_object(item), items.floor_square_of(item)) else {
		return Err(fail("the world object is not on a square"));
	};
	Ok(view.screen_of(square.x as f32 + lying.x, square.y as f32 + lying.y, square.z as f32 + lying.z))
}

/// The world object leaves the floor of its square; the item stays where it is otherwise.
fn take_off_the_floor(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	match c.this()? {
		Target::WorldItem(item) => {
			c.host.world_mut()?.items_mut().remove_from_floor(item);
			nothing()
		}
		_ => Err(fail("not a world item")),
	}
}
