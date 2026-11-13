//! The two questions a timed action asks of the containers it moves items between (spec timed-actions TA32).

use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::params::class;

// pzr:dev D354 every container still exists and allows the removal of its items: no world object that can vanish or forbid a removal exists yet
/// Adds the members to `ItemContainer`.
pub fn action_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isExistYet", &[], "boolean", |_| Ok(Return::Bool(true))).method(
		"isRemoveItemAllowed",
		&[class("InventoryItem")],
		"boolean",
		|_| Ok(Return::Bool(true)),
	)
}
