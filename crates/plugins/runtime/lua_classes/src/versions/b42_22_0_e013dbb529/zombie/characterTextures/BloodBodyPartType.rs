//! The Lua class `zombie.characterTextures.BloodBodyPartType`: the parts of the body clothes cover and blood and dirt lie on, the 17 body parts in the game's
//! order, the back, and `MAX`. Measured on the stock: tests/oracle/items/s1_blood_part_type.lua (the numbers, the names, the text of each member, the static
//! functions: an index or a name outside the members gives `MAX`, `valueOf` of an unknown name gives nothing).

use std::rc::Rc;

use pz_actors::body_parts::BodyPart;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::Ctx;
use crate::support::enum_classes::enum_class_builder;
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::{Host, fail};
use crate::support::params::{INT, TEXT, class};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characterTextures.BloodBodyPartType";
const CLASS_NAME: &str = "BloodBodyPartType";

/// The text key of the back; the other members use the key of their body part.
const BACK_TEXT_KEY: &str = "IGUI_health_Back";
const UNKNOWN_PART_TEXT_KEY: &str = "IGUI_health_Unknown_Body_Part";

pub fn build(host: &Rc<Host>) -> ClassDef {
	enum_class_builder(host, EnumClass::BloodBodyPartType)
		.method("index", &[], "int", |c| Ok(Return::Int(this_position(c)? as i64)))
		.method("ordinal", &[], "int", |c| Ok(Return::Int(this_position(c)? as i64)))
		.method("name", &[], "String", |c| Ok(Return::Text(this_value(c)?.name())))
		.method("getDisplayName", &[], "String", |c| display_name(c, this_value(c)?))
		.static_fn("ToIndex", &[class(CLASS_NAME)], "int", |c| {
			// a nil member answers 0 (measured: the row `bbpt.statics`)
			let position = c.enum_value_arg(0).map_or(0, |value| value.blood_part_index().map_or(-1, |at| at as i64));
			Ok(Return::Int(position))
		})
		.static_fn("FromIndex", &[INT], "BloodBodyPartType", |c| {
			let at = usize::try_from(c.int(0)).ok();
			member_at(c, at)
		})
		.static_fn("FromString", &[TEXT], "BloodBodyPartType", |c| {
			let named = EnumValue::named(EnumClass::BloodBodyPartType, c.text(0)?);
			member_at(c, named.and_then(EnumValue::blood_part_index))
		})
		.static_fn("valueOf", &[TEXT], "BloodBodyPartType", |c| {
			match EnumValue::named(EnumClass::BloodBodyPartType, c.text(0)?) {
				Some(value) => Ok(object_of(c, value)?),
				None => Ok(Return::Null),
			}
		})
		.build()
}

fn this_value(c: &Ctx<'_, '_>) -> Result<EnumValue, Exception> {
	match c.this()? {
		Target::Enum(value) if value.class == EnumClass::BloodBodyPartType => Ok(value),
		_ => Err(fail("not a BloodBodyPartType")),
	}
}

fn this_position(c: &Ctx<'_, '_>) -> Result<usize, Exception> {
	this_value(c)?.blood_part_index().ok_or_else(|| fail("not a BloodBodyPartType"))
}

fn object_of(
	c: &Ctx<'_, '_>,
	value: EnumValue,
) -> Result<Return, Exception> {
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Enum(value)))
}

/// The member at a position, or `MAX` for a position outside the members (a negative one too).
fn member_at(
	c: &Ctx<'_, '_>,
	position: Option<usize>,
) -> Result<Return, Exception> {
	let last = EnumClass::BloodBodyPartType.member_names().len() - 1;
	let ordinal = position.filter(|&at| at < last).unwrap_or(last);
	object_of(
		c,
		EnumValue {
			class: EnumClass::BloodBodyPartType,
			ordinal: ordinal as u16,
		},
	)
}

/// The name the player reads for a part, in the language in force (the key itself when the language has no text).
fn display_name(
	c: &Ctx<'_, '_>,
	value: EnumValue,
) -> Result<Return, Exception> {
	let key = match value.blood_part_index() {
		Some(at) if at < BodyPart::ALL.len() => BodyPart::ALL[at].display_text_key(),
		Some(at) if at == BodyPart::ALL.len() => BACK_TEXT_KEY,
		_ => UNKNOWN_PART_TEXT_KEY,
	};
	let text = c.host.client().texts.borrow().get_text_or_null(key, &[]);
	Ok(Return::Text(text.unwrap_or_else(|| key.to_owned())))
}
