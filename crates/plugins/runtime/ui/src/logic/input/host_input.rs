//! What the host (a window, a probe's script) has done with the mouse and the keys since the last frame: the state the frame samples.
//!
//! The mouse and keyboard are sampled once a frame as snapshots (spec/ui/input.md I1). A press and a release that both fall between two samples
//! would never be seen as a press, so the release of an unsampled press waits for the next sample.

use std::collections::BTreeSet;

use super::mouse_state::{MOUSE_BUTTON_COUNT, MouseSample};
use crate::types::host_event::HostEvent;
use crate::types::text_entry_event::TextEntryEvent;

/// What one frame samples from the host.
#[derive(Clone, Debug, PartialEq)]
pub struct InputSample {
	pub mouse: MouseSample,
	/// The codes of the keyboard keys that are down.
	pub keys_down: Vec<u16>,
	/// The key presses and typed characters queued since the last sample, for a text box (I25).
	pub text_events: Vec<TextEntryEvent>,
}

/// The host's devices as events change them.
#[derive(Clone, Debug)]
pub struct HostInput {
	pointer: (f32, f32),
	buttons: [bool; MOUSE_BUTTON_COUNT],
	button_unsampled: [bool; MOUSE_BUTTON_COUNT],
	button_release_waits: [bool; MOUSE_BUTTON_COUNT],
	keys: BTreeSet<u16>,
	key_unsampled: BTreeSet<u16>,
	key_release_waits: BTreeSet<u16>,
	wheel: i32,
	text_events: Vec<TextEntryEvent>,
	/// The events made since the log was last taken, when a recorder asked for them.
	log: Option<Vec<HostEvent>>,
}

impl Default for HostInput {
	fn default() -> Self {
		HostInput {
			pointer: (0.0, 0.0),
			buttons: [false; MOUSE_BUTTON_COUNT],
			button_unsampled: [false; MOUSE_BUTTON_COUNT],
			button_release_waits: [false; MOUSE_BUTTON_COUNT],
			keys: BTreeSet::new(),
			key_unsampled: BTreeSet::new(),
			key_release_waits: BTreeSet::new(),
			wheel: 0,
			text_events: Vec::new(),
			log: None,
		}
	}
}

impl HostInput {
	/// Starts keeping the events made from now on (the input recorder's tap; off by default).
	// pzr:ext D1558 the host's input events can be logged for the input recorder and replayed by `apply`; the stock has no such tap
	pub fn start_event_log(&mut self) {
		self.log.get_or_insert_with(Vec::new);
	}

	/// The events made since the last call, in order; empty while no log was started.
	pub fn take_events(&mut self) -> Vec<HostEvent> {
		self.log.as_mut().map(std::mem::take).unwrap_or_default()
	}

	/// Makes one recorded event again, as the host did.
	pub fn apply(&mut self, event: HostEvent) {
		match event {
			HostEvent::Pointer(x, y) => self.move_pointer(x, y),
			HostEvent::ButtonDown(button) => self.press_button(button),
			HostEvent::ButtonUp(button) => self.release_button(button),
			HostEvent::Wheel(notches) => self.turn_wheel(notches),
			HostEvent::KeyDown(code) => self.press_key(code),
			HostEvent::KeyRepeat(code) => self.repeat_key(code),
			HostEvent::KeyUp(code) => self.release_key(code),
			HostEvent::Char(character) => self.type_character(character),
		}
	}

	fn note(&mut self, event: HostEvent) {
		if let Some(log) = &mut self.log {
			log.push(event);
		}
	}

	/// The pointer is at window pixel `(x, y)` (the rows the interface sees; the host's top-origin row is one more, spec/ui/input.md I2).
	pub fn move_pointer(
		&mut self,
		x: f32,
		y: f32,
	) {
		self.note(HostEvent::Pointer(x, y));
		self.pointer = (x, y);
	}

	pub fn press_button(
		&mut self,
		button: usize,
	) {
		self.note(HostEvent::ButtonDown(button));
		if let Some(down) = self.buttons.get_mut(button) {
			*down = true;
			self.button_unsampled[button] = true;
			self.button_release_waits[button] = false;
		}
	}

	pub fn release_button(
		&mut self,
		button: usize,
	) {
		self.note(HostEvent::ButtonUp(button));
		if button >= MOUSE_BUTTON_COUNT {
			return;
		}
		if self.button_unsampled[button] {
			self.button_release_waits[button] = true;
		} else {
			self.buttons[button] = false;
		}
	}

	/// The wheel turned by `notches` (positive is up).
	pub fn turn_wheel(
		&mut self,
		notches: i32,
	) {
		self.note(HostEvent::Wheel(notches));
		self.wheel += notches;
	}

	/// A keyboard key went down; it is queued for a text box too.
	pub fn press_key(
		&mut self,
		code: u16,
	) {
		self.note(HostEvent::KeyDown(code));
		self.keys.insert(code);
		self.key_unsampled.insert(code);
		self.key_release_waits.remove(&code);
		self.text_events.push(TextEntryEvent::key(code));
	}

	/// A held key repeated: a text box gets it again, the key states do not change.
	pub fn repeat_key(
		&mut self,
		code: u16,
	) {
		self.note(HostEvent::KeyRepeat(code));
		self.text_events.push(TextEntryEvent::key(code));
	}

	pub fn release_key(
		&mut self,
		code: u16,
	) {
		self.note(HostEvent::KeyUp(code));
		if self.key_unsampled.contains(&code) {
			self.key_release_waits.insert(code);
		} else {
			self.keys.remove(&code);
		}
	}

	/// A character was typed.
	pub fn type_character(
		&mut self,
		character: char,
	) {
		self.note(HostEvent::Char(character));
		self.text_events.push(TextEntryEvent::character(character));
	}

	/// Whether the key is held now, by the events so far (not by the last sample).
	pub fn is_key_down(
		&self,
		code: u16,
	) -> bool {
		self.keys.contains(&code)
	}

	/// Where the pointer is now.
	pub fn pointer(&self) -> (f32, f32) {
		self.pointer
	}

	/// The sample of this frame: the wheel and the text queue are handed over and emptied; the releases that waited are done.
	pub fn sample(&mut self) -> InputSample {
		let sample = InputSample {
			mouse: MouseSample {
				pointer: self.pointer,
				buttons: self.buttons,
				wheel: self.wheel,
			},
			keys_down: self.keys.iter().copied().collect(),
			text_events: std::mem::take(&mut self.text_events),
		};
		self.wheel = 0;
		self.button_unsampled = [false; MOUSE_BUTTON_COUNT];
		for button in 0..MOUSE_BUTTON_COUNT {
			if std::mem::take(&mut self.button_release_waits[button]) {
				self.buttons[button] = false;
			}
		}
		self.key_unsampled.clear();
		for code in std::mem::take(&mut self.key_release_waits) {
			self.keys.remove(&code);
		}
		sample
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_press_and_a_release_between_samples_is_still_seen_for_one_frame() {
		let mut host = HostInput::default();
		host.press_button(0);
		host.release_button(0);
		assert!(host.sample().mouse.buttons[0]);
		assert!(!host.sample().mouse.buttons[0]);
		host.press_key(36);
		host.release_key(36);
		assert_eq!(host.sample().keys_down, vec![36]);
		assert!(host.sample().keys_down.is_empty());
	}

	#[test]
	fn a_release_after_a_sample_takes_effect_at_once() {
		let mut host = HostInput::default();
		host.press_button(0);
		host.sample();
		host.release_button(0);
		assert!(!host.sample().mouse.buttons[0]);
	}

	#[test]
	fn the_wheel_and_the_text_queue_are_handed_over_once() {
		let mut host = HostInput::default();
		host.turn_wheel(1);
		host.turn_wheel(1);
		host.type_character('a');
		host.repeat_key(14);
		let first = host.sample();
		assert_eq!(first.mouse.wheel, 2);
		assert_eq!(first.text_events.len(), 2);
		let second = host.sample();
		assert_eq!(second.mouse.wheel, 0);
		assert!(second.text_events.is_empty());
	}
}
