//! F2: the values a food shows by state (fresh, stale, rotten), cooked and burnt. With `b` the stored base value,
//! each stat follows the rule written beside it. Float arithmetic, in the order written.

use super::Food;
use crate::logic::quirks::Quirks;

/// Hunger (F2): cooked food gains this factor.
const COOKED_HUNGER_FACTOR: f32 = 1.3;
/// Hunger (F2): divisors of the magnitude by state, and the smallest magnitude a spoiled food keeps.
const BURNT_HUNGER_DIVISOR: f32 = 3.0;
const STALE_HUNGER_DIVISOR: f32 = 1.3;
const ROTTEN_HUNGER_DIVISOR: f32 = 2.2;
const MIN_SPOILED_HUNGER_MAGNITUDE: f32 = 0.01;
/// Thirst (F2).
const BURNT_THIRST_DIVISOR: f32 = 5.0;
const COOKED_THIRST_DIVISOR: f32 = 2.0;
/// Stress (F2).
const BURNT_STRESS_DIVISOR: f32 = 4.0;
const STALE_STRESS_DIVISOR: f32 = 1.3;
const ROTTEN_STRESS_DIVISOR: f32 = 2.0;
const COOKED_STRESS_FACTOR: f32 = 1.3;
/// Endurance (F2).
const BURNT_ENDURANCE_DIVISOR: f32 = 3.0;
const STALE_ENDURANCE_DIVISOR: f32 = 2.0;
const COOKED_ENDURANCE_FACTOR: f32 = 2.0;
/// Boredom and unhappiness (F2): what each state adds to the base value.
const BURNT_ADDED_TO_DISCOMFORT: f32 = 20.0;
const STALE_ADDED_TO_DISCOMFORT: f32 = 10.0;
const ROTTEN_ADDED_TO_DISCOMFORT: f32 = 20.0;
/// Boredom and unhappiness (measured on frozen foods, eating.md E2): a frozen food adds this to the base of both.
const FROZEN_ADDED_TO_DISCOMFORT: f32 = 30.0;
/// Unhappiness (F2): temperature adjustments of cooked, cookable food around the heat threshold.
const HEAT_THRESHOLD: f32 = 1.3;
const COLD_PENALTY: f32 = 2.0;
const HOT_BONUS: f32 = 2.0;

impl Food {
	/// `getHungerChange`, F2. Spoiled hunger keeps its sign and never shrinks below 0.01 in magnitude. Quirk Q087: with
	/// the faithful setting a cooked food keeps the cooked value whatever its state.
	pub fn hunger_change(
		&self,
		quirks: &Quirks,
	) -> f32 {
		let base = self.hunger;
		if base == 0.0 {
			return base;
		}
		if quirks.cooked_food_ignores_spoilage && self.cooked {
			return base * COOKED_HUNGER_FACTOR;
		}
		if let Some(divisor) = self.spoiled_hunger_divisor() {
			let sign = if base < 0.0 {
				-1.0
			} else {
				1.0
			};
			return (base.abs() / divisor).max(MIN_SPOILED_HUNGER_MAGNITUDE) * sign;
		}
		if self.cooked {
			return base * COOKED_HUNGER_FACTOR;
		}
		base
	}

	fn spoiled_hunger_divisor(&self) -> Option<f32> {
		if self.burnt {
			Some(BURNT_HUNGER_DIVISOR)
		} else if self.is_stale() {
			Some(STALE_HUNGER_DIVISOR)
		} else if self.is_rotten() {
			Some(ROTTEN_HUNGER_DIVISOR)
		} else {
			None
		}
	}

	/// `getThirstChange`, F2.
	pub fn thirst_change(&self) -> f32 {
		if self.burnt {
			self.thirst / BURNT_THIRST_DIVISOR
		} else if self.cooked {
			self.thirst / COOKED_THIRST_DIVISOR
		} else {
			self.thirst
		}
	}

	/// `getStressChange`, F2.
	pub fn stress_change(&self) -> f32 {
		if self.burnt {
			self.stress / BURNT_STRESS_DIVISOR
		} else if self.is_stale() {
			self.stress / STALE_STRESS_DIVISOR
		} else if self.is_rotten() {
			self.stress / ROTTEN_STRESS_DIVISOR
		} else if self.cooked {
			self.stress * COOKED_STRESS_FACTOR
		} else {
			self.stress
		}
	}

	/// `getEnduranceChange`, F2 (rotten uncooked food keeps its base value).
	pub fn endurance_change(&self) -> f32 {
		if self.burnt {
			self.endurance / BURNT_ENDURANCE_DIVISOR
		} else if self.is_stale() {
			self.endurance / STALE_ENDURANCE_DIVISOR
		} else if self.cooked {
			self.endurance * COOKED_ENDURANCE_FACTOR
		} else {
			self.endurance
		}
	}

	/// `getBoredomChange`, F2: the base plus what burnt, stale and rotten add (the additions stack).
	pub fn boredom_change(&self) -> f32 {
		let frozen = if self.frozen {
			FROZEN_ADDED_TO_DISCOMFORT
		} else {
			0.0
		};
		self.base_plus_spoilage(self.boredom) + frozen
	}

	/// `getUnhappyChange`, F2: like boredom, then cooked cookable food is 2 worse when cold if it hates being cold
	/// and 2 better when hot if it likes being hot.
	pub fn unhappy_change(&self) -> f32 {
		let mut value = self.base_plus_spoilage(self.unhappiness);
		if self.frozen {
			value += FROZEN_ADDED_TO_DISCOMFORT;
		}
		let cooked_cookable = self.script.cookable && self.cooked;
		if self.script.bad_cold && cooked_cookable && self.heat < HEAT_THRESHOLD {
			value += COLD_PENALTY;
		}
		if self.script.good_hot && cooked_cookable && self.heat > HEAT_THRESHOLD {
			value -= HOT_BONUS;
		}
		value
	}

	fn base_plus_spoilage(
		&self,
		base: f32,
	) -> f32 {
		let mut value = base;
		if self.burnt {
			value += BURNT_ADDED_TO_DISCOMFORT;
		}
		if self.is_stale() {
			value += STALE_ADDED_TO_DISCOMFORT;
		}
		if self.is_rotten() {
			value += ROTTEN_ADDED_TO_DISCOMFORT;
		}
		value
	}
}

#[cfg(test)]
mod tests {
	use super::super::{Food, FoodScript};
	use crate::logic::quirks::Quirks;

	fn apple_aged(days: f32) -> Food {
		let mut food = Food::new(FoodScript::sample_apple());
		food.set_age(days);
		food
	}

	#[test]
	fn fresh_cooked_and_burnt_apples_follow_the_spec_example() {
		// spec F2 example: age 0 hunger -0.16, cooked -0.208, burnt -0.05333
		let quirks = Quirks::default();
		let mut food = apple_aged(0.0);
		assert_eq!(food.hunger_change(&quirks), -0.16);
		food.set_cooked(true);
		assert!((food.hunger_change(&quirks) + 0.208).abs() < 1e-6);
		food.set_cooked(false);
		food.set_burnt(true);
		assert_eq!(food.hunger_change(&quirks), -0.16_f32 / 3.0);
	}

	#[test]
	fn rotten_cooked_food_keeps_the_cooked_value_unless_quirk_q087_is_off() {
		let faithful = Quirks::default();
		let plain = Quirks {
			cooked_food_ignores_spoilage: false,
			..Quirks::default()
		};
		let mut food = apple_aged(9.0);
		food.set_cooked(true);
		assert!((food.hunger_change(&faithful) + 0.208).abs() < 1e-6);
		assert_eq!(food.hunger_change(&plain), -0.16_f32 / 2.2);
	}

	#[test]
	fn spoiled_hunger_never_shrinks_below_a_hundredth() {
		let mut food = apple_aged(6.0);
		food.set_stored_hunger(-0.001);
		assert_eq!(food.hunger_change(&Quirks::default()), -0.01);
		food.set_stored_hunger(0.0);
		assert_eq!(food.hunger_change(&Quirks::default()), 0.0);
	}

	#[test]
	fn boredom_additions_stack_for_burnt_and_rotten_food() {
		let mut food = apple_aged(9.0);
		food.set_burnt(true);
		assert_eq!(food.boredom_change(), 40.0);
	}
}
