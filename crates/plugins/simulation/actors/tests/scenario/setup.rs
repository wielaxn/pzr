//! A case's `setup` object (spec scenario-format) turned into the simulation's typed inputs.

use serde_json::Value as Json;

use pz_actors::OptionSource;

use crate::scenario::parse::DEFAULT_HOUR;

/// The raw multiplier a case gets when it names none. The spec says the server's own value varies, so a case whose
/// reads depend on a rate sets it; the cases that do not read a rate run with this one.
const DEFAULT_RAW_MULTIPLIER: f64 = 4.5;

/// The `setup` object as an option source: `sandbox` and `server` option lists and `minutes_per_day`.
pub struct CaseOptions<'a>(pub &'a Json);

impl OptionSource for CaseOptions<'_> {
	fn sandbox_whole(
		&self,
		name: &str,
	) -> Option<i64> {
		self.0["sandbox"][name].as_i64()
	}

	fn sandbox_decimal(
		&self,
		name: &str,
	) -> Option<f64> {
		self.0["sandbox"][name].as_f64()
	}

	fn sandbox_flag(
		&self,
		name: &str,
	) -> Option<bool> {
		self.0["sandbox"][name].as_bool()
	}

	fn server_flag(
		&self,
		name: &str,
	) -> Option<bool> {
		self.0["server"][name].as_bool()
	}

	fn day_length_minutes(&self) -> Option<f64> {
		self.0["minutes_per_day"].as_f64()
	}
}

/// The raw multiplier of every update of the case.
pub fn raw_multiplier(setup: &Json) -> f64 {
	setup["multiplier"].as_f64().unwrap_or(DEFAULT_RAW_MULTIPLIER)
}

/// The clock the case starts at: nights survived and hour of the day.
pub fn start_clock(setup: &Json) -> (i32, f64) {
	let nights = setup["time"]["nights"].as_i64().unwrap_or(0) as i32;
	let hour = setup["time"]["hour"].as_f64().unwrap_or(DEFAULT_HOUR);
	(nights, hour)
}

/// Whether the scenario player starts inside a room: indoors unless the case says outdoors.
pub fn starts_in_room(setup: &Json) -> bool {
	setup["place"].as_str() != Some("outdoors")
}
