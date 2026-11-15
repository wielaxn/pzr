//! The sandbox options a loot fill reads, turned into the numbers of `pz_items::loot_fill::LootOptions` (loot-decay.md L9 to L13,
//! sandbox-effects.md SB-L1 to SB-L5).

use pz_items::loot_fill::{KIND_OPTIONS, LootOptions};

use crate::support::options::{OptionSet, OptionValue};

const ROLLS_MULTIPLIER: &str = "RollsMultiplier";
const REMOVAL_LIST: &str = "LootItemRemovalList";
const ZOMBIE_POP_LOOT_EFFECT: &str = "ZombiePopLootEffect";
const GENERATOR_SPAWNING: &str = "GeneratorSpawning";
const MAXIMUM_DIMINISHED_LOOT: &str = "MaximumDiminishedLoot";
const DAYS_UNTIL_MAXIMUM_DIMINISHED_LOOT: &str = "DaysUntilMaximumDiminishedLoot";
const ZOMBIES: &str = "Zombies";
const POPULATION_MULTIPLIER: &str = "ZombieConfig.PopulationMultiplier";
/// The value of `Zombies` that means no zombies at all.
const NO_ZOMBIES_CHOICE: f64 = 6.0;
const REMOVAL_SEPARATOR: char = ',';

/// The loot options the sandbox options say now.
pub fn read_loot_options(sandbox: &OptionSet) -> LootOptions {
	let mut options = LootOptions::default();
	for (kind, option, stock) in KIND_OPTIONS {
		options.kinds.set(kind, number(sandbox, option).unwrap_or(f64::from(stock)) as f32);
	}
	if let Some(spawning) = number(sandbox, GENERATOR_SPAWNING) {
		options.kinds.set_generator_spawning(spawning as i32);
	}
	options.rolls_multiplier =
		number(sandbox, ROLLS_MULTIPLIER).map_or(options.rolls_multiplier, |m| m as f32);
	options.zombie_loot_effect =
		number(sandbox, ZOMBIE_POP_LOOT_EFFECT).map_or(options.zombie_loot_effect, |e| e as f32);
	options.maximum_diminished_loot = number(sandbox, MAXIMUM_DIMINISHED_LOOT)
		.map_or(options.maximum_diminished_loot, |m| m as i32);
	options.days_until_maximum_diminished_loot =
		number(sandbox, DAYS_UNTIL_MAXIMUM_DIMINISHED_LOOT)
			.map_or(options.days_until_maximum_diminished_loot, |d| d as i32);
	options.no_zombies = number(sandbox, ZOMBIES) == Some(NO_ZOMBIES_CHOICE)
		|| number(sandbox, POPULATION_MULTIPLIER) == Some(0.0);
	options.removal = text(sandbox, REMOVAL_LIST)
		.map(|list| {
			list.split(REMOVAL_SEPARATOR).filter(|e| !e.is_empty()).map(str::to_owned).collect()
		})
		.unwrap_or_default();
	options
}

fn number(
	set: &OptionSet,
	name: &str,
) -> Option<f64> {
	match set.value(set.find(name)?) {
		OptionValue::Number(number) => Some(*number),
		_ => None,
	}
}

fn text(
	set: &OptionSet,
	name: &str,
) -> Option<String> {
	match set.value(set.find(name)?) {
		OptionValue::Text(text) => Some(text.clone()),
		_ => None,
	}
}
