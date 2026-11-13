//! Drainable items: candles, matches, lighters and the like count uses (spec: sim/items-containers.md "Drainable
//! items", rules D1 to D4; ledger sim.items.drain.001).

use pz_data_items::items::ItemScript;

use crate::logic::quirks::Quirks;
use crate::logic::script_values::{number_or, script_weight};
use crate::logic::use_rules::disappears_on_use;

/// D1: the `UseDelta` of a script without the key (property map default).
const DEFAULT_USE_DELTA: f32 = 0.03125;
/// CR4: the heat of a new item.
const NEW_ITEM_HEAT: f32 = 1.0;
/// D2: a set fraction of uses left lies between empty and full.
const EMPTY_FRACTION: f64 = 0.0;
const FULL_FRACTION: f64 = 1.0;

/// What happened to a drainable when it was used once (D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseOutcome {
	/// Uses are left, or the item is used up and stays with its weight unchanged (keep-on-deplete).
	Stays,
	/// The item is used up and leaves the container it was in.
	LeavesContainer,
}

/// A drainable item's use counter and weight.
#[derive(Debug, Clone, PartialEq)]
pub struct Drainable {
	script_weight: f32,
	empty_weight: f32,
	use_delta: f32,
	keep_on_deplete: bool,
	uses: i32,
	actual_weight: f32,
	heat: f32,
}

impl Drainable {
	/// A new drainable from its script: `floor(1 / UseDelta)` uses (D1), weight by D3.
	pub fn from_script(item: &ItemScript) -> Drainable {
		let use_delta = number_or(item, "usedelta", DEFAULT_USE_DELTA);
		let mut drainable = Drainable {
			script_weight: script_weight(item),
			empty_weight: number_or(item, "weightempty", 0.0),
			use_delta,
			keep_on_deplete: !disappears_on_use(item),
			uses: max_uses_for(use_delta),
			actual_weight: 0.0,
			heat: NEW_ITEM_HEAT,
		};
		drainable.update_weight();
		drainable
	}

	/// `getHeat`.
	pub fn heat(&self) -> f32 {
		self.heat
	}

	/// `getMaxUses`.
	pub fn max_uses(&self) -> i32 {
		max_uses_for(self.use_delta)
	}

	/// `getCurrentUses`.
	pub fn current_uses(&self) -> i32 {
		self.uses
	}

	/// `getUseDelta`.
	pub fn use_delta(&self) -> f32 {
		self.use_delta
	}

	/// `getCurrentUsesFloat`: uses times `UseDelta`.
	pub fn current_uses_float(&self) -> f32 {
		self.uses as f32 * self.use_delta
	}

	/// `getActualWeight`.
	pub fn actual_weight(&self) -> f32 {
		self.actual_weight
	}

	/// `setActualWeight` stores the weight until the next change of uses (D3 recomputes it).
	pub fn set_actual_weight(
		&mut self,
		weight: f32,
	) {
		self.actual_weight = weight;
	}

	/// D2 `setCurrentUses`: sets the count without a limit.
	pub fn set_current_uses(
		&mut self,
		uses: i32,
	) {
		self.uses = uses;
		self.update_weight();
	}

	/// D2 `setCurrentUsesFloat`: the fraction is limited to 0..1 and becomes `round(x / UseDelta)`, half up.
	pub fn set_current_uses_float(
		&mut self,
		fraction: f64,
	) {
		let limited = fraction.clamp(EMPTY_FRACTION, FULL_FRACTION) as f32;
		self.uses = round_half_up(limited / self.use_delta);
		self.update_weight();
	}

	/// D4 `Use`: takes one use away. Used up and keep-on-deplete: stays, weight unchanged. Used up otherwise: leaves
	/// its container. Quirk Q084: with the faithful setting a depleted keep-on-deplete item keeps counting below zero.
	pub fn use_once(
		&mut self,
		quirks: &Quirks,
	) -> UseOutcome {
		if !quirks.drainable_counts_below_zero && self.keep_on_deplete && self.uses <= 0 {
			return UseOutcome::Stays;
		}
		self.uses -= 1;
		if self.uses > 0 {
			self.update_weight();
			return UseOutcome::Stays;
		}
		if self.keep_on_deplete {
			return UseOutcome::Stays;
		}
		self.update_weight();
		UseOutcome::LeavesContainer
	}

	/// D3: with a `WeightEmpty` the weight runs from that empty weight to the full script weight with the uses left;
	/// otherwise it stays the script weight.
	fn update_weight(&mut self) {
		self.actual_weight = if self.empty_weight != 0.0 {
			(self.script_weight - self.empty_weight) * self.current_uses_float() + self.empty_weight
		} else {
			self.script_weight
		};
	}
}

/// D1: `floor(1 / UseDelta)` in float division (0.1 gives 10).
pub fn max_uses_for(use_delta: f32) -> i32 {
	(1.0 / use_delta).floor() as i32
}

fn round_half_up(value: f32) -> i32 {
	(f64::from(value) + 0.5).floor() as i32
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	fn drainable(script_text: &str) -> Drainable {
		let loaded =
			one(&format!("module T {{ item D {{ ItemType = base:drainable, {script_text} }} }}"));
		Drainable::from_script(loaded.catalog.get("T.D").expect("the test item is defined"))
	}

	#[test]
	fn a_use_delta_of_a_tenth_gives_ten_uses() {
		let item = drainable("Weight = 0.1, UseDelta = 0.1,");
		assert_eq!((item.max_uses(), item.current_uses()), (10, 10));
	}

	#[test]
	fn using_up_a_plain_drainable_leaves_the_container() {
		let mut item = drainable("Weight = 0.1, UseDelta = 0.5,");
		assert_eq!(item.use_once(&Quirks::default()), UseOutcome::Stays);
		assert_eq!(item.use_once(&Quirks::default()), UseOutcome::LeavesContainer);
	}

	#[test]
	fn a_depleted_keep_on_deplete_item_counts_below_zero_unless_the_quirk_is_off() {
		let mut faithful = drainable("Weight = 0.1, UseDelta = 0.5, KeepOnDeplete = true,");
		let mut plain_rule = faithful.clone();
		let off = Quirks {
			drainable_counts_below_zero: false,
			..Quirks::default()
		};
		for _ in 0..4 {
			faithful.use_once(&Quirks::default());
			plain_rule.use_once(&off);
		}
		assert_eq!(faithful.current_uses(), -2);
		assert_eq!(plain_rule.current_uses(), 0);
	}

	#[test]
	fn weight_runs_between_the_empty_weight_and_the_script_weight() {
		let mut item = drainable("Weight = 1.0, WeightEmpty = 0.5, UseDelta = 0.25,");
		item.set_current_uses(2);
		assert_eq!(item.actual_weight(), 0.75);
	}
}
