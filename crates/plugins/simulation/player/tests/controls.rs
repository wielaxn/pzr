//! The key semantics through the scheduler: the run and sprint keys as a hold or a toggle, a tap shorter than an update, the double tap,
//! and the sneak key as a toggle or a hold (spec player-locomotion PL-I3, PL-I4; options `toggleToRun`, `toggleToSprint`,
//! `dblTapJogToSprint`).

mod support;

use support::{PlayerApp, compass, floor_with};

use pz_options::{ControlOptions, OptionFiles, load_options};
use pz_player::logic::gait::Gait;
use pz_player::{Locomotion, PlayerControls, PlayerKeys};

/// An app whose stock options are `options` (the client options `toggleToRun`, `toggleToSprint`, `dblTapJogToSprint`) and whose sneak
/// control is `controls`.
fn app_with(
	options: ControlOptions,
	controls: PlayerControls,
) -> PlayerApp {
	let mut app = PlayerApp::new(floor_with(&[]), (30.5, 30.5));
	*app.runner.resources.write::<ControlOptions>().expect("the options") = options;
	*app.runner.resources.write::<PlayerControls>().expect("the controls") = controls;
	app.hold(compass("E"), false, false);
	app
}

fn options(
	toggle_to_run: bool,
	toggle_to_sprint: bool,
	double_tap_to_sprint: bool,
) -> ControlOptions {
	ControlOptions {
		toggle_to_run,
		toggle_to_sprint,
		double_tap_jog_to_sprint: double_tap_to_sprint,
		..ControlOptions::default()
	}
}

fn gait(app: &PlayerApp) -> Option<Gait> {
	app.runner.world.get::<&Locomotion>(app.player).expect("locomotion").gait
}

fn sneaking(app: &PlayerApp) -> bool {
	app.runner.world.get::<&Locomotion>(app.player).expect("locomotion").sneaking
}

fn keys(app: &mut PlayerApp) -> impl std::ops::DerefMut<Target = PlayerKeys> + '_ {
	app.runner.resources.write::<PlayerKeys>().expect("the keys")
}

/// Presses a gait key and lets it go before the tick: the host counted the press, the key is up at the update.
fn tap_run(app: &mut PlayerApp) {
	keys(app).run_presses += 1;
}

fn tap_sprint(app: &mut PlayerApp) {
	keys(app).sprint_presses += 1;
}

#[test]
fn the_stock_options_make_the_run_a_hold_and_the_sprint_a_toggle() {
	let mut app = app_with(ControlOptions::default(), PlayerControls::default());
	app.hold(compass("E"), true, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run));
	app.hold(compass("E"), false, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Walk), "the run ends with the key");
	app.hold(compass("E"), false, true);
	app.tick();
	app.hold(compass("E"), false, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint), "the sprint stays on after the key is up");
	app.hold(compass("E"), false, false);
	keys(&mut app).moves = Default::default();
	app.tick();
	assert_eq!(gait(&app), None, "stopping ends the toggle");
}

/// An app whose player has walked one update already: a sprint pressed now is not a start from standing.
fn walking_app_with(
	options: ControlOptions,
	controls: PlayerControls,
) -> PlayerApp {
	let mut app = app_with(options, controls);
	app.tick();
	app
}

#[test]
fn a_sprint_from_standing_runs_for_its_first_update() {
	let mut app = app_with(options(false, false, false), PlayerControls::default());
	app.hold(compass("E"), false, true);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run));
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint));
}

#[test]
fn with_the_toggles_off_both_keys_are_holds() {
	let mut app = walking_app_with(options(false, false, false), PlayerControls::default());
	app.hold(compass("E"), false, true);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint));
	app.hold(compass("E"), false, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Walk), "the sprint ends with the key");
}

#[test]
fn with_toggle_to_run_on_a_press_switches_the_run_on_until_the_player_stops() {
	let mut app = app_with(options(true, true, false), PlayerControls::default());
	app.hold(compass("E"), true, false);
	app.tick();
	app.hold(compass("E"), false, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run));
	keys(&mut app).moves = Default::default();
	app.tick();
	app.hold(compass("E"), false, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Walk), "a stop ended the toggle");
}

#[test]
fn a_tap_shorter_than_an_update_switches_a_toggle_on_and_does_nothing_to_a_hold() {
	let mut app = app_with(options(true, true, false), PlayerControls::default());
	tap_run(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run));
	let mut app = app_with(options(false, true, false), PlayerControls::default());
	tap_run(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Walk));
	let mut app = walking_app_with(options(false, true, false), PlayerControls::default());
	tap_sprint(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint));
	let mut app = walking_app_with(options(false, false, false), PlayerControls::default());
	tap_sprint(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Walk));
}

#[test]
fn a_double_tap_of_the_run_key_sprints_while_it_is_held() {
	let mut app = app_with(options(false, false, true), PlayerControls::default());
	app.hold(compass("E"), true, false);
	keys(&mut app).run_presses = 1;
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run));
	app.hold(compass("E"), false, false);
	for _ in 0..8 {
		app.tick();
	}
	app.hold(compass("E"), true, false);
	keys(&mut app).run_presses = 1;
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint));
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint), "it lasts while the key is held");
	app.hold(compass("E"), false, false);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Walk));
}

#[test]
fn two_taps_too_far_apart_are_not_a_double_tap() {
	let mut app = app_with(options(false, false, true), PlayerControls::default());
	app.hold(compass("E"), true, false);
	keys(&mut app).run_presses = 1;
	app.tick();
	app.hold(compass("E"), false, false);
	for _ in 0..40 {
		app.tick();
	}
	app.hold(compass("E"), true, false);
	keys(&mut app).run_presses = 1;
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run));
}

#[test]
fn the_sneak_key_flips_sneaking_with_each_press_by_default() {
	let mut app = app_with(ControlOptions::default(), PlayerControls::default());
	app.press_sneak();
	app.tick();
	assert!(sneaking(&app));
	app.tick();
	assert!(sneaking(&app), "sneaking stays after the key is up");
	app.press_sneak();
	app.tick();
	assert!(!sneaking(&app));
}

#[test]
fn with_the_sneak_hold_the_player_sneaks_only_while_the_key_is_down() {
	let mut app = app_with(
		ControlOptions::default(),
		PlayerControls {
			sneak_toggles: false,
		},
	);
	keys(&mut app).sneak = true;
	app.tick();
	assert!(sneaking(&app));
	keys(&mut app).sneak = false;
	app.tick();
	assert!(!sneaking(&app));
}

/// The control options a client options file (text of `options.ini`) says; no text is no file.
fn options_of_file(ini: Option<&str>) -> ControlOptions {
	let folder = std::env::temp_dir().join(format!("pz-player-options-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	let file = folder.join("options.ini");
	let files = match ini {
		Some(text) => {
			std::fs::write(&file, text).expect("the file");
			OptionFiles::NONE.with_client_file(file)
		}
		None => OptionFiles::NONE.with_client_file(folder.join("missing.ini")),
	};
	let loaded = load_options(&files, &Default::default()).expect("the options");
	std::fs::remove_dir_all(&folder).ok();
	ControlOptions::from_options(loaded.client.options())
}

#[test]
fn an_options_file_with_toggle_to_run_makes_a_press_of_the_run_key_a_toggle() {
	let mut app =
		app_with(options_of_file(Some("version=8\ntoggleToRun=true\n")), PlayerControls::default());
	tap_run(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Run), "the press switched the run on");
}

#[test]
fn with_no_options_file_the_keys_act_as_the_stock_defaults_say() {
	let mut app = app_with(options_of_file(None), PlayerControls::default());
	tap_run(&mut app);
	app.tick();
	assert_eq!(
		gait(&app),
		Some(Gait::Walk),
		"the run is a hold: a tap shorter than an update does nothing"
	);
	tap_sprint(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint), "the sprint is a toggle");
}
