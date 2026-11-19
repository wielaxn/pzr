//! The members of an item that read what its script says: the sounds and menu texts, the eat and read data, the tags, and the questions about
//! its kind (spec: sim/timed-actions.md "Engine surface", TA40 to TA53; items-containers). The script is found by the item's full type.

use pz_data_items::items::ItemScript;
use pz_items::inventory::ItemClass;
use pz_items::use_rules::{max_skill_level_trained, skill_level_trained};
use pz_lua::{Exception, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_finders::request::tag_text;
use crate::support::host::fail;
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::params::class;

/// `EatTime` of a script without the key: no time of its own, the action works it out from the food.
const NO_EAT_TIME: i32 = 0;
/// What reading a piece of literature does to the reader, by the member that tells it and the script key it comes from.
const CHANGE_KEYS: [(&str, &str); 3] = [
	("getUnhappyChange", "unhappychange"),
	("getBoredomChange", "boredomchange"),
	("getStressChange", "stresschange"),
];
/// The separator of the types a script lists in `RequireInHandOrInventory`.
const TYPE_SEPARATOR: char = '/';

/// Adds the script readers to `InventoryItem`.
pub fn item_script_members(b: ClassBuilder) -> ClassBuilder {
	let b = text_members(b);
	let b = number_members(b);
	kind_members(b)
}

/// Runs `read` on the item's script, found in the item scripts of the world by the item's full type; an item whose script is not there (a world that
/// was given no scripts) reads as having none.
fn from_script<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&ItemScript) -> R,
) -> Result<Option<R>, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let Ok(data) = c.host.world()?.item_data() else {
		return Ok(None);
	};
	Ok(data.catalog.get(&full_type).map(read))
}

/// A text of the script, or nil when it has none.
fn script_text(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Return, Exception> {
	let text = from_script(c, |script| script.key_text(key).map(str::to_owned))?.flatten();
	Ok(text_or_nil(text.as_deref()))
}

fn text_members(b: ClassBuilder) -> ClassBuilder {
	const TEXT_KEYS: [(&str, &str); 8] = [
		("getEquipSound", "equipsound"),
		("getUnequipSound", "unequipsound"),
		("getPlaceOneSound", "placeonesound"),
		("getPlaceMultipleSound", "placemultiplesound"),
		("getDropSound", "dropsound"),
		("getCustomEatSound", "customeatsound"),
		("getEatType", "eattype"),
		("getConsolidateOption", "consolidateoption"),
	];
	let b = TEXT_KEYS
		.iter()
		.fold(b, |b, &(member, key)| b.method(member, &[], "String", move |c| script_text(c, key)));
	b.method("getSwingAnim", &[], "String", |c| script_text(c, "swinganim"))
		// pzr:dev D400 the custom menu option of an item is not kept: no script key gives it and nothing sets it yet, so it reads as none
		.method("getCustomMenuOption", &[], "String", |_| Ok(Return::Null))
		.method("getRequireInHandOrInventory", &[], "ArrayList", |c| {
			let listed = from_script(c, |script| {
				script.key_text("requireinhandorinventory").map(str::to_owned)
			})?;
			let Some(listed) = listed.flatten() else {
				return Ok(Return::Null);
			};
			let types: Vec<Value> = listed
				.split(TYPE_SEPARATOR)
				.map(str::trim)
				.filter(|name| !name.is_empty())
				.map(Value::text)
				.collect();
			Ok(c.host.client().lists.make("ArrayList", types))
		})
}

fn number_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getEatTime", &[], "int", |c| {
		let time = from_script(c, |script| script.key_integer("eattime"))?.flatten();
		Ok(Return::Int(i64::from(time.unwrap_or(NO_EAT_TIME))))
	})
}

/// The members a piece of literature reads from its script: what it trains, what reading it does to the reader, and the read type (spec:
/// sim/timed-actions.md TA53, items-containers D14).
pub fn literature_script_members(b: ClassBuilder) -> ClassBuilder {
	let b = b
		.method("getReadType", &[], "String", |c| script_text(c, "readtype"))
		.method("getSkillTrained", &[], "String", |c| script_text(c, "skilltrained"))
		.method("getLvlSkillTrained", &[], "int", |c| {
			let level = from_script(c, skill_level_trained)?;
			Ok(Return::Int(i64::from(level.unwrap_or(-1))))
		})
		.method("getMaxLevelTrained", &[], "int", |c| {
			let level = from_script(c, max_skill_level_trained)?;
			Ok(Return::Int(i64::from(level.unwrap_or(-1))))
		});
	CHANGE_KEYS.into_iter().fold(b, |b, (member, key)| {
		b.method(member, &[], "float", move |c| {
			let change = from_script(c, |script| script.key_integer(key))?.flatten();
			Ok(Return::Float(change.unwrap_or(0) as f32))
		})
	})
}

fn kind_members(b: ClassBuilder) -> ClassBuilder {
	b.method("IsClothing", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| {
			matches!(item.class(), ItemClass::Clothing | ItemClass::AlarmClockClothing)
		})?))
	})
	.method("IsFood", &[], "boolean", |c| is_kind(c, ItemClass::Food))
	.method("IsDrainable", &[], "boolean", |c| is_kind(c, ItemClass::Drainable))
	.method("canBeActivated", &[], "boolean", |c| {
		let activated = from_script(c, |script| {
			script.key_text("activateditem").is_some_and(|text| text.eq_ignore_ascii_case("true"))
		})?;
		Ok(Return::Bool(activated.unwrap_or(false)))
	})
	.method("isForceDropHeavyItem", &[], "boolean", |c| {
		let item = this_item(c)?;
		Ok(Return::Bool(c.host.world()?.items().is_forced_to_drop_as_heavy(item)))
	})
	.method("hasTag", &[class("ItemTag")], "boolean", |c| {
		let tag = tag_text(c, 0)?;
		Ok(Return::Bool(read_item(c, |item| item.facts().has_tag(&tag))?))
	})
	.method("hasModData", &[], "boolean", |c| {
		let table = c.host.item_mod_data(c.lua(), this_item(c)?)?;
		let Ok(Value::Function(next)) = c.lua().globals().get_str("next") else {
			return Err(fail("no function next"));
		};
		let first = next.call(&[Value::Table(table)]).map_err(|e| fail(e.message()))?;
		Ok(Return::Bool(first.first().is_some_and(|key| !matches!(key, Value::Nil))))
	})
}

fn is_kind(
	c: &Ctx<'_, '_>,
	kind: ItemClass,
) -> Result<Return, Exception> {
	Ok(Return::Bool(read_item(c, |item| item.class() == kind)?))
}
