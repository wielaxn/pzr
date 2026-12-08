//! Every switch the engine has can be set from the client's command line and its settings file, and an unknown name is refused with the
//! list of the real ones (docs/design/engine-settings.md). The slugs are the ones `docs/parity/fixes.md` lists as built; a switch added to
//! the engine without a row there, or a row without the switch, fails here.

use std::collections::BTreeSet;
use std::path::PathBuf;

use pz_client::args::Args;
use pz_engine_settings::{engine_registry, list_settings_text, resolve_engine_settings};
use pz_options::{OptionFiles, load_options};

/// The switches built so far, by slug, as `docs/parity/fixes.md` names them in its registry rows.
const BUILT_SWITCHES: &[&str] = &[
	"quirk-tree-single-depth",
	"quirk-west-door-skin",
	"quirk-gate-from-model",
	"fix-faint-roof-ties",
	"fix-final-pass-filter",
	"fix-zoom-filter",
	"extra-late-pass-bilinear",
	"extra-late-pass-shift",
	"extra-ground-cover-behind-objects",
	"fix-furniture-in-ordinary-pass",
	"fix-sprite-strays-depth-holes",
	"fix-sprite-strays-exact-ties",
	"quirk-tree-crown-cut",
	"extra-tree-branch-outlines",
	"extra-tree-quick-fade",
	"quirk-tree-new-fade-in",
	"quirk-tree-cull-by-foot",
	"extra-tree-dither-fade",
	"fix-free-camera-whole-buildings",
	"quirk-cutout-roof-overhang",
	"extra-placeholder-character",
	"extra-3d-character",
	"fix-fallback-glyph-font",
	"quirk-camera-pan-clock",
	"quirk-camera-wide-window-zoom",
	"extra-no-wheel-zoom-over-interface",
	"extra-wall-clearance",
	"extra-smooth-stop",
	"fix-aim-arms-through-taps",
	"fix-close-failed-clips",
	"toggle-to-sneak",
	"extra-honour-scene-lighting-option",
	"quirk-item-clipping-translated-name",
	"quirk-item-fabric-lipstick-colours",
	"quirk-item-magazine-date-range",
	"quirk-item-random-colour-skips-last",
	"quirk-item-remove-by-text",
	"quirk-late-objects-smooth-zoomed-in",
	"quirk-light-sky-red-blue-swap",
	"quirk-wall-corner-nudge",
	"skip-new-game-intro-wait",
];

/// The numbers built so far.
const BUILT_NUMBERS: &[&str] = &[
	"extra-tree-fade-out-seconds",
	"extra-tree-fade-in-seconds",
	"extra-wall-clearance-tiles",
	"extra-idle-blend-variant",
	"extra-random-seed",
	"extra-fixed-hour-of-day",
];

/// The text of the two registries (fixes and deviations): a setting is named in one of them.
fn fixes_text() -> String {
	["fixes.md", "deviations.md"]
		.iter()
		.map(|name| {
			let path =
				PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../docs/parity").join(name);
			std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
		})
		.collect()
}

/// The run of a command line: the stock words, then `pzr`, our `--install` and the holder's words.
fn parse_with_stock(
	stock: &[&str],
	holder: &[&str],
) -> Result<pz_client::args::ClientRun, String> {
	let mut args = vec!["pz-client"];
	args.extend(stock);
	args.extend(["pzr", "--install", "/game"]);
	args.extend(holder);
	Args::try_parse_from(args).map_err(|why| why.to_string())?.into_run()
}

fn parse(words: &[&str]) -> Result<pz_client::args::ClientRun, String> {
	parse_with_stock(&[], words)
}

#[test]
fn the_registry_holds_exactly_the_switches_and_numbers_the_registry_document_lists() {
	let registry = engine_registry();
	let have: BTreeSet<&str> = registry.switches().iter().map(|s| s.slug).collect();
	let listed: BTreeSet<&str> = BUILT_SWITCHES.iter().copied().collect();
	assert_eq!(have, listed, "a switch was added or removed: update this list and fixes.md");
	let numbers: BTreeSet<&str> = registry.numbers().iter().map(|n| n.name).collect();
	assert_eq!(numbers, BUILT_NUMBERS.iter().copied().collect::<BTreeSet<_>>());
	let fixes = fixes_text();
	for name in BUILT_SWITCHES.iter().chain(BUILT_NUMBERS) {
		assert!(fixes.contains(&format!("`{name}`")), "fixes.md does not name `{name}`");
	}
}

#[test]
fn every_switch_is_accepted_on_the_command_line_with_either_value() {
	for slug in BUILT_SWITCHES {
		for value in ["true", "false"] {
			let pair = format!("{slug}={value}");
			let run = parse(&["--set", &pair]).unwrap_or_else(|why| panic!("{pair}: {why}"));
			assert_eq!(run.window.settings, [pair]);
		}
	}
}

#[test]
fn every_switch_is_accepted_after_a_profile_and_in_the_settings_file() {
	let folder = std::env::temp_dir().join(format!("pzr-settings-test-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	let file = folder.join("pzr-settings.toml");
	for slug in BUILT_SWITCHES {
		for profile in ["faithful", "faithful-cosmetic", "clean"] {
			let pair = format!("{slug}=true");
			parse(&["--profile", profile, "--set", &pair])
				.unwrap_or_else(|why| panic!("{profile} {pair}: {why}"));
		}
		std::fs::write(&file, format!("[switches]\n{slug} = false\n")).expect("the file");
		let path = file.to_str().expect("a path");
		parse(&["--settings", path]).unwrap_or_else(|why| panic!("file {slug}: {why}"));
	}
	std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn numbers_and_keys_are_set_from_the_command_line_and_the_file() {
	assert!(parse(&["--set", "number.extra-tree-fade-out-seconds=0.4"]).is_ok());
	assert!(parse(&["--set", "number.extra-wall-clearance-tiles=0.2"]).is_ok());
	assert!(parse(&["--set", "key.crouch=X", "--set", "key.run=Left Shift,Right Shift"]).is_ok());
	let settings = resolve_engine_settings(
		Some("[numbers]\nextra-wall-clearance-tiles = 0.1\n[keys]\nreset-view = \"Space\"\n"),
		&["number.extra-tree-fade-in-seconds=1"],
	)
	.expect("settings");
	assert_eq!(settings.numbers["extra-wall-clearance-tiles"], 0.1);
	assert_eq!(settings.numbers["extra-tree-fade-in-seconds"], 1.0);
	assert_eq!(
		settings.numbers["extra-tree-fade-out-seconds"], 0.25,
		"a number not given keeps its start"
	);
	assert_eq!(settings.keys["reset-view"], ["Space"]);
}

#[test]
fn a_really_unknown_name_is_refused_with_the_list_of_the_real_ones() {
	let text = parse(&["--set", "extra-nonsense=true"]).unwrap_err();
	assert!(text.contains("extra-nonsense") && text.contains("extra-3d-character"), "{text}");
	let text = parse(&["--set", "number.nonsense=1"]).unwrap_err();
	assert!(text.contains("nonsense") && text.contains("extra-wall-clearance-tiles"), "{text}");
	let text = parse(&["--set", "key.jump=Space"]).unwrap_err();
	assert!(text.contains("jump") && text.contains("crouch") && text.contains("quit"), "{text}");
	let text = parse(&["--set", "key.crouch=Hyper"]).unwrap_err();
	assert!(text.contains("Hyper") && text.contains("Left Shift"), "{text}");
	assert!(
		parse(&["--set", "key.crouch=C", "--set", "key.run=C"]).is_err(),
		"one key, two actions"
	);
}

#[test]
fn the_list_names_every_switch_number_and_key_with_its_defaults() {
	let stock =
		load_options(&OptionFiles::NONE, &Default::default()).expect("the stock's defaults");
	let text = list_settings_text(&stock).expect("the list");
	for name in BUILT_SWITCHES.iter().chain(BUILT_NUMBERS) {
		assert!(text.contains(name), "{name} is not listed");
	}
	let line = text.lines().find(|line| line.contains("extra-3d-character")).expect("its line");
	assert!(line.contains("off / on / on") && line.contains("cosmetic"), "{line}");
	let sneak = text.lines().find(|line| line.contains("toggle-to-sneak")).expect("its line");
	assert!(sneak.contains("on / on / on") && sneak.contains("option"), "{sneak}");
	assert!(text.contains("reset-view") && text.contains("Home"), "the keys of ours");
	assert!(text.contains("Lua/keysB42.ini") && text.contains("Crouch"), "the stock keys");
}

#[test]
fn the_stock_options_are_listed_apart_and_set_with_option_pairs() {
	let run = parse(&["--set", "option.toggleToRun=true", "--set", "option.server.PVP=false"])
		.expect("pairs");
	let controls = pz_options::ControlOptions::from_options(run.options.client.options());
	assert!(controls.toggle_to_run && controls.toggle_to_sprint);
	assert_eq!(run.options.server.value("PVP").as_deref(), Some("false"));
	let text = list_settings_text(&run.options).expect("the list");
	assert!(
		text.contains("  toggleToRun  true  (not the default)"),
		"the stock section shows the value this run has"
	);
	let why = parse(&["--set", "option.toggleToRunn=true"]).unwrap_err();
	assert!(why.contains("toggleToRunn") && why.contains("toggleToRun"), "{why}");
	assert!(
		parse(&["--set", "toggle-to-run=true"]).is_err(),
		"toggle-to-run is the stock's toggleToRun now"
	);
}

#[test]
fn an_options_file_decides_the_toggles_the_zoom_and_the_aim_pan() {
	let folder =
		std::env::temp_dir().join(format!("pzr-client-options-test-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	let file = folder.join("options.ini");
	std::fs::write(&file, "version=8\ntoggleToRun=true\ntoggleToSprint=false\nzoom=false\nzoomLevels2x=50;75;125\npanCameraWhileAiming=false\n")
		.expect("the file");
	let path = file.to_str().expect("a path");
	let run = parse(&["--options", path]).expect("the options file");
	let controls = pz_options::ControlOptions::from_options(run.options.client.options());
	assert!(controls.toggle_to_run && !controls.toggle_to_sprint);
	let camera = &run.window.camera;
	assert!(!camera.zoom_enabled && !camera.pan_while_aiming);
	assert_eq!(camera.zoom_levels_text, "50;75;125");
	let flagged = parse(&["--options", path, "--zoom-levels", "100;200"]).expect("flag over file");
	assert_eq!(flagged.window.camera.zoom_levels_text, "100;200", "a flag beats the file");
	std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn with_no_options_file_the_defaults_are_the_stocks_and_the_cameras_are_unchanged() {
	let run = parse(&[]).expect("no file");
	assert!(run.options.client.path().is_none());
	let fresh_install = pz_camera::ecs::resources::camera_options::CameraOptions {
		zoom_levels_text: "50;75;125;150;175;200".to_owned(),
		..Default::default()
	};
	assert_eq!(
		run.window.camera, fresh_install,
		"a game with no options file zooms like a fresh install"
	);
	let controls = pz_options::ControlOptions::from_options(run.options.client.options());
	assert_eq!(controls, pz_options::ControlOptions::default());
}

#[test]
fn an_options_file_without_a_zoom_list_keeps_all_ten_levels_and_a_flag_beats_the_fresh_list() {
	let folder = std::env::temp_dir().join(format!("pzr-client-zoom-test-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	let file = folder.join("options.ini");
	std::fs::write(&file, "version=8\n").expect("the file");
	let path = file.to_str().expect("a path");
	let from_file = parse(&["--options", path]).expect("the options file");
	assert_eq!(from_file.window.camera.zoom_levels_text, "");
	std::fs::remove_dir_all(&folder).ok();
	let flagged = parse(&["--zoom-levels", "100;200"]).expect("a flag");
	assert_eq!(flagged.window.camera.zoom_levels_text, "100;200");
	let paired = parse(&["--set", "option.zoomLevels2x=100;150"]).expect("an option pair");
	assert_eq!(paired.window.camera.zoom_levels_text, "100;150");
}

fn cache_folder_with(
	name: &str,
	files: &[(&str, &str)],
) -> PathBuf {
	let folder =
		std::env::temp_dir().join(format!("pzr-client-cache-{}-{name}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	for (relative, text) in files {
		let path = folder.join(relative);
		std::fs::create_dir_all(path.parent().expect("a folder")).expect("a scratch folder");
		std::fs::write(path, text).expect("a file");
	}
	folder
}

#[test]
fn the_stock_key_file_of_the_cache_folder_decides_the_stock_actions_and_the_command_line_beats_it()
{
	use pz_camera::types::client_action::ClientAction;
	use pz_input::PhysicalKey;
	use pz_render_window::logic::engine_settings::key_bindings;
	let folder = cache_folder_with(
		"keys",
		&[(
			"Lua/keysB42.ini",
			"VERSION=2\r\n[Player Control]\r\nForward=key:200\r\nRun=key:16\r\n[Combat]\r\nCrouch=key:45\r\n",
		)],
	);
	let dir = folder.to_str().expect("a path");
	let cachedir = format!("-cachedir={dir}");
	let run = parse_with_stock(&[&cachedir], &[]).expect("a cache folder");
	let keys = key_bindings(&run.window).expect("keys").pairs;
	assert!(keys.contains(&(PhysicalKey::KeyArrowUp, ClientAction::PanUp)));
	assert!(!keys.contains(&(PhysicalKey::KeyW, ClientAction::PanUp)), "the file replaced W");
	assert!(keys.contains(&(PhysicalKey::KeyQ, ClientAction::Run)));
	assert!(keys.contains(&(PhysicalKey::KeySpace, ClientAction::Shove)), "space stays the shove key");
	assert!(keys.contains(&(PhysicalKey::KeyX, ClientAction::Sneak)));
	let over = parse_with_stock(&[&cachedir], &["--set", "key.crouch=Z"]).expect("an override");
	let keys = key_bindings(&over.window).expect("keys").pairs;
	assert!(keys.contains(&(PhysicalKey::KeyZ, ClientAction::Sneak)));
	assert!(!keys.contains(&(PhysicalKey::KeyX, ClientAction::Sneak)));
	std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_stock_key_in_the_settings_file_is_refused_and_one_for_a_run_is_not() {
	let text = resolve_engine_settings(Some("[keys]\ncrouch = \"X\"\n"), &[""; 0]).unwrap_err();
	assert!(text.contains("keysB42.ini"), "{text}");
	let settings = resolve_engine_settings(None, &["key.crouch=X"]).expect("a binding for one run");
	assert_eq!(settings.keys["crouch"], ["X"]);
}

#[test]
fn with_no_cache_folder_the_keys_and_the_volumes_are_the_stocks() {
	use pz_input::PhysicalKey;
	use pz_render_window::logic::engine_settings::key_bindings;
	let run = parse(&[]).expect("no cache folder");
	assert!(run.window.stock_keys.bindings().is_empty());
	assert_eq!(run.window.user_volumes, pz_audio::UserVolumes::default());
	let keys = key_bindings(&run.window).expect("keys");
	assert!(keys.notes.is_empty());
	assert!(
		keys.pairs
			.contains(&(PhysicalKey::KeyW, pz_camera::types::client_action::ClientAction::PanUp))
	);
}

#[test]
fn the_volumes_of_the_cache_folders_options_file_reach_the_audio_settings() {
	let folder = cache_folder_with(
		"volumes",
		&[("options.ini", "version=8\nsoundVolume=3\nmusicVolume=0\n")],
	);
	let cachedir = format!("-cachedir={}", folder.display());
	let run = parse_with_stock(&[&cachedir], &[]).expect("a cache folder");
	assert_eq!(run.window.user_volumes.effects, 0.3);
	assert_eq!(run.window.user_volumes.music, 0.0);
	assert_eq!(run.window.user_volumes.ambience, 1.0);
	std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_sandbox_variables_of_the_cache_folder_are_read_for_the_single_player_game() {
	let folder = cache_folder_with(
		"sandbox",
		&[(
			"Server/servertest_SandboxVars.lua",
			"SandboxVars = {\n    VERSION = 6,\n    DayLength = 7,\n}\n",
		)],
	);
	let cachedir = format!("-cachedir={}", folder.display());
	let run = parse_with_stock(&[&cachedir], &[]).expect("a cache folder");
	assert_eq!(run.options.sandbox.value("DayLength").as_deref(), Some("7"));
	std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn sound_is_on_by_default_and_the_stock_word_nosound_turns_it_off_for_a_run() {
	let default = parse(&[]).expect("no flags");
	assert!(
		!default.window.settings.iter().any(|pair| pair.starts_with("audio.mode")),
		"nothing silences a run that did not ask for it"
	);
	let silent = parse_with_stock(&["-nosound"], &[]).expect("the stock word");
	assert!(silent.window.settings.iter().any(|pair| pair == "audio.mode=nosound"));
}
