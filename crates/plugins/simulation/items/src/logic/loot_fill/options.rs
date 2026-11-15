//! The sandbox numbers a loot fill reads (spec: sim/loot-decay.md L9 to L13, sandbox-effects.md SB-L1 to SB-L5, SB-Q2): the multiplier of each loot
//! kind, the rolls multiplier, the removal list, the zombie density term and the fall of loot with the age of the world.

use std::collections::HashMap;

/// L9: the generator's multiplier follows `GeneratorSpawning`; option 1 (none) is a multiplier of 0 and options 2 to 7 take these factors in turn
/// (SB-L3: insane, extreme, rare, normal, common, abundant).
const GENERATOR_FACTORS: [f32; 6] = [0.05, 0.2, 0.6, 1.0, 2.0, 3.0];
/// The loot kind of a generator.
pub const GENERATOR_KIND: &str = "Generator";

/// The loot kinds and the option each one is multiplied by, with the option's stock value (SB-L1).
pub const KIND_OPTIONS: [(&str, &str, f32); 21] = [
	("Food", "FoodLootNew", 0.8),
	("Literature", "LiteratureLootNew", 0.6),
	("SkillBook", "SkillBookLoot", 0.6),
	("RecipeResource", "RecipeResourceLoot", 0.6),
	("Medical", "MedicalLootNew", 0.6),
	("SurvivalGears", "SurvivalGearsLootNew", 0.6),
	("CannedFood", "CannedFoodLootNew", 0.6),
	("Weapon", "WeaponLootNew", 0.6),
	("RangedWeapon", "RangedWeaponLootNew", 1.2),
	("Ammo", "AmmoLootNew", 0.6),
	("Mechanics", "MechanicsLootNew", 0.6),
	("Other", "OtherLootNew", 0.8),
	("Clothing", "ClothingLootNew", 0.6),
	("Container", "ContainerLootNew", 0.6),
	("Key", "KeyLootNew", 0.4),
	("Media", "MediaLootNew", 0.6),
	("Memento", "MementoLootNew", 0.6),
	("Cookware", "CookwareLootNew", 0.6),
	("Material", "MaterialLootNew", 0.6),
	("Farming", "FarmingLootNew", 0.6),
	("Tool", "ToolLootNew", 0.6),
];

/// The stock `GeneratorSpawning` (the shipped default of option 4).
const STOCK_GENERATOR_SPAWNING: i32 = 4;
/// The `GeneratorSpawning` value that switches generators off.
const GENERATOR_SPAWNING_NONE: i32 = 1;
/// L13: the loot reduction counts at least this many days of world age.
const LEAST_DAYS_OF_AGE: i32 = 1;
/// L13: the reduction is a percentage out of this.
const PERCENT: f32 = 100.0;
/// L13: hours in a day.
const HOURS_PER_DAY: f32 = 24.0;

/// The multiplier of each loot kind.
#[derive(Debug, Clone, PartialEq)]
pub struct KindMultipliers {
	by_kind: HashMap<String, f32>,
}

impl Default for KindMultipliers {
	/// The stock values (SB-L1, generator with the stock `GeneratorSpawning`).
	fn default() -> KindMultipliers {
		let mut kinds = KindMultipliers {
			by_kind: KIND_OPTIONS
				.iter()
				.map(|(kind, _, stock)| ((*kind).to_owned(), *stock))
				.collect(),
		};
		kinds.set_generator_spawning(STOCK_GENERATOR_SPAWNING);
		kinds
	}
}

impl KindMultipliers {
	/// Sets the multiplier of a loot kind.
	pub fn set(
		&mut self,
		kind: &str,
		multiplier: f32,
	) {
		self.by_kind.insert(kind.to_owned(), multiplier);
	}

	/// L9: the generator's multiplier from the `GeneratorSpawning` option (1 none, 2 to 7 the six factors).
	pub fn set_generator_spawning(
		&mut self,
		option: i32,
	) {
		let multiplier = if option <= GENERATOR_SPAWNING_NONE {
			0.0
		} else {
			let at = (option - GENERATOR_SPAWNING_NONE - 1) as usize;
			GENERATOR_FACTORS[at.min(GENERATOR_FACTORS.len() - 1)]
		};
		self.set(GENERATOR_KIND, multiplier);
	}

	/// The multiplier of a loot kind; 1 for a kind no option names.
	pub fn of(
		&self,
		kind: &str,
	) -> f32 {
		self.by_kind.get(kind).copied().unwrap_or(1.0)
	}
}

/// Everything a fill reads from the options.
#[derive(Debug, Clone, PartialEq)]
pub struct LootOptions {
	/// L10: `RollsMultiplier`.
	pub rolls_multiplier: f32,
	/// L12: `ZombiePopLootEffect`.
	pub zombie_loot_effect: f32,
	/// L5: whether the items that carry "more when no zombies" are doubled: `Zombies` 6 or no population.
	pub no_zombies: bool,
	/// L11: the entries of `LootItemRemovalList`, split at commas, nothing trimmed.
	pub removal: Vec<String>,
	/// L9: the multiplier of each loot kind.
	pub kinds: KindMultipliers,
	/// L13: `MaximumDiminishedLoot`.
	pub maximum_diminished_loot: i32,
	/// L13: `DaysUntilMaximumDiminishedLoot`.
	pub days_until_maximum_diminished_loot: i32,
}

impl Default for LootOptions {
	/// The stock options: rolls 1, no density term, the stock kind multipliers, 20 percent less loot after 3650 days. `no_zombies` is false: the stock
	/// world has zombies.
	fn default() -> LootOptions {
		LootOptions {
			rolls_multiplier: 1.0,
			zombie_loot_effect: 0.0,
			no_zombies: false,
			removal: Vec::new(),
			kinds: KindMultipliers::default(),
			maximum_diminished_loot: 20,
			days_until_maximum_diminished_loot: 3650,
		}
	}
}

impl LootOptions {
	/// L11: whether the removal list names the item, by the name the table writes or that name without its module.
	pub fn removes(
		&self,
		name_as_written: &str,
	) -> bool {
		let without_module = name_as_written.rsplit_once('.').map_or(name_as_written, |(_, n)| n);
		self.removal.iter().any(|entry| entry == name_as_written || entry == without_module)
	}

	/// L13: the factor loot falls to at the given world age: `1 - pct / 100` with `pct = MaximumDiminishedLoot x days / DaysUntilMaximumDiminishedLoot`
	/// in whole numbers, the days at least 1 and at most the days until the maximum.
	pub fn age_factor(
		&self,
		world_age_hours: f32,
	) -> f32 {
		let until = self.days_until_maximum_diminished_loot;
		let days = ((world_age_hours / HOURS_PER_DAY) as i32).max(LEAST_DAYS_OF_AGE).min(until);
		let percent = if until > 0 {
			(i64::from(self.maximum_diminished_loot) * i64::from(days) / i64::from(until)) as i32
		} else {
			self.maximum_diminished_loot
		};
		1.0 - percent.clamp(0, PERCENT as i32) as f32 / PERCENT
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_stock_multipliers_are_the_options_defaults() {
		let kinds = KindMultipliers::default();
		assert_eq!(kinds.of("Food"), 0.8);
		assert_eq!(kinds.of("RangedWeapon"), 1.2);
		assert_eq!(kinds.of("Key"), 0.4);
		assert_eq!(kinds.of("Tool"), 0.6);
		assert_eq!(kinds.of(GENERATOR_KIND), 0.6);
	}

	#[test]
	fn generator_spawning_picks_its_factor() {
		let mut kinds = KindMultipliers::default();
		kinds.set_generator_spawning(1);
		assert_eq!(kinds.of(GENERATOR_KIND), 0.0);
		kinds.set_generator_spawning(2);
		assert_eq!(kinds.of(GENERATOR_KIND), 0.05);
		kinds.set_generator_spawning(7);
		assert_eq!(kinds.of(GENERATOR_KIND), 3.0);
	}

	#[test]
	fn a_removal_entry_must_equal_the_name_without_spaces_trimmed() {
		let options = LootOptions {
			removal: vec!["Pillow".to_owned(), "Base.Newspaper".to_owned(), " Apple".to_owned()],
			..LootOptions::default()
		};
		assert!(options.removes("Pillow"));
		assert!(options.removes("Base.Pillow"));
		assert!(!options.removes("Newspaper"));
		assert!(!options.removes("Apple"));
	}

	#[test]
	fn loot_falls_with_the_age_of_the_world_in_whole_numbers() {
		let stock = LootOptions::default();
		assert_eq!(stock.age_factor(0.0), 1.0);
		assert!((stock.age_factor(1000.0 * 24.0) - 0.95).abs() < 1e-6);
		let heavy = LootOptions {
			maximum_diminished_loot: 100,
			..LootOptions::default()
		};
		assert_eq!(heavy.age_factor(3650.0 * 24.0), 0.0);
		assert!((heavy.age_factor(1000.0 * 24.0) - 0.73).abs() < 1e-6);
	}
}
