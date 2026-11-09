use super::*;

fn key(
	down: bool,
	presses: u32,
) -> KeyFlow {
	KeyFlow {
		down,
		presses,
	}
}

const UP: KeyFlow = KeyFlow {
	down: false,
	presses: 0,
};

fn step(
	state: &mut ToggleState,
	toggles: GaitToggles,
	moving: bool,
	run: KeyFlow,
	sprint: KeyFlow,
) -> (bool, bool) {
	state.update_with_presses(toggles, moving, run, sprint)
}

fn hold_everything() -> GaitToggles {
	GaitToggles {
		toggle_to_run: false,
		toggle_to_sprint: false,
		double_tap_to_sprint: false,
	}
}

/// PL-I4: with the toggle options the stock has (sprint on, run off) a tap of the sprint key that is up again at the update still
/// switches the sprint on, and it stays on while the player moves.
#[test]
fn a_tap_of_the_sprint_key_toggles_the_sprint_on_until_the_player_stops() {
	let mut state = ToggleState::default();
	let options = GaitToggles::default();
	assert_eq!(step(&mut state, options, true, UP, key(false, 1)), (false, true));
	assert_eq!(step(&mut state, options, true, UP, UP), (false, true));
	assert_eq!(step(&mut state, options, false, UP, UP), (false, false));
	assert_eq!(step(&mut state, options, true, UP, UP), (false, false));
}

/// PL-I4: the run key is a hold unless `toggleToRun` is on; a tap shorter than an update leaves no trace on a hold.
#[test]
fn the_run_key_is_a_hold_by_default_and_a_toggle_when_the_option_is_on() {
	let mut held = ToggleState::default();
	step(&mut held, GaitToggles::default(), true, key(false, 1), UP);
	assert_eq!(step(&mut held, GaitToggles::default(), true, UP, UP), (false, false));
	let on = GaitToggles {
		toggle_to_run: true,
		..GaitToggles::default()
	};
	let mut toggled = ToggleState::default();
	step(&mut toggled, on, true, key(false, 1), UP);
	assert_eq!(step(&mut toggled, on, true, UP, UP), (true, false));
}

/// A held key is a hold for each gait while its toggle option is off, and runs exactly as long as it is down.
#[test]
fn a_gait_key_is_a_hold_when_its_toggle_is_off() {
	let mut state = ToggleState::default();
	let options = hold_everything();
	assert_eq!(step(&mut state, options, true, key(true, 1), key(true, 1)), (true, true));
	assert_eq!(step(&mut state, options, true, key(true, 0), key(true, 0)), (true, true));
	assert_eq!(step(&mut state, options, true, UP, UP), (false, false));
	assert_eq!(step(&mut state, options, true, key(false, 1), key(false, 1)), (false, false));
}

/// With the toggle on, a press that is already up at the update (a tap shorter than an update) switches the gait on, for each gait.
#[test]
fn a_tap_shorter_than_an_update_toggles_each_gait_that_has_its_toggle_on() {
	let both = GaitToggles {
		toggle_to_run: true,
		toggle_to_sprint: true,
		double_tap_to_sprint: false,
	};
	let mut state = ToggleState::default();
	assert_eq!(step(&mut state, both, true, key(false, 1), UP), (true, false));
	let mut state = ToggleState::default();
	assert_eq!(step(&mut state, both, true, UP, key(false, 1)), (false, true));
	let mut state = ToggleState::default();
	assert_eq!(
		step(&mut state, hold_everything(), true, key(false, 1), key(false, 1)),
		(false, false)
	);
}

/// A key found down at the update that was not down at the last one counts as a press even when no press was counted.
#[test]
fn the_edge_of_a_held_key_is_a_press() {
	let mut state = ToggleState::default();
	let options = GaitToggles::default();
	assert_eq!(step(&mut state, options, true, UP, key(true, 0)), (false, true));
	assert_eq!(step(&mut state, options, true, UP, UP), (false, true));
}

/// PL-I4: with the double tap on, a second press of the run key within 30 updates of the first starts a sprint that lasts while the run
/// key is held.
#[test]
fn a_double_tap_of_the_run_key_sprints_while_the_key_is_held() {
	let options = GaitToggles {
		double_tap_to_sprint: true,
		..hold_everything()
	};
	let mut state = ToggleState::default();
	assert_eq!(step(&mut state, options, true, key(true, 1), UP), (true, false), "one press runs");
	assert_eq!(step(&mut state, options, true, UP, UP), (false, false));
	for _ in 0..10 {
		step(&mut state, options, true, UP, UP);
	}
	assert_eq!(
		step(&mut state, options, true, key(true, 1), UP),
		(true, true),
		"the second press sprints"
	);
	assert_eq!(step(&mut state, options, true, key(true, 0), UP), (true, true));
	assert_eq!(step(&mut state, options, true, UP, UP), (false, false), "letting go ends it");
}

/// Two presses inside one update are a double tap too.
#[test]
fn two_presses_in_one_update_are_a_double_tap() {
	let options = GaitToggles {
		double_tap_to_sprint: true,
		..hold_everything()
	};
	let mut state = ToggleState::default();
	assert_eq!(step(&mut state, options, true, key(true, 2), UP), (true, true));
}

#[test]
fn presses_further_apart_than_the_window_or_with_the_option_off_are_no_double_tap() {
	let on = GaitToggles {
		double_tap_to_sprint: true,
		..hold_everything()
	};
	let mut late = ToggleState::default();
	step(&mut late, on, true, key(true, 1), UP);
	for _ in 0..DOUBLE_TAP_WINDOW_UPDATES {
		step(&mut late, on, true, UP, UP);
	}
	assert_eq!(
		step(&mut late, on, true, key(true, 1), UP),
		(true, false),
		"the 31st update after is too late"
	);
	let mut off = ToggleState::default();
	step(&mut off, hold_everything(), true, key(true, 1), UP);
	assert_eq!(step(&mut off, hold_everything(), true, key(true, 1), UP), (true, false));
}

/// PL-G4: a sprint put back to a run ends a double-tap sprint too.
#[test]
fn a_sprint_put_back_to_a_run_ends_the_double_tap_sprint() {
	let options = GaitToggles {
		double_tap_to_sprint: true,
		..hold_everything()
	};
	let mut state = ToggleState::default();
	step(&mut state, options, true, key(true, 2), UP);
	state.switch_sprint_off();
	assert_eq!(step(&mut state, options, true, key(true, 0), UP), (true, false));
}

/// The sprint toggle plays on until the player stops moving, even with the key up.
#[test]
fn a_press_of_the_sprint_key_toggles_it_on_until_the_player_stops() {
	let mut toggles = ToggleState::default();
	let options = GaitToggles::default();
	assert_eq!(toggles.update(options, true, false, true), (false, true));
	assert_eq!(toggles.update(options, true, false, false), (false, true));
	assert_eq!(toggles.update(options, false, false, false), (false, false));
	assert_eq!(toggles.update(options, true, false, false), (false, false));
}
