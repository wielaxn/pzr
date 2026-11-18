//! The loader (spec/mods/pzr-layout.md PM1.8, PM2.3, PM2.4, PM3.1 to PM3.8, PM4.1; ledger `mods.pzr.layout.001`, `mods.pzr.order.001`): discovery by
//! location, dependencies, conflicts, `only_with`, the game of the session, and that the loader writes nothing.

mod support;

use pz_modules::{Game, ModuleSettings, ModuleState, SessionInputs, VanillaState};
use support::{DataFolder, enabled};

fn state_of(session: &pz_modules::Session, namespace: &str) -> ModuleState {
	session
		.entry(namespace)
		.unwrap_or_else(|| panic!("no entry for {namespace}"))
		.state
		.clone()
}

fn loaded(session: &pz_modules::Session, namespace: &str) -> bool {
	state_of(session, namespace) == ModuleState::Loaded
}

fn with_vanilla(state: VanillaState, list: &[&str], version: Option<&str>) -> SessionInputs {
	let mut inputs = enabled(list);
	inputs.settings.vanilla_state = state;
	inputs.game_version = version.map(str::to_owned);
	inputs
}

#[test]
fn a_dependency_on_vanilla_is_met_by_its_mount_against_the_state() {
	let data = DataFolder::new("mounts");
	data.shim()
		.module("needs_game", "[dependencies]\nvanilla = \"*\"\n", &[])
		.module(
			"needs_data",
			"[dependencies]\nvanilla = { version = \"*\", mount = \"data\" }\n",
			&[],
		);
	let both = ["needs_game", "needs_data"];

	let game = data.session(&with_vanilla(VanillaState::Game, &both, None));
	assert!(loaded(&game, "needs_game") && loaded(&game, "needs_data"));

	let only_data = data.session(&with_vanilla(VanillaState::Data, &both, None));
	assert!(!loaded(&only_data, "needs_game"));
	assert_eq!(
		state_of(&only_data, "needs_game").reason(),
		Some("needs the vanilla game")
	);
	assert!(loaded(&only_data, "needs_data"));

	let off = data.session(&with_vanilla(VanillaState::Off, &both, None));
	assert_eq!(
		state_of(&off, "needs_game").reason(),
		Some("needs the vanilla game")
	);
	assert_eq!(
		state_of(&off, "needs_data").reason(),
		Some("needs the game's data")
	);
}

#[test]
fn a_requirement_on_the_games_version_is_matched_against_the_installed_version_text() {
	let data = DataFolder::new("gamever");
	data.shim()
		.module(
			"narrow",
			"[dependencies]\nvanilla = \">=42.20, <43\"\n",
			&[],
		)
		.module("any", "[dependencies]\nvanilla = \"*\"\n", &[]);
	let both = ["narrow", "any"];
	let fits = data.session(&with_vanilla(VanillaState::Game, &both, Some("42.22")));
	assert!(loaded(&fits, "narrow"));
	let too_new = data.session(&with_vanilla(VanillaState::Game, &both, Some("43.1")));
	assert!(!loaded(&too_new, "narrow") && loaded(&too_new, "any"));
	let unknown = data.session(&with_vanilla(VanillaState::Game, &both, None));
	assert!(
		!loaded(&unknown, "narrow"),
		"an unknown version fails a numeric requirement"
	);
	assert!(loaded(&unknown, "any"), "and passes *");
}

#[test]
fn a_module_with_no_shim_present_sees_the_vanilla_game_off() {
	let data = DataFolder::new("noshim");
	data.module("needs_game", "[dependencies]\nvanilla = \"*\"\n", &[])
		.module("free", "", &[]);
	let session = data.session(&enabled(&["needs_game", "free"]));
	assert_eq!(session.vanilla_state(), VanillaState::Off);
	assert!(!loaded(&session, "needs_game"));
	assert!(
		loaded(&session, "free"),
		"a module that says nothing about vanilla works without it"
	);
}

#[test]
fn a_conflict_refuses_the_later_module_in_load_order() {
	let data = DataFolder::new("conflict");
	data.module("first", "", &[])
		.module("second", "conflicts = [\"first\"]\n", &[]);
	let session = data.session(&enabled(&["first", "second"]));
	assert!(loaded(&session, "first"));
	assert!(matches!(
		state_of(&session, "second"),
		ModuleState::Rejected(_)
	));
	assert!(
		session
			.lines()
			.iter()
			.any(|l| l.contains("second") && l.contains("first")),
		"{:?}",
		session.lines()
	);
	// The other way round the later one is the one refused.
	let session = data.session(&enabled(&["second", "first"]));
	assert!(loaded(&session, "second"));
	assert!(matches!(
		state_of(&session, "first"),
		ModuleState::Rejected(_)
	));
}

#[test]
fn a_conflict_with_vanilla_refuses_while_the_game_runs_and_not_in_data_or_off() {
	let data = DataFolder::new("vanillaconflict");
	data.shim()
		.module("alone", "conflicts = [\"vanilla\"]\n", &[]);
	let game = data.session(&with_vanilla(VanillaState::Game, &["alone"], None));
	assert!(matches!(state_of(&game, "alone"), ModuleState::Rejected(_)));
	assert!(
		state_of(&game, "alone")
			.reason()
			.unwrap()
			.contains("turn the vanilla game off")
	);
	let data_state = data.session(&with_vanilla(VanillaState::Data, &["alone"], None));
	assert!(loaded(&data_state, "alone"));
	let off = data.session(&with_vanilla(VanillaState::Off, &["alone"], None));
	assert!(loaded(&off, "alone"));
}

#[test]
fn only_with_refuses_a_module_beside_a_module_it_did_not_list() {
	let data = DataFolder::new("onlywith");
	data.module("picky", "only_with = [\"friend\"]\n", &[])
		.module("friend", "", &[])
		.module("stranger", "", &[]);
	let with_friend = data.session(&enabled(&["picky", "friend"]));
	assert!(loaded(&with_friend, "picky"));
	let with_stranger = data.session(&enabled(&["picky", "friend", "stranger"]));
	assert!(matches!(
		state_of(&with_stranger, "picky"),
		ModuleState::Rejected(_)
	));
	assert!(
		state_of(&with_stranger, "picky")
			.reason()
			.unwrap()
			.contains("stranger")
	);
	assert!(loaded(&with_stranger, "friend") && loaded(&with_stranger, "stranger"));
}

#[test]
fn only_with_needs_vanilla_listed_while_the_vanilla_game_runs() {
	let data = DataFolder::new("onlywithvanilla");
	data.shim()
		.module("without", "only_with = []\n", &[])
		.module("with_vanilla", "only_with = [\"vanilla\"]\n", &[]);
	let game = data.session(&with_vanilla(VanillaState::Game, &["without"], None));
	assert!(matches!(
		state_of(&game, "without"),
		ModuleState::Rejected(_)
	));
	assert!(
		state_of(&game, "without")
			.reason()
			.unwrap()
			.contains("vanilla")
	);
	let listed = data.session(&with_vanilla(VanillaState::Game, &["with_vanilla"], None));
	assert!(loaded(&listed, "with_vanilla"));
	let off = data.session(&with_vanilla(VanillaState::Off, &["without"], None));
	assert!(loaded(&off, "without"));
}

#[test]
fn only_with_never_counts_dependencies_built_in_modules_or_itself_against_a_module() {
	let data = DataFolder::new("onlywithexempt");
	data.module(
		"picky",
		"only_with = []\n[dependencies]\nhelper = \"*\"\n",
		&[],
	)
	.module("helper", "", &[])
	.module("ui", "", &[]);
	let mut inputs = enabled(&["picky", "helper"]);
	inputs.builtin.insert("ui".to_owned());
	let session = data.session(&inputs);
	assert!(loaded(&session, "picky"), "{:?}", session.lines());
	assert!(
		loaded(&session, "ui"),
		"a built-in module is enabled by default"
	);
}

#[test]
fn two_standalone_game_modules_cannot_run_together() {
	let data = DataFolder::new("standalone");
	data.module("game_a", "conflicts = [\"vanilla\"]\n", &[])
		.module("game_b", "conflicts = [\"vanilla\"]\n", &[]);
	let session = data.session(&with_vanilla(
		VanillaState::Off,
		&["game_a", "game_b"],
		None,
	));
	assert!(loaded(&session, "game_a"));
	assert!(matches!(
		state_of(&session, "game_b"),
		ModuleState::Rejected(_)
	));
	assert_eq!(session.game(), &Game::Module("game_a".to_owned()));
}

#[test]
fn the_game_is_vanilla_when_it_runs_else_the_standalone_module_else_none() {
	let data = DataFolder::new("game");
	data.shim()
		.module("alone", "conflicts = [\"vanilla\"]\n", &[]);
	assert_eq!(
		data.session(&with_vanilla(VanillaState::Game, &["alone"], None))
			.game(),
		&Game::Vanilla
	);
	assert_eq!(
		data.session(&with_vanilla(VanillaState::Data, &["alone"], None))
			.game(),
		&Game::Module("alone".to_owned())
	);
	assert_eq!(
		data.session(&with_vanilla(VanillaState::Off, &[], None))
			.game(),
		&Game::None
	);
	let mut asked = with_vanilla(VanillaState::Data, &["alone"], None);
	asked.game_choice = Some("alone".to_owned());
	assert_eq!(
		data.session(&asked).game(),
		&Game::Module("alone".to_owned())
	);
}

#[test]
fn a_missing_dependency_names_the_listed_module_and_the_missing_one_and_spreads() {
	let data = DataFolder::new("missing");
	data.module("top", "[dependencies]\nmiddle = \"*\"\n", &[])
		.module("middle", "[dependencies]\ngone = \"*\"\n", &[])
		.module("fine", "", &[]);
	let session = data.session(&enabled(&["top", "middle", "fine"]));
	assert!(loaded(&session, "fine"));
	for namespace in ["middle", "top"] {
		assert!(
			matches!(state_of(&session, namespace), ModuleState::Unavailable(_)),
			"{namespace}"
		);
	}
	let line = session
		.lines()
		.iter()
		.find(|l| l.contains("\"middle\""))
		.expect("a line for middle");
	assert!(line.contains("gone"), "{line}");
}

#[test]
fn a_dependency_version_that_does_not_meet_the_requirement_makes_the_dependent_unavailable() {
	let data = DataFolder::new("depversion");
	data.module("user", "[dependencies]\nlib = \">=2\"\n", &[])
		.module("lib", "", &[]);
	let session = data.session(&enabled(&["user", "lib"]));
	assert!(loaded(&session, "lib"));
	assert!(
		state_of(&session, "user")
			.reason()
			.unwrap()
			.contains("found 1.0.0")
	);
}

#[test]
fn a_dependency_cycle_makes_every_module_of_the_cycle_unavailable_and_lists_it() {
	let data = DataFolder::new("cycle");
	data.module("ring_a", "[dependencies]\nring_b = \"*\"\n", &[])
		.module("ring_b", "[dependencies]\nring_c = \"*\"\n", &[])
		.module("ring_c", "[dependencies]\nring_a = \"*\"\n", &[])
		.module("outside", "", &[]);
	let session = data.session(&enabled(&["ring_a", "ring_b", "ring_c", "outside"]));
	for namespace in ["ring_a", "ring_b", "ring_c"] {
		let state = state_of(&session, namespace);
		assert!(matches!(state, ModuleState::Unavailable(_)), "{namespace}");
		assert!(state.reason().unwrap().contains("cycle"));
	}
	assert!(loaded(&session, "outside"));
}

#[test]
fn a_dependency_is_loaded_before_the_module_that_needs_it() {
	let data = DataFolder::new("deporder");
	data.module("user", "[dependencies]\nlib = \"*\"\n", &[])
		.module("lib", "", &[]);
	let session = data.session(&enabled(&["user", "lib"]));
	let names: Vec<String> = session.order().iter().map(|n| n.written()).collect();
	assert_eq!(names, ["lib", "user"]);
}

#[test]
fn a_refused_manifest_is_listed_with_its_reason_and_the_session_goes_on() {
	let data = DataFolder::new("refused");
	data.module("good", "", &[]);
	data.write(
		"modules/broken/module.toml",
		"namespace = \"broken\"\nname = \n",
	);
	data.write(
		"modules/renamed/module.toml",
		"namespace = \"other\"\nname = \"x\"\nversion = \"1.0.0\"\napi = 1\n",
	);
	let session = data.session(&enabled(&["good", "broken", "renamed"]));
	assert!(loaded(&session, "good"));
	assert!(matches!(
		state_of(&session, "broken"),
		ModuleState::Refused(_)
	));
	assert!(matches!(
		state_of(&session, "renamed"),
		ModuleState::Refused(_)
	));
}

#[test]
fn only_a_folder_of_modules_with_a_manifest_and_a_namespace_name_is_a_module() {
	let data = DataFolder::new("location");
	data.module(
		"outer",
		"",
		&[("modules/inner/module.toml", "namespace = \"inner\"\n")],
	);
	data.write(
		"workshop/SomeMod/modules/inside_mod/module.toml",
		"namespace = \"inside_mod\"\n",
	);
	data.write("modules/.hidden/module.toml", "namespace = \"hidden\"\n");
	data.write(
		"modules/NotANamespace/module.toml",
		"namespace = \"notanamespace\"\n",
	);
	data.write("modules/empty_folder/readme.txt", "no manifest\n");
	data.write("modules/loose_file.toml", "x = 1\n");
	let discovery = data.discovery();
	let found: Vec<&str> = discovery
		.found
		.iter()
		.map(|d| d.namespace.as_str())
		.collect();
	assert_eq!(found, ["outer"]);
	assert_eq!(discovery.ignored.len(), 4, "{:?}", discovery.ignored);
}

#[test]
fn the_loader_writes_nothing() {
	let data = DataFolder::new("nowrite");
	data.shim()
		.module("a", "", &[("lua/client/x.lua", "-- x\n")])
		.module(
			"b",
			"[dependencies]\na = \"*\"\n",
			&[("lua/shared/y.lua", "-- y\n")],
		);
	let before = data.snapshot();
	let session = data.session(&enabled(&["a", "b"]));
	let _ = session.lua_lists(
		pz_modules::SessionKind::Client { hosting: true },
		&Default::default(),
	);
	assert_eq!(data.snapshot(), before);
}

#[test]
fn load_times_decide_which_enabled_modules_a_session_wants() {
	let data = DataFolder::new("when");
	data.module("tool", "[load]\nwhen = \"debug\"\n", &[])
		.module(
			"menu_x",
			"[load]\nwhen = \"fallback\"\n[dependencies]\nlib_ui = \"*\"\n",
			&[],
		)
		.module("lib_ui", "[load]\nwhen = \"demand\"\n", &[])
		.module("plain", "", &[]);
	let all = ["tool", "menu_x", "lib_ui", "plain"];
	let normal = data.session(&enabled(&all));
	assert!(loaded(&normal, "plain"));
	assert!(matches!(
		state_of(&normal, "tool"),
		ModuleState::NotNeeded(_)
	));
	assert!(matches!(
		state_of(&normal, "menu_x"),
		ModuleState::NotNeeded(_)
	));
	assert!(
		matches!(state_of(&normal, "lib_ui"), ModuleState::NotNeeded(_)),
		"nothing demands it"
	);

	let mut debug = enabled(&all);
	debug.debug = true;
	assert!(loaded(&data.session(&debug), "tool"));

	let mut fallback = enabled(&all);
	fallback.fallback = true;
	let session = data.session(&fallback);
	assert!(loaded(&session, "menu_x"));
	assert!(
		loaded(&session, "lib_ui"),
		"a loaded module that depends on a demand module brings it in"
	);

	let mut engine = enabled(&["lib_ui"]);
	engine.engine_demands = vec!["lib_ui".to_owned()];
	assert!(loaded(&data.session(&engine), "lib_ui"));
}

#[test]
fn a_module_is_enabled_by_the_player_or_by_being_built_in_and_a_built_in_can_be_turned_off() {
	let data = DataFolder::new("enabled");
	data.module("mine", "", &[]).module("shipped", "", &[]);
	let mut inputs = enabled(&[]);
	inputs.builtin.insert("shipped".to_owned());
	let session = data.session(&inputs);
	assert_eq!(state_of(&session, "mine"), ModuleState::Disabled);
	assert!(loaded(&session, "shipped"));
	inputs.settings.disabled.push("shipped".to_owned());
	assert_eq!(
		state_of(&data.session(&inputs), "shipped"),
		ModuleState::Disabled
	);
}

#[test]
fn the_settings_file_round_trips_and_a_missing_file_is_the_default() {
	let data = DataFolder::new("settings");
	let path = data.root.join("settings/modules.toml");
	assert_eq!(
		ModuleSettings::read(&path).unwrap(),
		ModuleSettings::default()
	);
	let mut settings = ModuleSettings::default();
	settings.enable("alpha");
	settings.enable("beta");
	settings.disable("debug");
	settings.vanilla_state = VanillaState::Data;
	settings.game = Some("alpha".to_owned());
	settings.workshop_mods = vec![
		"1911132112/ManySpawns".to_owned(),
		"it's \"odd\"".to_owned(),
	];
	settings.write(&path).unwrap();
	assert_eq!(ModuleSettings::read(&path).unwrap(), settings);
	settings.disable("alpha");
	assert_eq!(settings.enabled, ["beta"]);
	settings.enable("debug");
	assert!(settings.disabled.is_empty() || !settings.disabled.contains(&"debug".to_owned()));
	std::fs::write(&path, "vanilla = 3\n[vanilla]\nstate = \"half\"\n").unwrap();
	assert!(ModuleSettings::read(&path).is_err());
}
