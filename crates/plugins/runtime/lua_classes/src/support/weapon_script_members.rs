//! The members of a hand weapon that read one number, flag or word of its script: the damage range, the reach, the angles, the counts, the sounds and the
//! numbers of a gun (spec: sim/weapon-items.md WI3 to WI6, WI9; sim/weapon-firearms.md "Lua-visible API"). A key the script leaves out reads as the
//! value the item property map shows for an instance that lacks it (spec/data/item-property-map.tsv).

use pz_data_items::items::KeyValue;
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::class_constants::identifier_of;
use crate::support::host::fail;
use crate::support::item_script_value_members::script_key_value;
use crate::support::params::class;

/// `MaxAngle` is carried by no weapon script: every weapon reads the cosine 1 (spec WI4).
const MAX_ANGLE: f32 = 1.0;

/// (member, script key, value of a script without the key): numbers the Lua sees as floats.
const FLOATS: [(&str, &str, f32); 18] = [
	("getMinDamage", "mindamage", 0.0),
	("getMaxDamage", "maxdamage", 1.5),
	("getMinRange", "minrange", 0.0),
	("getMaxRange", "maxrange", 1.0),
	("getMinAngle", "minangle", 1.0),
	("getPushBackMod", "pushbackmod", 1.0),
	("getCriticalDamageMultiplier", "critdmgmultiplier", 0.0),
	("getEnduranceMod", "endurancemod", 1.0),
	("getBaseSpeed", "basespeed", 1.0),
	("getSwingTime", "swingtime", 1.0),
	("getMinimumSwingTime", "minimumswingtime", 0.0),
	("getKnockdownMod", "knockdownmod", 1.0),
	("getStopPower", "stoppower", 5.0),
	("getAimingPerkHitChanceModifier", "aimingperkhitchancemodifier", 0.0),
	("getMinSightRange", "minsightrange", 0.0),
	("getMaxSightRange", "maxsightrange", 0.0),
	("getProjectileSpread", "projectilespread", 0.0),
	("getCyclicRateMultiplier", "cyclicratemultiplier", 0.0),
];

/// (member, script key, value of a script without the key): numbers the Lua sees as whole numbers.
const INTEGERS: [(&str, &str, i32); 14] = [
	("getMaxHitCount", "maxhitcount", 1000),
	("getDoorDamage", "doordamage", 1),
	("getTreeDamage", "treedamage", 0),
	("getSoundRadius", "soundradius", 0),
	("getSoundVolume", "soundvolume", 0),
	("getAimingTime", "aimingtime", 0),
	("getRecoilDelay", "recoildelay", 0),
	("getReloadTime", "reloadtime", 0),
	("getHitChance", "hitchance", 0),
	("getAimingPerkCritModifier", "aimingperkcritmodifier", 0),
	("getProjectileCount", "projectilecount", 1),
	("getSplatNumber", "splatnumber", 2),
	("getClipSize", "clipsize", 0),
	("getAmmoPerShoot", "ammopershoot", 1),
];

/// (member, script key, value of a script without the key): yes-or-no questions.
const FLAGS: [(&str, &str, bool); 11] = [
	("isRanged", "ranged", false),
	("isAimedFirearm", "isaimedfirearm", false),
	("isUseEndurance", "useendurance", true),
	("isPiercingBullets", "piercingbullets", false),
	("isRangeFalloff", "rangefalloff", false),
	("isAngleFalloff", "anglefalloff", false),
	("isRackAfterShoot", "rackaftershoot", false),
	("isManuallyRemoveSpentRounds", "manuallyremovespentrounds", false),
	("isInsertAllBulletsReload", "insertallbulletsreload", false),
	("needToBeClosedOnceReload", "needtobeclosedoncereload", false),
	("haveChamber", "havechamber", true),
];

/// (member, script key, word of a script without the key): sounds and the reload type; nil when the script gives none.
const WORDS: [(&str, &str, Option<&str>); 12] = [
	("getSwingSound", "swingsound", Some("BaseballBatSwing")),
	("getClickSound", "clicksound", Some("Stormy9mmClick")),
	("getRackSound", "racksound", None),
	("getInsertAmmoSound", "insertammosound", None),
	("getInsertAmmoStartSound", "insertammostartsound", None),
	("getInsertAmmoStopSound", "insertammostopsound", None),
	("getEjectAmmoSound", "ejectammosound", None),
	("getEjectAmmoStartSound", "ejectammostartsound", None),
	("getEjectAmmoStopSound", "ejectammostopsound", None),
	("getShellFallSound", "shellfallsound", None),
	("getWeaponReloadType", "weaponreloadtype", None),
	("getWeaponSprite", "weaponsprite", None),
];

/// Adds the script readers to `HandWeapon`.
pub fn weapon_script_members(b: ClassBuilder) -> ClassBuilder {
	let b = FLOATS.into_iter().fold(b, |b, (member, key, default)| {
		b.method(member, &[], "float", move |c| {
			Ok(Return::Float(number_of(c, key)?.unwrap_or(default)))
		})
	});
	let b = INTEGERS.into_iter().fold(b, |b, (member, key, default)| {
		b.method(member, &[], "int", move |c| {
			let whole = number_of(c, key)?.map_or(default, |number| number as i32);
			Ok(Return::Int(i64::from(whole)))
		})
	});
	let b = FLAGS.into_iter().fold(b, |b, (member, key, default)| {
		b.method(member, &[], "boolean", move |c| {
			Ok(Return::Bool(flag_of(c, key)?.unwrap_or(default)))
		})
	});
	let b = WORDS.into_iter().fold(b, |b, (member, key, default)| {
		b.method(member, &[], "String", move |c| word_of(c, key, default))
	});
	b.method("getMaxAngle", &[], "float", |_| Ok(Return::Float(MAX_ANGLE)))
		.method("isOfWeaponCategory", &[class("WeaponCategory")], "boolean", |c| {
			let constant = c.value_arg(0).ok_or_else(|| fail("argument 1 is not a weapon category"))?;
			let wanted = identifier_of(c.lua(), &constant)
				.ok_or_else(|| fail("the weapon category has no name"))?;
			Ok(Return::Bool(category_names(c)?.contains(&category_key(&wanted))))
		})
}

/// The categories the script names, each as its [`category_key`].
fn category_names(c: &Ctx<'_, '_>) -> Result<Vec<String>, Exception> {
	Ok(category_keys(script_key_value(c, "categories")?.as_ref()))
}

/// The categories a script's `Categories` value lists, each as its [`category_key`].
pub fn category_keys(value: Option<&KeyValue>) -> Vec<String> {
	match value {
		Some(KeyValue::IdentifierSet(set)) => set.iter().map(|name| category_key(name)).collect(),
		Some(KeyValue::Identifier(name) | KeyValue::Text(name)) => vec![category_key(name)],
		_ => Vec::new(),
	}
}

/// A weapon category compared without its namespace, its case and its underscores (`LONG_BLADE` and `base:longblade` are one).
pub fn category_key(name: &str) -> String {
	let path = name.split_once(':').map_or(name, |(_, path)| path);
	path.chars().filter(|letter| *letter != '_').flat_map(char::to_lowercase).collect()
}


fn number_of(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Option<f32>, Exception> {
	Ok(match script_key_value(c, key)? {
		Some(KeyValue::Number(number)) => Some(number),
		Some(KeyValue::Integer(number)) => Some(number as f32),
		_ => None,
	})
}

/// A flag a script gives as a boolean or as the text `true` or `false`.
fn flag_of(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Option<bool>, Exception> {
	Ok(match script_key_value(c, key)? {
		Some(KeyValue::Boolean(on)) => Some(on),
		Some(KeyValue::Text(text)) => Some(text.eq_ignore_ascii_case("true")),
		_ => None,
	})
}

fn word_of(
	c: &Ctx<'_, '_>,
	key: &str,
	default: Option<&str>,
) -> Result<Return, Exception> {
	let word = match script_key_value(c, key)? {
		Some(KeyValue::Text(text) | KeyValue::Identifier(text)) => Some(text),
		_ => default.map(str::to_owned),
	};
	Ok(word.map_or(Return::Null, Return::Text))
}

#[cfg(test)]
mod tests {
	use pz_data_items::items::KeyValue;

	use super::{category_key, category_keys};

	#[test]
	fn a_category_is_compared_by_its_bare_lower_case_name() {
		assert_eq!(category_key("LONG_BLADE"), "longblade");
		assert_eq!(category_key("base:longblade"), "longblade");
		assert_eq!(category_key("Base:Blunt"), "blunt");
	}

	// ledger: weapon.melee.xp.001
	#[test]
	fn the_categories_of_a_script_are_listed_whatever_the_value_kind() {
		let both = KeyValue::IdentifierSet(vec!["base:improvised".to_owned(), "base:spear".to_owned()]);
		assert_eq!(category_keys(Some(&both)), vec!["improvised", "spear"]);
		let one = KeyValue::Identifier("base:blunt".to_owned());
		assert_eq!(category_keys(Some(&one)), vec!["blunt"]);
		assert!(category_keys(None).is_empty());
	}
}
