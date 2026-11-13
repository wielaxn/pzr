//! A food counts its uses by the hunger it still takes away: one use for each hundredth of the stored hunger (spec: sim/inventory-engine.md CR4,
//! CO5; measured on all 722 foods of the build: a fresh apple of hunger -0.16 reads 16 uses and 0.16 as a fraction; a food whose script has no
//! hunger reads one use and a whole fraction).

use super::Food;

/// Uses per whole bar of hunger.
const USES_PER_HUNGER_BAR: f32 = 100.0;
/// The hunger one use of a food takes away: one hundredth of a bar (CO5).
const HUNGER_PER_USE: f32 = 0.01;
/// The uses and the fraction of a food that takes no hunger away.
const NO_HUNGER_USES: i32 = 1;
const NO_HUNGER_FRACTION: f32 = 1.0;

impl Food {
	/// `getCurrentUsesFloat`: the hunger the food still takes away, as a positive fraction.
	pub fn current_uses_float(&self) -> f32 {
		if self.script.script_hunger == 0.0 {
			return NO_HUNGER_FRACTION;
		}
		(-self.hunger).max(0.0)
	}

	/// `getCurrentUses`: the fraction in hundredths, cut off at the whole number. fitted: cutting reads the 722 foods of the build as they are
	/// made (a fresh apple reads 16) and reads an apple after one use (hunger 0.16 less 0.01, a 32-bit float just under 0.15) as 14, as the
	/// stock does (CO5); rounding reads 15. One measurement for the second fact, no held-out run.
	pub fn current_uses(&self) -> i32 {
		if self.script.script_hunger == 0.0 {
			return NO_HUNGER_USES;
		}
		(self.current_uses_float() * USES_PER_HUNGER_BAR).floor() as i32
	}

	/// One use of the food (CO5, removal by type text): one hundredth of its hunger less, down to none. fitted: with the cut-off reading of
	/// [`Food::current_uses`] this gives the measured 16 to 14 of a fresh apple.
	pub fn take_one_use(&mut self) {
		self.hunger = (self.hunger + HUNGER_PER_USE).min(0.0);
	}

	/// `getMaxUses`: the hunger the script takes away when the food is whole, in hundredths.
	pub fn max_uses(&self) -> i32 {
		if self.script.script_hunger == 0.0 {
			return NO_HUNGER_USES;
		}
		self.script.script_hunger.abs().round() as i32
	}

	/// `getHeat`.
	pub fn heat(&self) -> f32 {
		self.heat
	}
}
