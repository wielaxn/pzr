//! The members of a player that the inventory pane asks about each item it lists: whether the player has read a map and knows a food is poisonous.

use pz_lua::{ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::params::nothing;

// pzr:dev D544 a player has read no map and knows no poisonous food: what a character has learned from reading or eating is not kept yet
/// Adds `hasReadMap` and `isKnownPoison` to a player; both take the item and answer no.
pub fn character_pane_members(b: ClassBuilder) -> ClassBuilder {
	let b = ["hasReadMap", "isKnownPoison"].into_iter().fold(b, |b, name| {
		b.method(name, &[ParamType::Object], "boolean", |_| Ok(Return::Bool(false)))
	});
	// pzr:dev D544 a player is never attacking and has no aim to clear while the pane runs: attacks are not run from the Lua yet
	b.method("isAttacking", &[], "boolean", |_| Ok(Return::Bool(false))).method(
		"nullifyAiming",
		&[],
		"void",
		|_| nothing(),
	)
}
