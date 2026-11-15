//! What a drink does to the one who drinks it (spec: sim/fluids-water.md F2, F4, F5). The drink itself (the litres, the mixture's values,
//! the poison) is the container's (`pz_items::fluids::FluidContainer::drink`).

use pz_items::fluids::Drink;

use crate::ecs::components::nutrition::Nutrition;
use crate::logic::eating::add_nutrition;
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::stats::{BodyStats, Stat};

/// The data states these drinking values in hundredths of a bar.
const PERCENT: f32 = 100.0;
/// The positions of the drinking values in a fluid's property list (fluids data F6).
const FATIGUE: usize = 0;
const HUNGER: usize = 1;
const STRESS: usize = 2;
const THIRST: usize = 3;
const UNHAPPY: usize = 4;
const CALORIES: usize = 5;
const CARBOHYDRATES: usize = 6;
const LIPIDS: usize = 7;
const PROTEINS: usize = 8;
const ALCOHOL: usize = 9;
const ENDURANCE: usize = 12;
const FOOD_SICKNESS: usize = 13;
/// F4: intoxication of one litre of a fluid with alcohol 1.
const INTOXICATION_PER_ALCOHOL_LITRE: f32 = 400.0;
/// F4: the stomach factor by the hunger after the drink's own hunger change.
const FULL_STOMACH_HUNGER: f32 = 0.8;
const HALF_STOMACH_HUNGER: f32 = 0.6;
const FULL_STOMACH_FACTOR: f32 = 1.1;
const HALF_STOMACH_FACTOR: f32 = 1.25;
/// F5: Iron Gut halves the poison; Weak Stomach doubles it (1.2 when the container held tainted water).
const IRON_GUT_FACTOR: f32 = 0.5;
const WEAK_STOMACH_FACTOR: f32 = 2.0;
const WEAK_STOMACH_TAINTED_FACTOR: f32 = 1.2;

/// The traits that change what a drink poisons.
#[derive(Debug, Clone, Copy, Default)]
pub struct StomachTraits {
	pub iron_gut: bool,
	pub weak_stomach: bool,
}

/// The body parts a drink changes.
pub struct Drinker<'a> {
	pub stats: &'a mut BodyStats,
	pub extra: &'a mut ExtraStats,
	pub nutrition: &'a mut Nutrition,
	pub stomach: StomachTraits,
}

impl Drinker<'_> {
	/// Applies the drink.
	pub fn drink(
		&mut self,
		drink: &Drink,
	) {
		self.move_statistics(drink);
		self.add_alcohol(drink);
		self.add_poison(drink);
		self.add_nutrition(drink);
	}

	/// F2: each value is the drunk litres times the mixture's per-litre value; the data's hundredths become fractions of the bar.
	fn move_statistics(
		&mut self,
		drink: &Drink,
	) {
		let by = |index: usize| drink.litres * drink.per_litre[index];
		let by_bar = |index: usize| drink.litres * (drink.per_litre[index] / PERCENT);
		self.stats.add(Stat::Thirst, f64::from(by_bar(THIRST)));
		self.stats.add(Stat::Hunger, f64::from(by_bar(HUNGER)));
		self.stats.add(Stat::Stress, f64::from(by_bar(STRESS)));
		self.stats.add(Stat::Fatigue, f64::from(by_bar(FATIGUE)));
		self.stats.add(Stat::Endurance, f64::from(by_bar(ENDURANCE)));
		self.stats.add(Stat::Unhappiness, f64::from(by(UNHAPPY)));
		self.stats.add(Stat::Boredom, f64::from(by(UNHAPPY)));
		let sickness = self.extra.get(ExtraStat::FoodSickness) + by(FOOD_SICKNESS);
		self.extra.set(ExtraStat::FoodSickness, f64::from(sickness));
	}

	/// F4: the alcohol raises intoxication, more on a fuller stomach; the factor reads the hunger after this drink's own hunger change.
	fn add_alcohol(
		&mut self,
		drink: &Drink,
	) {
		let alcohol = drink.litres * drink.per_litre[ALCOHOL];
		let hunger = self.stats.get(Stat::Hunger);
		let factor = if hunger > FULL_STOMACH_HUNGER {
			FULL_STOMACH_FACTOR
		} else if hunger > HALF_STOMACH_HUNGER {
			HALF_STOMACH_FACTOR
		} else {
			1.0
		};
		self.stats
			.add(Stat::Intoxication, f64::from(INTOXICATION_PER_ALCOHOL_LITRE * alcohol * factor));
	}

	/// F5: the poison, by the traits Iron Gut and Weak Stomach.
	fn add_poison(
		&mut self,
		drink: &Drink,
	) {
		let poison = drink.poison * self.stomach_factor(drink);
		let sum = self.extra.get(ExtraStat::Poison) + poison;
		self.extra.set(ExtraStat::Poison, f64::from(sum));
	}

	fn stomach_factor(
		&self,
		drink: &Drink,
	) -> f32 {
		let mut factor = 1.0;
		if self.stomach.iron_gut {
			factor *= if drink.had_tainted_water {
				0.0
			} else if drink.mostly_bleach {
				1.0
			} else {
				IRON_GUT_FACTOR
			};
		}
		if self.stomach.weak_stomach {
			factor *= if drink.had_tainted_water {
				WEAK_STOMACH_TAINTED_FACTOR
			} else {
				WEAK_STOMACH_FACTOR
			};
		}
		factor
	}

	/// F2: calories, carbohydrates, lipids and proteins go to the nutrition counters.
	fn add_nutrition(
		&mut self,
		drink: &Drink,
	) {
		let by = |index: usize| drink.litres * drink.per_litre[index];
		add_nutrition(self.nutrition, by(CALORIES), by(CARBOHYDRATES), by(LIPIDS), by(PROTEINS));
	}
}
