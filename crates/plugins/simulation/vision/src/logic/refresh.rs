//! The timer that renews a viewer's flags (spec `spec/render/vision-smooth.md` VS1, VS3; deviation D600).
//!
//! The can-see and could-see flags of a player, the lit and dimmed squares, the seen memory and the cut-aways' input are not worked out every
//! update: they are renewed once every `1 / lightFPS` seconds of the run's clock, from the view a fixed time before the renewal, and hold in
//! between. The first renewal of a viewer is at its first update, whatever the phase.

use crate::logic::look::ViewMoment;

/// A renewal is due when the clock has run this near to a whole period (float slack: four updates of 1/60 s are a period of 1/15 s).
const PERIOD_SLACK_SECONDS: f64 = 1e-9;

/// When a looking viewer's flags are renewed next, and the view of the renewal that stands.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FlagTimer {
	/// Seconds of the run's clock since the last renewal (more than the period never: a renewal takes one period off).
	credit: f64,
	started: bool,
	due: bool,
	worked_from: Option<ViewMoment>,
}

impl FlagTimer {
	/// One update of `update_seconds` passes; the renewal is due now when a period has run out. The first call is always due.
	pub fn advance(
		&mut self,
		update_seconds: f64,
		period_seconds: f64,
	) {
		self.credit += update_seconds;
		self.due = !self.started || self.credit + PERIOD_SLACK_SECONDS >= period_seconds;
		if self.due {
			self.started = true;
			self.credit = (self.credit - period_seconds).max(0.0);
		}
	}

	/// Whether the flags are renewed at this update.
	pub fn is_due(&self) -> bool {
		self.due
	}

	/// Notes the view the renewal of this update is worked out from.
	pub fn renewed_from(
		&mut self,
		moment: ViewMoment,
	) {
		self.worked_from = Some(moment);
	}

	/// The view the flags that stand were worked out from; `None` before the first renewal.
	pub fn worked_from(&self) -> Option<ViewMoment> {
		self.worked_from
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const PERIOD: f64 = 1.0 / 15.0;

	fn due_at(
		update_seconds: f64,
		updates: usize,
	) -> Vec<usize> {
		let mut timer = FlagTimer::default();
		let mut at = Vec::new();
		for update in 0..updates {
			timer.advance(update_seconds, PERIOD);
			if timer.is_due() {
				at.push(update);
			}
		}
		at
	}

	#[test]
	fn vs1_a_the_flags_are_renewed_every_4_updates_at_60_a_second_from_the_first_update() {
		assert_eq!(due_at(1.0 / 60.0, 17), [0, 4, 8, 12, 16]);
	}

	#[test]
	fn vs1_a_the_flags_are_renewed_every_2_updates_at_30_a_second() {
		assert_eq!(due_at(1.0 / 30.0, 9), [0, 2, 4, 6, 8]);
	}

	#[test]
	fn vs1_a_the_period_is_time_and_not_a_count_of_updates() {
		assert_eq!(due_at(1.0 / 120.0, 17), [0, 8, 16]);
		let at = due_at(1.0 / 20.0, 40);
		assert!((29..=31).contains(&at.len()), "15 a second for two seconds: {at:?}");
	}

	#[test]
	fn between_renewals_the_timer_says_not_due_and_remembers_the_view() {
		let mut timer = FlagTimer::default();
		timer.advance(1.0 / 60.0, PERIOD);
		assert!(timer.is_due());
		assert_eq!(timer.worked_from(), None);
		let moment = ViewMoment {
			position: crate::logic::viewer::ViewPoint {
				x: 1.0,
				y: 2.0,
			},
			axis: crate::logic::viewer::LookDirection::EAST,
			cone_degrees: 144.0,
		};
		timer.renewed_from(moment);
		timer.advance(1.0 / 60.0, PERIOD);
		assert!(!timer.is_due());
		assert_eq!(timer.worked_from(), Some(moment));
	}
}
