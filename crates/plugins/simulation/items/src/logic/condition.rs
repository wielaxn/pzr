//! Item condition (spec: sim/items-containers.md "Condition", rules K1 and K2; ledger sim.items.condition.001).
//! How condition falls with use belongs to the combat and crafting specs.

use pz_data_items::items::ItemScript;

use crate::logic::script_values::integer_or;

/// K1: `ConditionMax` of a script without the key (property map default).
const DEFAULT_CONDITION_MAX: i32 = 10;
/// K1: `ConditionLowerChanceOneIn` of a script without the key (property map default).
const DEFAULT_LOWER_CHANCE: i32 = 10;

/// The condition of an item: current value, maximum and the chance it drops with use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condition {
	current: i32,
	max: i32,
	lower_chance_one_in: i32,
}

impl Condition {
	/// K1: a new item has the script's maximum condition.
	pub fn from_script(item: &ItemScript) -> Condition {
		let max = integer_or(item, "conditionmax", DEFAULT_CONDITION_MAX);
		Condition {
			current: max,
			max,
			lower_chance_one_in: integer_or(
				item,
				"conditionlowerchanceonein",
				DEFAULT_LOWER_CHANCE,
			),
		}
	}

	/// `getCondition`.
	pub fn current(&self) -> i32 {
		self.current
	}

	/// `getConditionMax`.
	pub fn max(&self) -> i32 {
		self.max
	}

	/// `getConditionLowerChance`: the "one in" of the chance that use lowers it.
	pub fn lower_chance_one_in(&self) -> i32 {
		self.lower_chance_one_in
	}

	/// K2 `setCondition`: limited to 0..max.
	pub fn set_current(
		&mut self,
		condition: i32,
	) {
		self.current = condition.min(self.max).max(0);
	}

	/// K2 `setConditionMax`: stored as given (0 and 100 allowed); a following `set_current` is limited by it.
	pub fn set_max(
		&mut self,
		max: i32,
	) {
		self.max = max;
	}

	/// Clothing D4: the condition as a share of the maximum, 0 to 100, worked out in 32-bit floats as the stock's readings are (0 for a maximum of 0).
	pub fn percent(&self) -> f32 {
		if self.max <= 0 {
			return 0.0;
		}
		self.current as f32 / self.max as f32 * 100.0
	}

	/// K2 `isBroken`.
	pub fn is_broken(&self) -> bool {
		self.current <= 0
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	fn axe_condition() -> Condition {
		let loaded =
			one("module T { item A { ConditionMax = 13, ConditionLowerChanceOneIn = 35, } }");
		Condition::from_script(loaded.catalog.get("T.A").expect("the test item is defined"))
	}

	#[test]
	fn a_new_item_has_its_maximum_condition_and_the_scripts_chance() {
		let condition = axe_condition();
		assert_eq!(
			(condition.current(), condition.max(), condition.lower_chance_one_in()),
			(13, 13, 35)
		);
		assert!(!condition.is_broken());
	}

	// clothing D4, measured: 1 of 30 reads 3.3333335, 3 of 10 reads 30.000002 (the shares are worked out in 32-bit floats).
	#[test]
	fn the_percent_is_a_share_of_the_maximum_in_32_bit_floats() {
		let mut condition = axe_condition();
		condition.set_max(30);
		condition.set_current(1);
		assert_eq!(condition.percent(), 3.333_333_5);
		condition.set_max(10);
		condition.set_current(3);
		assert_eq!(condition.percent(), 30.000_002);
		condition.set_current(0);
		assert_eq!(condition.percent(), 0.0);
	}

	#[test]
	fn setting_the_condition_limits_it_to_zero_and_the_maximum() {
		let mut condition = axe_condition();
		condition.set_current(14);
		assert_eq!(condition.current(), 13);
		condition.set_current(-5);
		assert_eq!(condition.current(), 0);
		assert!(condition.is_broken());
	}

	#[test]
	fn a_maximum_of_zero_holds_every_condition_at_zero() {
		let mut condition = axe_condition();
		condition.set_max(0);
		condition.set_current(5);
		assert_eq!(condition.current(), 0);
	}
}
