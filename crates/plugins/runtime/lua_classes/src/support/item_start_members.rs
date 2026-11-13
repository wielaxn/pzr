//! The members of an item the start path asks: the name an item is given after a character (`nameAfterDescriptor`, spec/sim/player-creation.md PI4) and whether it
//! is a bag (`IsInventoryContainer`, spec/sim/live-start.md LS33).

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::item_calls::{item_class, this_item};
use crate::support::item_names::display_name;
use crate::support::params::{class, nothing};

/// Adds the members to `InventoryItem`.
pub fn item_start_members(b: ClassBuilder) -> ClassBuilder {
	b.method("nameAfterDescriptor", &[class("SurvivorDesc")], "void", name_after_descriptor).method(
		"IsInventoryContainer",
		&[],
		"boolean",
		|c| {
			let item = this_item(c)?;
			let world = c.host.world()?;
			Ok(Return::Bool(item_class(world.items().item(item)) == BAG_CLASS))
		},
	)
}

/// The class of an item that holds other items.
const BAG_CLASS: &str = "InventoryContainer";

// pzr:dev D303 the form of the name is fitted to one measured case (the identity card) and used for every item the start path names
/// `nameAfterDescriptor(desc)`: the item's name becomes `<display name>: <forename> <surname>` (the identity card of a new character reads
/// `ID Card: Kurtis Goddard`, measured on the server's start; the same form is used for every item the start path names).
fn name_after_descriptor(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let (forename, surname) = {
		let fields = c.host.client().survivor.borrow();
		(fields.forename.clone(), fields.surname.clone())
	};
	let shown = {
		let world = c.host.world()?;
		display_name(c.host, world.items().item(item))
	};
	let name = format!("{shown}: {forename} {surname}");
	c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_name(name);
	nothing()
}
