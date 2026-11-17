//! The Lua class `zombie.inventory.ItemPickerJava`: the loot tables' picker (loot-spawning.md LT1, LT3; loot-decay.md L1 to L13). `fillContainer` rolls
//! the container's lists and marks it explored, `Parse` and `InitSandboxLootSettings` make the next fill read the tables and the options again,
//! `getLootModifier` gives an item's multiplier.

use std::rc::Rc;

use pz_items::loot_fill::{CatalogItems, LootItems};
use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::loot::fill::fill_container;
use crate::support::params::{TEXT, class, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.inventory.ItemPickerJava";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ItemPickerJava", LONG_NAME)
		.static_fn("fillContainer", &[class("ItemContainer"), class("IsoPlayer")], "void", |c| {
			if let Some(Target::Container(container)) = c.target_arg(0)? {
				fill_container(c, container)?;
			}
			nothing()
		})
		.static_fn("Parse", &[], "void", |c| {
			c.host.loot().read_again();
			nothing()
		})
		.static_fn("InitSandboxLootSettings", &[], "void", |c| {
			c.host.loot().read_options_again();
			nothing()
		})
		// pzr:dev D744 the overlay update of a container object changes nothing: the stock's street bins keep their sprite when filled and emptied (measured); a mailbox's was not measured
		.static_fn("updateOverlaySprite", &[ParamType::Object], "void", |_| nothing())
		// pzr:dev D495 `getLootModifier` answers 0 for a name that is no item: the stock's answer for an unknown name is not measured
		.static_fn("getLootModifier", &[TEXT], "float", |c| {
			let options = c.host.loot().options(c.host);
			let environment = c.host.world()?.item_data().map_err(fail)?;
			let items = CatalogItems {
				catalog: &environment.catalog,
			};
			let multiplier =
				items.resolve(c.text(0)?, &options).map_or(0.0, |item| item.multiplier);
			Ok(Return::Float(multiplier))
		})
		.build()
}
