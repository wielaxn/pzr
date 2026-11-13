//! The day on which water or electricity shuts off, drawn from the sandbox choice (spec/ui/core-and-misc-api.md N9, spec/data/sandbox-options.md D5).

/// The day that means never.
pub const NEVER: i64 = 2_147_483_647;
/// The day that means no shut-off at a set time: the world starts with the service on.
pub const NO_SHUTOFF: i64 = -1;
/// The earliest day electricity shuts off in the choices 2 to 6.
const ELECTRICITY_EARLIEST_DAY: i64 = 14;

/// Which service shuts off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Service {
	Water,
	Electricity,
}

/// The days a choice draws from: the first and the one after the last.
fn day_range(
	service: Service,
	choice: i64,
) -> Option<(i64, i64)> {
	let growing_end = match choice {
		2 => 30,
		3 => 60,
		4 => 180,
		5 => 360,
		6 => 1800,
		_ => 0,
	};
	match (choice, service) {
		(2..=6, Service::Water) => Some((0, growing_end)),
		(2..=6, Service::Electricity) => Some((ELECTRICITY_EARLIEST_DAY, growing_end)),
		(7, _) => Some((60, 180)),
		(8, _) => Some((180, 360)),
		_ => None,
	}
}

/// The shut-off day for a choice: a whole number from the choice's range (the end excluded) picked by `fraction` in [0, 1), never for the last choice,
/// and none for a choice that sets no time.
pub fn shutoff_day(
	service: Service,
	choice: i64,
	fraction: f64,
) -> i64 {
	if choice == 9 {
		return NEVER;
	}
	match day_range(service, choice) {
		Some((first, end)) => first + (fraction * (end - first) as f64) as i64,
		None => NO_SHUTOFF,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn water_ranges_follow_the_choice() {
		assert_eq!(shutoff_day(Service::Water, 2, 0.0), 0);
		assert_eq!(shutoff_day(Service::Water, 2, 0.999), 29);
		assert_eq!(shutoff_day(Service::Water, 5, 0.999), 359);
		assert_eq!(shutoff_day(Service::Water, 6, 0.9999), 1799);
	}

	#[test]
	fn electricity_starts_at_fourteen_for_the_growing_choices() {
		assert_eq!(shutoff_day(Service::Electricity, 2, 0.0), 14);
		assert_eq!(shutoff_day(Service::Electricity, 2, 0.999), 29);
		assert_eq!(shutoff_day(Service::Electricity, 6, 0.0), 14);
	}

	#[test]
	fn the_fixed_ranges_are_the_same_for_both_services() {
		assert_eq!(shutoff_day(Service::Water, 7, 0.0), 60);
		assert_eq!(shutoff_day(Service::Electricity, 7, 0.999), 179);
		assert_eq!(shutoff_day(Service::Water, 8, 0.0), 180);
		assert_eq!(shutoff_day(Service::Electricity, 8, 0.999), 359);
	}

	#[test]
	fn the_last_choice_is_never_and_the_others_set_no_time() {
		assert_eq!(shutoff_day(Service::Water, 9, 0.5), NEVER);
		assert_eq!(shutoff_day(Service::Electricity, 9, 0.5), NEVER);
		assert_eq!(shutoff_day(Service::Water, 1, 0.5), NO_SHUTOFF);
		assert_eq!(shutoff_day(Service::Electricity, 10, 0.5), NO_SHUTOFF);
	}
}
