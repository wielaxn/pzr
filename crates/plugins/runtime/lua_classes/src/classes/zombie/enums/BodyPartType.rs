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
			let part =
				c.enum_value_arg(0)?.body_part().ok_or_else(|| fail("not a BodyPartType"))?;
			let index = BodyPart::ALL.iter().position(|&known| known == part);
			Ok(Return::Int(index.map_or(-1, |index| index as i64)))
		})
		.static_fn("FromIndex", &[INT], "BodyPartType", from_index)
		.build()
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
