//! Where the game clock stood at the last update, for the events that fire when a minute, an hour or a day turns.

use pz_core::CalendarDate;

/// The minute of the day and the date the clock showed at the last update; none before the first update, so the first update fires the minute events.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ClockMarks {
	pub last: Option<(CalendarDate, u32)>,
}
