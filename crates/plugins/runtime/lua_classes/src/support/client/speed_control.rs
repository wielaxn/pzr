//! The speed control of the game screen: the buttons and the calls that set the game's speed and the factor the clock and every rate are scaled by
//! (spec/ui/widgets-java.md V4, spec/sim/live-start.md LS24). The state lives in [`FlowRequests`]; the engine reads the speed (0 pauses) and the
//! factor each update.

use super::flow_requests::{FlowRequests, NORMAL_SPEED, NORMAL_SPEED_FACTOR};

/// The speed number that means "go back to the speed before the pause".
const RESUME: i32 = 5;
/// The speeds of the buttons and the factors they set.
const PAUSED: i32 = 0;
const FAST: (i32, f64) = (2, 5.0);
const FASTER: (i32, f64) = (3, 20.0);
const WAIT: (i32, f64) = (4, 40.0);

/// The names of the control's buttons.
const BUTTON_PAUSE: &str = "Pause";
const BUTTON_PLAY: &str = "Play";
const BUTTON_FAST: &str = "Fast Forward x 1";
const BUTTON_FASTER: &str = "Fast Forward x 2";
const BUTTON_WAIT: &str = "Wait";

// pzr:dev D275 the speed control sets the speed and the clock factor only: no music or sound state, no step-forward button, no drawn buttons
impl FlowRequests {
	/// `SetCurrentGameSpeed(n)`: the factor goes back to 1 at once; pausing remembers the speed it left; 5 resumes the remembered speed, and the factor
	/// stays 1 (the stock's own quirk, `ui.javaw.speed.001`: a resume from the wait speed runs at the factor of a plain play).
	pub fn set_current_speed(
		&self,
		speed: i32,
	) {
		self.speed_factor.set(NORMAL_SPEED_FACTOR);
		let was = self.game_speed.get().unwrap_or(NORMAL_SPEED);
		if speed == PAUSED && was != PAUSED {
			self.remembered_speed.set(was);
		}
		let speed = if speed == RESUME {
			self.remembered_speed.get()
		} else {
			speed
		};
		self.game_speed.set(Some(speed));
	}

	/// `ButtonClicked(name)`: the factor goes back to 1, then the button acts; a name that is not a button does nothing more.
	pub fn click_speed_button(
		&self,
		name: &str,
	) {
		self.speed_factor.set(NORMAL_SPEED_FACTOR);
		match name {
			BUTTON_PAUSE if self.is_paused() => self.set_current_speed(RESUME),
			BUTTON_PAUSE => self.set_current_speed(PAUSED),
			BUTTON_PLAY => self.set_current_speed(NORMAL_SPEED),
			BUTTON_FAST => self.run_at(FAST),
			BUTTON_FASTER => self.run_at(FASTER),
			BUTTON_WAIT => self.run_at(WAIT),
			_ => {}
		}
	}

	fn run_at(
		&self,
		(speed, factor): (i32, f64),
	) {
		self.set_current_speed(speed);
		self.speed_factor.set(factor);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn running() -> FlowRequests {
		let flow = FlowRequests::default();
		flow.game_speed.set(Some(NORMAL_SPEED));
		flow
	}

	#[test]
	fn the_faster_buttons_set_the_speed_and_the_factor() {
		let flow = running();
		for (button, speed, factor) in [
			(BUTTON_FAST, 2, 5.0),
			(BUTTON_FASTER, 3, 20.0),
			(BUTTON_WAIT, 4, 40.0),
			(BUTTON_PLAY, 1, 1.0),
		] {
			flow.click_speed_button(button);
			assert_eq!((flow.game_speed.get(), flow.speed_factor.get()), (Some(speed), factor));
		}
	}

	#[test]
	fn pause_toggles_and_a_resume_keeps_the_speed_but_not_the_factor() {
		let flow = running();
		flow.click_speed_button(BUTTON_WAIT);
		flow.click_speed_button(BUTTON_PAUSE);
		assert!(flow.is_paused());
		assert_eq!(flow.speed_factor.get(), 1.0);
		flow.click_speed_button(BUTTON_PAUSE);
		assert_eq!(flow.game_speed.get(), Some(4), "the speed before the pause comes back");
		assert_eq!(flow.speed_factor.get(), 1.0, "the factor does not");
	}

	#[test]
	fn setting_the_speed_resets_the_factor() {
		let flow = running();
		flow.click_speed_button(BUTTON_FASTER);
		flow.set_current_speed(2);
		assert_eq!((flow.game_speed.get(), flow.speed_factor.get()), (Some(2), 1.0));
	}
}
