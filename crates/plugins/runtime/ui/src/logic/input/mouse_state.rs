//! The mouse as the frame sees it: the pointer, the buttons and their edges, the wheel (spec/ui/input.md I2, I2b, I11).

/// How many mouse buttons the host has (the loops over buttons use it; at least left, right and middle).
pub const MOUSE_BUTTON_COUNT: usize = 5;
/// The code a mouse button has when it is used as a key: 10000 plus the button number (I10).
pub const MOUSE_KEY_BASE: u16 = 10_000;
/// How long the right button must be held before it counts as a key that is down, in milliseconds (I11).
pub const RIGHT_BUTTON_DELAY_MS: f64 = 150.0;

/// What the host's mouse looked like at one sample.
#[derive(Clone, Debug, PartialEq)]
pub struct MouseSample {
	/// The pointer in window pixels.
	pub pointer: (f32, f32),
	pub buttons: [bool; MOUSE_BUTTON_COUNT],
	/// The notches the wheel turned since the previous sample; positive is up.
	pub wheel: i32,
}

/// The mouse over two samples: the edges are the difference.
#[derive(Clone, Debug)]
pub struct MouseState {
	now: [bool; MOUSE_BUTTON_COUNT],
	before: [bool; MOUSE_BUTTON_COUNT],
	/// The buttons that went down over the interface: a key query for them answers false until the button is released (I11).
	ui_blocked: [bool; MOUSE_BUTTON_COUNT],
	wheel: i32,
	pointer: (f32, f32),
	last_pointer: (f32, f32),
	right_down_since_ms: Option<f64>,
	/// The time of the last movement, wheel turn or button change, for the test of which of mouse and controller was used last.
	last_activity_ms: f64,
}

impl Default for MouseState {
	fn default() -> Self {
		MouseState {
			now: [false; MOUSE_BUTTON_COUNT],
			before: [false; MOUSE_BUTTON_COUNT],
			ui_blocked: [false; MOUSE_BUTTON_COUNT],
			wheel: 0,
			pointer: (0.0, 0.0),
			last_pointer: (0.0, 0.0),
			right_down_since_ms: None,
			last_activity_ms: 0.0,
		}
	}
}

impl MouseState {
	/// Takes the sample of a new frame: what was current becomes the previous state (I2).
	pub fn refresh(
		&mut self,
		sample: &MouseSample,
		now_ms: f64,
	) {
		let moved = sample.pointer != self.pointer;
		self.before = self.now;
		self.now = sample.buttons;
		self.wheel = sample.wheel;
		self.pointer = sample.pointer;
		for button in 0..MOUSE_BUTTON_COUNT {
			if !self.now[button] {
				self.ui_blocked[button] = false;
			}
		}
		self.track_right_button(now_ms);
		let changed = self.now != self.before;
		if moved || changed || sample.wheel != 0 {
			self.last_activity_ms = now_ms;
		}
	}

	fn track_right_button(
		&mut self,
		now_ms: f64,
	) {
		if !self.now[1] {
			self.right_down_since_ms = None;
		} else if self.right_down_since_ms.is_none() {
			self.right_down_since_ms = Some(now_ms);
		}
	}

	/// The pointer in window pixels.
	pub fn pointer(&self) -> (f32, f32) {
		self.pointer
	}

	/// Moves the pointer where the Lua asked (`setMouseXY`), which the next sample then reads as unchanged.
	pub fn place_pointer(
		&mut self,
		pointer: (f32, f32),
	) {
		self.pointer = pointer;
	}

	/// The pointer at the end of the previous frame's routing (`UIManager.getLastMouseX`).
	pub fn last_pointer(&self) -> (f32, f32) {
		self.last_pointer
	}

	/// Stores the pointer as the one the next frame's movement is measured from (I14).
	pub fn remember_pointer(&mut self) {
		self.last_pointer = self.pointer;
	}

	/// The wheel notches of this frame; positive is up.
	pub fn wheel(&self) -> i32 {
		self.wheel
	}

	pub fn is_down(
		&self,
		button: usize,
	) -> bool {
		self.now.get(button).copied().unwrap_or(false)
	}

	pub fn was_down(
		&self,
		button: usize,
	) -> bool {
		self.before.get(button).copied().unwrap_or(false)
	}

	/// Down now and not at the previous sample.
	pub fn is_pressed(
		&self,
		button: usize,
	) -> bool {
		self.is_down(button) && !self.was_down(button)
	}

	/// Not down now and down at the previous sample.
	pub fn is_released(
		&self,
		button: usize,
	) -> bool {
		!self.is_down(button) && self.was_down(button)
	}

	/// Down at both samples.
	pub fn is_held(
		&self,
		button: usize,
	) -> bool {
		self.is_down(button) && self.was_down(button)
	}

	/// Marks the button as one that went down over the interface (I11).
	pub fn block_for_game(
		&mut self,
		button: usize,
	) {
		if let Some(blocked) = self.ui_blocked.get_mut(button) {
			*blocked = true;
		}
	}

	pub fn is_blocked_for_game(
		&self,
		button: usize,
	) -> bool {
		self.ui_blocked.get(button).copied().unwrap_or(false)
	}

	/// Whether the right button has been held for the delay and the game may read it as a key (I11).
	pub fn right_button_delay_passed(
		&self,
		now_ms: f64,
	) -> bool {
		self.right_down_since_ms.is_some_and(|since| now_ms - since >= RIGHT_BUTTON_DELAY_MS)
	}

	/// The time of the last pointer activity in milliseconds.
	pub fn last_activity_ms(&self) -> f64 {
		self.last_activity_ms
	}

	/// The key code of a mouse button.
	pub fn key_code_of(button: usize) -> u16 {
		MOUSE_KEY_BASE + button as u16
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sample(
		pointer: (f32, f32),
		left: bool,
		wheel: i32,
	) -> MouseSample {
		let mut buttons = [false; MOUSE_BUTTON_COUNT];
		buttons[0] = left;
		MouseSample {
			pointer,
			buttons,
			wheel,
		}
	}

	#[test]
	fn a_button_is_pressed_for_one_frame_then_held_then_released() {
		let mut mouse = MouseState::default();
		mouse.refresh(&sample((0.0, 0.0), true, 0), 0.0);
		assert!(mouse.is_pressed(0) && !mouse.is_held(0));
		mouse.refresh(&sample((0.0, 0.0), true, 0), 16.0);
		assert!(!mouse.is_pressed(0) && mouse.is_held(0));
		mouse.refresh(&sample((0.0, 0.0), false, 0), 32.0);
		assert!(mouse.is_released(0) && !mouse.is_down(0));
	}

	#[test]
	fn a_button_that_went_down_over_the_interface_stays_blocked_until_released() {
		let mut mouse = MouseState::default();
		mouse.refresh(&sample((0.0, 0.0), true, 0), 0.0);
		mouse.block_for_game(0);
		mouse.refresh(&sample((0.0, 0.0), true, 0), 16.0);
		assert!(mouse.is_blocked_for_game(0));
		mouse.refresh(&sample((0.0, 0.0), false, 0), 32.0);
		assert!(!mouse.is_blocked_for_game(0));
	}

	#[test]
	fn the_right_button_counts_as_a_key_after_a_hundred_and_fifty_milliseconds() {
		let mut mouse = MouseState::default();
		let mut buttons = [false; MOUSE_BUTTON_COUNT];
		buttons[1] = true;
		let held = MouseSample {
			pointer: (0.0, 0.0),
			buttons,
			wheel: 0,
		};
		mouse.refresh(&held, 1000.0);
		assert!(!mouse.right_button_delay_passed(1100.0));
		mouse.refresh(&held, 1150.0);
		assert!(mouse.right_button_delay_passed(1150.0));
	}

	#[test]
	fn activity_is_stamped_by_movement_the_wheel_and_buttons() {
		let mut mouse = MouseState::default();
		mouse.refresh(&sample((5.0, 5.0), false, 0), 10.0);
		assert_eq!(mouse.last_activity_ms(), 10.0);
		mouse.refresh(&sample((5.0, 5.0), false, 0), 20.0);
		assert_eq!(mouse.last_activity_ms(), 10.0);
		mouse.refresh(&sample((5.0, 5.0), false, -1), 30.0);
		assert_eq!(mouse.last_activity_ms(), 30.0);
	}
}
