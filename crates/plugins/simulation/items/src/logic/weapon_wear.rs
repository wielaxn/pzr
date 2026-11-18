//! The wear a weapon carries besides its condition: the sharpness of an edge, the condition of a head and the number of repairs (spec
//! sim/weapon-items.md WI9, sim/weapon-wear.md WW1). The limits that tie these to the item's condition are applied by the item.

use pz_data_items::items::ItemScript;

const SHARPNESS: &str = "Sharpness";
const HEAD_CONDITION: &str = "HeadCondition";
const HEAD_CONDITION_MAX: &str = "HeadConditionMax";

/// A head's condition and the most it can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadCondition {
	pub current: i32,
	pub max: i32,
}

/// The wear state of a weapon.
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponWear {
	/// The sharpness, 0 to 1; none for a weapon whose script has no `Sharpness`.
	sharpness: Option<f32>,
	/// The head, for a weapon whose script has a `HeadCondition`.
	head: Option<HeadCondition>,
	times_repaired: i32,
}

impl WeaponWear {
	/// A new weapon: the script's sharpness and head condition. A head holds at most the script's `HeadConditionMax`, else the weapon's maximum
	/// condition (WI9), and a new head is not above that.
	pub fn from_script(
		script: &ItemScript,
		condition_max: i32,
	) -> WeaponWear {
		let head_max = whole_attribute(script, HEAD_CONDITION_MAX).unwrap_or(condition_max);
		WeaponWear {
			sharpness: script.attribute_number(SHARPNESS),
			head: whole_attribute(script, HEAD_CONDITION).map(|current| HeadCondition {
				current: current.min(head_max),
				max: head_max,
			}),
			times_repaired: 0,
		}
	}

	pub fn sharpness(&self) -> Option<f32> {
		self.sharpness
	}

	pub fn set_sharpness(
		&mut self,
		sharpness: f32,
	) {
		if self.sharpness.is_some() {
			self.sharpness = Some(sharpness);
		}
	}

	pub fn head(&self) -> Option<HeadCondition> {
		self.head
	}

	pub fn set_head_current(
		&mut self,
		current: i32,
	) {
		if let Some(head) = &mut self.head {
			head.current = current;
		}
	}

	pub fn times_repaired(&self) -> i32 {
		self.times_repaired
	}

	pub fn set_times_repaired(
		&mut self,
		times: i32,
	) {
		self.times_repaired = times;
	}
}

fn whole_attribute(
	script: &ItemScript,
	name: &str,
) -> Option<i32> {
	script.attribute_number(name).map(|number| number as i32)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	fn wear_of(keys: &str) -> WeaponWear {
		let loaded = one(&format!(
			"module T {{ item W {{ ItemType = base:weapon, ConditionMax = 12, {keys} }} }}"
		));
		WeaponWear::from_script(loaded.catalog.get("T.W").expect("the test item is defined"), 12)
	}

	#[test]
	fn a_new_weapon_has_the_scripts_sharpness_and_head_condition() {
		let wear = wear_of("Sharpness = 1.0, HeadCondition = 10, HeadConditionMax = 10,");
		assert_eq!(wear.sharpness(), Some(1.0));
		assert_eq!(
			wear.head(),
			Some(HeadCondition {
				current: 10,
				max: 10
			})
		);
		assert_eq!(wear.times_repaired(), 0);
	}

	#[test]
	fn a_head_without_its_own_maximum_holds_at_most_the_weapons_condition() {
		let wear = wear_of("HeadCondition = 8,");
		assert_eq!(
			wear.head(),
			Some(HeadCondition {
				current: 8,
				max: 12
			})
		);
	}

	#[test]
	fn a_weapon_without_the_keys_has_no_sharpness_and_no_head() {
		let wear = wear_of("");
		assert_eq!((wear.sharpness(), wear.head()), (None, None));
	}
}
