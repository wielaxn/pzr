//! What an item script says about a weapon, and the state a weapon item carries (spec `sim/movement-combat.md`: C2,
//! C3, F1). The rules that use these numbers (critical chance, jams, damage) live in `pz-actors`, which also knows the
//! attacker; this module only reads the script once, when the item is made.

use pz_data_items::items::{ItemScript, KeyValue};

use crate::logic::script_values::number_or;

/// The item type of weapons.
const WEAPON_TYPE: &str = "base:weapon";

/// The weapon category a script names; it decides which skill a swing uses (C3). A weapon with no category, or one
/// this list does not know, uses the Blunt skill (spec C3: "otherwise blunt").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponSkill {
	Axe,
	Blunt,
	SmallBlunt,
	LongBlade,
	SmallBlade,
	Spear,
}

impl WeaponSkill {
	/// The skill of a script category in stored form (`base:longblade`), when the category names one.
	fn from_category(category: &str) -> Option<WeaponSkill> {
		match category {
			"base:axe" => Some(WeaponSkill::Axe),
			"base:blunt" => Some(WeaponSkill::Blunt),
			"base:smallblunt" => Some(WeaponSkill::SmallBlunt),
			"base:longblade" => Some(WeaponSkill::LongBlade),
			"base:smallblade" => Some(WeaponSkill::SmallBlade),
			"base:spear" => Some(WeaponSkill::Spear),
			_ => None,
		}
	}
}

/// Script `CriticalChance` of a weapon script without the key: the sledgehammer's script has none and the oracle reads
/// 20 for it (`combat/crit`, 6 cases).
const DEFAULT_CRITICAL_CHANCE: f32 = 20.0;
/// Script `JamGunChance` of a script without the key: such a weapon never jams (F1: "a weapon with j 0 never jams").
const DEFAULT_JAM_GUN_CHANCE: f32 = 0.0;

/// The numbers of a weapon script.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponScript {
	/// `MinDamage` (C2 item 1).
	pub min_damage: f32,
	/// `MaxDamage` (C2 item 1).
	pub max_damage: f32,
	/// `CriticalChance`, percent (C3).
	pub critical_chance: f32,
	/// `MaxRange`, tiles: the reach the distance factor divides by (C2 item 4).
	pub max_range: f32,
	/// `JamGunChance`, percent (F1).
	pub jam_chance: f32,
	/// `TwoHandWeapon` (C3, C2 item 8).
	pub two_handed: bool,
	/// `AlwaysKnockdown`: the critical chance reads 100 (C3).
	pub always_knockdown: bool,
	/// `Ranged`: the critical chance follows the firearm terms.
	pub ranged: bool,
	/// The skill the weapon's category uses.
	pub skill: WeaponSkill,
}

impl WeaponScript {
	/// The weapon numbers of a script, or `None` for an item that is not a weapon.
	pub fn from_script(script: &ItemScript) -> Option<WeaponScript> {
		if !script.is_type(WEAPON_TYPE) {
			return None;
		}
		Some(WeaponScript {
			min_damage: number_or(script, "mindamage", 0.0),
			max_damage: number_or(script, "maxdamage", 0.0),
			critical_chance: number_or(script, "criticalchance", DEFAULT_CRITICAL_CHANCE),
			max_range: number_or(script, "maxrange", 0.0),
			jam_chance: number_or(script, "jamgunchance", DEFAULT_JAM_GUN_CHANCE),
			two_handed: script.key_is_true("twohandweapon"),
			always_knockdown: script.key_is_true("alwaysknockdown"),
			ranged: script.key_is_true("ranged"),
			skill: skill_of(script),
		})
	}
}

/// The skill of the first listed category that names one (a crafted spear lists `improvised` before `spear`).
fn skill_of(script: &ItemScript) -> WeaponSkill {
	let categories: Vec<&str> = match script.key_value("categories") {
		Some(KeyValue::IdentifierSet(set)) => set.iter().map(String::as_str).collect(),
		Some(KeyValue::Identifier(id)) => vec![id.as_str()],
		Some(KeyValue::Text(text)) => vec![text.as_str()],
		_ => Vec::new(),
	};
	categories
		.into_iter()
		.find_map(|category| WeaponSkill::from_category(&category.to_ascii_lowercase()))
		.unwrap_or(WeaponSkill::Blunt)
}

/// A weapon item: its script numbers and whether it is jammed. The condition is the item's own (K).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weapon {
	pub script: WeaponScript,
	/// `isJammed`: set by a failed jam check, cleared by `setJammed(false)`.
	pub jammed: bool,
}

impl Weapon {
	/// A new weapon: not jammed.
	pub fn new(script: WeaponScript) -> Weapon {
		Weapon {
			script,
			jammed: false,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	fn script_of(text: &str) -> WeaponScript {
		let loaded = one(text);
		let script = loaded.catalog.get("T.W").expect("the test item is defined");
		WeaponScript::from_script(script).expect("the test item is a weapon")
	}

	#[test]
	fn a_weapon_script_gives_its_numbers_and_its_category_skill() {
		let weapon = script_of(
			"module T { item W { ItemType = base:weapon, Categories = base:longblade, MinDamage = 2.0, MaxDamage = 3.0, \
			 CriticalChance = 20.0, MaxRange = 1.23, TwoHandWeapon = true, JamGunChance = 2, } }",
		);
		assert_eq!(weapon.skill, WeaponSkill::LongBlade);
		assert_eq!((weapon.min_damage, weapon.max_damage), (2.0, 3.0));
		assert!(weapon.two_handed && !weapon.always_knockdown && !weapon.ranged);
		assert_eq!(weapon.jam_chance, 2.0);
	}

	#[test]
	fn the_first_category_that_names_a_skill_decides_it() {
		let weapon = script_of(
			"module T { item W { ItemType = base:weapon, Categories = base:improvised;base:spear, } }",
		);
		assert_eq!(weapon.skill, WeaponSkill::Spear);
	}

	// The sledgehammer's script has no CriticalChance and the oracle reads 20.
	#[test]
	fn a_weapon_without_a_critical_chance_reads_20() {
		let weapon = script_of("module T { item W { ItemType = base:weapon, } }");
		assert_eq!(weapon.critical_chance, 20.0);
	}

	#[test]
	fn a_weapon_without_a_known_category_uses_the_blunt_skill() {
		let weapon = script_of("module T { item W { ItemType = base:weapon, } }");
		assert_eq!(weapon.skill, WeaponSkill::Blunt);
	}

	#[test]
	fn an_item_that_is_not_a_weapon_has_no_weapon_numbers() {
		let loaded = one("module T { item W { ItemType = base:normal, } }");
		let script = loaded.catalog.get("T.W").expect("defined");
		assert!(WeaponScript::from_script(script).is_none());
	}
}
