//! The keyboard as the frame sees it: which keys are down, which were, and the edges between (spec/ui/input.md I18, I19).

use super::key_hooks::KeyEdge;

/// The number of key codes the keyboard samples (`Keyboard.KEYBOARD_SIZE`).
pub const KEYBOARD_SIZE: usize = 256;

/// One key's change at a frame, in the order the events are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyTransition {
	pub code: u16,
	pub edge: KeyEdge,
	/// An eaten key's release is swallowed, and its press too (I18, I19).
	pub eaten: bool,
}

/// The keys at two samples and the marks that swallow a release.
#[derive(Clone, Debug)]
pub struct KeyboardState {
	now: [bool; KEYBOARD_SIZE],
	before: [bool; KEYBOARD_SIZE],
	eaten: [bool; KEYBOARD_SIZE],
	/// Whether the Lua key events fire (`doKeyPress`).
	pub lua_key_events: bool,
}

impl Default for KeyboardState {
	fn default() -> Self {
		KeyboardState {
			now: [false; KEYBOARD_SIZE],
			before: [false; KEYBOARD_SIZE],
			eaten: [false; KEYBOARD_SIZE],
			lua_key_events: true,
		}
	}
}

impl KeyboardState {
	/// Takes the sample of a new frame: the keys of `down` are down, every other is up.
	pub fn refresh(
		&mut self,
		down: &[u16],
	) {
		self.before = self.now;
		self.now = [false; KEYBOARD_SIZE];
		for &code in down {
			if let Some(key) = self.now.get_mut(usize::from(code)) {
				*key = true;
			}
		}
	}

	/// Whether the key is down now, whatever a text box is doing.
	pub fn is_down_raw(
		&self,
		code: u16,
	) -> bool {
		self.now.get(usize::from(code)).copied().unwrap_or(false)
	}

	/// Whether the key was down at the previous sample.
	pub fn was_down_raw(
		&self,
		code: u16,
	) -> bool {
		self.before.get(usize::from(code)).copied().unwrap_or(false)
	}

	/// Swallows the next release of the key, and the press that goes with it.
	pub fn eat(
		&mut self,
		code: u16,
	) {
		if let Some(mark) = self.eaten.get_mut(usize::from(code)) {
			*mark = true;
		}
	}

	/// The changes of this frame, key code 1 up (code 0 never makes events): releases, holds and presses (I19). A release clears the key's eaten
	/// mark after reporting it.
	pub fn transitions(&mut self) -> Vec<KeyTransition> {
		let mut found = Vec::new();
		for code in 1..KEYBOARD_SIZE {
			let edge = match (self.now[code], self.before[code]) {
				(false, true) => KeyEdge::Released,
				(true, true) => KeyEdge::Held,
				(true, false) => KeyEdge::Pressed,
				(false, false) => continue,
			};
			found.push(KeyTransition {
				code: code as u16,
				edge,
				eaten: self.eaten[code],
			});
			if edge == KeyEdge::Released {
				self.eaten[code] = false;
			}
		}
		found
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_tap_gives_a_press_a_hold_and_a_release() {
		let mut keys = KeyboardState::default();
		keys.refresh(&[36]);
		assert_eq!(keys.transitions()[0].edge, KeyEdge::Pressed);
		keys.refresh(&[36]);
		assert_eq!(keys.transitions()[0].edge, KeyEdge::Held);
		keys.refresh(&[]);
		assert_eq!(keys.transitions()[0].edge, KeyEdge::Released);
		keys.refresh(&[]);
		assert!(keys.transitions().is_empty());
	}

	#[test]
	fn an_eaten_key_is_marked_until_its_release_and_then_clear() {
		let mut keys = KeyboardState::default();
		keys.refresh(&[36]);
		keys.transitions();
		keys.eat(36);
		keys.refresh(&[36]);
		assert!(keys.transitions()[0].eaten);
		keys.refresh(&[]);
		let release = keys.transitions()[0];
		assert!(release.eaten && release.edge == KeyEdge::Released);
		keys.refresh(&[36]);
		assert!(!keys.transitions()[0].eaten);
	}

	#[test]
	fn the_states_read_the_two_samples() {
		let mut keys = KeyboardState::default();
		keys.refresh(&[36]);
		assert!(keys.is_down_raw(36) && !keys.was_down_raw(36));
		keys.refresh(&[36]);
		assert!(keys.is_down_raw(36) && keys.was_down_raw(36));
	}
}
