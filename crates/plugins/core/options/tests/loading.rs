//! The stock options a run starts with: the file, the defaults when it is missing, the command line on top, and the typed groups.

use std::fs;
use std::path::PathBuf;

use pz_entities::{App, StageId};
use pz_options::{
	ControlOptions, GraphicsOptions, OptionFiles, OptionsPlugin, SandboxVariables, ServerSettings,
	SoundOptions, StockKeyBindings, ZoomOptions, load_options, parse_option_overrides,
};

fn scratch(name: &str) -> PathBuf {
	let folder =
		std::env::temp_dir().join(format!("pz-options-loading-{}-{name}", std::process::id()));
	let _ = fs::remove_dir_all(&folder);
	fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

fn app_with(plugin: OptionsPlugin) -> pz_entities::Runner {
	let mut app = App::new(&[StageId(0)]);
	app.add_plugin(plugin);
	app.finish().expect("the app")
}

#[test]
fn with_no_file_every_option_is_the_stocks_default() {
	let runner = app_with(OptionsPlugin::defaults());
	let controls = *runner.resources.read::<ControlOptions>().expect("controls");
	assert!(
		controls.toggle_to_sprint && !controls.toggle_to_run && !controls.double_tap_jog_to_sprint
	);
	assert_eq!(runner.resources.read::<SoundOptions>().expect("sound").ambient_volume, 5);
	assert_eq!(runner.resources.read::<GraphicsOptions>().expect("graphics").frame_rate, 60);
	assert!(runner.resources.read::<ZoomOptions>().expect("zoom").zoom_enabled);
	assert_eq!(
		runner.resources.read::<ServerSettings>().expect("server").options().defs().len(),
		144
	);
	assert_eq!(
		runner.resources.read::<SandboxVariables>().expect("sandbox").options().defs().len(),
		269
	);
}

#[test]
fn a_file_that_sets_toggle_to_run_turns_the_run_toggle_on() {
	let folder = scratch("file");
	let file = folder.join("options.ini");
	fs::write(
		&file,
		"version=8\ntoggleToRun=true\ndblTapJogToSprint=TRUE\ntoggleToSprint=0\nmusicVolume=4\n",
	)
	.expect("the file");
	let files = OptionFiles::NONE.with_client_file(file);
	let runner = app_with(OptionsPlugin::load(&files, &Default::default()).expect("load"));
	let controls = *runner.resources.read::<ControlOptions>().expect("controls");
	assert!(
		controls.toggle_to_run && controls.double_tap_jog_to_sprint && !controls.toggle_to_sprint
	);
	assert_eq!(runner.resources.read::<SoundOptions>().expect("sound").music_volume, 4);
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_value_the_stock_rejects_keeps_the_default() {
	let folder = scratch("rejected");
	let file = folder.join("options.ini");
	fs::write(&file, "version=8\nsoundVolume=11\nzoom=yes\nmusicVolume=-1\n").expect("the file");
	let loaded =
		load_options(&OptionFiles::NONE.with_client_file(file), &Default::default()).expect("load");
	let sound = SoundOptions::from_options(loaded.client.options());
	assert_eq!((sound.sound_volume, sound.music_volume), (10, 10), "spec client-options C2, C4");
	assert!(ZoomOptions::from_options(loaded.client.options()).zoom_enabled);
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_command_line_beats_the_file() {
	let folder = scratch("override");
	let file = folder.join("options.ini");
	fs::write(&file, "version=8\ntoggleToRun=false\n").expect("the file");
	let overrides = parse_option_overrides(&[
		"option.TOGGLETORUN=true",
		"option.server.PVP=false",
		"option.sandbox.ZombieLore.Toughness=1",
	])
	.expect("pairs");
	let loaded = load_options(&OptionFiles::NONE.with_client_file(file), &overrides).expect("load");
	assert!(ControlOptions::from_options(loaded.client.options()).toggle_to_run);
	assert_eq!(loaded.server.value("PVP").as_deref(), Some("false"));
	assert_eq!(loaded.sandbox.value("ZombieLore.Toughness").as_deref(), Some("1"));
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn an_unknown_or_refused_override_is_an_error_that_says_so() {
	let unknown = parse_option_overrides(&["option.toggleToRunn=true"]).expect("pairs");
	let why = load_options(&OptionFiles::NONE, &unknown).unwrap_err().to_string();
	assert!(why.contains("toggleToRunn") && why.contains("options.ini"), "{why}");
	let refused = parse_option_overrides(&["option.soundVolume=11"]).expect("pairs");
	let why = load_options(&OptionFiles::NONE, &refused).unwrap_err().to_string();
	assert!(why.contains("soundVolume") && why.contains("11"), "{why}");
	let near = parse_option_overrides(&["option.toggle=true"]).expect("pairs");
	assert!(
		load_options(&OptionFiles::NONE, &near).unwrap_err().to_string().contains("toggleToRun")
	);
}

#[test]
fn the_cache_folder_files_are_read_and_a_missing_one_is_the_defaults() {
	let folder = scratch("cache");
	fs::create_dir_all(folder.join("Server")).expect("server folder");
	fs::write(folder.join("Server").join("servertest.ini"), "PVP=false\nMaxPlayers=8\n")
		.expect("server ini");
	let loaded =
		load_options(&OptionFiles::in_cache_folder(&folder), &Default::default()).expect("load");
	assert_eq!(loaded.server.value("PVP").as_deref(), Some("false"));
	assert_eq!(loaded.server.value("MaxPlayers").as_deref(), Some("8"));
	assert!(loaded.client.path().is_some() && !loaded.client.has_unsaved_changes());
	assert_eq!(
		loaded.sandbox.value("ZombieLore.Toughness"),
		SandboxVariables::defaults().value("ZombieLore.Toughness")
	);
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_file_with_an_empty_key_is_refused_whole() {
	let folder = scratch("emptykey");
	let file = folder.join("options.ini");
	fs::write(&file, "version=8\n=true\ntoggleToRun=true\n").expect("the file");
	let why = load_options(&OptionFiles::NONE.with_client_file(file), &Default::default())
		.unwrap_err()
		.to_string();
	assert!(why.contains("empty key"), "{why}");
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_cache_folder_gives_the_key_bindings_file_and_without_one_there_are_none() {
	let folder = scratch("keys");
	fs::create_dir_all(folder.join("Lua")).expect("the Lua folder");
	fs::write(
		folder.join("Lua/keysB42.ini"),
		"VERSION=2\r\n[Player Control]\r\nForward=key:200\r\n[Combat]\r\nAim=key:29;altCode:10001\r\n",
	)
	.expect("the file");
	let loaded =
		load_options(&OptionFiles::in_cache_folder(&folder), &Default::default()).expect("load");
	assert_eq!(loaded.keys.get("Forward").map(|b| b.key), Some(200));
	assert_eq!(loaded.keys.get("Aim").map(|b| b.alt_key), Some(10_001));
	let runner = app_with(OptionsPlugin::from_loaded(loaded));
	assert!(runner.resources.read::<StockKeyBindings>().expect("keys").get("Forward").is_some());
	let none = load_options(&OptionFiles::NONE, &Default::default()).expect("load");
	assert!(none.keys.bindings().is_empty());
	let empty_folder = scratch("no-keys");
	let missing = load_options(&OptionFiles::in_cache_folder(&empty_folder), &Default::default())
		.expect("a missing file is the defaults");
	assert!(missing.keys.bindings().is_empty());
	fs::remove_dir_all(&folder).ok();
	fs::remove_dir_all(&empty_folder).ok();
}
