//! The food values an item script gives (spec: sim/items-containers.md, "Food"), converted the way a new food item
//! gets them: hunger, thirst, stress and endurance divided by 100, boredom and unhappiness kept as written.

use pz_data_items::items::{ItemCatalog, ItemScript, KeyValue};

use crate::logic::script_values::{number_or, script_weight};

/// Script percent values become fractions of the stat bar when the item is made.
const PERCENT_DIVISOR: f32 = 100.0;
/// `DaysFresh` and `DaysTotallyRotten` when the key is absent: the food never spoils.
pub(super) const NEVER_SPOILS_DAYS: f32 = 1_000_000_000.0;

/// Everything a food instance needs from its script.
#[derive(Debug, Clone, PartialEq)]
pub struct FoodScript {
	/// The script `Weight`.
	pub weight: f32,
	/// The script `HungerChange` and `ThirstChange` as written (negative when the food nourishes), used by F5.
	pub script_hunger: f32,
	pub script_thirst: f32,
	/// Converted starting values of a new item.
	pub hunger: f32,
	pub thirst: f32,
	pub stress: f32,
	pub endurance: f32,
	pub boredom: f32,
	pub unhappiness: f32,
	/// The script's nutrition values (`Calories`, `Carbohydrates`, `Lipids`, `Proteins`); 0 when the key is absent.
	pub calories: f32,
	pub carbohydrates: f32,
	pub lipids: f32,
	pub proteins: f32,
	/// `getOffAge`: the age in days at which the food goes stale.
	pub days_fresh: f32,
	/// `getOffAgeMax`: the age in days at which the food is rotten.
	pub days_totally_rotten: f32,
	/// `FatigueChange` as a fraction of the bar (a coffee drink lowers fatigue).
	pub fatigue: f32,
	/// `FoodSicknessChange` as written (0 to 100 scale).
	pub food_sickness: f32,
	/// `PoisonPower`: what a bite poisons; 0 when the key is absent.
	pub poison_power: f32,
	/// `DangerousUncooked`: the food poisons unless cooked or burnt.
	pub dangerous_uncooked: bool,
	/// `FluReduction` and `PainReduction` as written.
	pub flu_reduction: i32,
	pub pain_reduction: i32,
	/// The name of the item's `OnEat` function, when it has one.
	pub on_eat: Option<String>,
	pub bad_cold: bool,
	pub good_hot: bool,
	pub cookable: bool,
	/// F5: the weight of the empty item left behind by a food with `ReplaceOnUse`, when the script has one.
	pub empty_container_weight: Option<f32>,
}

impl FoodScript {
	/// Reads the food values of `item`; `catalog` resolves the item a `ReplaceOnUse` food leaves behind.
	pub fn from_item(
		item: &ItemScript,
		catalog: &ItemCatalog,
	) -> FoodScript {
		let value = |key: &str| number_or(item, key, 0.0);
		let script_hunger = value("hungerchange");
		let script_thirst = value("thirstchange");
		FoodScript {
			weight: script_weight(item),
			script_hunger,
			script_thirst,
			hunger: script_hunger / PERCENT_DIVISOR,
			thirst: script_thirst / PERCENT_DIVISOR,
			stress: value("stresschange") / PERCENT_DIVISOR,
			endurance: value("endurancechange") / PERCENT_DIVISOR,
			boredom: value("boredomchange"),
			unhappiness: value("unhappychange"),
			calories: value("calories"),
			carbohydrates: value("carbohydrates"),
			lipids: value("lipids"),
			proteins: value("proteins"),
			days_fresh: number_or(item, "daysfresh", NEVER_SPOILS_DAYS),
			days_totally_rotten: number_or(item, "daystotallyrotten", NEVER_SPOILS_DAYS),
			fatigue: value("fatiguechange") / PERCENT_DIVISOR,
			food_sickness: value("foodsicknesschange"),
			poison_power: value("poisonpower"),
			dangerous_uncooked: item.key_is_true("dangerousuncooked"),
			flu_reduction: value("flureduction") as i32,
			pain_reduction: value("painreduction") as i32,
			on_eat: item.key_text("oneat").map(str::to_owned),
			bad_cold: item.key_is_true("badcold"),
			good_hot: item.key_is_true("goodhot"),
			cookable: item.key_is_true("iscookable"),
			empty_container_weight: empty_container_weight(item, catalog),
		}
	}
}

fn empty_container_weight(
	item: &ItemScript,
	catalog: &ItemCatalog,
) -> Option<f32> {
	let Some(KeyValue::Text(left_behind)) = item.key_value("replaceonuse") else {
		return None;
	};
	catalog.get(left_behind).map(script_weight)
}

#[cfg(test)]
impl FoodScript {
	/// An apple as the stock scripts give it (weight 0.2, hunger -16, thirst -7, fresh 5 days, rotten at 8).
	pub(crate) fn sample_apple() -> FoodScript {
		FoodScript {
			weight: 0.2,
			script_hunger: -16.0,
			script_thirst: -7.0,
			hunger: -0.16,
			thirst: -0.07,
			stress: 0.0,
			endurance: 0.0,
			boredom: 0.0,
			unhappiness: 0.0,
			calories: 52.0,
			carbohydrates: 14.0,
			lipids: 0.2,
			proteins: 0.3,
			days_fresh: 5.0,
			days_totally_rotten: 8.0,
			fatigue: 0.0,
			food_sickness: 0.0,
			poison_power: 0.0,
			dangerous_uncooked: false,
			flu_reduction: 0,
			pain_reduction: 0,
			on_eat: None,
			bad_cold: false,
			good_hot: false,
			cookable: false,
			empty_container_weight: None,
		}
	}
}
