//! The gameplay numbers a Lua mod can change, gathered for the simulation (spec `sim/tunable-constants.md`).
//!
//! Each domain crate keeps its own `Tunables` with the vanilla defaults. The simulation holds one of each, filled
//! once at start-up from the global Lua table `ZomboidGlobals` and never again (T1): [`SimTunables::from_table`] is
//! that copy, and the caller (the Lua boundary, later) passes a [`TableLookup`] over the table as it stands at that
//! moment. Until then the vanilla values stand.

use crate::logic::tunables::Tunables as BodyTunables;
use pz_items::tunables::Tunables as ItemTunables;
pub use pz_items::tunables::{TableLookup, TunablesError};

/// Every `ZomboidGlobals` number the rules in this build read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SimTunables {
	/// The body rates (body-skills B1 to B5).
	pub body: BodyTunables,
	/// The item numbers (items-containers W4).
	pub items: ItemTunables,
}

impl SimTunables {
	/// Copies the keys of both domains out of the table. A missing or non-number key is an error naming it (T4):
	/// start-up stops, a default is never substituted.
	pub fn from_table(table: &dyn TableLookup) -> Result<SimTunables, TunablesError> {
		Ok(SimTunables {
			body: BodyTunables::from_table(table)?,
			items: ItemTunables::from_table(table)?,
		})
	}
}

#[cfg(test)]
mod tests {
	use std::collections::HashMap;

	use crate::logic::tunables::HUNGER_INCREASE_KEY;
	use pz_items::tunables::EQUIPPED_OR_WORN_KEY;

	use super::*;

	struct ListedTable(HashMap<&'static str, f64>);

	impl TableLookup for ListedTable {
		fn number(
			&self,
			key: &str,
		) -> Option<f64> {
			self.0.get(key).copied()
		}
	}

	fn vanilla_table() -> HashMap<&'static str, f64> {
		let vanilla = SimTunables::default();
		HashMap::from([
			("HungerIncrease", vanilla.body.hunger_increase),
			("ThirstIncrease", vanilla.body.thirst_increase),
			("FatigueIncrease", vanilla.body.fatigue_increase),
			("StressDecrease", vanilla.body.stress_decrease),
			("BoredomIncrease", vanilla.body.boredom_increase),
			("BoredomDecrease", vanilla.body.boredom_decrease),
			("IdleIncrease", vanilla.body.idle_increase),
			(EQUIPPED_OR_WORN_KEY, f64::from(vanilla.items.equipped_or_worn_multiplier)),
		])
	}

	#[test]
	fn the_vanilla_table_gives_the_vanilla_defaults() {
		let tunables = SimTunables::from_table(&ListedTable(vanilla_table())).unwrap();
		assert_eq!(tunables, SimTunables::default());
	}

	#[test]
	fn a_changed_key_reaches_its_domain() {
		let mut table = vanilla_table();
		table.insert(HUNGER_INCREASE_KEY, 0.5);
		let tunables = SimTunables::from_table(&ListedTable(table)).unwrap();
		assert_eq!(tunables.body.hunger_increase, 0.5);
	}

	#[test]
	fn a_missing_key_stops_start_up_with_its_name() {
		let mut table = vanilla_table();
		table.remove(EQUIPPED_OR_WORN_KEY);
		let error = SimTunables::from_table(&ListedTable(table)).unwrap_err();
		assert_eq!(error.key(), EQUIPPED_OR_WORN_KEY);
	}
}
