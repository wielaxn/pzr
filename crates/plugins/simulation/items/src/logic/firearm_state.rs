//! What a firearm holds besides its rounds: the chambered round, the spent cases and the fire mode (spec sim/weapon-items.md WI9, sim/weapon-firearms.md
//! WF6, WF21). The rules that depend on the script (a chamber only on a gun with one, the capacity of the drum) are checked by the weapon that owns this
//! state.

use pz_data_items::items::ItemScript;

/// The separator of the fire modes a script lists in `FireModePossibilities`.
const MODE_SEPARATOR: char = '/';

/// The state of a firearm's chamber and fire mode.
#[derive(Debug, Clone, PartialEq)]
pub struct FirearmState {
	round_chambered: bool,
	spent_round_chambered: bool,
	spent_round_count: i32,
	/// The fire modes the script lets the gun cycle through.
	modes: Vec<String>,
	/// The mode the gun is in; the script's `FireMode` for a new gun.
	mode: Option<String>,
}

impl FirearmState {
	/// A new gun: nothing chambered, no spent case, the script's fire mode.
	pub fn from_script(script: &ItemScript) -> FirearmState {
		FirearmState {
			round_chambered: false,
			spent_round_chambered: false,
			spent_round_count: 0,
			modes: modes_of(script),
			mode: script.key_text("firemode").map(str::to_owned),
		}
	}

	pub fn is_round_chambered(&self) -> bool {
		self.round_chambered
	}

	pub fn set_round_chambered(
		&mut self,
		chambered: bool,
	) {
		self.round_chambered = chambered;
	}

	pub fn is_spent_round_chambered(&self) -> bool {
		self.spent_round_chambered
	}

	pub fn set_spent_round_chambered(
		&mut self,
		spent: bool,
	) {
		self.spent_round_chambered = spent;
	}

	pub fn spent_round_count(&self) -> i32 {
		self.spent_round_count
	}

	pub fn set_spent_round_count(
		&mut self,
		count: i32,
	) {
		self.spent_round_count = count;
	}

	pub fn fire_mode(&self) -> Option<&str> {
		self.mode.as_deref()
	}

	/// More than one mode to choose from.
	pub fn is_select_fire(&self) -> bool {
		self.modes.len() > 1
	}

	/// The next listed mode after the current one, round to the first; the first when the gun is in none of them. A gun with one mode or none stays.
	pub fn cycle_fire_mode(&mut self) {
		if !self.is_select_fire() {
			return;
		}
		let current = self
			.mode
			.as_deref()
			.and_then(|mode| self.modes.iter().position(|listed| listed == mode));
		let next = current.map_or(0, |index| (index + 1) % self.modes.len());
		self.mode = Some(self.modes[next].clone());
	}
}

fn modes_of(script: &ItemScript) -> Vec<String> {
	script
		.key_text("firemodepossibilities")
		.map(|listed| {
			listed
				.split(MODE_SEPARATOR)
				.map(str::trim)
				.filter(|mode| !mode.is_empty())
				.map(str::to_owned)
				.collect()
		})
		.unwrap_or_default()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	fn state_of(keys: &str) -> FirearmState {
		let loaded = one(&format!("module T {{ item G {{ ItemType = base:weapon, {keys} }} }}"));
		FirearmState::from_script(loaded.catalog.get("T.G").expect("the test item is defined"))
	}

	#[test]
	fn a_new_gun_holds_nothing_in_its_chamber_and_starts_in_the_scripts_mode() {
		let gun = state_of("FireMode = Auto, FireModePossibilities = Auto/Single,");
		assert!(!gun.is_round_chambered() && !gun.is_spent_round_chambered());
		assert_eq!(gun.spent_round_count(), 0);
		assert_eq!(gun.fire_mode(), Some("Auto"));
	}

	#[test]
	fn a_gun_with_two_listed_modes_cycles_between_them() {
		let mut gun = state_of("FireMode = Auto, FireModePossibilities = Auto/Single,");
		assert!(gun.is_select_fire());
		gun.cycle_fire_mode();
		assert_eq!(gun.fire_mode(), Some("Single"));
		gun.cycle_fire_mode();
		assert_eq!(gun.fire_mode(), Some("Auto"));
	}

	#[test]
	fn a_gun_with_no_listed_modes_keeps_its_mode() {
		let mut gun = state_of("FireMode = Single,");
		assert!(!gun.is_select_fire());
		gun.cycle_fire_mode();
		assert_eq!(gun.fire_mode(), Some("Single"));
	}

	#[test]
	fn a_gun_without_a_fire_mode_has_none() {
		assert_eq!(state_of("").fire_mode(), None);
	}
}
