//! The body rates a Lua mod can change (spec `sim/tunable-constants.md`, rule T1; ledger sim.constants.table.001;
//! docs/parity/fixes.md row Q093).
//!
//! The original keeps them in the global Lua table `ZomboidGlobals` and copies them into its rules once, at start-up,
//! after every mod's Lua has loaded and after the game boot event. [`Tunables::from_table`] is that copy: the caller
//! (the Lua boundary, later) decides when to call it and passes a [`TableLookup`] over the table as it stands at that
//! moment. The rate functions read the struct, never the table, so a later change to the table changes nothing here.
//!
//! Only the keys that a rule in this crate reads are here. `AngerDecrease`, `PoisonLevelDecrease`,
//! `FoodSicknessDecrease` and `UnhappinessIncrease` (spec O-1 to O-4) are also copied by the original but no rule in
//! this crate uses them yet, so they join this struct together with the rule that reads them. The constants that are
//! not in the table (trait factors, fatigue floor, outdoors boredom factor, idleness divisor, moodle thresholds) stay
//! engine constants in their own modules (spec "Constants that are not in a Lua table").

use pz_items::tunables::required_number;
pub use pz_items::tunables::{TableLookup, TunablesError};

/// `ZomboidGlobals` keys read by this crate, as the shipped table spells them.
pub const HUNGER_INCREASE_KEY: &str = "HungerIncrease";
pub const THIRST_INCREASE_KEY: &str = "ThirstIncrease";
pub const FATIGUE_INCREASE_KEY: &str = "FatigueIncrease";
pub const STRESS_DECREASE_KEY: &str = "StressDecrease";
pub const BOREDOM_INCREASE_KEY: &str = "BoredomIncrease";
pub const BOREDOM_DECREASE_KEY: &str = "BoredomDecrease";
pub const IDLE_INCREASE_KEY: &str = "IdleIncrease";

/// The seven base rates of spec body-skills B1 to B5. `Default` holds the vanilla values. All are per update at
/// multiplier 1 before the sandbox, day-length and trait factors, held in double precision. Source of every default:
/// the shipped table value, reproduced by the oracle (body-skills B1 to B5; T1 shows each follows the table).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tunables {
	/// `HungerIncrease`: hunger gained per update (B1). Vanilla `0.0000032 * 3`.
	pub hunger_increase: f64,
	/// `ThirstIncrease`: thirst gained per update (B2). Vanilla `0.0000040 * 2`.
	pub thirst_increase: f64,
	/// `FatigueIncrease`: fatigue gained per update (B3). Vanilla 0.0000345.
	pub fatigue_increase: f64,
	/// `StressDecrease`: stress lost per update (B4). Vanilla 0.00003.
	pub stress_decrease: f64,
	/// `BoredomIncrease`: boredom gained per unit of idleness per update, in a room (B5). Vanilla 0.001.
	pub boredom_increase: f64,
	/// `BoredomDecrease`: boredom lost per update outside a room, before the outdoors factor (B5). Vanilla 0.0385.
	pub boredom_decrease: f64,
	/// `IdleIncrease`: idleness gained per update in a room, before the idleness divisor (B5). Vanilla 0.0005.
	pub idle_increase: f64,
}

impl Default for Tunables {
	fn default() -> Self {
		Tunables {
			hunger_increase: 0.0000032 * 3.0,
			thirst_increase: 0.0000040 * 2.0,
			fatigue_increase: 0.0000345,
			stress_decrease: 0.00003,
			boredom_increase: 0.001,
			boredom_decrease: 0.0385,
			idle_increase: 0.0005,
		}
	}
}

impl Tunables {
	/// Copy the keys this crate uses out of the table. Call it once per run, after all mod Lua has loaded and after
	/// the game boot event (T1); a missing or non-number key is an error (T4), never a default.
	pub fn from_table(table: &dyn TableLookup) -> Result<Tunables, TunablesError> {
		Ok(Tunables {
			hunger_increase: required_number(table, HUNGER_INCREASE_KEY)?,
			thirst_increase: required_number(table, THIRST_INCREASE_KEY)?,
			fatigue_increase: required_number(table, FATIGUE_INCREASE_KEY)?,
			stress_decrease: required_number(table, STRESS_DECREASE_KEY)?,
			boredom_increase: required_number(table, BOREDOM_INCREASE_KEY)?,
			boredom_decrease: required_number(table, BOREDOM_DECREASE_KEY)?,
			idle_increase: required_number(table, IDLE_INCREASE_KEY)?,
		})
	}
}
