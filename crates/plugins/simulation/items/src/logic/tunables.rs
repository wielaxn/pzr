//! The gameplay numbers of this crate that a Lua mod can change (spec `sim/tunable-constants.md`, rule T1; ledger
//! sim.constants.table.001; docs/parity/fixes.md row Q093).
//!
//! The original keeps them in the global Lua table `ZomboidGlobals` and copies them into its rules once, at start-up,
//! after every mod's Lua has loaded and after the game boot event. Here the copy is [`Tunables::from_table`]: the
//! caller (the Lua boundary, later) decides when to call it and passes a [`TableLookup`] over the table as it stands
//! at that moment. Rule code reads the resulting struct, never the table, so a change made after the copy changes
//! the Lua table and nothing else (T1), while shipped Lua keeps reading the table live (T3).
//!
//! [`TableLookup`] and [`TunablesError`] are shared with `pz-actors`, whose own `Tunables` is filled the same way.

use std::fmt;

/// Read access to the numbers of the Lua table `ZomboidGlobals`. The real implementation sits in the crate that owns
/// the Lua boundary; tests use a plain map.
pub trait TableLookup {
	/// The value stored under `key`, or `None` when the key is absent or its value is not a number.
	fn number(
		&self,
		key: &str,
	) -> Option<f64>;
}

/// A table key the engine needs is missing or does not hold a number (spec T4). The original stops start-up here and
/// so must any caller: a default is never substituted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TunablesError {
	key: String,
}

impl TunablesError {
	pub fn new(key: &str) -> TunablesError {
		TunablesError {
			key: key.to_owned(),
		}
	}

	/// The table key that was missing or not a number.
	pub fn key(&self) -> &str {
		&self.key
	}
}

impl fmt::Display for TunablesError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		write!(
			f,
			"ZomboidGlobals.{} is missing or is not a number; the game cannot start",
			self.key
		)
	}
}

impl std::error::Error for TunablesError {}

/// Read one required number from the table.
pub fn required_number(
	table: &dyn TableLookup,
	key: &str,
) -> Result<f64, TunablesError> {
	table.number(key).ok_or_else(|| TunablesError::new(key))
}

/// The table key of [`Tunables::equipped_or_worn_multiplier`].
pub const EQUIPPED_OR_WORN_KEY: &str = "EquippedOrWornEncumbranceMultiplier";

/// The weight numbers a mod can change. `Default` holds the vanilla values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tunables {
	/// W4, `EquippedOrWornEncumbranceMultiplier`: the share of its normal weight that an item counts while held in a
	/// hand or worn (a factor, no unit). Vanilla 0.3 (spec items-containers W4, oracle-measured). Copied once at
	/// start-up (T1, measured) while shipped Lua also reads the table live (T3): after a late change the rules keep
	/// this copy.
	pub equipped_or_worn_multiplier: f32,
}

impl Default for Tunables {
	fn default() -> Self {
		Tunables {
			equipped_or_worn_multiplier: 0.3,
		}
	}
}

impl Tunables {
	/// Copy the keys this crate uses out of the table. Call it once per run, after all mod Lua has loaded and after
	/// the game boot event (T1); a missing or non-number key is an error (T4), never a default.
	pub fn from_table(table: &dyn TableLookup) -> Result<Tunables, TunablesError> {
		Ok(Tunables {
			equipped_or_worn_multiplier: required_number(table, EQUIPPED_OR_WORN_KEY)? as f32,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::HashMap;

	struct FakeTable(HashMap<&'static str, f64>);

	impl TableLookup for FakeTable {
		fn number(
			&self,
			key: &str,
		) -> Option<f64> {
			self.0.get(key).copied()
		}
	}

	#[test]
	fn the_vanilla_table_gives_the_default() {
		let table = FakeTable(HashMap::from([(EQUIPPED_OR_WORN_KEY, 0.3)]));
		assert_eq!(Tunables::from_table(&table), Ok(Tunables::default()));
	}

	#[test]
	fn a_changed_value_is_copied() {
		let table = FakeTable(HashMap::from([(EQUIPPED_OR_WORN_KEY, 0.6)]));
		let tunables = Tunables::from_table(&table).unwrap();
		assert_eq!(tunables.equipped_or_worn_multiplier, 0.6_f32);
	}

	#[test]
	fn a_missing_key_is_a_start_up_error_naming_the_key() {
		let error = Tunables::from_table(&FakeTable(HashMap::new())).unwrap_err();
		assert_eq!(error.key(), EQUIPPED_OR_WORN_KEY);
		assert!(error.to_string().contains(EQUIPPED_OR_WORN_KEY));
	}
}
