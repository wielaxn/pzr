//! The members of an item that read one value of its script, by the key and the form the item property table of the stock gives them
//! (spec/data/item-property-map.tsv: the Lua-visible value of each key and its default; `item-scripts.md`). The script is found by the item's full type.

use pz_data_items::items::{KeyValue, PropertyValue};
use pz_lua::{Exception, Return, Value};

use crate::classes::zombie::scripting::objects::ammo_type::ammo_type_object;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::item_calls::read_item;

/// The type a member is declared to answer with.
type Form = &'static str;

const BOOL: Form = "boolean";
const INT_FORM: Form = "int";
const FLOAT_FORM: Form = "float";
const TEXT_FORM: Form = "String";
const LIST_FORM: Form = "ArrayList";

/// (member, script key, form): the readers of the pane, the loot window, the hotbar and the actions.
const MEMBERS: [(&str, &str, Form); 44] = [
	("canBePlaced", "canbeplaced", BOOL),
	("canBeRemote", "canberemote", BOOL),
	("canBeWrite", "canbewrite", BOOL),
	("getAlcoholPower", "alcoholpower", FLOAT_FORM),
	("getBandagePower", "bandagepower", FLOAT_FORM),
	("getReduceInfectionPower", "reduceinfectionpower", FLOAT_FORM),
	("isAlcoholic", "alcoholic", BOOL),
	("getAttachmentReplacement", "attachmentreplacement", TEXT_FORM),
	("getAttachmentType", "attachmenttype", TEXT_FORM),
	("getAttachmentsProvided", "attachmentsprovided", LIST_FORM),
	("getBloodClothingType", "bloodlocation", LIST_FORM),
	("getBreakSound", "breaksound", TEXT_FORM),
	("getClothingExtraSubmenu", "clothingextrasubmenu", TEXT_FORM),
	("getClothingItemExtra", "clothingitemextra", LIST_FORM),
	("getClothingItemExtraOption", "clothingitemextraoption", LIST_FORM),
	("getDoubleClickRecipe", "doubleclickrecipe", TEXT_FORM),
	("getExplosionTimer", "explosiontimer", INT_FORM),
	("getFabricType", "fabrictype", TEXT_FORM),
	("getFireMode", "firemode", TEXT_FORM),
	("getFoodType", "foodtype", TEXT_FORM),
	("getHerbalistType", "herbalisttype", TEXT_FORM),
	("getIcon", "icon", TEXT_FORM),
	("getMagazineType", "magazinetype", TEXT_FORM),
	("getMakeUpType", "makeuptype", TEXT_FORM),
	("getMeltingTime", "meltingtime", INT_FORM),
	("getMinutesToBurn", "minutestoburn", INT_FORM),
	("getMinutesToCook", "minutestocook", INT_FORM),
	("getOpeningRecipe", "openingrecipe", TEXT_FORM),
	("getOriginX", "originx", INT_FORM),
	("getOriginY", "originy", INT_FORM),
	("getOriginZ", "originz", INT_FORM),
	("getPartType", "parttype", TEXT_FORM),
	("getRemoteRange", "remoterange", INT_FORM),
	("getReplaceOnDeplete", "replaceondeplete", TEXT_FORM),
	("getReplaceOnUse", "replaceonuse", TEXT_FORM),
	("getSensorRange", "sensorrange", INT_FORM),
	("isBadCold", "badcold", BOOL),
	("isCanBandage", "canbandage", BOOL),
	("isGoodHot", "goodhot", BOOL),
	("isHidden", "hidden", BOOL),
	("isIsCookable", "iscookable", BOOL),
	("isRemoteController", "remotecontroller", BOOL),
	("isSpice", "spice", BOOL),
	("isTrap", "trap", BOOL),
];

/// The keys of the instance getters whose answer is a flag that is false, or a number that is 0, when the script does not give them (the "default" column of the
/// item property table of the stock, measured on instances: spec/data/item-property-map.tsv rows `inst:`).
const INSTANCE_DEFAULTS: [&str; 18] = [
	"alcoholic",
	"alcoholpower",
	"bandagepower",
	"reduceinfectionpower",
	"canbeplaced",
	"canberemote",
	"canbewrite",
	"explosiontimer",
	"meltingtime",
	"originx",
	"originy",
	"originz",
	"remoterange",
	"sensorrange",
	"badcold",
	"goodhot",
	"remotecontroller",
	"trap",
];

/// Adds the script value readers to `InventoryItem`.
pub fn item_script_value_members(b: ClassBuilder) -> ClassBuilder {
	let b = b.method("getAmmoType", &[], "AmmoType", |c| match script_value(c, "ammotype")? {
		Return::Text(location) => Ok(ammo_type_object(c.host.client(), &location)),
		other => Ok(other),
	});
	MEMBERS.into_iter().fold(b, |b, (member, key, form)| {
		b.method(member, &[], form, move |c| script_value_or_default(c, key, form))
	})
}

/// What the script says for `key`, or the instance getter's default for the keys that have one.
fn script_value_or_default(
	c: &Ctx<'_, '_>,
	key: &str,
	form: Form,
) -> Result<Return, Exception> {
	let value = script_value(c, key)?;
	if !matches!(value, Return::Null) || !INSTANCE_DEFAULTS.contains(&key) {
		return Ok(value);
	}
	Ok(match form {
		BOOL => Return::Bool(false),
		FLOAT_FORM => Return::Float(0.0),
		_ => Return::Int(0),
	})
}

/// What the item's script says for `key`, as the Lua sees it; nil when the script gives nothing and the property has no default.
fn script_value(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Return, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let world = c.host.world()?;
	let Ok(data) = world.item_data() else {
		return Ok(Return::Null);
	};
	let Some(script) = data.catalog.get(&full_type) else {
		return Ok(Return::Null);
	};
	if let Some(value) = script.property_of_key(key) {
		return Ok(shown(c, &value));
	}
	// a key the property table does not carry reads as the value the script gave it
	Ok(match script.key_value(key) {
		Some(KeyValue::Text(text) | KeyValue::Identifier(text)) => Return::Text(text.clone()),
		Some(KeyValue::Boolean(on)) => Return::Bool(*on),
		Some(KeyValue::Integer(number)) => Return::Int(i64::from(*number)),
		Some(KeyValue::Number(number)) => Return::Float(*number),
		Some(KeyValue::List(names) | KeyValue::IdentifierSet(names)) => {
			let names = names.iter().map(|name| Value::text(name)).collect();
			c.host.client().lists.make("ArrayList", names)
		}
		_ => Return::Null,
	})
}

/// A number the script gives for `key`, or `default` when the item's script has none.
pub fn script_number_or(
	c: &Ctx<'_, '_>,
	key: &str,
	default: f32,
) -> Result<f32, Exception> {
	Ok(match script_key_value(c, key)? {
		Some(KeyValue::Number(number)) => number,
		Some(KeyValue::Integer(number)) => number as f32,
		_ => default,
	})
}

/// A flag the script gives for `key`, or `default` when the item's script has none.
pub fn script_flag_or(
	c: &Ctx<'_, '_>,
	key: &str,
	default: bool,
) -> Result<bool, Exception> {
	Ok(match script_key_value(c, key)? {
		Some(KeyValue::Boolean(on)) => on,
		_ => default,
	})
}

/// Whether the item's script has the key at all.
pub fn script_has_key(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<bool, Exception> {
	Ok(script_key_value(c, key)?.is_some())
}

/// The value the item's script gives `key`, in its parsed form.
pub fn script_key_value(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Option<KeyValue>, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let world = c.host.world()?;
	let Ok(data) = world.item_data() else {
		return Ok(None);
	};
	Ok(data.catalog.get(&full_type).and_then(|script| script.key_value(key)).cloned())
}

fn shown(
	c: &Ctx<'_, '_>,
	value: &PropertyValue<'_>,
) -> Return {
	match value {
		PropertyValue::Boolean(on) => Return::Bool(*on),
		PropertyValue::Integer(number) => Return::Int(i64::from(*number)),
		PropertyValue::Number(number) => Return::Float(*number as f32),
		PropertyValue::Text(text) => Return::Text(text.to_string()),
		PropertyValue::Identifier(text) => Return::Text((*text).to_owned()),
		PropertyValue::List(names) | PropertyValue::IdentifierSet(names) => {
			let names = names.iter().map(|name| Value::text(name)).collect();
			c.host.client().lists.make("ArrayList", names)
		}
	}
}
