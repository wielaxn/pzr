//! F5: a food weighs less as it is eaten.

use super::Food;
use crate::logic::weights;

/// F5: the share of the food left, as a percentage of the script value, is the stored value times this over the
/// script value.
const PERCENT: f32 = 100.0;

impl Food {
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

	/// `getActualWeight`, F5: the script weight times the share left. A food that leaves an empty container behind
	/// is the empty container's weight plus the rest times the share.
	pub fn actual_weight(&self) -> f32 {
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
