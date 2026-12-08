//! The sandbox and server options the simulation rules read, as typed values.
//!
//! [`SimOptions`] is what the rules see. It is filled from an [`OptionSource`]: the option readers of `pz-data-options` (the
//! sandbox and server option sets) and the Lua option objects implement that trait where the Lua boundary lives, and
//! tests implement it over a plain list. Which option feeds which rule is in the specs: `StatsDecrease`
//! (body-skills B1 to B3), `SleepAllowed` and `SleepNeeded` (B3), `FoodRotSpeed`, `FridgeFactor` and
//! `ElecShutModifier` (items-containers F3, F4), `MultiplierConfig.*` (body-skills X2) and the day length (B0).

use crate::logic::body_health::danger_options::{DangerOptions, Transmission};
use crate::logic::body_rates::{SleepRules, StatsDecrease};
use crate::logic::combat::critical::ZombieToughness;
use crate::logic::combat::zombie_armour::ArmourRules;
use crate::logic::experience::SandboxExperienceMultipliers;
use crate::logic::perks::Perk;
use pz_items::food::{
	AgingSettings, DEFAULT_ELECTRICITY_SHUT_DAYS, DEFAULT_FRIDGE_FACTOR_OPTION,
	DEFAULT_ROT_SPEED_OPTION, fridge_factor_for_option, rot_speed_for_option,
};

use pz_climate::DEFAULT_DAY_LENGTH_MINUTES;

/// The sandbox option names the simulation reads.
const STATS_DECREASE_OPTION: &str = "StatsDecrease";
const FOOD_ROT_SPEED_OPTION: &str = "FoodRotSpeed";
const FRIDGE_FACTOR_OPTION: &str = "FridgeFactor";
const ELECTRICITY_SHUT_OPTION: &str = "ElecShutModifier";
const ZOMBIE_TOUGHNESS_OPTION: &str = "ZombieLore.Toughness";
const FIREARM_JAM_MULTIPLIER_OPTION: &str = "FirearmJamMultiplier";
const MULTI_HIT_ZOMBIES_OPTION: &str = "MultiHitZombies";
const ZOMBIE_ARMOUR_FACTOR_OPTION: &str = "ZombieLore.ZombiesArmorFactor";
const ZOMBIE_MAX_DEFENSE_OPTION: &str = "ZombieLore.ZombiesMaxDefense";
const GLOBAL_TOGGLE_OPTION: &str = "MultiplierConfig.GlobalToggle";
const GLOBAL_MULTIPLIER_OPTION: &str = "MultiplierConfig.Global";
const PER_SKILL_MULTIPLIER_PREFIX: &str = "MultiplierConfig.";
/// The server option names the simulation reads.
const TRANSMISSION_OPTION: &str = "ZombieLore.Transmission";
const MORTALITY_OPTION: &str = "ZombieLore.Mortality";
const REANIMATE_OPTION: &str = "ZombieLore.Reanimate";
const ZOMBIE_STRENGTH_OPTION: &str = "ZombieLore.Strength";
const DRAG_DOWN_OPTION: &str = "ZombieLore.ZombiesDragDown";
const CRAWLERS_DRAG_DOWN_OPTION: &str = "ZombieLore.ZombiesCrawlersDragDown";
const REAR_VULNERABILITY_OPTION: &str = "RearVulnerability";
const INJURY_SEVERITY_OPTION: &str = "InjurySeverity";
const WOUND_INFECTION_FACTOR_OPTION: &str = "WoundInfectionFactor";
const SLEEP_ALLOWED_OPTION: &str = "SleepAllowed";
const SLEEP_NEEDED_OPTION: &str = "SleepNeeded";

/// Where option values come from. Every method answers `None` for an option the source does not have or that has
/// another type; the defaults of [`SimOptions`] then stand.
pub trait OptionSource {
	/// A whole-number or choice sandbox option.
	fn sandbox_whole(
		&self,
		name: &str,
	) -> Option<i64>;
	/// A decimal sandbox option.
	fn sandbox_decimal(
		&self,
		name: &str,
	) -> Option<f64>;
	/// A yes/no sandbox option.
	fn sandbox_flag(
		&self,
		name: &str,
	) -> Option<bool>;
	/// A yes/no server option.
	fn server_flag(
		&self,
		name: &str,
	) -> Option<bool>;
	/// The length of a game day in real minutes (the derived value of the `DayLength` option, sandbox D1).
	fn day_length_minutes(&self) -> Option<f64>;
}

/// The options the rules read. `Default` is the stock server: a 90 minute day, normal statistics decrease, no
/// sleeping rules, normal food rot, the stock experience multipliers.
#[derive(Debug, Clone, PartialEq)]
pub struct SimOptions {
	/// Length of a game day in real minutes.
	pub day_length_minutes: f64,
	/// `StatsDecrease`.
	pub stats_decrease: StatsDecrease,
	/// `SleepAllowed` and `SleepNeeded`.
	pub sleep_rules: SleepRules,
	/// `FoodRotSpeed`, `FridgeFactor` and `ElecShutModifier`.
	pub aging: AgingSettings,
	/// `MultiplierConfig.*`.
	pub experience: SandboxExperienceMultipliers,
	/// `ZombieLore.Toughness` (movement-combat C3).
	pub zombie_toughness: ZombieToughness,
	/// `FirearmJamMultiplier` (movement-combat F1); the stock value is 1.
	pub firearm_jam_multiplier: f32,
	/// `MultiHitZombies`: a melee swing may hit as many targets as the weapon's hit count (player-combat PA13, sandbox-effects SB-Z18); off, it hits one.
	pub multi_hit_zombies: bool,
	/// `ZombieLore.ZombiesArmorFactor` and `ZombieLore.ZombiesMaxDefense` (weapon-melee WM8, sandbox-effects SB-Z13).
	pub zombie_armour: ArmourRules,
	/// `ZombieLore.Transmission`, `Mortality`, `Reanimate`, `Strength`, `ZombiesDragDown`, `RearVulnerability`, `InjurySeverity` and
	/// `WoundInfectionFactor` (player-danger Inputs).
	pub danger: DangerOptions,
}

/// The stock `FirearmJamMultiplier` (`spec/data/sandbox-options.tsv`).
const STOCK_FIREARM_JAM_MULTIPLIER: f32 = 1.0;

impl Default for SimOptions {
	fn default() -> Self {
		SimOptions {
			day_length_minutes: DEFAULT_DAY_LENGTH_MINUTES,
			stats_decrease: StatsDecrease::Normal,
			sleep_rules: SleepRules::default(),
			aging: AgingSettings::default(),
			experience: SandboxExperienceMultipliers::default(),
			zombie_toughness: ZombieToughness::STOCK,
			firearm_jam_multiplier: STOCK_FIREARM_JAM_MULTIPLIER,
			multi_hit_zombies: false,
			zombie_armour: ArmourRules::STOCK,
			danger: DangerOptions::default(),
		}
	}
}

impl SimOptions {
	/// Reads every option the rules use from a source; an option the source lacks keeps its default.
	pub fn from_source(source: &dyn OptionSource) -> SimOptions {
		let defaults = SimOptions::default();
		SimOptions {
			day_length_minutes: source.day_length_minutes().unwrap_or(defaults.day_length_minutes),
			stats_decrease: stats_decrease_from(source).unwrap_or(defaults.stats_decrease),
			sleep_rules: SleepRules {
				sleep_allowed: source.server_flag(SLEEP_ALLOWED_OPTION).unwrap_or(false),
				sleep_needed: source.server_flag(SLEEP_NEEDED_OPTION).unwrap_or(false),
			},
			aging: aging_from(source),
			experience: experience_multipliers_from(source),
			zombie_toughness: source
				.sandbox_whole(ZOMBIE_TOUGHNESS_OPTION)
				.and_then(|value| u8::try_from(value).ok())
				.map_or(defaults.zombie_toughness, ZombieToughness),
			firearm_jam_multiplier: source
				.sandbox_decimal(FIREARM_JAM_MULTIPLIER_OPTION)
				.map_or(defaults.firearm_jam_multiplier, |value| value as f32),
			multi_hit_zombies: source
				.sandbox_flag(MULTI_HIT_ZOMBIES_OPTION)
				.unwrap_or(defaults.multi_hit_zombies),
			zombie_armour: ArmourRules {
				factor: source
					.sandbox_decimal(ZOMBIE_ARMOUR_FACTOR_OPTION)
					.map_or(defaults.zombie_armour.factor, |value| value as f32),
				max_defense: source
					.sandbox_decimal(ZOMBIE_MAX_DEFENSE_OPTION)
					.map_or(defaults.zombie_armour.max_defense, |value| value as f32),
			},
			danger: danger_from(source),
		}
	}
}

fn small_option(
	source: &dyn OptionSource,
	name: &str,
	default: u8,
) -> u8 {
	source.sandbox_whole(name).and_then(|value| u8::try_from(value).ok()).unwrap_or(default)
}

fn danger_from(source: &dyn OptionSource) -> DangerOptions {
	let stock = DangerOptions::default();
	DangerOptions {
		transmission: source
			.sandbox_whole(TRANSMISSION_OPTION)
			.and_then(Transmission::from_option_value)
			.unwrap_or(stock.transmission),
		mortality: small_option(source, MORTALITY_OPTION, stock.mortality),
		reanimate: small_option(source, REANIMATE_OPTION, stock.reanimate),
		zombie_strength: small_option(source, ZOMBIE_STRENGTH_OPTION, stock.zombie_strength),
		drag_down: source.sandbox_flag(DRAG_DOWN_OPTION).unwrap_or(stock.drag_down),
		crawlers_drag_down: source.sandbox_flag(CRAWLERS_DRAG_DOWN_OPTION).unwrap_or(stock.crawlers_drag_down),
		rear_vulnerability: small_option(source, REAR_VULNERABILITY_OPTION, stock.rear_vulnerability),
		injury_severity: small_option(source, INJURY_SEVERITY_OPTION, stock.injury_severity),
		wound_infection_factor: source
			.sandbox_decimal(WOUND_INFECTION_FACTOR_OPTION)
			.map_or(stock.wound_infection_factor, |value| value as f32),
	}
}

fn stats_decrease_from(source: &dyn OptionSource) -> Option<StatsDecrease> {
	let value = u8::try_from(source.sandbox_whole(STATS_DECREASE_OPTION)?).ok()?;
	StatsDecrease::from_option_value(value)
}

fn whole_option(
	source: &dyn OptionSource,
	name: &str,
	default: i32,
) -> i32 {
	source.sandbox_whole(name).and_then(|value| i32::try_from(value).ok()).unwrap_or(default)
}

fn aging_from(source: &dyn OptionSource) -> AgingSettings {
	let rot_option = whole_option(source, FOOD_ROT_SPEED_OPTION, DEFAULT_ROT_SPEED_OPTION);
	let fridge_option = whole_option(source, FRIDGE_FACTOR_OPTION, DEFAULT_FRIDGE_FACTOR_OPTION);
	AgingSettings {
		rot_speed: rot_speed_for_option(rot_option),
		fridge_factor: fridge_factor_for_option(fridge_option),
		electricity_shut_days: whole_option(
			source,
			ELECTRICITY_SHUT_OPTION,
			DEFAULT_ELECTRICITY_SHUT_DAYS,
		),
	}
}

/// X2: the global toggle and multiplier, then the per-skill multipliers the source has.
fn experience_multipliers_from(source: &dyn OptionSource) -> SandboxExperienceMultipliers {
	let mut multipliers = SandboxExperienceMultipliers::default();
	if let Some(use_global) = source.sandbox_flag(GLOBAL_TOGGLE_OPTION) {
		multipliers.use_global = use_global;
	}
	if let Some(global) = source.sandbox_decimal(GLOBAL_MULTIPLIER_OPTION) {
		multipliers.global = global as f32;
	}
	for perk in Perk::all() {
		let name = format!("{PER_SKILL_MULTIPLIER_PREFIX}{}", perk.id());
		if let Some(factor) = source.sandbox_decimal(&name) {
			multipliers.per_perk.insert(perk, factor as f32);
		}
	}
	multipliers
}

#[cfg(test)]
mod tests {
	use std::collections::HashMap;

	use super::*;

	#[derive(Default)]
	struct ListedOptions {
		numbers: HashMap<&'static str, f64>,
		flags: HashMap<&'static str, bool>,
		server_flags: HashMap<&'static str, bool>,
		day_length: Option<f64>,
	}

	impl OptionSource for ListedOptions {
		fn sandbox_whole(
			&self,
			name: &str,
		) -> Option<i64> {
			self.numbers.get(name).map(|&n| n as i64)
		}
		fn sandbox_decimal(
			&self,
			name: &str,
		) -> Option<f64> {
			self.numbers.get(name).copied()
		}
		fn sandbox_flag(
			&self,
			name: &str,
		) -> Option<bool> {
			self.flags.get(name).copied()
		}
		fn server_flag(
			&self,
			name: &str,
		) -> Option<bool> {
			self.server_flags.get(name).copied()
		}
		fn day_length_minutes(&self) -> Option<f64> {
			self.day_length
		}
	}

	#[test]
	fn a_source_with_nothing_gives_the_stock_server() {
		assert_eq!(SimOptions::from_source(&ListedOptions::default()), SimOptions::default());
	}

	#[test]
	fn the_listed_options_reach_the_rules() {
		let mut source = ListedOptions::default();
		source.numbers.insert("StatsDecrease", 5.0);
		source.numbers.insert("FoodRotSpeed", 1.0);
		source.numbers.insert("MultiplierConfig.Cooking", 2.5);
		source.flags.insert("MultiplierConfig.GlobalToggle", false);
		source.server_flags.insert("SleepAllowed", true);
		source.server_flags.insert("SleepNeeded", true);
		source.day_length = Some(60.0);

		let options = SimOptions::from_source(&source);

		assert_eq!(options.stats_decrease, StatsDecrease::VerySlow);
		assert_eq!(options.aging.rot_speed, rot_speed_for_option(1));
		assert!(!options.experience.use_global);
		assert_eq!(options.experience.per_perk.get(&Perk::Cooking), Some(&2.5));
		assert!(options.sleep_rules.sleep_allowed && options.sleep_rules.sleep_needed);
		assert_eq!(options.day_length_minutes, 60.0);
	}

	#[test]
	fn a_stats_decrease_outside_one_to_five_keeps_the_default() {
		let mut source = ListedOptions::default();
		source.numbers.insert("StatsDecrease", 9.0);
		assert_eq!(SimOptions::from_source(&source).stats_decrease, StatsDecrease::Normal);
	}
}
