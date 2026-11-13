//! The members of `SurvivorDesc` the creation screens use: names, sex, voice, profession and the clothes worn (spec/sim/player-creation.md PF2). The clothes are
//! the worn list of a character that holds them for the description (the wardrobe).

use pz_actors::CharacterSpec;
use pz_entities::hecs::Entity;
use pz_lua::{Exception, ParamType, Return, Value};

use super::survivor_fields::SurvivorFields;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::optional_item_arg;
use crate::support::host::fail;
use crate::support::item_lists::item_or_nil;
use crate::support::params::{BOOLEAN, DOUBLE, TEXT, class};
use crate::support::target::Target;
use crate::support::worn_members::{location_arg, wear};

const WORN_ITEMS_CLASS: &str = "WornItems";
const ITEM: &str = "InventoryItem";
const LOCATION: &str = "ItemBodyLocation";

fn fields<R>(
	c: &Ctx<'_, '_>,
	run: impl FnOnce(&mut SurvivorFields) -> R,
) -> R {
	run(&mut c.host.client().survivor.borrow_mut())
}

/// How a value prints (`tostring`): the name of a profession object.
fn printed(
	c: &Ctx<'_, '_>,
	value: Value,
) -> Result<String, pz_lua::Exception> {
	let refuse = || pz_lua::Exception("the value cannot be printed".to_string());
	let Ok(Value::Function(tostring)) = c.lua().globals().get_str("tostring") else {
		return Err(refuse());
	};
	let printed = tostring.call(&[value]).map_err(|why| pz_lua::Exception(why.to_string()))?;
	printed.first().and_then(Value::as_text).ok_or_else(refuse)
}

/// Adds the members to `SurvivorDesc`.
pub fn with_survivor_members(class_builder: ClassBuilder) -> ClassBuilder {
	let builder = with_names(class_builder);
	let builder = with_voice(builder);
	with_clothes(builder)
}

fn with_names(builder: ClassBuilder) -> ClassBuilder {
	builder
		.method("getForename", &[], "String", |c| {
			Ok(Return::Text(fields(c, |f| f.forename.clone())))
		})
		.method("setForename", &[TEXT], "void", |c| {
			let text = c.text(0)?.to_owned();
			fields(c, |f| f.forename = text);
			Ok(Return::Void)
		})
		.method("getSurname", &[], "String", |c| Ok(Return::Text(fields(c, |f| f.surname.clone()))))
		.method("setSurname", &[TEXT], "void", |c| {
			let text = c.text(0)?.to_owned();
			fields(c, |f| f.surname = text);
			Ok(Return::Void)
		})
		.method("isFemale", &[], "boolean", |c| Ok(Return::Bool(fields(c, |f| f.female))))
		.method("setFemale", &[BOOLEAN], "void", |c| {
			let female = c.bool(0);
			fields(c, |f| f.female = female);
			Ok(Return::Void)
		})
}

fn with_voice(builder: ClassBuilder) -> ClassBuilder {
	builder
		.method("getVoicePrefix", &[], "String", |c| {
			Ok(Return::Text(fields(c, |f| f.voice_prefix.clone())))
		})
		.method("setVoicePrefix", &[TEXT], "void", |c| {
			let text = c.text(0)?.to_owned();
			fields(c, |f| f.voice_prefix = text);
			Ok(Return::Void)
		})
		.method("getVoiceType", &[], "String", |c| {
			Ok(Return::Text(fields(c, |f| f.voice_type.clone())))
		})
		.method("setVoiceType", &[TEXT], "void", |c| {
			let voice = c.text(0)?.to_owned();
			fields(c, |f| f.voice_type = voice);
			Ok(Return::Void)
		})
		.method("getVoicePitch", &[], "float", |c| {
			Ok(Return::Float(fields(c, |f| f.voice_pitch) as f32))
		})
		.method("setVoicePitch", &[DOUBLE], "void", |c| {
			let pitch = c.float(0);
			fields(c, |f| f.voice_pitch = pitch);
			Ok(Return::Void)
		})
}

/// The character that holds the description's clothes: made when the screens first dress the description.
pub fn wardrobe(c: &Ctx<'_, '_>) -> Result<Entity, Exception> {
	let client = c.host.client();
	if let Some(held) = client.wardrobe.get() {
		return Ok(held);
	}
	let made = c.host.world_mut()?.spawn_character(CharacterSpec::default());
	client.wardrobe.set(Some(made));
	Ok(made)
}

fn with_clothes(builder: ClassBuilder) -> ClassBuilder {
	let builder = with_profession(builder);
	builder
		.method("getWornItems", &[], WORN_ITEMS_CLASS, |c| {
			let target = Target::WornList(wardrobe(c)?);
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		.method("setWornItem", &[class(LOCATION), class(ITEM)], "void", |c| {
			let (holder, location) = (wardrobe(c)?, location_arg(c, 0)?);
			match optional_item_arg(c, 1)? {
				Some(item) => wear(c, holder, &location, item)?,
				None => take_off_at(c, holder, &location)?,
			}
			Ok(Return::Void)
		})
		.method("getWornItem", &[class(LOCATION)], ITEM, |c| {
			let (holder, location) = (wardrobe(c)?, location_arg(c, 0)?);
			let inventory = c.host.world()?.inventory_of(holder).map_err(fail)?;
			let item = c.host.world()?.items().worn_at(inventory, &location);
			item_or_nil(c, item)
		})
}

/// Takes what is worn at the location off the description.
fn take_off_at(
	c: &Ctx<'_, '_>,
	holder: Entity,
	location: &str,
) -> Result<(), Exception> {
	let mut world = c.host.world_mut()?;
	let inventory = world.inventory_of(holder).map_err(fail)?;
	let mut items = world.items_mut();
	if let Some(item) = items.worn_at(inventory, location) {
		items.remove_worn(inventory, item);
	}
	Ok(())
}

fn with_profession(builder: ClassBuilder) -> ClassBuilder {
	builder
		.method("getCharacterProfession", &[], "CharacterProfession", |c| {
			Ok(fields(c, |f| f.profession.clone())
				.map_or(Return::Null, |(value, _)| Return::Value(value)))
		})
		.method("setCharacterProfession", &[ParamType::Object], "void", |c| {
			let chosen = match c.value_arg(0) {
				Some(value) => Some((value.clone(), printed(c, value)?)),
				None => None,
			};
			fields(c, |f| f.profession = chosen);
			Ok(Return::Void)
		})
		.method("isCharacterProfession", &[ParamType::Object], "boolean", |c| {
			let wanted = match c.value_arg(0) {
				Some(value) => Some(printed(c, value)?),
				None => None,
			};
			let held = fields(c, |f| f.profession.as_ref().map(|(_, text)| text.clone()));
			Ok(Return::Bool(wanted.is_some() && held == wanted))
		})
}
