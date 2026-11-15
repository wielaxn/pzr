//! The Lua class `zombie.enums.BodyPartType`: the objects that stand for the members of the enum, and the two functions that number them.

use std::rc::Rc;

use pz_actors::body_parts::BodyPart;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::Ctx;
use crate::support::enum_classes::enum_class_builder;
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::{Host, fail};
use crate::support::params::{INT, class};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.enums.BodyPartType";

pub fn build(host: &Rc<Host>) -> ClassDef {
	enum_class_builder(host, EnumClass::BodyPartType)
		.static_fn("ToIndex", &[class("BodyPartType")], "int", |c| {
			let value = c.enum_value_arg(0)?;
			if value.is_body_part_end() {
				return Ok(Return::Int(BodyPart::ALL.len() as i64));
			}
			let part = value.body_part().ok_or_else(|| fail("not a BodyPartType"))?;
			let index = BodyPart::ALL.iter().position(|&known| known == part);
			Ok(Return::Int(index.map_or(-1, |index| index as i64)))
		})
		.static_fn("FromIndex", &[INT], "BodyPartType", from_index)
		.static_fn("getDisplayName", &[class("BodyPartType")], "String", display_name)
		.static_fn("ToString", &[class("BodyPartType")], "String", name_text)
		.build()
}

/// `ToString`: the member's own name (`Hand_L`), and the display text for `MAX` (measured: tests/oracle/ui/probes/W_wear_ui.lua, run `wearui`).
fn name_text(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let value = c.enum_value_arg(0)?;
	match value.body_part() {
		Some(part) => Ok(Return::Text(part.name().to_owned())),
		None => display_name(c),
	}
}

/// The text for a member that is no part of the body (`MAX`).
const UNKNOWN_PART_TEXT_KEY: &str = "IGUI_health_Unknown_Body_Part";

/// The name the player reads for a part, in the language in force (the key itself when the language has no text).
fn display_name(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let value = c.enum_value_arg(0)?;
	let key = match value.body_part() {
		Some(part) => part.display_text_key(),
		None if value.is_body_part_end() => UNKNOWN_PART_TEXT_KEY,
		None => return Err(fail("not a BodyPartType")),
	};
	let text = c.host.client().texts.borrow().get_text_or_null(key, &[]);
	Ok(Return::Text(text.unwrap_or_else(|| key.to_owned())))
}

/// The member at a position of the game's order of the parts; none outside it.
fn from_index(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let Some(ordinal) =
		u16::try_from(c.int(0)).ok().filter(|&n| usize::from(n) < BodyPart::ALL.len())
	else {
		return Ok(Return::Null);
	};
	let member = EnumValue {
		class: EnumClass::BodyPartType,
		ordinal,
	};
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Enum(member)))
}
