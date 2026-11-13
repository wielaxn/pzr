//! The Lua class `zombie.iso.objects.IsoWorldInventoryObject`.
//!
//! An item that lies on the floor of a square: the world object that holds it (spec sim/inventory-engine.md CE3, CE5, TR5).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::item_lists::item_or_nil;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.iso.objects.IsoWorldInventoryObject";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoWorldInventoryObject", LONG_NAME)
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
		.build()
}
