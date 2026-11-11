//! The window's mouse and keyboard as the interface's devices: the pointer, the buttons, the wheel, the keys and the typed text of the window
//! plugin's resources are handed to the interface's `HostInput` once a pass (spec/ui/input.md I1, I2).

use std::collections::BTreeSet;

use pz_entities::Resources;
use pz_input::{KEY_TABLE, PhysicalKey, ResourceMouseState, ResourceRawInput, ResourceTextInput};
use pz_render_ui::HostInput;

/// A mouse key code is 10000 plus the button number (spec/ui/input.md I10).
const MOUSE_CODE_BASE: u16 = 10_000;

/// The stock code of a key of this engine: the scan code number of the keyboard, or 10000 plus the button of the mouse.
fn stock_code(key: PhysicalKey) -> Option<u16> {
	KEY_TABLE.iter().find(|row| row.key == Some(key)).and_then(|row| row.stock_code)
}

/// What the last pass saw, so the next one gives only what changed.
#[derive(Default)]
pub struct InputFeed {
	buttons: BTreeSet<u16>,
	keys: BTreeSet<u16>,
}

impl InputFeed {
	/// Hands what the window plugin collected this pass to the interface's devices.
	pub fn feed(
		&mut self,
		resources: &Resources,
		input: &mut HostInput,
	) {
		if let Some(mouse) = resources.read::<ResourceMouseState>() {
			// The row the interface reads is one above the window's own row (spec/ui/input.md I2).
			input.move_pointer(mouse.x, mouse.y - 1.0);
			self.feed_buttons(&mouse.down, input);
			let notches: f32 = mouse.wheel_steps.iter().sum();
			input.turn_wheel(notches.round() as i32);
		}
		if let Some(raw) = resources.read::<ResourceRawInput>() {
			self.feed_keys(&raw, input);
		}
		if let Some(text) = resources.read::<ResourceTextInput>() {
			feed_text(&text, input);
		}
	}

	fn feed_buttons(
		&mut self,
		down: &[PhysicalKey],
		input: &mut HostInput,
	) {
		let now: BTreeSet<u16> = down.iter().filter_map(|key| stock_code(*key)).collect();
		for code in now.difference(&self.buttons) {
			input.press_button(usize::from(code.saturating_sub(MOUSE_CODE_BASE)));
		}
		for code in self.buttons.difference(&now) {
			input.release_button(usize::from(code.saturating_sub(MOUSE_CODE_BASE)));
		}
		self.buttons = now;
	}

	fn feed_keys(
		&mut self,
		raw: &ResourceRawInput,
		input: &mut HostInput,
	) {
		let now: BTreeSet<u16> = raw
			.active_physical_keys
			.iter()
			.filter(|(_, down)| **down)
			.filter_map(|(key, _)| stock_code(*key))
			.filter(|code| *code < MOUSE_CODE_BASE)
			.collect();
		for code in now.difference(&self.keys) {
			input.press_key(*code);
		}
		for code in self.keys.difference(&now) {
			input.release_key(*code);
		}
		self.keys = now;
	}
}

fn feed_text(
	text: &ResourceTextInput,
	input: &mut HostInput,
) {
	for key in &text.repeated_keys {
		if let Some(code) = stock_code(*key) {
			input.repeat_key(code);
		}
	}
	for typed in &text.typed {
		typed.chars().for_each(|character| input.type_character(character));
	}
}
