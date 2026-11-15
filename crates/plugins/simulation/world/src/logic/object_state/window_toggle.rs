//! A character's toggle of a window: what the engine function behind the open-window and close-window states does when the animation says the
//! sash moves (spec `spec/sim/world-interaction.md` WI11). A pure function of the window's state; the caller applies the result.

use super::window::WindowState;

/// What the toggle reads besides the window's state.
#[derive(Debug, Clone, Copy)]
pub struct WindowToggleFacts {
	pub window: WindowState,
	/// The one who toggles is a zombie.
	pub by_zombie: bool,
	/// The sandbox option that lets zombies set off a house alarm (`Lore.TriggerHouseAlarm`).
	pub zombies_trigger_alarms: bool,
}

/// What one toggle came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowToggle {
	/// The window's state afterwards.
	pub window: WindowState,
	/// The sash opened or shut; the picture, the lighting and the container event follow.
	pub flipped: bool,
	/// The window was opened by someone who can set off the building's alarm: the alarm check runs.
	pub alarm_check: bool,
}

/// WI11: a permanently locked, broken or barricaded window does nothing; any other clears its lock, flips, and the opening of it by anything but a
/// zombie (or by a zombie when the option says so) runs the house alarm check.
pub fn toggle_window(facts: &WindowToggleFacts) -> WindowToggle {
	let mut window = facts.window;
	if is_fixed(&window) {
		return WindowToggle {
			window,
			flipped: false,
			alarm_check: false,
		};
	}
	window.locked = false;
	window.open = !window.open;
	let alarm_check = window.open && (!facts.by_zombie || facts.zombies_trigger_alarms);
	WindowToggle {
		window,
		flipped: true,
		alarm_check,
	}
}

// pzr:dev D560 a barricade on either side of the window stops the toggle: the state holds one barricade and no side
/// WI11: the windows the toggle leaves alone. A window whose glass is out is as broken as one with glass left in it.
fn is_fixed(window: &WindowState) -> bool {
	window.permanently_locked
		|| window.smashed
		|| window.glass_removed
		|| window.barricade.is_some()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::object_state::barricade::Barricade;

	fn facts(window: WindowState) -> WindowToggleFacts {
		WindowToggleFacts {
			window,
			by_zombie: false,
			zombies_trigger_alarms: false,
		}
	}

	// spec: WI11: a window opens and shuts; its lock flag is cleared by the toggle (a locked window opened from the room side opens and stays unlocked).
	#[test]
	fn a_toggle_flips_the_sash_and_clears_the_lock() {
		let locked = WindowState {
			locked: true,
			..WindowState::default()
		};
		let opened = toggle_window(&facts(locked));
		assert!(opened.flipped && opened.window.open && !opened.window.locked);
		let shut = toggle_window(&facts(opened.window));
		assert!(shut.flipped && !shut.window.open);
	}

	// spec: WI11: nothing happens to a permanently locked, broken or barricaded window.
	#[test]
	fn a_fixed_window_does_nothing() {
		for window in [
			WindowState {
				permanently_locked: true,
				..WindowState::default()
			},
			WindowState {
				smashed: true,
				..WindowState::default()
			},
			WindowState {
				smashed: true,
				glass_removed: true,
				..WindowState::default()
			},
			WindowState {
				barricade: Some(Barricade::empty()),
				..WindowState::default()
			},
		] {
			let result = toggle_window(&facts(window));
			assert!(!result.flipped && !result.alarm_check);
			assert_eq!(result.window, window);
		}
	}

	// spec: WI11: opening by anything but a zombie runs the alarm check; a zombie does only when the option says so; shutting never does.
	#[test]
	fn only_an_opening_runs_the_alarm_check_and_a_zombie_needs_the_option() {
		let shut = WindowState::default();
		assert!(toggle_window(&facts(shut)).alarm_check);
		let zombie = WindowToggleFacts {
			by_zombie: true,
			..facts(shut)
		};
		assert!(!toggle_window(&zombie).alarm_check);
		let alarming = WindowToggleFacts {
			zombies_trigger_alarms: true,
			..zombie
		};
		assert!(toggle_window(&alarming).alarm_check);
		let open = WindowState {
			open: true,
			..shut
		};
		assert!(!toggle_window(&facts(open)).alarm_check);
	}
}
