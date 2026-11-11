//! Changing an option and saving it: the stock's file format, nothing written without a change, the command line's values never written.

use std::fs;
use std::path::PathBuf;

use pz_entities::{App, StageId};
use pz_options::{
	ClientOptionsStore, ControlOptions, OptionFiles, OptionsPlugin, ZoomOptions, load_options,
	save_client_options, set_client_option,
};

fn scratch(name: &str) -> PathBuf {
	let folder =
		std::env::temp_dir().join(format!("pz-options-write-{}-{name}", std::process::id()));
	let _ = fs::remove_dir_all(&folder);
	fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

fn runner_over(
	files: &OptionFiles,
	overrides: &[&str],
) -> pz_entities::Runner {
	let pairs = pz_options::parse_option_overrides(overrides).expect("pairs");
	let mut app = App::new(&[StageId(0)]);
	app.add_plugin(OptionsPlugin::load(files, &pairs).expect("load"));
	app.finish().expect("the app")
}

#[test]
fn a_change_reaches_the_group_at_once_and_the_file_only_on_a_save() {
	let folder = scratch("change");
	let file = folder.join("options.ini");
	let runner = runner_over(&OptionFiles::NONE.with_client_file(file.clone()), &[]);
	assert!(
		!save_client_options(&runner.resources).expect("nothing to save"),
		"no change, no write"
	);
	assert!(!file.exists());
	set_client_option(&runner.resources, "toggleToRun", "true").expect("set");
	assert!(runner.resources.read::<ControlOptions>().expect("controls").toggle_to_run);
	assert!(!file.exists(), "a change alone writes nothing");
	assert!(save_client_options(&runner.resources).expect("save"));
	let text = fs::read_to_string(&file).expect("the file");
	assert!(text.starts_with("version=8\n"), "spec client-options I5");
	assert!(text.contains("\ntoggleToRun=true\n"));
	assert!(!runner.resources.read::<ClientOptionsStore>().expect("store").has_unsaved_changes());
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_file_is_written_in_the_stocks_order_with_the_stocks_line_ends() {
	let mut store = ClientOptionsStore::defaults();
	store.set("zoom", "false").expect("set");
	let text = store.file_text();
	let keys: Vec<&str> =
		text.lines().skip(1).map(|line| line.split('=').next().unwrap_or("")).collect();
	let mut sorted = keys.clone();
	sorted.sort_by_key(|key| key.to_lowercase());
	assert_eq!(keys, sorted, "I5: alphabetical, ignoring letter case");
	assert_eq!(keys.first(), Some(&"3DGroundItem"));
	assert!(!text.ends_with('\n') && !text.contains("\r\n"), "no trailing line end");
	assert!(text.contains("\nzoom=false"));
}

#[test]
fn what_was_saved_is_what_the_next_start_reads() {
	let folder = scratch("roundtrip");
	let files = OptionFiles::NONE.with_client_file(folder.join("options.ini"));
	let runner = runner_over(&files, &[]);
	set_client_option(&runner.resources, "zoomLevels2x", "50;75;125").expect("levels");
	set_client_option(&runner.resources, "autozoom", "true,false").expect("autozoom");
	set_client_option(&runner.resources, "dblTapJogToSprint", "true").expect("double tap");
	save_client_options(&runner.resources).expect("save");
	let again = runner_over(&files, &[]);
	let zoom = again.resources.read::<ZoomOptions>().expect("zoom").clone();
	assert_eq!(zoom.zoom_levels_text(), "50;75;125");
	assert_eq!(
		zoom.auto_zoom,
		[true, false, false, false],
		"a short list is padded with false (C5)"
	);
	assert!(again.resources.read::<ControlOptions>().expect("controls").double_tap_jog_to_sprint);
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_value_the_stock_refuses_changes_nothing() {
	let runner = runner_over(&OptionFiles::NONE, &[]);
	assert!(set_client_option(&runner.resources, "soundVolume", "11").is_err());
	assert!(set_client_option(&runner.resources, "noSuchOption", "1").is_err());
	assert!(set_client_option(&runner.resources, "zoom", "yes").is_err());
	let store = runner.resources.read::<ClientOptionsStore>().expect("store");
	assert_eq!(store.value("soundVolume"), Some("10"));
	assert!(!store.has_unsaved_changes());
}

#[test]
fn a_value_given_for_one_run_is_not_written_by_a_save_of_another_option() {
	let folder = scratch("override-not-saved");
	let file = folder.join("options.ini");
	let files = OptionFiles::NONE.with_client_file(file.clone());
	let runner = runner_over(&files, &["option.toggleToRun=true"]);
	assert!(runner.resources.read::<ControlOptions>().expect("controls").toggle_to_run);
	set_client_option(&runner.resources, "musicVolume", "2").expect("set");
	save_client_options(&runner.resources).expect("save");
	let text = fs::read_to_string(&file).expect("the file");
	assert!(text.contains("\nmusicVolume=2"));
	assert!(text.contains("\ntoggleToRun=false"), "the run's override stays out of the file");
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn server_and_sandbox_files_are_written_back_in_their_formats() {
	let folder = scratch("server");
	let files = OptionFiles::in_cache_folder(&folder);
	let mut loaded = load_options(&files, &Default::default()).expect("load");
	loaded.server.set("PVP", "false").expect("server set");
	loaded.sandbox.set("ZombieLore.Toughness", "1").expect("sandbox set");
	assert!(loaded.server.save().expect("save server"));
	assert!(loaded.sandbox.save().expect("save sandbox"));
	let again = load_options(&files, &Default::default()).expect("reload");
	assert_eq!(again.server.value("PVP").as_deref(), Some("false"));
	assert_eq!(again.sandbox.value("ZombieLore.Toughness").as_deref(), Some("1"));
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_start_writes_the_file_in_the_stocks_format_and_a_first_run_gets_the_fresh_values() {
	let folder = scratch("at-start");
	let file = folder.join("options.ini");
	let mut first =
		ClientOptionsStore::from_file_text(Some(file.clone()), None).expect("a first run");
	assert!(!first.read_from_file());
	assert!(first.write_at_start().expect("written"));
	let text = fs::read_to_string(&file).expect("the file");
	assert!(text.starts_with("version=8\n3DGroundItem=true\n"));
	assert!(text.contains("\nlanguage=EN\n"), "O6: the system language, upper case");
	assert!(
		text.ends_with("\nzoomLevels2x=50;75;125;150;175;200"),
		"O6: the fresh install's zoom levels"
	);

	fs::write(&file, "version=8\nzoom=false\nvsync=1\n").expect("an old file");
	let mut second = ClientOptionsStore::from_file_text(
		Some(file.clone()),
		Some("version=8\nzoom=false\nvsync=1\n"),
	)
	.expect("a file");
	assert!(second.read_from_file());
	second.apply_overrides(&[("soundVolume".to_owned(), "3".to_owned())]).expect("this run only");
	assert!(second.write_at_start().expect("written"));
	let text = fs::read_to_string(&file).expect("the file");
	assert!(text.contains("\nzoom=false\n") && text.contains("\nvsync=true\n"));
	assert!(text.contains("\nsoundVolume=10\n"), "a value for this run only is not written");
	assert!(text.contains("\nuncappedFPS=false\n") && text.contains("\nframeRate=60\n"), "O4");
	fs::remove_dir_all(&folder).ok();
}
