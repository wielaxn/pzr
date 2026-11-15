//! The interact key's sampler (spec player-interaction PI1): a timer in real seconds that decides, at the first update when the key is released or has
//! been held half a second, whether the press is a tap or a hold, and what happens to the pending state after the decision.

/// PI1: a press held this long is a hold; a decision under it is a tap.
pub const HOLD_SECONDS: f64 = 0.5;
/// The timer counts whole updates of a sixtieth of a second, so a sum that falls a rounding short of the mark still reaches it.
const MARK_SLACK: f64 = 1e-9;

/// The press the sampler hands to a decision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held {
	/// The timer's value at the decision, in seconds.
	pub seconds: f64,
}

impl Held {
	/// PI1: 0.5 seconds or more is a hold.
	pub fn is_hold(&self) -> bool {
		self.seconds + MARK_SLACK >= HOLD_SECONDS
	}

	/// The held time in whole milliseconds, as the Lua event carries it.
	pub fn milliseconds(&self) -> u32 {
		(self.seconds * 1000.0).round() as u32
	}
}

/// The state of one player's interact key between updates.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InteractTimer {
	pending: bool,
	seconds: f64,
}

impl InteractTimer {
	/// One update: the timer takes in `seconds` of real time while the key is down. A decision is due at the update when the key is up after a press, or
	/// the timer has reached the half second; the press it is made for is handed back.
	pub fn sample(
		&mut self,
		key_down: bool,
		seconds: f64,
	) -> Option<Held> {
		if key_down {
			self.pending = true;
			self.seconds += seconds;
		}
		let held = Held {
			seconds: self.seconds,
		};
		let due = self.pending && (!key_down || held.is_hold());
		due.then_some(held)
	}

	/// The decision found and did something: the pending state and the timer are cleared (a key still down starts them again at the next update).
	pub fn performed(&mut self) {
		*self = InteractTimer::default();
	}

	/// The decision found nothing, or was refused (movement blocked): the pending state stays while the key does, and the decision is made again at
	/// the next update. A released key clears it.
	pub fn found_nothing(
		&mut self,
		key_down: bool,
	) {
		if !key_down {
			*self = InteractTimer::default();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const UPDATE: f64 = 1.0 / 60.0;

	/// Presses the key for `updates` updates and then lets go; for each update that asks for a decision, `finds` says whether it found something. Returns
	/// the decisions that were due: (the update, milliseconds, found).
	fn press(
		updates: u32,
		finds: bool,
	) -> Vec<(u32, u32, bool)> {
		let mut timer = InteractTimer::default();
		let mut decisions = Vec::new();
		for update in 1..=updates + 3 {
			let down = update <= updates;
			if let Some(held) = timer.sample(down, UPDATE) {
				decisions.push((update, held.milliseconds(), finds));
				if finds {
					timer.performed();
				} else {
					timer.found_nothing(down);
				}
			}
		}
		decisions
	}

	// spec: WI1: a press released after 29 updates is one tap and decides at the release.
	#[test]
	fn a_tap_decides_once_at_the_release() {
		let decisions = press(29, true);
		assert_eq!(decisions.len(), 1);
		assert_eq!(decisions[0].0, 30);
		assert!(decisions[0].1 < 500);
	}

	// spec: WI1: 31 and 45 updates toggle twice: the hold at the half second, then the release of the timer that started again.
	#[test]
	fn a_press_held_past_the_half_second_decides_at_the_mark_and_again_at_the_release() {
		for updates in [31, 45] {
			let decisions = press(updates, true);
			assert_eq!(decisions.len(), 2, "{updates} updates");
			assert_eq!(decisions[0].0, 30);
			assert!(decisions[0].1 >= 500);
			assert_eq!(decisions[1].0, updates + 1);
		}
	}

	// spec: WI1: a press of 30 updates reaches the mark at its last update and decides once.
	#[test]
	fn a_press_of_exactly_the_half_second_is_one_hold() {
		let decisions = press(30, true);
		assert_eq!(decisions.len(), 1);
		assert_eq!(decisions[0].0, 30);
	}

	// spec: WI1: a tap that finds nothing fires one event; from the mark a held key fires one at every update (a fridge: 1 for a 3-update press, 16 to 19
	// for 45).
	#[test]
	fn a_press_that_finds_nothing_decides_at_every_update_from_the_mark() {
		assert_eq!(press(3, false).len(), 1);
		let held = press(45, false).len();
		assert!((16..=19).contains(&held), "{held}");
	}

	// spec: PI1: a released key clears the pending state whether or not anything was found.
	#[test]
	fn a_released_key_clears_the_pending_state() {
		let mut timer = InteractTimer::default();
		assert!(timer.sample(true, UPDATE).is_none());
		assert!(timer.sample(false, UPDATE).is_some());
		timer.found_nothing(false);
		assert!(timer.sample(false, UPDATE).is_none());
	}

	// spec: PI2: a decision that is refused keeps the pending state; it is made at the first update that is free.
	#[test]
	fn a_refused_decision_waits_while_the_key_is_down() {
		let mut timer = InteractTimer::default();
		for _ in 0..40 {
			if timer.sample(true, UPDATE).is_some() {
				timer.found_nothing(true);
			}
		}
		assert!(timer.sample(true, UPDATE).expect("still pending").is_hold());
	}
}
