//! The Lua class `zombie.characters.skills.PerkFactory$Perks`: the table `Perks`, which holds the members of `Perk`
//! (put there at install by `SimApi::install`), and the functions that find a member by name or by number.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::enums::EnumClass;
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};
use crate::support::perk_facts::{OTHER_MEMBERS, PERK_FACTS, member_object, member_with_index};

pub const LONG_NAME: &str = "zombie.characters.skills.PerkFactory$Perks";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, EnumClass::Perk.table_name(), LONG_NAME)
		.static_fn("FromString", &[TEXT], "Perk", |c| {
			let found = c.text(0).ok().and_then(|name| member_object(c.lua(), name));
			Ok(found.map_or(Return::Null, Return::Value))
		})
		.static_fn("fromIndex", &[INT], "Perk", |c| {
			let member =
				member_with_index(c.int(0)).and_then(|value| member_object(c.lua(), &value.name()));
			Ok(member.map_or(Return::Null, Return::Value))
		})
		.static_fn("getMaxIndex", &[], "int", |_| Ok(Return::Int(highest_index())))
		.build()
}

/// The number of the last member of the enumeration.
fn highest_index() -> i64 {
	PERK_FACTS
		.iter()
		.map(|fact| fact.index)
		.chain(OTHER_MEMBERS.iter().map(|(_, index)| *index))
		.max()
		.unwrap_or(0)
}
