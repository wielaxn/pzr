//! One moodle's place in the panel: its level, its slide into place and its wiggle (spec/ui/body-and-moodles.md BM1, BM4; widgets-java V6).

/// A new slot starts this many pixels below its place and slides up (V6).
const ENTRY_OFFSET: f32 = 500.0;
/// Each update the slot covers this part of the way to its place (V6).
const EASE_FRACTION: f32 = 0.15;
/// A slot closer than this to its place snaps to it (V6).
const SNAP_DISTANCE: f32 = 0.8;
/// The wiggle strength falls each update by this part of itself, divided by the frame-rate lock over 30 (BM4).
const WIGGLE_DECAY: f32 = 0.040_000_02;
/// The wiggle ends below this strength (BM4).
const WIGGLE_END: f32 = 0.01;
/// The reference frame rate of the decay (BM4).
const REFERENCE_FPS: f32 = 30.0;
/// The widest swing of the wiggle at strength 1, in pixels (BM4).
const WIGGLE_REACH: f32 = 15.6;
/// The phase moves by this much a millisecond of render time: 0.8 x 0.5 over 33.3 ms (BM4).
const PHASE_PER_MS: f32 = 0.8 * 0.5 / 33.3;

/// What one kind of moodle has in the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoodleSlot {
	/// The level the slot shows, 1 to 4; 0 when the moodle has no slot.
	pub level: u8,
	/// The slot's top, in pixels below the panel's top; none while it has no slot.
	pub top: Option<f32>,
	/// The wiggle strength, 1 right after a level change.
	pub wiggle: f32,
	/// The angle of the wiggle's swing.
	pub phase: f32,
}

impl MoodleSlot {
	/// The slot shows a new level: a moodle that appears has no wiggle and starts below its place, one that goes has no place, and a change wiggles.
	pub fn show_level(
		&mut self,
		level: u8,
	) {
		if level == self.level {
			return;
		}
		if level == 0 || self.level == 0 {
			self.wiggle = 0.0;
			self.top = None;
		} else {
			self.wiggle = 1.0;
		}
		self.level = level;
	}

	/// A wiggle asked for by the engine's own call: it starts at full strength when the moodle has a slot.
	pub fn start_wiggle(&mut self) {
		if self.level > 0 {
			self.wiggle = 1.0;
		}
	}

	/// One update: the slide toward `place`, from below the place when the slot has none yet.
	pub fn slide_toward(
		&mut self,
		place: f32,
	) {
		let Some(top) = self.top else {
			self.top = Some(place + ENTRY_OFFSET);
			return;
		};
		let remaining = place - top;
		self.top = Some(if remaining.abs() > SNAP_DISTANCE {
			top + remaining * EASE_FRACTION
		} else {
			place
		});
	}

	/// One update: the wiggle weakens, and ends below a hundredth.
	pub fn weaken_wiggle(
		&mut self,
		frame_rate_lock: f32,
	) {
		self.wiggle -= self.wiggle * WIGGLE_DECAY / (frame_rate_lock / REFERENCE_FPS);
		if self.wiggle < WIGGLE_END {
			self.wiggle = 0.0;
		}
	}

	/// One rendered frame: the swing's angle moves with the time since the last render.
	pub fn advance_phase(
		&mut self,
		milliseconds: f32,
	) {
		self.phase += PHASE_PER_MS * milliseconds;
	}

	/// How far the slot is moved sideways now, in pixels.
	pub fn sideways(&self) -> f32 {
		self.phase.sin() * WIGGLE_REACH * self.wiggle
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: ui.body.moodle.layout.001
	// spec V6: a new slot starts 500 pixels below its place and moves 15 percent of the remaining distance a update, snapping within 0.8 pixel.
	#[test]
	fn a_new_slot_starts_below_and_eases_into_place() {
		let mut slot = MoodleSlot::default();
		slot.show_level(2);
		slot.slide_toward(42.0);
		assert_eq!(slot.top, Some(542.0));
		slot.slide_toward(42.0);
		assert_eq!(slot.top, Some(542.0 + (42.0 - 542.0) * 0.15));
		for _ in 0..80 {
			slot.slide_toward(42.0);
		}
		assert_eq!(slot.top, Some(42.0));
	}

	// ledger: ui.body.moodle.wiggle.001
	// spec BM4: a changed level wiggles at strength 1, a moodle that appears does not.
	#[test]
	fn a_change_wiggles_and_an_appearance_does_not() {
		let mut slot = MoodleSlot::default();
		slot.show_level(1);
		assert_eq!(slot.wiggle, 0.0);
		slot.show_level(2);
		assert_eq!(slot.wiggle, 1.0);
		slot.show_level(0);
		assert_eq!((slot.wiggle, slot.top), (0.0, None));
	}

	// ledger: ui.body.moodle.wiggle.001
	// spec BM4: strength falls by 4 percent over (lock / 30) an update, ends below 0.01; the swing is sin(phase) x 15.6 x strength.
	#[test]
	fn the_wiggle_weakens_and_swings_by_the_strength() {
		let mut slot = MoodleSlot {
			level: 3,
			wiggle: 1.0,
			phase: std::f32::consts::FRAC_PI_2,
			top: Some(0.0),
		};
		assert!((slot.sideways() - 15.6).abs() < 1e-4);
		slot.weaken_wiggle(60.0);
		assert!((slot.wiggle - 0.98).abs() < 1e-6);
		slot.wiggle = 0.0099;
		slot.weaken_wiggle(60.0);
		assert_eq!(slot.wiggle, 0.0);
	}
}
