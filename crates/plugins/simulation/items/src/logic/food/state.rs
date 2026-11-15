//! F1: fresh, stale and rotten by age against the script's days.

use super::Food;

impl Food {
	/// `isFresh`: younger than `DaysFresh`.
	pub fn is_fresh(&self) -> bool {
		self.age < self.script.days_fresh
	}

	/// Stale: at least `DaysFresh` old and not yet `DaysTotallyRotten` (neither fresh nor rotten).
	pub fn is_stale(&self) -> bool {
		self.script.days_fresh <= self.age && self.age < self.script.days_totally_rotten
	}

	/// Whether the food ever spoils: its script gives `DaysFresh`.
	pub fn can_spoil(&self) -> bool {
		self.script.days_fresh < super::script::NEVER_SPOILS_DAYS
	}

	/// Whether the food ever turns rotten: its script gives `DaysTotallyRotten`.
	pub fn can_rot(&self) -> bool {
		self.script.days_totally_rotten < super::script::NEVER_SPOILS_DAYS
	}

	/// `getOffAge`: the age in days at which the food goes stale.
	pub fn stale_age_days(&self) -> f32 {
		self.script.days_fresh
	}

	/// `getOffAgeMax`: the age in days at which the food is rotten.
	pub fn rotten_age_days(&self) -> f32 {
		self.script.days_totally_rotten
	}

	/// `isRotten`: at least `DaysTotallyRotten` old.
	pub fn is_rotten(&self) -> bool {
		self.age >= self.script.days_totally_rotten
	}
}

#[cfg(test)]
mod tests {
	use super::super::{Food, FoodScript};

	#[test]
	fn states_change_at_the_two_thresholds() {
		let mut food = Food::new(FoodScript::sample_apple());
		for (age, fresh, stale, rotten) in [
			(0.0, true, false, false),
			(4.99, true, false, false),
			(5.0, false, true, false),
			(7.99, false, true, false),
			(8.0, false, false, true),
		] {
			food.set_age(age);
			assert_eq!(
				(food.is_fresh(), food.is_stale(), food.is_rotten()),
				(fresh, stale, rotten),
				"age {age}"
			);
		}
	}
}
