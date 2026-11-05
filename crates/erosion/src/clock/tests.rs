use super::*;

fn settings(months: i32, speed: u8, erosion_days: i32) -> ClockSettings {
	ClockSettings {
		months_since_apocalypse: months,
		speed,
		erosion_days,
	}
}

/// The clock at the first read, after 1 step and after 288 steps (two game days).
fn reads(settings: ClockSettings) -> (i32, i32, i32) {
	let mut clock = ErosionClock::start(settings);
	let start = clock.value();
	clock.advance();
	let after_one = clock.value();
	for _ in 1..288 {
		clock.advance();
	}
	(start, after_one, clock.value())
}

#[test]
fn the_eight_sandbox_combinations_of_the_oracle_run() {
	// TimeSinceApo, ErosionSpeed, ErosionDays -> start, after 1 step, after 288 steps (spec Evidence, clock table).
	let cases = [
		((4, 4, 0), (45, 45, 46)),
		((3, 3, 0), (60, 60, 62)),
		((2, 1, 0), (100, 100, 110)),
		((2, 4, 50), (60, 0, 4)),
		((5, 5, 0), (24, 24, 24)),
		((3, 2, 0), (100, 100, 104)),
		((1, 3, 0), (0, 0, 2)),
		((12, 4, 0), (100, 100, 101)),
	];
	for ((months, speed, erosion_days), expected) in cases {
		assert_eq!(
			reads(settings(months, speed, erosion_days)),
			expected,
			"{months} {speed} {erosion_days}"
		);
	}
}

#[test]
fn the_default_clock_rises_by_one_every_two_game_days() {
	let mut clock = ErosionClock::start(ClockSettings::default());
	assert_eq!(clock.value(), 0);
	for _ in 0..287 {
		clock.advance();
	}
	assert_eq!(clock.value(), 0);
	clock.advance();
	assert_eq!(clock.value(), 1);
	for _ in 0..288 * 120 {
		clock.advance();
	}
	assert_eq!(clock.value(), 121, "the clock is not capped at 100");
}

#[test]
fn with_erosion_days_the_clock_is_a_share_of_those_days() {
	let mut clock = ErosionClock::start(settings(1, 4, 10));
	for _ in 0..144 * 5 {
		clock.advance();
	}
	assert_eq!(clock.value(), 50);
}

#[test]
fn a_negative_erosion_days_stops_the_clock() {
	let mut clock = ErosionClock::start(settings(12, 4, -1));
	for _ in 0..1000 {
		clock.advance();
	}
	assert_eq!(clock.value(), 0);
}

#[test]
fn odd_settings_do_not_fail() {
	assert_eq!(
		ErosionClock::start(settings(4, 0, 0)).value(),
		45,
		"speed 0 counts as the default"
	);
	assert_eq!(ErosionClock::start(settings(4, 9, 0)).value(), 45);
	assert_eq!(ErosionClock::start(settings(0, 4, 0)).value(), 0);
	assert_eq!(ErosionClock::start(settings(-7, 4, 0)).value(), 0);
	assert_eq!(ErosionClock::start(settings(i32::MAX, 1, 0)).value(), 100);
	assert_eq!(
		ErosionClock::start(settings(i32::MAX, 4, i32::MAX)).value(),
		100
	);
}
