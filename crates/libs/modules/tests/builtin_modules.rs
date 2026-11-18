//! The modules the release ships as files (spec/mods/pzr-layout.md PM1.9, PM1.10; ledger `mods.pzr.fallback.001`, `mods.pzr.installer.001`): the hash
//! list, the start check by size and modification time, a changed and a missing file, `repair`, the development run, the module tables of the Lua
//! globals, the bundle gate and the commands.

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use pz_lua::{Lua, LuaOptions, Value};
use pz_modules::builtin::{
	HASH_LIST_PATH, HashList, OWN_FILES_MESSAGE, RepairAction, check_builtin_files, repair,
	startup_check,
};
use pz_modules::bundle::{build_bundle, find_module_folders};
use pz_modules::cli::{
	DataFolderArgs, ModulesAction, ModulesArgs, RepairArgs, run_modules, run_repair,
};
use pz_modules::{ModuleState, Role, SessionInputs, SessionKind, discover};
use support::DataFolder;

/// Repository-shaped module folders: `<crate>/lua/modules/ui` and `.../menu`, with Lua under `lua/client`.
fn repository(name: &str) -> (DataFolder, PathBuf) {
	let repo = DataFolder::new(name);
	let write = |path: &str, text: &str| repo.write(path, text);
	let header = |ns: &str, extra: &str| {
		format!("namespace = \"{ns}\"\nname = \"{ns}\"\nversion = \"1.0.0\"\napi = 1\n{extra}")
	};
	write(
		"crate_a/lua/modules/ui/module.toml",
		&header("ui", "[load]\nwhen = \"demand\"\n"),
	);
	write(
		"crate_a/lua/modules/ui/lua/client/theme.lua",
		"-- ui theme\npzr.ui.theme = 'plain'\n",
	);
	write(
		"crate_a/lua/modules/ui/lua/client/window.lua",
		"-- ui window\npzr.ui.window = true\n",
	);
	write(
		"crate_b/lua/modules/menu/module.toml",
		&header(
			"menu",
			"[load]\nwhen = \"fallback\"\n[dependencies]\nui = \"*\"\n",
		),
	);
	write(
		"crate_b/lua/modules/menu/lua/client/menu.lua",
		"-- menu\npzr.menu.ready = true\n",
	);
	let root = repo.root.clone();
	(repo, root)
}

/// A release folder made by the bundle step, and a data folder the installer would have made from it (the files copied).
struct Installed {
	release: PathBuf,
	data: DataFolder,
}

fn installed(name: &str) -> Installed {
	let (_repo, root) = repository(&format!("{name}-repo"));
	let release =
		std::env::temp_dir().join(format!("pz-modules-release-{name}-{}", std::process::id()));
	let folders = find_module_folders(&root);
	build_bundle(&folders, &release).expect("the bundle builds");
	let data = DataFolder::new(&format!("{name}-data"));
	copy_tree(&release.join("pzr"), &data.root);
	Installed { release, data }
}

fn copy_tree(from: &Path, to: &Path) {
	std::fs::create_dir_all(to).unwrap();
	for entry in std::fs::read_dir(from).unwrap().flatten() {
		let target = to.join(entry.file_name());
		if entry.path().is_dir() {
			copy_tree(&entry.path(), &target);
		} else {
			std::fs::copy(entry.path(), target).unwrap();
		}
	}
}

fn builtin_of(data: &DataFolder) -> pz_modules::builtin::StartupCheck {
	startup_check(&data.root, false).expect("a start check")
}

#[test]
fn the_bundle_finds_the_module_folders_runs_the_gate_and_writes_the_hash_list() {
	let (_repo, root) = repository("bundle");
	let folders = find_module_folders(&root);
	let names: Vec<&str> = folders
		.iter()
		.filter_map(|f| f.file_name()?.to_str())
		.collect();
	assert_eq!(names, ["menu", "ui"]);
	let out = std::env::temp_dir().join(format!("pz-modules-bundle-{}", std::process::id()));
	let bundle = build_bundle(&folders, &out).expect("builds");
	assert_eq!(bundle.namespaces, ["menu", "ui"]);
	let list = HashList::read(&out.join("pzr")).expect("the hash list");
	assert_eq!(list.files().len(), bundle.files);
	assert!(list.files().contains_key("modules/ui/lua/client/theme.lua"));
	assert!(list.files().contains_key("modules/menu/module.toml"));
	assert_eq!(HashList::parse(&list.to_text()).unwrap(), list);
}

#[test]
fn the_bundle_fails_on_a_warning_of_a_shipped_module() {
	let (repo, root) = repository("bundlewarn");
	repo.write(
		"crate_a/lua/modules/ui/module.toml",
		"namespace = \"ui\"\nname = \"ui\"\nversion = \"1.0.0\"\napi = 1\n[lua]\norder = [\"lua/client/gone.lua\"]\n",
	);
	let out = std::env::temp_dir().join(format!("pz-modules-bundlewarn-{}", std::process::id()));
	let problems = build_bundle(&find_module_folders(&root), &out).unwrap_err();
	assert!(
		problems
			.iter()
			.any(|p| p.contains("ui") && p.contains("matches no file")),
		"{problems:?}"
	);
}

#[test]
fn a_hash_list_line_must_be_a_hash_and_a_path() {
	assert!(
		HashList::parse("nonsense\n")
			.unwrap_err()
			.contains("line 1")
	);
	assert!(HashList::parse("abc  modules/x\n").is_err());
	assert!(HashList::parse("\n").unwrap().is_empty());
}

#[test]
fn a_release_shaped_folder_with_every_file_equal_is_built_in() {
	let setup = installed("allmatch");
	let check = builtin_of(&setup.data);
	let builtin = check.report.builtin();
	assert!(builtin.contains("ui") && builtin.contains("menu"));
	assert!(check.menu_problem().is_none());
	let inputs = SessionInputs::default().with_builtin_report(&check.report);
	let session = pz_modules::Session::build(&discover(&setup.data.modules_dir()), &inputs);
	let ui = session.entry("ui").unwrap();
	assert!(ui.builtin && !ui.changed_since_release);
}

#[test]
fn one_changed_file_leaves_a_module_of_its_namespace_without_the_built_in_standing() {
	let setup = installed("changed");
	setup
		.data
		.write("modules/ui/lua/client/theme.lua", "-- edited\n");
	let check = builtin_of(&setup.data);
	assert!(!check.report.builtin().contains("ui"));
	assert!(check.report.builtin().contains("menu"));
	assert_eq!(
		check.report.modules["ui"].changed,
		["modules/ui/lua/client/theme.lua"]
	);
	let inputs = SessionInputs::default().with_builtin_report(&check.report);
	let session = pz_modules::Session::build(&discover(&setup.data.modules_dir()), &inputs);
	let ui = session.entry("ui").unwrap();
	assert!(!ui.builtin);
	assert!(ui.changed_since_release);
	assert!(check.menu_problem().unwrap().starts_with(OWN_FILES_MESSAGE));
}

#[test]
fn a_file_added_to_a_shipped_module_counts_as_a_change_and_a_backup_does_not() {
	let setup = installed("added");
	setup
		.data
		.write("modules/ui/lua/client/extra.lua", "-- extra\n");
	let report = builtin_of(&setup.data).report;
	assert_eq!(
		report.modules["ui"].added,
		["modules/ui/lua/client/extra.lua"]
	);
	assert!(!report.builtin().contains("ui"));
	let setup = installed("backup");
	setup
		.data
		.write("modules/ui/lua/client/theme.lua.mine", "-- my copy\n");
	assert!(builtin_of(&setup.data).report.builtin().contains("ui"));
}

#[test]
fn one_missing_file_refuses_the_module_and_the_client_path_shows_the_message() {
	let setup = installed("missing");
	std::fs::remove_file(setup.data.root.join("modules/menu/lua/client/menu.lua")).unwrap();
	let check = builtin_of(&setup.data);
	assert_eq!(
		check.report.damaged()["menu"],
		["modules/menu/lua/client/menu.lua"]
	);
	let message = check
		.menu_problem()
		.expect("the client cannot draw its menu");
	assert!(
		message.contains("run pzr repair or the installer again"),
		"{message}"
	);
	let inputs = SessionInputs::default().with_builtin_report(&check.report);
	let session = pz_modules::Session::build(&discover(&setup.data.modules_dir()), &inputs);
	assert!(matches!(
		session.entry("menu").unwrap().state,
		ModuleState::Refused(_)
	));
	assert!(session.module("menu").is_none());
}

#[test]
fn damage_to_a_module_the_menu_does_not_need_gives_no_menu_message() {
	let (_repo, root) = repository("othermodule");
	let extra = root.join("crate_c/lua/modules/tools_one");
	std::fs::create_dir_all(extra.join("lua/client")).unwrap();
	std::fs::write(
		extra.join("module.toml"),
		"namespace = \"tools_one\"\nname = \"t\"\nversion = \"1.0.0\"\napi = 1\n",
	)
	.unwrap();
	std::fs::write(extra.join("lua/client/t.lua"), "-- t\n").unwrap();
	let release =
		std::env::temp_dir().join(format!("pz-modules-release-other-{}", std::process::id()));
	build_bundle(&find_module_folders(&root), &release).unwrap();
	let data = DataFolder::new("othermodule-data");
	copy_tree(&release.join("pzr"), &data.root);
	std::fs::remove_file(data.root.join("modules/tools_one/lua/client/t.lua")).unwrap();
	let check = builtin_of(&data);
	assert!(check.menu_problem().is_none());
	assert!(check.report.damaged().contains_key("tools_one"));
}

#[test]
fn the_second_start_hashes_nothing_and_a_touched_file_is_hashed_again() {
	let setup = installed("cache");
	let first = builtin_of(&setup.data);
	assert!(first.hashed > 0);
	let second = builtin_of(&setup.data);
	assert_eq!(
		second.hashed, 0,
		"the size and the time of every file are those of the last check"
	);
	assert!(second.report.builtin().contains("ui"));
	let file = setup.data.root.join("modules/ui/lua/client/window.lua");
	std::fs::write(&file, "-- ui window\npzr.ui.window = true\n").unwrap();
	let later = SystemTime::now() + Duration::from_secs(5);
	std::fs::File::options()
		.write(true)
		.open(&file)
		.unwrap()
		.set_modified(later)
		.unwrap();
	let third = builtin_of(&setup.data);
	assert_eq!(
		third.hashed, 1,
		"only the file that changed is hashed again"
	);
	assert!(
		third.report.builtin().contains("ui"),
		"the content is the release's"
	);
}

#[test]
fn repair_restores_a_missing_file_and_keeps_a_changed_one_as_mine() {
	let setup = installed("repair");
	let data = &setup.data;
	std::fs::remove_file(data.root.join("modules/menu/lua/client/menu.lua")).unwrap();
	data.write("modules/ui/lua/client/theme.lua", "-- my edit\n");
	let list = HashList::read(&data.root).unwrap();
	let mut cache = pz_modules::builtin::CheckCache::default();
	let report = check_builtin_files(&data.root, &list, &mut cache);

	let nothing = repair(&data.root, &list, &report, None);
	assert!(
		!nothing.is_complete(),
		"with no release folder it only reports"
	);
	assert!(!data.root.join("modules/menu/lua/client/menu.lua").exists());

	let done = repair(&data.root, &list, &report, Some(&setup.release));
	assert!(done.is_complete());
	assert!(
		done.files
			.iter()
			.any(|f| f.action == RepairAction::Restored)
	);
	assert!(done.files.iter().any(
		|f| matches!(&f.action, RepairAction::Replaced { kept_as } if kept_as == "theme.lua.mine")
	));
	assert_eq!(
		std::fs::read_to_string(data.root.join("modules/ui/lua/client/theme.lua.mine")).unwrap(),
		"-- my edit\n"
	);
	let mut cache = pz_modules::builtin::CheckCache::default();
	let after = check_builtin_files(&data.root, &list, &mut cache);
	assert!(after.problems().is_empty(), "{:?}", after.problems());
}

#[test]
fn repair_refuses_a_release_copy_that_is_not_the_listed_file_and_works_with_no_module_present() {
	let setup = installed("repairnone");
	let data = &setup.data;
	std::fs::remove_dir_all(data.root.join("modules")).unwrap();
	let list = HashList::read(&data.root).unwrap();
	let mut cache = pz_modules::builtin::CheckCache::default();
	let report = check_builtin_files(&data.root, &list, &mut cache);
	assert_eq!(report.damaged().len(), 2);
	let done = repair(&data.root, &list, &report, Some(&setup.release));
	assert!(done.is_complete());
	assert!(data.root.join("modules/ui/module.toml").is_file());
	// A release folder whose copy was tampered with is not used.
	std::fs::write(
		setup.release.join("pzr/modules/ui/lua/client/theme.lua"),
		"-- tampered\n",
	)
	.unwrap();
	std::fs::remove_file(data.root.join("modules/ui/lua/client/theme.lua")).unwrap();
	let report = check_builtin_files(
		&data.root,
		&list,
		&mut pz_modules::builtin::CheckCache::default(),
	);
	let done = repair(&data.root, &list, &report, Some(&setup.release));
	assert!(!done.is_complete());
}

#[test]
fn a_development_run_skips_the_check_and_runs_the_edited_file_from_disk() {
	let setup = installed("dev");
	setup.data.write(
		"modules/ui/lua/client/theme.lua",
		"-- dev edit\npzr.ui.theme = 'edited'\n",
	);
	let check = startup_check(&setup.data.root, true).unwrap();
	assert!(check.skipped && check.hashed == 0);
	assert!(
		check.report.builtin().contains("ui"),
		"the run trusts the files it was told not to check"
	);
	let mut inputs = SessionInputs::default().with_builtin_report(&check.report);
	inputs.engine_demands = vec!["ui".to_owned()];
	let session = pz_modules::Session::build(&discover(&setup.data.modules_dir()), &inputs);
	let lists = session.lua_lists(SessionKind::Client { hosting: false }, &Default::default());
	let lua = Lua::new(LuaOptions::default()).unwrap();
	pz_modules::run::run_entries(&lua, lists.pass(Role::Client)).expect("the files run");
	assert_eq!(text_of(&lua, "return pzr.ui.theme"), "edited");
	// The framework's hot reload: edit again, run the same list again.
	setup.data.write(
		"modules/ui/lua/client/theme.lua",
		"-- dev edit 2\npzr.ui.theme = 'again'\n",
	);
	pz_modules::run::run_entries(&lua, lists.pass(Role::Client)).unwrap();
	assert_eq!(text_of(&lua, "return pzr.ui.theme"), "again");
}

fn text_of(lua: &Lua, chunk: &str) -> String {
	match lua.eval(chunk, "=test").unwrap().into_iter().next() {
		Some(value @ Value::Str(_)) => value.as_text().expect("text"),
		other => panic!("not text: {other:?}"),
	}
}

#[test]
fn the_pzr_global_is_nil_in_a_plain_start_and_holds_a_table_per_loaded_module() {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	assert_eq!(text_of(&lua, "return type(pzr)"), "nil");
	let setup = installed("tables");
	let mut inputs = SessionInputs::default().with_builtin_report(&builtin_of(&setup.data).report);
	inputs.engine_demands = vec!["ui".to_owned()];
	inputs.fallback = true;
	let session = pz_modules::Session::build(&discover(&setup.data.modules_dir()), &inputs);
	let lists = session.lua_lists(SessionKind::Client { hosting: false }, &Default::default());
	pz_modules::run::run_entries(&lua, lists.pass(Role::Client)).expect("ui and menu run");
	assert_eq!(
		text_of(&lua, "return type(pzr) .. type(pzr.ui) .. type(pzr.menu)"),
		"tabletabletable"
	);
	assert_eq!(text_of(&lua, "return tostring(pzr.menu.ready)"), "true");
	let chunks: Vec<&str> = lists
		.pass(Role::Client)
		.iter()
		.map(|e| e.chunk.as_str())
		.collect();
	assert_eq!(
		chunks,
		[
			"pzr/ui/client/theme.lua",
			"pzr/ui/client/window.lua",
			"pzr/menu/client/menu.lua"
		]
	);
}

#[test]
fn a_file_that_raises_stops_the_run_and_names_its_chunk() {
	let data = DataFolder::new("raises");
	data.module("bad", "", &[("lua/client/boom.lua", "error('boom')\n")]);
	let mut inputs = SessionInputs::default();
	inputs.settings.enabled = vec!["bad".to_owned()];
	let session = data.session(&inputs);
	let lists = session.lua_lists(SessionKind::Client { hosting: false }, &Default::default());
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let why = pz_modules::run::run_entries(&lua, lists.pass(Role::Client))
		.unwrap_err()
		.to_string();
	assert!(
		why.contains("pzr/bad/client/boom.lua") && why.contains("boom"),
		"{why}"
	);
}

fn data_args(data: &DataFolder) -> DataFolderArgs {
	DataFolderArgs {
		data_dir: Some(data.root.clone()),
		dev_mode: false,
	}
}

fn modules_command(data: &DataFolder, action: ModulesAction) -> (Result<(), String>, String) {
	let mut out = Vec::new();
	let result = run_modules(
		&ModulesArgs {
			action,
			data: data_args(data),
		},
		&mut out,
	);
	(result, String::from_utf8(out).unwrap())
}

#[test]
fn the_modules_commands_list_show_enable_disable_verify_and_reload() {
	let setup = installed("commands");
	let data = &setup.data;
	data.module("mine", "", &[("lua/shared/s.lua", "-- s\n")]);

	let (result, text) = modules_command(data, ModulesAction::List);
	assert!(result.is_ok());
	assert!(text.contains("ui") && text.contains("[built-in]"), "{text}");
	assert!(text.contains("mine") && text.contains("disabled"), "{text}");

	assert!(
		modules_command(
			data,
			ModulesAction::Enable {
				namespace: "mine".to_owned()
			}
		)
		.0
		.is_ok()
	);
	let (_, text) = modules_command(data, ModulesAction::List);
	assert!(
		text.lines()
			.any(|l| l.starts_with("mine") && l.contains("loaded")),
		"{text}"
	);
	let (_, shown) = modules_command(
		data,
		ModulesAction::Show {
			namespace: "mine".to_owned(),
		},
	);
	assert!(shown.contains("lua shared: lua/shared/s.lua"), "{shown}");
	assert!(
		modules_command(
			data,
			ModulesAction::Disable {
				namespace: "mine".to_owned()
			}
		)
		.0
		.is_ok()
	);
	assert!(
		modules_command(
			data,
			ModulesAction::Enable {
				namespace: "nope".to_owned()
			}
		)
		.0
		.is_err()
	);

	let (result, text) = modules_command(data, ModulesAction::Verify);
	assert!(result.is_ok(), "{text}");
	assert!(text.contains("match the release"), "{text}");
	data.write("modules/ui/lua/client/theme.lua", "-- edited\n");
	let (result, text) = modules_command(data, ModulesAction::Verify);
	assert_eq!(result.unwrap_err(), OWN_FILES_MESSAGE);
	assert!(
		text.contains("changed since release: modules/ui/lua/client/theme.lua"),
		"{text}"
	);

	let (result, text) = modules_command(
		data,
		ModulesAction::Reload {
			namespace: "ui".to_owned(),
		},
	);
	assert!(result.is_ok());
	assert!(text.contains("lua client:"), "{text}");
}

#[test]
fn the_repair_command_restores_from_the_release_folder_and_reports_without_one() {
	let setup = installed("repaircmd");
	let data = &setup.data;
	std::fs::remove_file(data.root.join("modules/ui/module.toml")).unwrap();
	let mut out = Vec::new();
	let without = run_repair(
		&RepairArgs {
			from: None,
			data: data_args(data),
		},
		&mut out,
	);
	assert!(without.is_err());
	assert!(
		String::from_utf8(out)
			.unwrap()
			.contains("not restored modules/ui/module.toml")
	);
	let mut out = Vec::new();
	let with = run_repair(
		&RepairArgs {
			from: Some(setup.release.clone()),
			data: data_args(data),
		},
		&mut out,
	);
	assert!(with.is_ok(), "{with:?}");
	assert!(
		String::from_utf8(out)
			.unwrap()
			.contains("restored modules/ui/module.toml")
	);
	assert!(data.root.join("modules/ui/module.toml").is_file());
	let mut out = Vec::new();
	let clean = run_repair(
		&RepairArgs {
			from: None,
			data: data_args(data),
		},
		&mut out,
	);
	let text = String::from_utf8(out).unwrap();
	assert!(
		clean.is_ok() && text.contains("matches the release"),
		"{clean:?} {text}"
	);
	assert!(data.root.join(HASH_LIST_PATH).is_file());
}
