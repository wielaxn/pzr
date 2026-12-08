//! One bite of a food: how much of the food a bite takes and what the eater gets (spec: sim/eating.md E1 to E6, E8, E10).
//! The rules for the eater's side (clamping, traits, the draw of a rotten food's dose) belong to the character; this
//! module only reads the food and shrinks it.

use super::Food;
use crate::logic::quirks::Quirks;

/// E1: a remainder of less than this much hunger goes with the bite.
const SMALL_REMAINDER: f32 = 0.01;
/// E3: a burnt food gives a fifth of its calories and nutrients (the share times the value, then divided: measured to the last bit).
const BURNT_NUTRITION_DIVISOR: f32 = 5.0;
/// E5: poison of a share of a food that is dangerous uncooked and is neither cooked nor burnt.
const DANGEROUS_UNCOOKED_POISON: f32 = 15.0;
/// E5: pain of a share is the poison power over this.
const POISON_PAIN_DIVISOR: f32 = 6.0;
/// E6: food sickness of a share of a poisonous wild berry or mushroom.
const WILD_FOOD_SICKNESS: f32 = 50.0;
/// E8: the poison a share of rotten food adds is its base hunger times one of these two doses.
const LIGHT_ROTTEN_DOSE: f32 = 20.0;
const HEAVY_ROTTEN_DOSE: f32 = 50.0;
/// E8: the days past the rotten age count at most this much in the chance of the heavy dose.
const MOST_ROTTEN_DAYS_COUNTED: f32 = 5.0;
/// E8: exactly at the rotten age the days count as this many.
const DAYS_AT_THE_ROTTEN_AGE: f32 = 1.0;

// pzr:dev D418 the other two OnEat functions of the scripts (rat poison, correction fluid) do nothing: eating those two foods follows the common rules only
/// The names of the `OnEat` functions the engine owns (item scripts name them as data).
const WILD_FOOD_HOOK: &str = "RecipeCodeOnEat.consumeWildFoodGeneric";
const NICOTINE_HOOK: &str = "RecipeCodeOnEat.consumeNicotine";

/// Which dose a rotten food gives, as the draw decided (E8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RottenDose {
	Light,
	Heavy,
}

/// The poison a whole rotten food adds, by the dose the draw picks (E8), and the chance of the heavy one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RottenPoison {
	pub light: f32,
	pub heavy: f32,
	pub heavy_chance: f32,
}

/// What one bite changes, ready to add to the eater: every amount is the food's reading times the share the bite took.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bite {
	/// The share of the food's remainder the bite took, up to 1 (the whole food).
	pub share: f32,
	pub hunger: f32,
	pub thirst: f32,
	pub stress: f32,
	pub endurance: f32,
	pub boredom: f32,
	pub unhappiness: f32,
	pub fatigue: f32,
	pub calories: f32,
	pub carbohydrates: f32,
	pub lipids: f32,
	pub proteins: f32,
	/// The poison of a whole food from its power and from being dangerous uncooked (without a rotten food's dose); the bite takes its share.
	pub poison: f32,
	pub pain: f32,
	pub food_sickness: f32,
	/// The dose a rotten food adds, drawn by the eater.
	pub rotten: Option<RottenPoison>,
	/// The food's `OnEat` function is the tobacco one (E9).
	pub is_tobacco: bool,
	/// The food was cooked when it was eaten (the Food Eaten timer reads it, player-danger DG11 (6)).
	pub cooked: bool,
	/// The whole food's hunger at creation, as a positive number: eating does not change it, nor does a script's `setHungChange`.
	pub base_hunger: f32,
}

impl Bite {
	/// The poison this bite adds, with the dose a rotten food gives (the share of the food's poison and dose together, E5 and E8).
	pub fn total_poison(
		&self,
		dose: RottenDose,
	) -> f32 {
		let rotten = self.rotten.map_or(0.0, |poison| match dose {
			RottenDose::Light => poison.light,
			RottenDose::Heavy => poison.heavy,
		});
		share_of(self.share, self.poison + rotten)
	}
}

impl Food {
	/// A bite of `fraction` of the food's base amount: the bite's changes, and the food shrinks by what was taken. `None` when the
	/// bite takes nothing (a fraction of 0 or less). A whole bite leaves the food's values not-a-number, as a food that was eaten up
	/// reads (E10); the caller takes the food out of its container.
	pub fn take_bite(
		&mut self,
		fraction: f32,
		quirks: &Quirks,
	) -> Option<Bite> {
		let share = self.share_of_remainder(fraction)?;
		let bite = self.bite_of_share(share, quirks);
		self.shrink_by(share);
		Some(bite)
	}

	/// E1: the share of what is left of the food that a bite of `fraction` of the base amount takes.
	fn share_of_remainder(
		&self,
		fraction: f32,
	) -> Option<f32> {
		if fraction <= 0.0 {
			return None;
		}
		let fraction = fraction.min(1.0);
		let left = self.hunger.abs();
		if self.hunger == 0.0 {
			return Some(fraction);
		}
		let bite = fraction * self.base_hunger.abs();
		if left - bite < SMALL_REMAINDER {
			return Some(1.0);
		}
		let share = bite / left;
		// a share that is not a number (a food that was eaten up) stays not a number: every reading of the bite is not a number too
		Some(if share > 1.0 {
			1.0
		} else {
			share
		})
	}

	fn bite_of_share(
		&self,
		share: f32,
		quirks: &Quirks,
	) -> Bite {
		let script = &self.script;
		let nutrition_divisor = if self.burnt {
			BURNT_NUTRITION_DIVISOR
		} else {
			1.0
		};
		let poison_power = self.poison_power;
		let uncooked_danger = if script.dangerous_uncooked && !self.cooked && !self.burnt {
			DANGEROUS_UNCOOKED_POISON
		} else {
			0.0
		};
		let is_wild = script.on_eat.as_deref() == Some(WILD_FOOD_HOOK) && poison_power > 0.0;
		let wild_sickness = if is_wild {
			WILD_FOOD_SICKNESS
		} else {
			0.0
		};
		Bite {
			share,
			hunger: share * self.hunger_change(quirks),
			thirst: share * self.thirst_change(),
			stress: share * self.stress_change(),
			endurance: share * self.endurance_change(),
			boredom: share * self.boredom_change(),
			unhappiness: share * self.unhappy_change(),
			fatigue: share * script.fatigue,
			calories: share * self.nutrition.calories / nutrition_divisor,
			carbohydrates: share * self.nutrition.carbohydrates / nutrition_divisor,
			lipids: share * self.nutrition.lipids / nutrition_divisor,
			proteins: share * self.nutrition.proteins / nutrition_divisor,
			poison: poison_power + uncooked_danger,
			pain: share_of(share, poison_power / POISON_PAIN_DIVISOR),
			food_sickness: share_of(share, script.food_sickness + wild_sickness),
			rotten: self.rotten_poison(),
			is_tobacco: script.on_eat.as_deref() == Some(NICOTINE_HOOK),
			cooked: self.cooked,
			base_hunger: self.base_hunger.abs(),
		}
	}

	/// E8: the two doses a whole rotten food adds, and the chance of the heavy one.
	fn rotten_poison(&self) -> Option<RottenPoison> {
		if !self.is_rotten() {
			return None;
		}
		let base = self.base_hunger.abs();
		let window = self.script.days_totally_rotten - self.script.days_fresh;
		let days_past = self.age - self.script.days_totally_rotten;
		let days_counted = if days_past == 0.0 {
			DAYS_AT_THE_ROTTEN_AGE
		} else {
			days_past.min(MOST_ROTTEN_DAYS_COUNTED)
		};
		Some(RottenPoison {
			light: base * LIGHT_ROTTEN_DOSE,
			heavy: base * HEAVY_ROTTEN_DOSE,
			heavy_chance: (days_counted / window).min(1.0),
		})
	}

	/// E10: what is left of the food after a bite of `share` of it. A whole bite leaves nothing readable.
	fn shrink_by(
		&mut self,
		share: f32,
	) {
		let left = if share >= 1.0 {
			f32::NAN
		} else {
			1.0 - share
		};
		self.hunger *= left;
		self.thirst *= left;
		self.stress *= left;
		self.endurance *= left;
		self.boredom *= left;
		self.unhappiness *= left;
		self.nutrition.calories *= left;
		self.nutrition.carbohydrates *= left;
		self.nutrition.lipids *= left;
		self.nutrition.proteins *= left;
	}
}

/// The share of a part of a bite that only counts when there is some: a bite of nothing at all adds none (E10: a bite of a food that was eaten up
/// moves the hunger-like statistics to not-a-number and leaves poison, pain and food sickness alone when the food has none).
fn share_of(
	share: f32,
	amount: f32,
) -> f32 {
	if amount == 0.0 {
		0.0
	} else {
		share * amount
	}
}

#[cfg(test)]
mod tests {
	use super::super::{Food, FoodScript};
	use super::RottenDose;
	use crate::logic::quirks::Quirks;

	fn apple() -> Food {
		Food::new(FoodScript::sample_apple())
	}

	#[test]
	fn half_an_apple_takes_half_of_every_reading_and_leaves_half() {
		let mut food = apple();
		let bite = food.take_bite(0.5, &Quirks::default()).unwrap();
		assert_eq!(bite.share, 0.5);
		assert_eq!(bite.hunger, -0.08);
		assert_eq!(food.stored_hunger(), -0.08);
		assert_eq!(bite.calories, 26.0);
	}

	#[test]
	fn a_bite_of_nothing_or_less_takes_nothing() {
		let mut food = apple();
		assert!(food.take_bite(0.0, &Quirks::default()).is_none());
		assert!(food.take_bite(-0.5, &Quirks::default()).is_none());
		assert_eq!(food.stored_hunger(), -0.16);
	}

	#[test]
	fn two_bites_take_shares_of_the_base_amount_not_of_the_rest() {
		let mut food = apple();
		food.take_bite(0.25, &Quirks::default()).unwrap();
		let second = food.take_bite(0.5, &Quirks::default()).unwrap();
		assert!((second.share - 0.5 / 0.75).abs() < 1e-6);
		assert!((food.stored_hunger() + 0.04).abs() < 1e-6);
	}

	#[test]
	fn a_remainder_below_a_hundredth_of_hunger_goes_with_the_bite() {
		let mut food = apple();
		let bite = food.take_bite(0.94, &Quirks::default()).unwrap();
		assert_eq!(bite.share, 1.0);
		assert!(food.stored_hunger().is_nan());
		let mut food = apple();
		assert!(food.take_bite(0.93, &Quirks::default()).unwrap().share < 1.0);
	}

	#[test]
	fn a_food_without_hunger_takes_the_fraction_asked() {
		let mut script = FoodScript::sample_apple();
		script.hunger = 0.0;
		script.script_hunger = 0.0;
		let mut food = Food::new(script);
		assert_eq!(food.take_bite(0.3, &Quirks::default()).unwrap().share, 0.3);
		assert_eq!(food.take_bite(5.0, &Quirks::default()).unwrap().share, 1.0);
	}

	#[test]
	fn burnt_food_gives_a_fifth_of_its_nutrition() {
		let mut food = apple();
		food.set_burnt(true);
		let bite = food.take_bite(1.0, &Quirks::default()).unwrap();
		assert!((bite.calories - 52.0 * 0.2).abs() < 1e-4);
	}

	#[test]
	fn raw_dangerous_food_poisons_and_cooked_does_not() {
		let mut script = FoodScript::sample_apple();
		script.dangerous_uncooked = true;
		let mut raw = Food::new(script.clone());
		assert_eq!(
			raw.take_bite(1.0, &Quirks::default()).unwrap().total_poison(RottenDose::Light),
			15.0
		);
		let mut cooked = Food::new(script);
		cooked.set_cooked(true);
		assert_eq!(
			cooked.take_bite(1.0, &Quirks::default()).unwrap().total_poison(RottenDose::Light),
			0.0
		);
	}

	#[test]
	fn the_poison_power_adds_poison_and_a_sixth_of_it_as_pain() {
		let mut food = apple();
		food.set_poison_power(6.0);
		let bite = food.take_bite(0.5, &Quirks::default()).unwrap();
		assert_eq!((bite.total_poison(RottenDose::Light), bite.pain), (3.0, 0.5));
	}

	#[test]
	fn rotten_food_offers_two_doses_by_its_base_hunger() {
		let mut food = apple();
		food.set_age(8.0);
		let rotten = food.take_bite(1.0, &Quirks::default()).unwrap().rotten.unwrap();
		assert!((rotten.light - 3.2).abs() < 1e-5 && (rotten.heavy - 8.0).abs() < 1e-5);
		assert!((rotten.heavy_chance - 1.0 / 3.0).abs() < 1e-6);
	}

	#[test]
	fn the_heavy_dose_chance_grows_with_the_days_past_up_to_five() {
		let chance = |age: f32| {
			let mut food = apple();
			food.set_age(age);
			food.take_bite(1.0, &Quirks::default()).unwrap().rotten.unwrap().heavy_chance
		};
		assert!((chance(9.0) - 1.0 / 3.0).abs() < 1e-6);
		assert!((chance(10.0) - 2.0 / 3.0).abs() < 1e-6);
		assert_eq!(chance(20.0), 1.0);
	}
}
