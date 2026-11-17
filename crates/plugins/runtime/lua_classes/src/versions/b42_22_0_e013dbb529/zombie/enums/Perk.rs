//! The Lua class `zombie.enums.Perk`: the objects that stand for the members of the table `Perks`, and what the shipped Lua asks of a skill: its
//! name, group, number and the experience each of its levels takes.
//!
//! A member of the perk list and its member of the table `Perks` are one object here.

use std::rc::Rc;

use pz_actors::perks::{MAX_LEVEL, Perk};
use pz_lua::{Exception, Return};

use crate::support::builder::Ctx;
use crate::support::enum_classes::enum_class_builder;
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::{Host, fail};
use crate::support::params::{INT, nothing};
use crate::support::perk_facts::{NO_GROUP, fact_of, index_of, member_object};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.enums.Perk";
/// The class name the members of `Perks` are made under.
const CLASS_NAME: &str = "Perk";

pub fn build(host: &Rc<Host>) -> pz_lua::ClassDef {
	let class = enum_class_builder(host, EnumClass::Perk)
		.method("getType", &[], "Perk", |c| Ok(this_object(c)?))
		.method("getId", &[], "String", |c| Ok(Return::Text(this_value(c)?.name())))
		.method("toString", &[], "String", |c| Ok(Return::Text(this_value(c)?.name())))
		.method("getName", &[], "String", |c| Ok(name_of(c)?))
		.method("getParent", &[], "Perk", |c| Ok(parent_of(c)?))
		.method("isPassiv", &[], "boolean", |c| {
			Ok(Return::Bool(this_perk(c).is_ok_and(Perk::is_passive)))
		})
		.method("index", &[], "int", |c| {
			Ok(index_of(this_value(c)?).map_or(Return::Null, Return::Int))
		})
		// pzr:dev D1020 no skill is custom and `setCustom` changes nothing: skills are fixed data
		.method("isCustom", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("setCustom", &[], "void", |_| nothing())
		.method("getTotalXpForLevel", &[INT], "float", |c| {
			Ok(Return::Float(total_for_level(this_perk(c)?, c.int(0))))
		})
		.method("getXpForLevel", &[INT], "float", |c| {
			Ok(Return::Float(cost_of_level(this_perk(c)?, c.int(0))))
		});
	(1..=MAX_LEVEL).fold(class, with_level_cost_getter).build()
}

/// `getXp1` to `getXp10`: the experience it takes to rise to that level from the one below.
fn with_level_cost_getter(
	class: crate::support::builder::ClassBuilder,
	level: usize,
) -> crate::support::builder::ClassBuilder {
	class.method(&format!("getXp{level}"), &[], "int", move |c| {
		Ok(Return::Int(cost_of_level(this_perk(c)?, level as i64) as i64))
	})
}

fn this_value(c: &Ctx<'_, '_>) -> Result<EnumValue, Exception> {
	match c.this()? {
		Target::Enum(value) => Ok(value),
		_ => Err(fail("not a Perk")),
	}
}

fn this_perk(c: &Ctx<'_, '_>) -> Result<Perk, Exception> {
	this_value(c)?.perk().ok_or_else(|| fail("this member of Perks is no skill"))
}

fn this_object(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let bits = c.this_bits().ok_or_else(|| fail("a method called without an object"))?;
	Ok(Return::Object {
		bits,
		class: CLASS_NAME.to_owned(),
	})
}

/// The skill's name in the language in force; the member's own name for a member that is no skill.
fn name_of(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let Ok(perk) = this_perk(c) else {
		return Ok(Return::Text(this_value(c)?.name()));
	};
	let key = fact_of(perk).name_key;
	let name = c.host.client().texts.borrow().get_text(key, &[]);
	Ok(name.map_or(Return::Null, Return::Text))
}

/// The group the skill is listed under; `Perks.None` for a group and for a skill of no group.
fn parent_of(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let name = match this_perk(c) {
		Ok(perk) => perk.group().map_or(NO_GROUP, Perk::id),
		Err(_) => NO_GROUP,
	};
	Ok(member_object(c.lua(), name).map_or(Return::Null, Return::Value))
}

/// The experience at which the skill reaches `level`: zero below level 1 and the total of level 10 above it (oracle `skillsB`, `totalEdge`).
fn total_for_level(
	perk: Perk,
	level: i64,
) -> f32 {
	let level = level.clamp(0, MAX_LEVEL as i64) as usize;
	perk.level_totals()[level]
}

/// What `getXpForLevel` answers for a level that is none of 1 to 10 (oracle `skillsB`, `xpForLevel`).
const NO_SUCH_LEVEL: f32 = -1.0;

/// The experience it takes to rise to `level` from the level below.
fn cost_of_level(
	perk: Perk,
	level: i64,
) -> f32 {
	let Some(level) = usize::try_from(level).ok().filter(|level| (1..=MAX_LEVEL).contains(level))
	else {
		return NO_SUCH_LEVEL;
	};
	let totals = perk.level_totals();
	totals[level] - totals[level - 1]
}
