//! The Lua file lists per role (spec/mods/pzr-layout.md PM2.7, PM5.9; ledger `mods.pzr.manifest.001`): folder discovery, the stock's sort and passes,
//! `order` around the marker, include and exclude, one run per path, and files that run on `require`.

mod support;

use std::collections::BTreeMap;

use pz_content::mods::lua_order::mod_lua_files;
use pz_content::mods::world::ModWorld;
use pz_modules::manifest::NodeName;
use pz_modules::{ExternalLua, LuaEntry, LuaLists, Role, Session, SessionKind};
use support::{DataFolder, enabled};

const CLIENT_HOSTING: SessionKind = SessionKind::Client { hosting: true };

fn names(lists: &LuaLists, role: Role) -> Vec<String> {
	lists.pass(role).iter().map(|e| e.chunk.clone()).collect()
}

fn lists_of(data: &DataFolder, modules: &[&str], kind: SessionKind) -> (Session, LuaLists) {
	let session = data.session(&enabled(modules));
	let lists = session.lua_lists(kind, &ExternalLua::new());
	(session, lists)
}

fn file(path: &str) -> (&str, &str) {
	(path, "-- lua\n")
}

#[test]
fn a_module_with_no_lua_section_runs_its_three_role_folders_and_not_a_stray_file() {
	let data = DataFolder::new("folders");
	data.module(
		"plain",
		"",
		&[
			file("lua/shared/s.lua"),
			file("lua/client/c.lua"),
			file("lua/server/v.lua"),
			file("lua/x.lua"),
			file("lua/client/notes.txt"),
		],
	);
	let (_, lists) = lists_of(&data, &["plain"], CLIENT_HOSTING);
	assert_eq!(names(&lists, Role::Shared), ["pzr/plain/shared/s.lua"]);
	assert_eq!(names(&lists, Role::Client), ["pzr/plain/client/c.lua"]);
	assert_eq!(names(&lists, Role::Server), ["pzr/plain/server/v.lua"]);
}

#[test]
fn the_sort_is_the_stocks_whole_path_ignoring_case() {
	let data = DataFolder::new("sort");
	data.module(
		"sorted",
		"",
		&[
			file("lua/shared/b.lua"),
			file("lua/shared/A.lua"),
			file("lua/shared/a/inner.lua"),
			file("lua/shared/9.lua"),
			file("lua/shared/10.lua"),
			file("lua/shared/_first.lua"),
		],
	);
	let (_, lists) = lists_of(&data, &["sorted"], CLIENT_HOSTING);
	let keys: Vec<&str> = lists
		.pass(Role::Shared)
		.iter()
		.map(|e| e.key.as_str())
		.collect();
	assert_eq!(
		keys,
		[
			"10.lua",
			"9.lua",
			"_first.lua",
			"a.lua",
			"a/inner.lua",
			"b.lua"
		]
	);
}

#[test]
fn the_passes_are_the_stocks_and_a_dedicated_server_never_lists_client() {
	let data = DataFolder::new("passes");
	data.module(
		"plain",
		"",
		&[
			file("lua/shared/s.lua"),
			file("lua/client/c.lua"),
			file("lua/server/v.lua"),
		],
	);
	let (_, server) = lists_of(&data, &["plain"], SessionKind::DedicatedServer);
	assert_eq!(names(&server, Role::Shared), ["pzr/plain/shared/s.lua"]);
	assert_eq!(names(&server, Role::Server), ["pzr/plain/server/v.lua"]);
	assert!(server.pass(Role::Client).is_empty());
	assert_eq!(
		server.passes.iter().map(|(r, _)| *r).collect::<Vec<_>>(),
		[Role::Shared, Role::Server]
	);
	let (_, single) = lists_of(&data, &["plain"], SessionKind::Client { hosting: false });
	assert_eq!(
		single.passes.iter().map(|(r, _)| *r).collect::<Vec<_>>(),
		[Role::Shared, Role::Client]
	);
	let (_, hosting) = lists_of(&data, &["plain"], CLIENT_HOSTING);
	assert_eq!(
		hosting.passes.iter().map(|(r, _)| *r).collect::<Vec<_>>(),
		[Role::Shared, Role::Client, Role::Server]
	);
}

#[test]
fn order_puts_named_files_first_and_last_around_the_marker() {
	let data = DataFolder::new("order");
	data.module(
		"ordered",
		"[lua]\norder = [\"lua/client/theme.lua\", \"...\", \"lua/client/last.lua\"]\n",
		&[
			file("lua/client/a.lua"),
			file("lua/client/last.lua"),
			file("lua/client/theme.lua"),
			file("lua/client/z.lua"),
		],
	);
	let (session, lists) = lists_of(&data, &["ordered"], CLIENT_HOSTING);
	assert_eq!(
		names(&lists, Role::Client),
		[
			"pzr/ordered/client/theme.lua",
			"pzr/ordered/client/a.lua",
			"pzr/ordered/client/z.lua",
			"pzr/ordered/client/last.lua"
		]
	);
	assert!(session.entry("ordered").unwrap().warnings.is_empty());
}

#[test]
fn include_and_exclude_act_on_the_module_files() {
	let data = DataFolder::new("incexc");
	data.module(
		"mixed",
		"[lua]\ninclude = { client = [\"extra/*.lua\"] }\nexclude = [\"**/test_*.lua\"]\n",
		&[
			file("lua/client/a.lua"),
			file("lua/client/test_a.lua"),
			file("extra/e.lua"),
		],
	);
	let (_, lists) = lists_of(&data, &["mixed"], CLIENT_HOSTING);
	assert_eq!(
		names(&lists, Role::Client),
		["pzr/mixed/client/a.lua", "pzr/mixed/extra/e.lua"]
	);
}

#[test]
fn a_path_runs_once_at_the_first_position_with_the_last_providers_file_across_two_modules_and_a_mod()
 {
	let data = DataFolder::new("oneperpath");
	data.shim();
	data.module(
		"alpha",
		"",
		&[
			("lua/shared/common.lua", "-- alpha\n"),
			file("lua/shared/only_alpha.lua"),
		],
	);
	data.module(
		"beta",
		"[overrides]\nalpha = [\"lua/shared/common.lua\"]\n",
		&[
			("lua/shared/common.lua", "-- beta\n"),
			file("lua/shared/only_beta.lua"),
		],
	);
	let mods = mods_folder(
		&data,
		&[(
			"workshop",
			"SomeMod",
			&[
				("shared/common.lua", "-- mod\n"),
				("shared/only_mod.lua", "-- mod2\n"),
			],
		)],
	);
	let world = ModWorld::scan(&mods, &Default::default());
	let folder = world.by_id("SomeMod").expect("the mod");
	let mut external = ExternalLua::new();
	external.insert(
		NodeName::Mod("SomeMod".to_owned()),
		mod_lua_files(folder, "shared")
			.into_iter()
			.map(|(key, path)| LuaEntry {
				role: Role::Shared,
				// The mod rules key a file by its path below the mod's version folder; below the role folder it is the module's key.
				key: key.trim_start_matches("media/lua/shared/").to_owned(),
				chunk: "mod".to_owned(),
				file: path,
				owner: NodeName::Mod("SomeMod".to_owned()),
				on_demand: false,
			})
			.collect(),
	);
	let mut inputs = enabled(&["alpha", "beta"]);
	inputs.workshop_mods = vec![pz_modules::WorkshopMod {
		id: "SomeMod".to_owned(),
		requires: Vec::new(),
	}];
	let session = data.session(&inputs);
	let lists = session.lua_lists(CLIENT_HOSTING, &external);
	let shared = lists.pass(Role::Shared);
	let keys: Vec<&str> = shared.iter().map(|e| e.key.as_str()).collect();
	assert_eq!(
		keys,
		[
			"common.lua",
			"only_alpha.lua",
			"only_beta.lua",
			"only_mod.lua"
		],
		"one run per path, first position"
	);
	let common = &shared[0];
	assert_eq!(
		common.owner,
		NodeName::Mod("SomeMod".to_owned()),
		"the last provider's file runs"
	);
	assert_eq!(std::fs::read_to_string(&common.file).unwrap(), "-- mod\n");
}

/// A mod of the fixture: its folder, its id and its Lua files below `media/lua`.
type FixtureMod<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

/// A mods folder under the data folder: `<folder>/<mod>/42/media/lua/<file>` with a `mod.info`.
fn mods_folder(data: &DataFolder, mods: &[FixtureMod<'_>]) -> std::path::PathBuf {
	let mut root = data.root.clone();
	for (folder, id, files) in mods {
		root = data.root.join(folder);
		data.write(
			&format!("{folder}/{id}/42/mod.info"),
			&format!("id={id}\nname={id}\n"),
		);
		for (path, text) in *files {
			data.write(&format!("{folder}/{id}/42/media/lua/{path}"), text);
		}
	}
	root
}

#[test]
fn a_later_module_replaces_an_earlier_modules_file_only_when_it_declares_the_override() {
	let data = DataFolder::new("shadow");
	data.module("alpha", "", &[("lua/shared/x.lua", "-- alpha\n")]);
	data.module("beta", "", &[("lua/shared/x.lua", "-- beta\n")]);
	data.module(
		"gamma",
		"[overrides]\nalpha = [\"lua/shared/x.lua\"]\n",
		&[("lua/shared/x.lua", "-- gamma\n")],
	);
	let session = data.session(&enabled(&["alpha", "beta"]));
	let lists = session.lua_lists(CLIENT_HOSTING, &ExternalLua::new());
	assert_eq!(
		std::fs::read_to_string(&lists.pass(Role::Shared)[0].file).unwrap(),
		"-- alpha\n"
	);
	assert_eq!(lists.pass(Role::Shared).len(), 1);
	assert!(
		lists
			.lines
			.iter()
			.any(|l| l.contains("beta") && l.contains("alpha") && l.contains("x.lua")),
		"{:?}",
		lists.lines
	);
	let session = data.session(&enabled(&["alpha", "gamma"]));
	let lists = session.lua_lists(CLIENT_HOSTING, &ExternalLua::new());
	assert_eq!(
		std::fs::read_to_string(&lists.pass(Role::Shared)[0].file).unwrap(),
		"-- gamma\n"
	);
	assert!(lists.lines.is_empty());
}

#[test]
fn files_that_run_on_demand_run_once_when_required_and_not_at_the_modules_slot() {
	let data = DataFolder::new("demand");
	data.module(
		"lazy",
		"[lua]\ndemand = [\"lua/shared/heavy/**\"]\n",
		&[
			file("lua/shared/a.lua"),
			file("lua/shared/heavy/big.lua"),
			file("lua/shared/heavy/Other.lua"),
		],
	);
	let (_, mut lists) = lists_of(&data, &["lazy"], CLIENT_HOSTING);
	assert_eq!(names(&lists, Role::Shared), ["pzr/lazy/shared/a.lua"]);
	assert!(lists.demand.waits_for("heavy/big"));
	let first = lists
		.demand
		.require("heavy/big")
		.expect("the first require runs the file");
	assert_eq!(first.chunk, "pzr/lazy/shared/heavy/big.lua");
	assert!(
		lists.demand.require("heavy/big").is_none(),
		"a second require does not run it again"
	);
	assert!(!lists.demand.waits_for("heavy/big.lua"));
	assert!(
		lists.demand.require("HEAVY/other.lua").is_some(),
		"the path is matched ignoring case, with or without .lua"
	);
	assert!(lists.demand.require("unknown").is_none());
}

#[test]
fn a_dependency_module_with_load_demand_runs_nothing_until_required() {
	let data = DataFolder::new("loaddemand");
	data.module(
		"whole",
		"[lua]\nload = \"demand\"\n",
		&[file("lua/client/a.lua"), file("lua/client/b.lua")],
	);
	let (_, mut lists) = lists_of(&data, &["whole"], CLIENT_HOSTING);
	assert!(lists.pass(Role::Client).is_empty());
	assert!(lists.demand.require("a").is_some());
	assert!(lists.demand.require("b").is_some());
}

#[test]
fn chunk_names_leave_the_leading_lua_folder_out() {
	let data = DataFolder::new("chunks");
	data.module(
		"chunky",
		"[lua]\nroots = [\"lua\", \"more\"]\n",
		&[file("lua/client/theme.lua"), file("more/client/extra.lua")],
	);
	let (_, lists) = lists_of(&data, &["chunky"], CLIENT_HOSTING);
	let chunks: BTreeMap<_, _> = lists
		.pass(Role::Client)
		.iter()
		.map(|e| (e.key.clone(), e.chunk.clone()))
		.collect();
	assert_eq!(chunks["theme.lua"], "pzr/chunky/client/theme.lua");
	assert_eq!(chunks["extra.lua"], "pzr/chunky/more/client/extra.lua");
}
