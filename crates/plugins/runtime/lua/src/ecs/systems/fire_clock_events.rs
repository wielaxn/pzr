//! Climate stage, right after the clock moved: the events of the game's minutes, hours and days (live-start LS21 step 8, LS25).

use pz_climate::WorldClock;
use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::{fire_now, with_link};
use crate::ecs::resources::clock_marks::ClockMarks;

const EVERY_TEN_MINUTES: &str = "EveryTenMinutes";
const EVERY_ONE_MINUTE: &str = "EveryOneMinute";
const EVERY_HOURS: &str = "EveryHours";
const EVERY_DAYS: &str = "EveryDays";
const MINUTES_PER_HOUR: u32 = 60;
const MINUTES_PER_TEN: u32 = 10;

/// Fires the events of the clock's turns since the last update, ten minutes before one minute (the order of the first update, measured). The first
/// update fires the two minute events. The Lua's clock is told what the clock shows first, so the handlers read the clock of this update.
pub fn fire_clock_events(
	world: &mut World,
	resources: &Resources,
) {
	let (date, minute) = {
		let Some(clock) = resources.read::<WorldClock>() else {
			return;
		};
		with_link(|link| link.set_clock(*clock));
		(clock.date(), (clock.hour_of_day() * f64::from(MINUTES_PER_HOUR)).floor() as u32)
	};
	let before =
		resources.write::<ClockMarks>().and_then(|mut marks| marks.last.replace((date, minute)));
	for event in turned_events(before, (date, minute)) {
		fire_now(world, resources, event, &[]);
	}
}

/// The events due when the clock goes from `before` to `now`.
fn turned_events(
	before: Option<(pz_core::CalendarDate, u32)>,
	now: (pz_core::CalendarDate, u32),
) -> Vec<&'static str> {
	let Some((then_date, then_minute)) = before else {
		return vec![EVERY_TEN_MINUTES, EVERY_ONE_MINUTE];
	};
	let mut due = Vec::new();
	if then_date == now.0 && then_minute == now.1 {
		return due;
	}
	let new_day = then_date != now.0;
	if new_day || then_minute / MINUTES_PER_TEN != now.1 / MINUTES_PER_TEN {
		due.push(EVERY_TEN_MINUTES);
	}
	due.push(EVERY_ONE_MINUTE);
	if new_day || then_minute / MINUTES_PER_HOUR != now.1 / MINUTES_PER_HOUR {
		due.push(EVERY_HOURS);
	}
	if new_day {
		due.push(EVERY_DAYS);
	}
	due
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::CalendarDate;

	const DAY: CalendarDate = CalendarDate {
		year: 1993,
		month: 6,
		day: 8,
	};

	#[test]
	fn the_first_update_fires_the_minute_events_ten_first() {
		assert_eq!(turned_events(None, (DAY, 540)), vec![EVERY_TEN_MINUTES, EVERY_ONE_MINUTE]);
	}

	#[test]
	fn nothing_fires_inside_a_minute() {
		assert!(turned_events(Some((DAY, 540)), (DAY, 540)).is_empty());
	}

	#[test]
	fn a_minute_turn_fires_the_minute_event_and_a_ten_minute_turn_the_other_too() {
		assert_eq!(turned_events(Some((DAY, 541)), (DAY, 542)), vec![EVERY_ONE_MINUTE]);
		assert_eq!(
			turned_events(Some((DAY, 549)), (DAY, 550)),
			vec![EVERY_TEN_MINUTES, EVERY_ONE_MINUTE]
		);
	}

	#[test]
	fn an_hour_turn_and_a_day_turn_add_their_events() {
		assert_eq!(
			turned_events(Some((DAY, 599)), (DAY, 600)),
			vec![EVERY_TEN_MINUTES, EVERY_ONE_MINUTE, EVERY_HOURS]
		);
		let next = CalendarDate {
			day: 9,
			..DAY
		};
		assert_eq!(
			turned_events(Some((DAY, 1439)), (next, 0)),
			vec![EVERY_TEN_MINUTES, EVERY_ONE_MINUTE, EVERY_HOURS, EVERY_DAYS]
		);
	}
}
