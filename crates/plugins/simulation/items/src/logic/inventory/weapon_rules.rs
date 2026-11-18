//! The rules of a weapon item that tie its state to its condition and its script: the limits on sharpness and head condition (spec
//! sim/weapon-wear.md WW1), the drum of spent cases and the magazine flag (sim/weapon-items.md WI9).

use super::item::Item;

/// The sharpness a weapon without an edge reads as: nothing blunts it.
const NO_EDGE_SHARPNESS: f32 = 1.0;
/// WW1: a weapon is dull at this share of its best sharpness or less.
const DULL_SHARE: f32 = 1.0 / 3.0;

impl Item {
	/// `hasSharpness`: the script gives the weapon a sharpness.
	pub fn has_sharpness(&self) -> bool {
		self.weapon.as_ref().is_some_and(|weapon| weapon.wear().sharpness().is_some())
	}

	/// `getSharpness`.
	pub fn sharpness(&self) -> f32 {
		self.weapon
			.as_ref()
			.and_then(|weapon| weapon.wear().sharpness())
			.unwrap_or(NO_EDGE_SHARPNESS)
	}

	/// `getMaxSharpness`: a damaged blade cannot be ground to full sharpness; the share of the head condition, or of the condition for a weapon with
	/// no head, that is left (WW1).
	pub fn max_sharpness(&self) -> f32 {
		match self.head_condition_share() {
			Some(share) => share,
			None => share_of(self.condition.current(), self.condition.max()),
		}
	}

	/// `setSharpness`: held between 0 and the best sharpness the wear allows (WW1); a weapon with no edge keeps none.
	pub fn set_sharpness(
		&mut self,
		sharpness: f32,
	) {
		let best = self.max_sharpness();
		if let Some(weapon) = self.weapon.as_mut() {
			weapon.wear_mut().set_sharpness(sharpness.clamp(0.0, best));
		}
	}

	/// `isDull`: at or below a third of the best sharpness (WW1).
	pub fn is_dull(&self) -> bool {
		self.sharpness() <= self.max_sharpness() * DULL_SHARE
	}

	/// `hasHeadCondition`.
	pub fn has_head_condition(&self) -> bool {
		self.head_condition_share().is_some()
	}

	/// `getHeadCondition`; 0 for a weapon with no head.
	pub fn head_condition(&self) -> i32 {
		self.weapon.as_ref().and_then(|weapon| weapon.wear().head()).map_or(0, |head| head.current)
	}

	/// `getHeadConditionMax`; 0 for a weapon with no head.
	pub fn head_condition_max(&self) -> i32 {
		self.weapon.as_ref().and_then(|weapon| weapon.wear().head()).map_or(0, |head| head.max)
	}

	/// `setHeadCondition`: held between 0 and the head's maximum; a head at 0 breaks the weapon, so its condition goes to 0 (WW1).
	pub fn set_head_condition(
		&mut self,
		condition: i32,
	) {
		let Some(head) = self.weapon.as_ref().and_then(|weapon| weapon.wear().head()) else {
			return;
		};
		let held = condition.clamp(0, head.max.max(0));
		if let Some(weapon) = self.weapon.as_mut() {
			weapon.wear_mut().set_head_current(held);
		}
		if held == 0 {
			self.condition.set_current(0);
		}
	}

	/// `getHaveBeenRepaired`.
	pub fn times_repaired(&self) -> i32 {
		self.weapon.as_ref().map_or(0, |weapon| weapon.wear().times_repaired())
	}

	/// `setHaveBeenRepaired`.
	pub fn set_times_repaired(
		&mut self,
		times: i32,
	) {
		if let Some(weapon) = self.weapon.as_mut() {
			weapon.wear_mut().set_times_repaired(times);
		}
	}

	/// `setSpentRoundCount`: from 0 to the rounds the gun holds when full.
	pub fn set_spent_round_count(
		&mut self,
		count: i32,
	) {
		let capacity = self.fields().max_ammo();
		if let Some(weapon) = self.weapon.as_mut() {
			weapon.set_spent_round_count(count, capacity);
		}
	}

	/// `setContainsClip`: only a gun whose script names a magazine type takes one; for any other gun the call changes nothing.
	pub fn set_magazine_inserted(
		&mut self,
		inserted: bool,
	) {
		if self.weapon.as_ref().is_some_and(|weapon| weapon.takes_magazine()) {
			self.fields_mut().set_clip_inserted(inserted);
		}
	}

	/// The share of the head left, for a weapon with a head.
	fn head_condition_share(&self) -> Option<f32> {
		let head = self.weapon.as_ref()?.wear().head()?;
		Some(share_of(head.current, head.max))
	}
}

fn share_of(
	current: i32,
	max: i32,
) -> f32 {
	if max <= 0 {
		return 0.0;
	}
	current as f32 / max as f32
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::inventory::ItemStore;
	use crate::logic::test_support::one;

	/// A new weapon item with the given script keys, in a store of its own.
	fn item_of(keys: &str) -> Item {
		let load = one(&format!("module T {{ item W {{ {keys} }} }}"));
		let mut store = ItemStore::default();
		let id = store
			.create_item(load.catalog.get("T.W").expect("the test item is defined"), &load.catalog);
		store.item(id).clone()
	}

	const AXE: &str = "ItemType = base:weapon, ConditionMax = 10, Sharpness = 1.0, HeadCondition = 10, HeadConditionMax = 10,";
	const BAT: &str = "ItemType = base:weapon, ConditionMax = 10,";
	const PISTOL: &str =
		"ItemType = base:weapon, ConditionMax = 10, MaxAmmo = 15, MagazineType = Base.9mmClip,";
	const REVOLVER: &str =
		"ItemType = base:weapon, ConditionMax = 10, MaxAmmo = 6, HaveChamber = false,";

	#[test]
	fn a_new_axe_has_full_sharpness_and_a_full_head() {
		let axe = item_of(AXE);
		assert!(axe.has_sharpness() && axe.has_head_condition());
		assert_eq!((axe.sharpness(), axe.max_sharpness()), (1.0, 1.0));
		assert_eq!((axe.head_condition(), axe.head_condition_max()), (10, 10));
		assert!(!axe.is_dull());
	}

	#[test]
	fn sharpness_cannot_exceed_the_share_of_the_head_that_is_left() {
		let mut axe = item_of(AXE);
		axe.set_head_condition(4);
		axe.set_sharpness(0.9);
		assert_eq!(axe.max_sharpness(), 0.4);
		assert_eq!(axe.sharpness(), 0.4);
	}

	#[test]
	fn without_a_head_the_condition_limits_the_sharpness() {
		let mut knife = item_of("ItemType = base:weapon, ConditionMax = 10, Sharpness = 1.0,");
		knife.condition_mut().set_current(5);
		knife.set_sharpness(1.0);
		assert_eq!(knife.sharpness(), 0.5);
	}

	#[test]
	fn sharpness_is_not_below_zero_and_a_weapon_with_no_edge_keeps_none() {
		let mut axe = item_of(AXE);
		axe.set_sharpness(-3.0);
		assert_eq!(axe.sharpness(), 0.0);
		let mut bat = item_of(BAT);
		bat.set_sharpness(0.2);
		assert!(!bat.has_sharpness());
	}

	#[test]
	fn a_weapon_is_dull_at_a_third_of_its_best_sharpness_or_less() {
		let mut axe = item_of(AXE);
		axe.set_sharpness(0.34);
		assert!(!axe.is_dull());
		axe.set_sharpness(0.33);
		assert!(axe.is_dull());
	}

	#[test]
	fn a_head_at_zero_breaks_the_weapon_and_the_head_is_held_to_its_maximum() {
		let mut axe = item_of(AXE);
		axe.set_head_condition(99);
		assert_eq!(axe.head_condition(), 10);
		assert!(!axe.condition().is_broken());
		axe.set_head_condition(0);
		assert!(axe.condition().is_broken());
	}

	#[test]
	fn the_repair_count_is_kept() {
		let mut bat = item_of(BAT);
		assert_eq!(bat.times_repaired(), 0);
		bat.set_times_repaired(3);
		assert_eq!(bat.times_repaired(), 3);
	}

	#[test]
	fn the_spent_cases_of_a_drum_are_held_between_zero_and_its_capacity() {
		let mut revolver = item_of(REVOLVER);
		revolver.set_spent_round_count(4);
		assert_eq!(revolver.weapon().expect("a weapon").spent_round_count(), 4);
		revolver.set_spent_round_count(9);
		assert_eq!(revolver.weapon().expect("a weapon").spent_round_count(), 6);
		revolver.set_spent_round_count(-2);
		assert_eq!(revolver.weapon().expect("a weapon").spent_round_count(), 0);
	}

	#[test]
	fn a_magazine_goes_only_into_a_gun_that_takes_one() {
		let mut pistol = item_of(PISTOL);
		pistol.set_magazine_inserted(true);
		assert!(pistol.fields().is_clip_inserted());
		let mut revolver = item_of(REVOLVER);
		revolver.set_magazine_inserted(true);
		assert!(!revolver.fields().is_clip_inserted());
	}

	#[test]
	fn a_chamber_is_only_on_a_gun_with_one() {
		let mut pistol = item_of(PISTOL);
		let weapon = pistol.weapon_mut().expect("a weapon");
		weapon.set_round_chambered(true);
		weapon.set_spent_round_chambered(true);
		assert!(weapon.is_round_chambered() && weapon.is_spent_round_chambered());
		let mut revolver = item_of(REVOLVER);
		let weapon = revolver.weapon_mut().expect("a weapon");
		weapon.set_round_chambered(true);
		weapon.set_spent_round_chambered(true);
		assert!(!weapon.is_round_chambered() && !weapon.is_spent_round_chambered());
	}
}
