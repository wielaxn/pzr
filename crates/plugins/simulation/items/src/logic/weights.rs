//! Item weight rules W1 to W5 (spec: sim/items-containers.md, ledger sim.items.weight.001): what an item weighs
//! loose, held or worn, and attached to a hotbar slot. All arithmetic is 32-bit float, in the order written.
//! The held-or-worn share is a [`Tunables`] field (a mod can change it); the hotbar share is an engine constant.

use crate::logic::tunables::Tunables;

/// W5: an item attached to a hotbar slot weighs this share of its normal weight.
pub const HOTBAR_MULTIPLIER: f32 = 0.7;
/// A bag's weight reduction is a percentage out of this.
const FULL_PERCENT: f32 = 100.0;

/// W1: a weight is never negative.
pub fn non_negative(weight: f32) -> f32 {
	weight.max(0.0)
}

/// W3: weight of an item carried loose in a container: its own weight plus what it holds.
pub fn unequipped_weight(
	actual_weight: f32,
	contents_weight: f32,
) -> f32 {
	actual_weight + contents_weight
}

/// W4: weight of an item that is not a bag while held in a hand or worn.
pub fn equipped_weight(
	actual_weight: f32,
	contents_weight: f32,
	tunables: &Tunables,
) -> f32 {
	(actual_weight + contents_weight) * tunables.equipped_or_worn_multiplier
}

/// W4: weight of a bag while held or worn: its own weight times 0.3, plus the contents reduced by the bag's weight
/// reduction (a reduction of 0 leaves the contents whole).
pub fn equipped_bag_weight(
	actual_weight: f32,
	contents_weight: f32,
	weight_reduction_percent: i32,
	tunables: &Tunables,
) -> f32 {
	let contents_share = if weight_reduction_percent > 0 {
		1.0 - weight_reduction_percent as f32 / FULL_PERCENT
	} else {
		1.0
	};
	actual_weight * tunables.equipped_or_worn_multiplier + contents_weight * contents_share
}

/// W5: weight of an item attached to a hotbar slot and not equipped.
pub fn hotbar_weight(
	actual_weight: f32,
	contents_weight: f32,
) -> f32 {
	(actual_weight + contents_weight) * HOTBAR_MULTIPLIER
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn schoolbag_with_three_items_of_two_and_a_half_weighs_2_55_held() {
		// spec W4 example: weight 1, reduction 70, contents 7.5
		let held = equipped_bag_weight(1.0, 7.5, 70, &Tunables::default());
		assert_eq!(held, 2.55_f32);
		assert_eq!(unequipped_weight(1.0, 7.5), 8.5);
	}

	#[test]
	fn a_bag_without_reduction_keeps_its_contents_whole() {
		assert_eq!(equipped_bag_weight(1.0, 2.0, 0, &Tunables::default()), 1.0 * 0.3 + 2.0);
	}

	#[test]
	fn a_changed_multiplier_scales_held_weights() {
		let doubled = Tunables {
			equipped_or_worn_multiplier: 0.6,
		};
		assert_eq!(equipped_weight(1.0, 1.0, &doubled), 2.0 * 0.6_f32);
		assert_eq!(equipped_bag_weight(1.0, 2.0, 0, &doubled), 1.0 * 0.6 + 2.0);
		assert_eq!(equipped_weight(1.0, 1.0, &Tunables::default()), 0.6_f32);
	}

	#[test]
	fn negative_weights_become_zero() {
		assert_eq!(non_negative(-1.0), 0.0);
		assert_eq!(non_negative(0.05), 0.05);
	}
}
