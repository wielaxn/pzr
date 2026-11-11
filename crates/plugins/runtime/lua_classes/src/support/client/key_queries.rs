//! The questions the Lua asks about keys and mouse buttons by code or by binding name (spec/ui/input.md I18, I22, I29).

use pz_ui::logic::input::key_codes::{ALT_KEYS, CONTROL_KEYS, META_KEYS, SHIFT_KEYS};
use pz_ui::{HeldKeys, KeyBinding, MOUSE_BUTTON_COUNT, MOUSE_KEY_BASE, MouseState};

use super::ClientState;

/// What a key query asks about a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
	/// Down now.
	Now,
	/// Down at the previous sample.
	Before,
	/// Down now and not before.
	Pressed,
}

impl ClientState {
	/// Whether a text box is in text-entry mode: the keys below 10000 then read as up (I18).
	pub fn text_entry_active(&self) -> bool {
		let Some(active) = self.input.active_text_entry.get() else {
			return false;
		};
		self.text_boxes.borrow().get(&active).is_some_and(|state| state.doing_entry)
	}

	/// `isKeyDown`, `wasKeyDown` and `isKeyPressed` of a code (I22): a mouse button by its UI-checked state, a keyboard key by the sample and
	/// never while a text box has the keyboard.
	pub fn key_state(
		&self,
		code: i32,
		moment: Moment,
	) -> bool {
		if code >= i32::from(MOUSE_KEY_BASE) {
			return self.mouse_key_state((code - i32::from(MOUSE_KEY_BASE)) as usize, moment);
		}
		if code <= 0 || code >= pz_ui::KEYBOARD_SIZE as i32 || self.text_entry_active() {
			return false;
		}
		let keys = self.input.keyboard.borrow();
		let (now, before) = (keys.is_down_raw(code as u16), keys.was_down_raw(code as u16));
		match moment {
			Moment::Now => now,
			Moment::Before => before,
			Moment::Pressed => now && !before,
		}
	}

	fn mouse_key_state(
		&self,
		button: usize,
		moment: Moment,
	) -> bool {
		if button >= MOUSE_BUTTON_COUNT {
			return false;
		}
		let mouse = self.input.mouse.borrow();
		if mouse.is_blocked_for_game(button) {
			return false;
		}
		let held_for_game = match button {
			1 => mouse.is_down(1) && mouse.right_button_delay_passed(self.now_ms.get()),
			_ => mouse.is_down(button),
		};
		match moment {
			Moment::Now => held_for_game,
			Moment::Before => mouse.was_down(button),
			Moment::Pressed => mouse.is_pressed(button) && held_for_game,
		}
	}

	/// Whether any key of a modifier is down by the sample, which text entry does not blank (I29).
	pub fn modifier_down_raw(
		&self,
		keys: [u16; 2],
	) -> bool {
		let keyboard = self.input.keyboard.borrow();
		keys.iter().any(|&code| keyboard.is_down_raw(code))
	}

	/// `isShiftKeyDown`, `isCtrlKeyDown`, `isAltKeyDown` and `isMetaKeyDown`: a key of the modifier is down and no text box has the keyboard.
	pub fn modifier_down(
		&self,
		keys: [u16; 2],
	) -> bool {
		keys.iter().any(|&code| self.key_state(i32::from(code), Moment::Now))
	}

	/// Whether the binding is valid and either of its keys is in the asked state, the name forms of the queries (I22, I29).
	pub fn binding_state(
		&self,
		name: &str,
		moment: Moment,
	) -> bool {
		let binding = self.input.bindings.borrow().binding(name);
		self.binding_key_in_state(&binding, moment).is_some()
	}

	/// The code of the binding's key that is in the asked state (`whichKeyDown`), when the binding is valid.
	pub fn binding_key_in_state(
		&self,
		binding: &KeyBinding,
		moment: Moment,
	) -> Option<i32> {
		let mouse_down = |code: i32| self.key_state(code, Moment::Now);
		let held = HeldKeys {
			shift: self.modifier_down_raw(SHIFT_KEYS),
			ctrl: self.modifier_down_raw(CONTROL_KEYS),
			alt: self.modifier_down_raw(ALT_KEYS),
			mouse_down: &mouse_down,
		};
		if !self.input.bindings.borrow().is_valid(binding, &held) {
			return None;
		}
		[binding.key, binding.alt_key]
			.into_iter()
			.find(|&code| code != 0 && self.key_state(code, moment))
	}

	/// The mouse is not part of key queries made while the left button state matters; the state of a button as the mouse knows it.
	pub fn mouse(&self) -> std::cell::Ref<'_, MouseState> {
		self.input.mouse.borrow()
	}

	/// Whether either meta key is down (`isMetaKeyDown`).
	pub fn meta_down(&self) -> bool {
		self.modifier_down(META_KEYS)
	}
}
