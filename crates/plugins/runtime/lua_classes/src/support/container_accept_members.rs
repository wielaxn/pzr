//! What a container takes: `isItemAllowed` and the accept function and category the container asks (spec/sim/items-containers.md R7). `AddItem` does not
//! ask: the callers check first.

use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::container_accept::is_item_allowed;
use crate::support::container_args::this_container;
use crate::support::params::{TEXT, class, nothing};

/// Adds the members to `ItemContainer`.
pub fn accept_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isItemAllowed", &[class("InventoryItem")], "boolean", |c| {
		let item = c.item_arg(0)?;
		Ok(Return::Bool(is_item_allowed(c, this_container(c)?, item)?))
	})
	.method("getAcceptItemFunction", &[], "String", |c| {
		let world = c.host.world()?;
		let items = world.items();
		let function = items.accept_function_of(this_container(c)?);
		Ok(function.map_or(Return::Null, |text| Return::Text(text.to_owned())))
	})
	.method("setAcceptItemFunction", &[TEXT], "void", |c| {
		let container = this_container(c)?;
		let function = Some(c.text(0)?.to_owned()).filter(|text| !text.is_empty());
		c.host.world_mut()?.items_mut().set_accept_function(container, function);
		nothing()
	})
	.method("getOnlyAcceptCategory", &[], "String", |c| {
		let world = c.host.world()?;
		let items = world.items();
		let category = items.container(this_container(c)?).only_accept_category();
		Ok(category.map_or(Return::Null, |text| Return::Text(text.to_owned())))
	})
	.method("setOnlyAcceptCategory", &[TEXT], "void", |c| {
		let container = this_container(c)?;
		let category = Some(c.text(0)?.to_owned()).filter(|text| !text.is_empty());
		c.host.world_mut()?.items_mut().set_only_accept_category(container, category);
		nothing()
	})
}
