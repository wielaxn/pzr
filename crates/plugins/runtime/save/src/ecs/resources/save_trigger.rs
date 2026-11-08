/// Asks for a save. A save runs in the tick after it is requested, from the first system of the chain to the last, and clears the
/// request when it ends.
#[derive(Debug, Default)]
pub struct SaveTrigger {
	requested: bool,
	interval_ticks: Option<u32>,
	ticks_since_save: u32,
}

impl SaveTrigger {
	/// A trigger that saves by itself every `interval_ticks` ticks (at least 1).
	pub fn every(interval_ticks: u32) -> SaveTrigger {
		SaveTrigger {
			interval_ticks: Some(interval_ticks.max(1)),
			..SaveTrigger::default()
		}
	}

	/// Asks for a save at the next stage run.
	pub fn request(&mut self) {
		self.requested = true;
	}

	/// Whether a save is asked for.
	pub fn is_requested(&self) -> bool {
		self.requested
	}

	/// Whether the trigger saves by itself on a timer.
	pub fn has_interval(&self) -> bool {
		self.interval_ticks.is_some()
	}

	/// Counts one tick towards the next timed save and asks for it when the interval is up.
	pub fn count_tick(&mut self) {
		let Some(interval) = self.interval_ticks else {
			return;
		};
		self.ticks_since_save += 1;
		if self.ticks_since_save >= interval {
			self.requested = true;
		}
	}

	/// Ends the request: the next timed save is a whole interval away.
	pub fn finish(&mut self) {
		self.requested = false;
		self.ticks_since_save = 0;
	}
}
