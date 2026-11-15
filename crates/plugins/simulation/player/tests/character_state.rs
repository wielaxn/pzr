//! The state the Lua reads (`isAiming`, `isSneaking`, `isPlayerMoving`) and the stop calls use (`running`): the player plugin writes it every tick from its own flags.

mod support;

use support::{PlayerApp, compass, floor_with};

use pz_actors::CharacterState;
use pz_player::PlayerAim;

fn state(app: &PlayerApp) -> CharacterState {
	*app.runner.world.get::<&CharacterState>(app.player).expect("the character's state")
}

fn standing_app() -> PlayerApp {
	PlayerApp::new(floor_with(&[]), (30.5, 30.5))
}

#[test]
fn a_player_standing_still_is_doing_nothing() {
	let mut app = standing_app();
	app.tick();
	assert_eq!(state(&app), CharacterState::default());
}

#[test]
fn a_walking_player_is_moving() {
	let mut app = standing_app();
	app.hold(compass("E"), false, false);
	app.tick();
	assert!(state(&app).moving);
	app.runner.resources.write::<pz_player::PlayerKeys>().expect("the keys").moves =
		Default::default();
	app.tick();
	assert!(!state(&app).moving, "the movement ends with the keys");
}

#[test]
fn a_running_player_is_running_and_a_walking_one_is_not() {
	let mut app = standing_app();
	app.hold(compass("E"), false, false);
	app.tick();
	assert!(state(&app).moving && !state(&app).running);
	app.hold(compass("E"), true, false);
	app.tick();
	assert!(state(&app).running, "the run key gives a run");
	app.hold(compass("E"), false, true);
	app.tick();
	assert!(state(&app).running, "a sprint counts as running");
}

#[test]
fn the_sneak_flag_follows_the_sneak_key() {
	let mut app = standing_app();
	app.press_sneak();
	app.tick();
	assert!(state(&app).sneaking);
	app.press_sneak();
	app.tick();
	assert!(!state(&app).sneaking);
}

#[test]
fn an_aiming_player_is_aiming_while_the_aim_input_is_held() {
	let mut app = standing_app();
	*app.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: true,
		..PlayerAim::default()
	};
	app.tick();
	assert!(state(&app).aiming);
	*app.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim::default();
	app.tick();
	assert!(!state(&app).aiming);
}

#[test]
fn nothing_writes_sleep_or_death_yet() {
	let mut app = standing_app();
	app.tick();
	assert!(!state(&app).asleep && !state(&app).dead);
}
