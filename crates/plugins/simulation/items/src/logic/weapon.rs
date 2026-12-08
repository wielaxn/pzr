//! What an item script says about a weapon, and the state a weapon item carries (spec `sim/movement-combat.md`: C2,
//! C3, F1). The rules that use these numbers (critical chance, jams, damage) live in `pz-actors`, which also knows the
//! attacker; this module only reads the script once, when the item is made.

use pz_data_items::items::{ItemScript, KeyValue};

use crate::logic::condition::Condition;
use crate::logic::firearm_state::FirearmState;
use crate::logic::inventory::ItemId;
use crate::logic::script_values::{integer_or, number_or, script_weight};
use crate::logic::weapon_wear::WeaponWear;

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

/// The swing animation a weapon script names, as far as the stance of the hands tells them apart (spec held-items HI1); any other swing
/// (`Bat`, `Handgun`, `Rifle` and the rest) is `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwingKind {
	Stab,
	Heavy,
	Throw,
	Spear,
	Other,
}

impl SwingKind {
	/// The kind of a script's `SwingAnim` text, compared without regard to case.
	fn from_text(text: Option<&str>) -> SwingKind {
		match text.map(str::to_ascii_lowercase).as_deref() {
			Some("stab") => SwingKind::Stab,
			Some("heavy") => SwingKind::Heavy,
			Some("throw") => SwingKind::Throw,
			Some("spear") => SwingKind::Spear,
			_ => SwingKind::Other,
		}
	}
}

/// Script `CriticalChance` of a weapon script without the key: the sledgehammer's script has none and the oracle reads
/// 20 for it (`combat/crit`, 6 cases).
const DEFAULT_CRITICAL_CHANCE: f32 = 20.0;
/// Script `JamGunChance` of a script without the key: such a weapon never jams (F1: "a weapon with j 0 never jams").
const DEFAULT_JAM_GUN_CHANCE: f32 = 0.0;

/// `BaseSpeed` of a script without the key (combat-hit S1: "default 1").
const DEFAULT_BASE_SPEED: f32 = 1.0;

/// `HaveChamber` of a script without the key: a gun has a chamber (spec weapon-items WI4).
const DEFAULT_HAVE_CHAMBER: bool = true;

/// The defaults of a script without the key (weapon-items WI4: "every stock item states the keys it uses, so these matter for mods").
const DEFAULT_MIN_RANGE: f32 = 0.0;
const DEFAULT_MAX_ANGLE: f32 = 1.0;
const DEFAULT_MIN_ANGLE: f32 = 0.5;
const DEFAULT_MAX_HIT_COUNT: i32 = 1000;
const DEFAULT_PUSH_BACK: f32 = 1.0;
const DEFAULT_CRITICAL_MULTIPLIER: f32 = 2.0;
const DEFAULT_ENDURANCE_MOD: f32 = 1.0;
const DEFAULT_CONDITION_LOWER_CHANCE_ONE_IN: i32 = 10;
/// spec: weapon.melee.xp.002 (the key's default is true: 47 weapon scripts leave it out)
const DEFAULT_KNOCK_BACK_ON_NO_DEATH: bool = true;

/// `DoorDamage` of a script without the key (weapon-melee WM12a: the item property default is 1).
const DEFAULT_DOOR_DAMAGE: f32 = 1.0;
/// `TreeDamage` of a script without the key (weapon-melee WM13: 255 of 354 scripts have 0).
const DEFAULT_TREE_DAMAGE: f32 = 0.0;

/// The tag of weapons whose hits earn no Maintenance experience (weapon-wear WW8: the plank).
const NO_MAINTENANCE_XP_TAG: &str = "base:nomaintenancexp";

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
	/// `SwingAnim`: which stance the hands take.
	pub swing: SwingKind,
	/// `BaseSpeed`: the weapon's share of the swing speed (combat-hit S1).
	pub base_speed: f32,
	/// `MinRange`: a target nearer than this is shoved instead of struck (player-combat PA3).
	pub min_range: f32,
	/// `MinAngle` and `MaxAngle`: the cosines that bound the cone of the swing (player-combat PA7).
	pub min_angle: f32,
	pub max_angle: f32,
	/// `MaxHitcount`: how many targets one swing may hit (player-combat PA13).
	pub max_hit_count: i32,
	/// `PushBackMod`: how far a hit stages the zombie back (combat-hit H5).
	pub push_back: f32,
	/// `CritDmgMultiplier`: what a critical swing multiplies the damage by, at least 2 (weapon-melee WM9).
	pub critical_multiplier: f32,
	/// `EnduranceMod`: the weapon's share of the endurance a swing costs (player-combat PA20).
	pub endurance_mod: f32,
	/// `UseEndurance`: a weapon that does not use endurance (the guns) costs none.
	pub uses_endurance: bool,
	/// `ConditionLowerChanceOneIn`: a hit wears the weapon one time in this many (player-combat PA22).
	pub condition_lower_chance_one_in: i32,
	/// `KnockBackOnNoDeath` (default true): a melee hit that leaves its target alive trains Strength (weapon-melee WM19).
	pub knock_back_on_no_death: bool,
	/// The script's tag `nomaintenancexp`: a hit with the weapon earns no Maintenance experience (weapon-wear WW8).
	pub no_maintenance_xp: bool,
	/// The script's `Weight`: what the bare hands weigh in the endurance a shove costs (player-combat PA20).
	pub script_weight: f32,
	/// `DoorDamage`: what a hit on a door, a window's barricade or a built object takes before the edge's sharpness and the wielder's strength (weapon-melee WM12a).
	pub door_damage: f32,
	/// `TreeDamage`: what a hit on a tree takes before the edge's sharpness (weapon-melee WM13).
	pub tree_damage: f32,
	/// Whether the script's `Categories` list holds `Axe`: an Axeman's blow on a tree is half as strong again (weapon-melee WM13).
	pub lists_axe: bool,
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
			swing: SwingKind::from_text(script.key_text("swinganim")),
			base_speed: number_or(script, "basespeed", DEFAULT_BASE_SPEED),
			min_range: number_or(script, "minrange", DEFAULT_MIN_RANGE),
			min_angle: number_or(script, "minangle", DEFAULT_MIN_ANGLE),
			max_angle: number_or(script, "maxangle", DEFAULT_MAX_ANGLE),
			max_hit_count: integer_or(script, "maxhitcount", DEFAULT_MAX_HIT_COUNT),
			push_back: number_or(script, "pushbackmod", DEFAULT_PUSH_BACK),
			critical_multiplier: number_or(
				script,
				"critdmgmultiplier",
				DEFAULT_CRITICAL_MULTIPLIER,
			),
			endurance_mod: number_or(script, "endurancemod", DEFAULT_ENDURANCE_MOD),
			uses_endurance: flag_or(script, "useendurance", true),
			condition_lower_chance_one_in: integer_or(script, "conditionlowerchanceonein", DEFAULT_CONDITION_LOWER_CHANCE_ONE_IN),
			knock_back_on_no_death: flag_or(script, "knockbackonnodeath", DEFAULT_KNOCK_BACK_ON_NO_DEATH),
			no_maintenance_xp: script.has_tag(NO_MAINTENANCE_XP_TAG),
			script_weight: script_weight(script),
			door_damage: number_or(script, "doordamage", DEFAULT_DOOR_DAMAGE),
			tree_damage: number_or(script, "treedamage", DEFAULT_TREE_DAMAGE),
			lists_axe: listed_categories(script).iter().any(|category| category.eq_ignore_ascii_case(AXE_CATEGORY)),
		})
	}
}

/// The category that makes a weapon an axe for the Axeman's bonus.
const AXE_CATEGORY: &str = "base:axe";

/// The words of the script's `Categories` list.
fn listed_categories(script: &ItemScript) -> Vec<&str> {
	match script.key_value("categories") {
		Some(KeyValue::IdentifierSet(set)) => set.iter().map(String::as_str).collect(),
		Some(KeyValue::Identifier(id)) => vec![id.as_str()],
		Some(KeyValue::Text(text)) => vec![text.as_str()],
		_ => Vec::new(),
	}
}

/// A flag a script gives as a boolean or as the text `true` or `false`; `default` when the key is absent.
fn flag_or(
	script: &ItemScript,
	key: &str,
	default: bool,
) -> bool {
	match script.key_value(key) {
		Some(KeyValue::Boolean(on)) => *on,
		Some(KeyValue::Text(text)) => text.eq_ignore_ascii_case("true"),
		_ => default,
	}
}

/// The skill of the first listed category that names one (a crafted spear lists `improvised` before `spear`).
fn skill_of(script: &ItemScript) -> WeaponSkill {
	listed_categories(script)
		.into_iter()
		.find_map(|category| WeaponSkill::from_category(&category.to_ascii_lowercase()))
		.unwrap_or(WeaponSkill::Blunt)
}

/// A weapon item: its script numbers and the state it carries (WI9). The condition is the item's own (K).
#[derive(Debug, Clone, PartialEq)]
pub struct Weapon {
	pub script: WeaponScript,
	/// `isJammed`: set by a failed jam check, cleared by `setJammed(false)`.
	pub jammed: bool,
	/// `HaveChamber`: a round can wait in the chamber (WI9).
	has_chamber: bool,
	/// The script names a `MagazineType`: a magazine can be in the gun (WI9).
	takes_magazine: bool,
	firearm: FirearmState,
	wear: WeaponWear,
	/// The weapon parts mounted on the weapon, one per part type.
	parts: Vec<ItemId>,
}

impl Weapon {
	/// A new weapon: not jammed, nothing chambered, full sharpness and head condition.
	pub fn from_script(
		item: &ItemScript,
		condition: &Condition,
	) -> Option<Weapon> {
		let script = WeaponScript::from_script(item)?;
		Some(Weapon {
			script,
			jammed: false,
			has_chamber: flag_or(item, "havechamber", DEFAULT_HAVE_CHAMBER),
			takes_magazine: item.key_text("magazinetype").is_some(),
			firearm: FirearmState::from_script(item),
			wear: WeaponWear::from_script(item, condition.max()),
			parts: Vec::new(),
		})
	}

	/// Whether the gun takes a magazine.
	pub fn takes_magazine(&self) -> bool {
		self.takes_magazine
	}

	/// `isRoundChambered`.
	pub fn is_round_chambered(&self) -> bool {
		self.firearm.is_round_chambered()
	}

	/// `setRoundChambered`: only a gun with a chamber holds a round in it.
	pub fn set_round_chambered(
		&mut self,
		chambered: bool,
	) {
		self.firearm.set_round_chambered(chambered && self.has_chamber);
	}

	/// `isSpentRoundChambered`.
	pub fn is_spent_round_chambered(&self) -> bool {
		self.firearm.is_spent_round_chambered()
	}

	/// `setSpentRoundChambered`: only a gun with a chamber holds a case in it.
	pub fn set_spent_round_chambered(
		&mut self,
		spent: bool,
	) {
		self.firearm.set_spent_round_chambered(spent && self.has_chamber);
	}

	/// `getSpentRoundCount`.
	pub fn spent_round_count(&self) -> i32 {
		self.firearm.spent_round_count()
	}

	/// `setSpentRoundCount`: from 0 to the rounds the gun holds when full.
	pub fn set_spent_round_count(
		&mut self,
		count: i32,
		capacity: i32,
	) {
		self.firearm.set_spent_round_count(count.clamp(0, capacity.max(0)));
	}

	/// `getFireMode`.
	pub fn fire_mode(&self) -> Option<&str> {
		self.firearm.fire_mode()
	}

	/// `isSelectFire`: the script lists more than one fire mode.
	pub fn is_select_fire(&self) -> bool {
		self.firearm.is_select_fire()
	}

	/// `cycleFireMode`.
	pub fn cycle_fire_mode(&mut self) {
		self.firearm.cycle_fire_mode();
	}

	/// The wear state: sharpness, head condition and the repair count.
	pub fn wear(&self) -> &WeaponWear {
		&self.wear
	}

	/// The wear state, to change it.
	pub fn wear_mut(&mut self) -> &mut WeaponWear {
		&mut self.wear
	}

	/// `getAllWeaponParts`: the mounted parts.
	pub fn parts(&self) -> &[ItemId] {
		&self.parts
	}

	/// Records a part as mounted; the rule of one part per part type and the numbers a part adds belong to fitting (spec weapon-wear WW13).
	pub fn mount_part(
		&mut self,
		part: ItemId,
	) {
		if !self.parts.contains(&part) {
			self.parts.push(part);
		}
	}

	/// Records a part as taken off; whether it was mounted.
	pub fn unmount_part(
		&mut self,
		part: ItemId,
	) -> bool {
		let before = self.parts.len();
		self.parts.retain(|mounted| *mounted != part);
		self.parts.len() != before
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

	// ledger: weapon.melee.xp.002
	#[test]
	fn a_weapon_script_may_switch_off_the_strength_training_of_a_hit_that_leaves_the_target_alive() {
		let trained = script_of("module T { item W { ItemType = base:weapon, } }");
		let untrained = script_of("module T { item W { ItemType = base:weapon, KnockBackOnNoDeath = false, } }");
		assert!(trained.knock_back_on_no_death, "the key's default is true");
		assert!(!untrained.knock_back_on_no_death);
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

	#[test]
	fn the_swing_animation_names_the_swing_kind_without_regard_to_case() {
		let kinds = [("Stab", SwingKind::Stab), ("heavy", SwingKind::Heavy), ("Throw", SwingKind::Throw), ("SPEAR", SwingKind::Spear), ("Bat", SwingKind::Other)];
		for (text, kind) in kinds {
			let weapon = script_of(&format!("module T {{ item W {{ ItemType = base:weapon, SwingAnim = {text}, }} }}"));
			assert_eq!(weapon.swing, kind, "{text}");
		}
		let none = script_of("module T { item W { ItemType = base:weapon, } }");
		assert_eq!(none.swing, SwingKind::Other);
	}
}
