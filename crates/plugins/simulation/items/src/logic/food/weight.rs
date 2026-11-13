//! F5: a food weighs less as it is eaten.

use super::Food;
use crate::logic::weights;

/// F5: the share of the food left, as a percentage of the script value, is the stored value times this over the
/// script value.
const PERCENT: f32 = 100.0;

/// W9: the weight set by hand and whether the food reports it instead of its computed weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomWeight {
	enabled: bool,
	stored: f32,
}

impl CustomWeight {
	/// A food that reports its computed weight; the stored weight starts as the script's.
	pub(super) fn off(script_weight: f32) -> CustomWeight {
		CustomWeight {
			enabled: false,
			stored: script_weight,
		}
	}
}

impl Food {
	/// `setActualWeight`: stores the weight (not below 0); it is reported once the custom-weight flag is on (W9).
	pub fn set_stored_weight(
		&mut self,
		weight: f32,
	) {
		self.custom_weight.stored = weights::non_negative(weight);
	}

	/// `setCustomWeight`.
	pub fn set_custom_weight(
		&mut self,
		enabled: bool,
	) {
		self.custom_weight.enabled = enabled;
	}

	/// `isCustomWeight`: false for a new food.
	pub fn is_custom_weight(&self) -> bool {
		self.custom_weight.enabled
	}

	/// The share of the food left: stored hunger (or, for a food with no hunger, thirst) over the script value.
	/// Foods that change neither count as whole.
	fn share_left(&self) -> f32 {
		if self.script.script_hunger < 0.0 {
			self.hunger * PERCENT / self.script.script_hunger
		} else if self.script.script_thirst < 0.0 {
			self.thirst * PERCENT / self.script.script_thirst
		} else {
			1.0
		}
	}

	/// `getActualWeight`, F5 and W9: the stored weight when the custom-weight flag is on, else the script weight times the share left. A food that leaves an empty container behind
	/// is the empty container's weight plus the rest times the share.
	pub fn actual_weight(&self) -> f32 {
		if self.custom_weight.enabled {
			return self.custom_weight.stored;
		}
		let share = self.share_left();
		match self.script.empty_container_weight {
			Some(empty) => (self.script.weight - empty) * share + empty,
			None => self.script.weight * share,
		}
	}

	/// `getWeight`: the script weight, except that a food leaving an empty container behind reports its actual weight.
	pub fn weight(&self) -> f32 {
		if self.script.empty_container_weight.is_some() {
			self.actual_weight()
		} else {
			weights::non_negative(self.script.weight)
		}
	}
}

#[cfg(test)]
mod custom_weight_tests {
	use super::super::{Food, FoodScript};

	#[test]
	fn a_stored_weight_is_reported_only_while_the_custom_weight_flag_is_on() {
		let mut food = Food::new(FoodScript::sample_apple());
		food.set_stored_weight(2.0);
		assert_eq!(food.actual_weight(), 0.2);
		food.set_custom_weight(true);
		assert_eq!(food.actual_weight(), 2.0);
		food.set_custom_weight(false);
		assert_eq!(food.actual_weight(), 0.2);
	}

	#[test]
	fn a_negative_stored_weight_is_kept_at_zero() {
		let mut food = Food::new(FoodScript::sample_apple());
		food.set_stored_weight(-1.0);
		food.set_custom_weight(true);
		assert_eq!(food.actual_weight(), 0.0);
	}
}
