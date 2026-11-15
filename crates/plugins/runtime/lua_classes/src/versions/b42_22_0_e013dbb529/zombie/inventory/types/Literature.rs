//! The Lua class `zombie.inventory.types.Literature`: books, magazines, newspapers and papers (spec: sim/inventory-engine.md CR4, CR6).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::item_calls::{read_item, this_item};
use crate::support::item_creation_members::literature_members;
use crate::support::item_script_members::literature_script_members;
use crate::support::item_state_members::literature_state_members;
use crate::support::params::{INT, nothing};

pub const LONG_NAME: &str = "zombie.inventory.types.Literature";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "Literature", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.method("getNumberOfPages", &[], "int", |c| {
			Ok(Return::Int(i64::from(read_item(c, |item| item.fields().number_of_pages())?)))
		})
		.method("setNumberOfPages", &[INT], "void", |c| {
			let item = this_item(c)?;
			let pages = c.int32(0);
			c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_number_of_pages(pages);
			nothing()
		});
	let b = literature_script_members(literature_state_members(b));
	literature_members(b).build()
}
