//! The manifest parser and validator (spec/mods/pzr-layout.md section 2; ledger `mods.pzr.manifest.001`): keys, refusals, warnings, the glob
//! rules of `[lua]` and the release gate.

use pz_modules::manifest::{LuaLoad, Mount, NodeName, OrderEntry, Part};
use pz_modules::{
	Glob, GlobError, LuaPlan, Manifest, ModuleFiles, Parsed, RefusalKind, Role, Warning,
	check_shipped_modules, parse_manifest, plan_lua,
};

const BASE: &str = "namespace = \"demo\"\nname = \"Demo\"\nversion = \"1.2.3\"\napi = 1\n";

fn manifest(extra: &str) -> Parsed {
	let text = format!("{BASE}{extra}");
	parse_manifest(&text, "demo").unwrap_or_else(|why| panic!("{text}\n-> refused: {why}"))
}

fn refusal(extra: &str) -> RefusalKind {
	let text = format!("{BASE}{extra}");
	match parse_manifest(&text, "demo") {
		Ok(_) => panic!("{text}\n-> was accepted"),
		Err(why) => why.kind,
	}
}

fn glob(pattern: &str) -> Glob {
	Glob::parse(pattern).unwrap_or_else(|why| panic!("{pattern}: {why}"))
}

fn plan_of(extra: &str, paths: &[&str]) -> (Manifest, LuaPlan, Vec<Warning>) {
	let parsed = manifest(extra);
	let planned = plan_lua(
		&parsed.manifest,
		&ModuleFiles::from_paths(paths.iter().copied()),
	);
	let mut warnings = parsed.warnings;
	warnings.extend(planned.warnings);
	(parsed.manifest, planned.plan, warnings)
}

fn files(plan: &LuaPlan, role: Role) -> Vec<String> {
	plan.run_list(role).map(|f| f.file.clone()).collect()
}

// ---- the keys of the table in PM2.2 ----

#[test]
fn a_manifest_that_says_nothing_about_vanilla_loads_with_no_warning() {
	let parsed = manifest("");
	assert_eq!(parsed.manifest.namespace, "demo");
	assert_eq!(parsed.manifest.name, "Demo");
	assert_eq!(parsed.manifest.version.to_string(), "1.2.3");
	assert!(parsed.manifest.conflicts.is_empty());
	assert!(parsed.manifest.only_with.is_none());
	assert!(parsed.manifest.vanilla_dependency().is_none());
	assert!(!parsed.manifest.is_standalone_game());
	assert!(parsed.warnings.is_empty());
}

#[test]
fn conflicts_with_vanilla_marks_a_standalone_game_module() {
	let parsed = manifest("conflicts = [\"vanilla\", \"other\"]\n");
	assert!(parsed.manifest.is_standalone_game());
	assert_eq!(parsed.manifest.conflicts, ["vanilla", "other"]);
	assert!(parsed.warnings.is_empty());
}

#[test]
fn only_with_loads_with_the_discouraged_whitelist_warning() {
	let parsed = manifest("only_with = [\"vanilla\", \"helper\"]\n");
	assert_eq!(
		parsed.manifest.only_with.as_deref(),
		Some(&["vanilla".to_owned(), "helper".to_owned()][..])
	);
	assert_eq!(parsed.warnings, [Warning::OnlyWith]);
	assert!(parsed.warnings[0].to_string().contains("prefer conflicts"));
}

#[test]
fn a_dependency_on_vanilla_has_a_mount_and_a_requirement() {
	let parsed = manifest(
		"[dependencies]\nvanilla = { version = \">=42.20, <43\", mount = \"data\" }\nhelper = \"^1.2\"\n",
	);
	let vanilla = parsed
		.manifest
		.vanilla_dependency()
		.expect("a dependency on vanilla");
	assert_eq!(vanilla.mount, Mount::Data);
	assert!(
		vanilla
			.requirement
			.matches(&semver::Version::new(42, 22, 0))
	);
	assert!(!vanilla.requirement.matches(&semver::Version::new(43, 0, 0)));
	let helper = &parsed
		.manifest
		.dependencies
		.iter()
		.find(|d| d.namespace == "helper")
		.unwrap();
	assert_eq!(helper.mount, Mount::Game);
}

#[test]
fn a_plain_vanilla_requirement_mounts_the_game() {
	let parsed = manifest("[dependencies]\nvanilla = \"*\"\n");
	assert_eq!(
		parsed.manifest.vanilla_dependency().unwrap().mount,
		Mount::Game
	);
}

#[test]
fn a_bad_mount_refuses_the_module() {
	assert_eq!(
		refusal("[dependencies]\nvanilla = { version = \"*\", mount = \"half\" }\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn a_mount_on_another_module_refuses_the_module() {
	assert_eq!(
		refusal("[dependencies]\nhelper = { version = \"*\", mount = \"data\" }\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn optional_dependencies_are_a_list_and_only_order() {
	let parsed = manifest("[dependencies]\noptional = [\"nice\", \"vanilla\"]\n");
	assert_eq!(parsed.manifest.optional_dependencies, ["nice", "vanilla"]);
	assert!(parsed.manifest.dependencies.is_empty());
}

#[test]
fn a_bad_version_requirement_refuses_the_module() {
	assert_eq!(
		refusal("[dependencies]\nhelper = \"not a version\"\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn order_names_are_namespaces_vanilla_or_workshop_mods() {
	let parsed =
		manifest("[order]\nbefore = [\"vanilla\"]\nafter = [\"mod:SomeId\", \"helper\"]\n");
	assert_eq!(parsed.manifest.order.before, [NodeName::Vanilla]);
	assert_eq!(
		parsed.manifest.order.after,
		[
			NodeName::Mod("SomeId".to_owned()),
			NodeName::Module("helper".to_owned())
		]
	);
	assert_eq!(
		refusal("[order]\nbefore = [\"Not A Namespace\"]\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn load_times_are_always_debug_demand_and_fallback() {
	use pz_modules::manifest::LoadWhen;
	assert_eq!(manifest("").manifest.load_when, LoadWhen::Always);
	assert_eq!(
		manifest("[load]\nwhen = \"debug\"\n").manifest.load_when,
		LoadWhen::Debug
	);
	assert_eq!(
		manifest("[load]\nwhen = \"demand\"\n").manifest.load_when,
		LoadWhen::Demand
	);
	assert_eq!(
		manifest("[load]\nwhen = \"fallback\"\n").manifest.load_when,
		LoadWhen::Fallback
	);
	assert_eq!(
		manifest("requires_debug = true\n").manifest.load_when,
		LoadWhen::Debug
	);
	assert_eq!(
		refusal("[load]\nwhen = \"sometimes\"\n"),
		RefusalKind::BadValue
	);
	assert_eq!(
		refusal("requires_debug = true\n[load]\nwhen = \"fallback\"\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn the_namespace_must_equal_the_folder_name() {
	let text = BASE.to_owned();
	let why = parse_manifest(&text, "renamed_copy").unwrap_err();
	assert_eq!(why.kind, RefusalKind::FolderMismatch);
}

#[test]
fn a_namespace_is_a_to_z_digits_and_underscore_of_two_to_thirty_two_characters() {
	for bad in ["A_b", "a", "1ab", "a-b", &"a".repeat(33)] {
		let text = BASE.replace("\"demo\"", &format!("\"{bad}\""));
		let why = parse_manifest(&text, bad).unwrap_err();
		assert_eq!(why.kind, RefusalKind::BadNamespace, "{bad}");
	}
	for good in ["ab", "a_1", &"a".repeat(32)] {
		let text = BASE.replace("\"demo\"", &format!("\"{good}\""));
		assert!(parse_manifest(&text, good).is_ok(), "{good}");
	}
}

#[test]
fn reserved_namespaces_are_refused() {
	for reserved in ["pzr", "engine", "core", "lua", "game", "std"] {
		let text = BASE.replace("\"demo\"", &format!("\"{reserved}\""));
		let why = parse_manifest(&text, reserved).unwrap_err();
		assert_eq!(why.kind, RefusalKind::ReservedNamespace, "{reserved}");
	}
}

#[test]
fn vanilla_is_reserved_for_the_shim_alone() {
	let plain = BASE.replace("\"demo\"", "\"vanilla\"");
	assert_eq!(
		parse_manifest(&plain, "vanilla").unwrap_err().kind,
		RefusalKind::ReservedNamespace
	);
	let shim = "namespace = \"vanilla\"\nname = \"Project Zomboid\"\nversion = \"1\"\napi = 1\nkind = \"vanilla-shim\"\n[shim]\npointer = \"install.toml\"\n";
	assert!(parse_manifest(shim, "vanilla").is_ok());
	assert_eq!(
		refusal("kind = \"vanilla-shim\"\n"),
		RefusalKind::ReservedNamespace
	);
}

#[test]
fn a_missing_required_key_refuses_the_module() {
	for key in ["namespace", "name", "version", "api"] {
		let text: String = BASE
			.lines()
			.filter(|l| !l.starts_with(key))
			.map(|l| format!("{l}\n"))
			.collect();
		let why = parse_manifest(&text, "demo").unwrap_err();
		assert_eq!(why.kind, RefusalKind::MissingKey, "{key}");
	}
}

#[test]
fn a_value_of_the_wrong_type_refuses_the_module() {
	let text = BASE.replace("api = 1", "api = \"one\"");
	assert_eq!(
		parse_manifest(&text, "demo").unwrap_err().kind,
		RefusalKind::WrongType
	);
	assert_eq!(refusal("conflicts = \"other\"\n"), RefusalKind::WrongType);
	assert_eq!(refusal("[lua]\norder = [1]\n"), RefusalKind::WrongType);
}

#[test]
fn a_syntax_error_refuses_the_module_and_names_the_line() {
	let why = parse_manifest("namespace = \"demo\"\nname = \n", "demo").unwrap_err();
	assert_eq!(why.kind, RefusalKind::Syntax);
	assert!(why.message.contains("line 2"), "{}", why.message);
}

#[test]
fn the_api_level_must_be_one_the_engine_accepts() {
	let newer = BASE.replace("api = 1", "api = 2");
	let why = parse_manifest(&newer, "demo").unwrap_err();
	assert_eq!(why.kind, RefusalKind::ApiTooNew);
	assert!(why.message.contains("newer engine"));
	let zero = BASE.replace("api = 1", "api = 0");
	assert_eq!(
		parse_manifest(&zero, "demo").unwrap_err().kind,
		RefusalKind::BadValue
	);
}

#[test]
fn the_version_is_major_minor_patch() {
	for bad in ["1", "1.2", "one"] {
		let text = BASE.replace("1.2.3", bad);
		assert_eq!(
			parse_manifest(&text, "demo").unwrap_err().kind,
			RefusalKind::BadValue,
			"{bad}"
		);
	}
}

#[test]
fn the_name_is_at_most_sixty_characters() {
	let long = BASE.replace("\"Demo\"", &format!("\"{}\"", "n".repeat(61)));
	assert_eq!(
		parse_manifest(&long, "demo").unwrap_err().kind,
		RefusalKind::BadValue
	);
	let fits = BASE.replace("\"Demo\"", &format!("\"{}\"", "n".repeat(60)));
	assert!(parse_manifest(&fits, "demo").is_ok());
}

#[test]
fn unknown_keys_and_tables_warn_and_are_ignored() {
	let parsed = manifest("colour = \"red\"\n[sparkle]\nlevel = 3\n[lua]\nspeed = 9\n");
	let paths: Vec<String> = parsed
		.warnings
		.iter()
		.filter_map(|w| match w {
			Warning::UnknownKey { path } => Some(path.clone()),
			_ => None,
		})
		.collect();
	assert!(paths.contains(&"colour".to_owned()));
	assert!(paths.contains(&"sparkle".to_owned()));
	assert!(paths.contains(&"lua.speed".to_owned()));
}

#[test]
fn a_wasm_entry_is_read_and_refused_with_the_engines_words() {
	let why = parse_manifest(
		&format!("{BASE}structure = 1\npatch = 4\n[wasm]\nmodule = \"x.wasm\"\n"),
		"demo",
	)
	.unwrap_err();
	assert_eq!(why.kind, RefusalKind::WasmEntry);
	assert_eq!(
		why.message,
		"wasm entry points are not supported by this engine build"
	);
	assert_eq!(refusal("structure = \"one\"\n"), RefusalKind::WrongType);
	assert_eq!(refusal("structure = -1\n"), RefusalKind::BadValue);
}

#[test]
fn replaced_parts_are_the_known_ones_and_a_plugin_part_needs_wasm() {
	let parsed = manifest(
		"[replaces]\nparts = [\"menu.fallback\", \"ui.theme\"]\nrequired = true\n[lua]\nmenu = \"lua/client/menu.lua\"\n",
	);
	let replaces = parsed.manifest.replaces.unwrap();
	assert_eq!(replaces.parts, [Part::MenuFallback, Part::UiTheme]);
	assert!(replaces.required);
	assert_eq!(
		refusal("[replaces]\nparts = [\"world.builder\"]\n"),
		RefusalKind::BadValue
	);
	assert_eq!(
		refusal("[replaces]\nparts = [\"plugin.light\"]\n"),
		RefusalKind::WasmEntry
	);
}

#[test]
fn a_menu_entry_file_needs_a_replaced_menu_part() {
	assert_eq!(
		refusal("[lua]\nmenu = \"lua/client/menu.lua\"\n"),
		RefusalKind::BadValue
	);
	assert_eq!(
		refusal("[replaces]\nparts = [\"ui.theme\"]\n[lua]\nlauncher = \"lua/client/l.lua\"\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn options_have_a_kind_a_default_and_a_label() {
	let parsed = manifest(
		"[options]\nshow = { kind = \"bool\", default = true, label = \"Show\" }\nsize = { kind = \"number\", default = 3 }\nmode = { kind = \"choice\", default = \"b\", choices = [\"a\", \"b\"] }\n",
	);
	assert_eq!(parsed.manifest.options.len(), 3);
	assert_eq!(
		refusal("[options]\nshow = { kind = \"bool\", default = \"yes\" }\n"),
		RefusalKind::WrongType
	);
	assert_eq!(
		refusal("[options]\nshow = { kind = \"colour\", default = 1 }\n"),
		RefusalKind::BadValue
	);
	assert_eq!(
		refusal("[options]\nmode = { kind = \"choice\", default = \"z\", choices = [\"a\"] }\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn content_folders_stay_inside_the_module() {
	let parsed = manifest("[content]\nmedia = \"media\"\nassets = \"assets\"\n");
	assert_eq!(parsed.manifest.content.media.as_deref(), Some("media"));
	assert_eq!(
		refusal("[content]\nmedia = \"../elsewhere\"\n"),
		RefusalKind::BadValue
	);
	assert_eq!(
		refusal("[content]\nmedia = \"/etc\"\n"),
		RefusalKind::BadValue
	);
}

#[test]
fn overrides_name_a_module_and_exact_relative_paths() {
	let parsed =
		manifest("[overrides]\nvanilla = [\"lua/shared/a.lua\"]\nhelper = [\"scripts/x.txt\"]\n");
	assert_eq!(parsed.manifest.overrides["vanilla"], ["lua/shared/a.lua"]);
	assert_eq!(
		refusal("[overrides]\nvanilla = [\"../a.lua\"]\n"),
		RefusalKind::BadValue
	);
}

// ---- the glob syntax of PM2.7 ----

#[test]
fn a_star_stays_inside_one_folder() {
	let g = glob("lua/client/*.lua");
	assert!(g.matches("lua/client/a.lua"));
	assert!(!g.matches("lua/client/deep/a.lua"));
	assert!(!g.matches("lua/server/a.lua"));
}

#[test]
fn a_double_star_crosses_folders_and_may_match_none() {
	let g = glob("lua/**/a.lua");
	assert!(g.matches("lua/a.lua"), "no folder between");
	assert!(g.matches("lua/x/a.lua"));
	assert!(g.matches("lua/x/y/z/a.lua"));
	assert!(!g.matches("other/a.lua"));
	assert!(glob("**/*.lua").matches("one.lua"));
	assert!(glob("lua/**").matches("lua/x/y.lua"));
}

#[test]
fn a_question_mark_is_one_character_but_not_a_separator() {
	let g = glob("lua/client/a?.lua");
	assert!(g.matches("lua/client/ab.lua"));
	assert!(!g.matches("lua/client/a.lua"));
	assert!(!g.matches("lua/client/abc.lua"));
	assert!(!glob("a?b").matches("a/b"));
}

#[test]
fn a_class_matches_one_of_its_characters_or_a_range() {
	let g = glob("t[a-c]st.lua");
	assert!(g.matches("tast.lua"));
	assert!(g.matches("tcst.lua"));
	assert!(!g.matches("tdst.lua"));
	assert!(glob("t[xyz]").matches("ty"));
}

#[test]
fn a_negated_class_matches_anything_else() {
	let g = glob("t[!a]st.lua");
	assert!(g.matches("tbst.lua"));
	assert!(!g.matches("tast.lua"));
}

#[test]
fn matching_ignores_ascii_case_in_the_pattern_and_the_path() {
	assert!(glob("Lua/Client/*.LUA").matches("lua/client/Theme.lua"));
	assert!(glob("t[A-C]st").matches("tbst"));
}

#[test]
fn a_pattern_with_a_syntax_error_is_refused() {
	assert_eq!(
		Glob::parse("a**b").unwrap_err(),
		GlobError::DoubleStarInSegment
	);
	assert_eq!(
		Glob::parse("lua/../x.lua").unwrap_err(),
		GlobError::ParentSegment
	);
	assert_eq!(Glob::parse("/etc/x.lua").unwrap_err(), GlobError::Absolute);
	assert_eq!(Glob::parse("C:/x.lua").unwrap_err(), GlobError::Absolute);
	assert_eq!(Glob::parse("a[].lua").unwrap_err(), GlobError::EmptyClass);
	assert_eq!(Glob::parse("a[!].lua").unwrap_err(), GlobError::EmptyClass);
	assert_eq!(
		Glob::parse("a[bc.lua").unwrap_err(),
		GlobError::UnclosedClass
	);
	assert_eq!(
		Glob::parse("a[c-a]").unwrap_err(),
		GlobError::BackwardsRange
	);
	assert_eq!(Glob::parse("").unwrap_err(), GlobError::Empty);
	assert_eq!(Glob::parse("a//b").unwrap_err(), GlobError::EmptySegment);
	for pattern in ["a**b", "../x", "/abs", "x[]"] {
		let text = format!("{BASE}[lua]\nexclude = [\"{pattern}\"]\n");
		assert_eq!(
			parse_manifest(&text, "demo").unwrap_err().kind,
			RefusalKind::BadGlob,
			"{pattern}"
		);
	}
}

#[test]
fn only_lua_files_are_ever_matched_for_lua() {
	let (_, plan, _) = plan_of(
		"[lua]\ninclude = { client = [\"extra/**\"] }\n",
		&["extra/a.lua", "extra/readme.txt", "extra/b.LUA"],
	);
	let client = files(&plan, Role::Client);
	assert_eq!(client, ["extra/a.lua", "extra/b.LUA"]);
}

// ---- the [lua] table and the warnings of PM2.7 ----

#[test]
fn a_module_with_no_lua_section_finds_its_lua_by_folder_and_warns_of_nothing() {
	let paths = [
		"module.toml",
		"lua/shared/a.lua",
		"lua/client/ui/b.lua",
		"lua/client/a.lua",
		"lua/server/s.lua",
		"lua/stray.lua",
		"lua/client/readme.txt",
	];
	let (manifest, plan, warnings) = plan_of("", &paths);
	assert!(warnings.is_empty(), "{warnings:?}");
	assert_eq!(manifest.lua.roots, ["lua"]);
	assert_eq!(files(&plan, Role::Shared), ["lua/shared/a.lua"]);
	assert_eq!(
		files(&plan, Role::Client),
		["lua/client/a.lua", "lua/client/ui/b.lua"]
	);
	assert_eq!(files(&plan, Role::Server), ["lua/server/s.lua"]);
}

#[test]
fn a_module_with_no_lua_at_all_warns_of_nothing() {
	let (_, plan, warnings) = plan_of("", &["module.toml", "media/scripts/x.txt"]);
	assert!(warnings.is_empty());
	assert_eq!(plan.all().count(), 0);
}

#[test]
fn an_order_entry_that_matches_nothing_warns() {
	let (_, _, warnings) = plan_of(
		"[lua]\norder = [\"lua/client/gone.lua\", \"...\"]\n",
		&["lua/client/a.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::MatchesNothing {
			section: "order",
			pattern: "lua/client/gone.lua".to_owned()
		}]
	);
}

#[test]
fn an_include_entry_that_matches_nothing_warns() {
	let (_, _, warnings) = plan_of(
		"[lua]\ninclude = { shared = [\"extra/*.lua\"] }\n",
		&["lua/shared/a.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::MatchesNothing {
			section: "include",
			pattern: "extra/*.lua".to_owned()
		}]
	);
}

#[test]
fn an_exclude_entry_that_matches_nothing_warns() {
	let (_, _, warnings) = plan_of(
		"[lua]\nexclude = [\"**/test_*.lua\"]\n",
		&["lua/shared/a.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::MatchesNothing {
			section: "exclude",
			pattern: "**/test_*.lua".to_owned()
		}]
	);
}

#[test]
fn a_demand_entry_that_matches_nothing_warns() {
	let (_, _, warnings) = plan_of(
		"[lua]\ndemand = [\"lua/client/lazy.lua\"]\n",
		&["lua/client/a.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::MatchesNothing {
			section: "demand",
			pattern: "lua/client/lazy.lua".to_owned()
		}]
	);
}

#[test]
fn a_listed_root_folder_that_does_not_exist_warns() {
	let (_, _, warnings) = plan_of(
		"[lua]\nroots = [\"lua\", \"extra/lua\"]\n",
		&["lua/client/a.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::MatchesNothing {
			section: "roots",
			pattern: "extra/lua".to_owned()
		}]
	);
}

#[test]
fn a_file_that_is_both_ordered_and_excluded_warns_and_the_exclude_wins() {
	let (_, plan, warnings) = plan_of(
		"[lua]\norder = [\"lua/client/b.lua\", \"...\"]\nexclude = [\"lua/client/b.lua\"]\n",
		&["lua/client/a.lua", "lua/client/b.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::OrderedAndExcluded {
			file: "lua/client/b.lua".to_owned()
		}]
	);
	assert_eq!(files(&plan, Role::Client), ["lua/client/a.lua"]);
}

#[test]
fn a_second_marker_warns_and_is_ignored() {
	let (manifest, _, warnings) = plan_of(
		"[lua]\norder = [\"lua/client/b.lua\", \"...\", \"...\"]\n",
		&["lua/client/a.lua", "lua/client/b.lua"],
	);
	assert_eq!(warnings, [Warning::SecondMarker]);
	let markers = manifest
		.lua
		.order
		.iter()
		.filter(|e| matches!(e, OrderEntry::Marker))
		.count();
	assert_eq!(markers, 1);
}

#[test]
fn a_file_that_is_both_ordered_and_on_demand_warns() {
	let (_, plan, warnings) = plan_of(
		"[lua]\norder = [\"lua/client/b.lua\", \"...\"]\ndemand = [\"lua/client/b.lua\"]\n",
		&["lua/client/a.lua", "lua/client/b.lua"],
	);
	assert_eq!(
		warnings,
		[Warning::OrderedAndOnDemand {
			file: "lua/client/b.lua".to_owned()
		}]
	);
	assert_eq!(files(&plan, Role::Client), ["lua/client/a.lua"]);
	assert_eq!(plan.demand_list(Role::Client).count(), 1);
}

#[test]
fn load_demand_makes_every_file_on_demand_and_order_warns_about_each_it_names() {
	let (manifest, plan, warnings) = plan_of(
		"[lua]\nload = \"demand\"\norder = [\"lua/client/a.lua\", \"...\"]\n",
		&["lua/client/a.lua", "lua/client/b.lua"],
	);
	assert_eq!(manifest.lua.load, LuaLoad::Demand);
	assert_eq!(plan.run_list(Role::Client).count(), 0);
	assert_eq!(plan.demand_list(Role::Client).count(), 2);
	assert_eq!(
		warnings,
		[Warning::OrderedAndOnDemand {
			file: "lua/client/a.lua".to_owned()
		}]
	);
}

#[test]
fn order_puts_named_files_first_and_last_around_the_marker() {
	let (_, plan, warnings) = plan_of(
		"[lua]\norder = [\"lua/client/theme.lua\", \"lua/client/text.lua\", \"...\", \"lua/client/last.lua\"]\n",
		&[
			"lua/client/a.lua",
			"lua/client/last.lua",
			"lua/client/text.lua",
			"lua/client/theme.lua",
			"lua/client/z.lua",
		],
	);
	assert!(warnings.is_empty(), "{warnings:?}");
	assert_eq!(
		files(&plan, Role::Client),
		[
			"lua/client/theme.lua",
			"lua/client/text.lua",
			"lua/client/a.lua",
			"lua/client/z.lua",
			"lua/client/last.lua"
		]
	);
}

#[test]
fn without_a_marker_the_ordered_files_come_first() {
	let (_, plan, _) = plan_of(
		"[lua]\norder = [\"lua/client/z.lua\"]\n",
		&["lua/client/a.lua", "lua/client/z.lua"],
	);
	assert_eq!(
		files(&plan, Role::Client),
		["lua/client/z.lua", "lua/client/a.lua"]
	);
}

#[test]
fn a_file_matched_by_several_entries_runs_at_its_first_entry() {
	let (_, plan, _) = plan_of(
		"[lua]\norder = [\"lua/client/b.lua\", \"lua/client/*.lua\", \"...\"]\n",
		&["lua/client/a.lua", "lua/client/b.lua", "lua/client/c.lua"],
	);
	assert_eq!(
		files(&plan, Role::Client),
		["lua/client/b.lua", "lua/client/a.lua", "lua/client/c.lua"]
	);
}

#[test]
fn an_order_entry_never_moves_a_file_into_another_role() {
	let (_, plan, _) = plan_of(
		"[lua]\norder = [\"**/x.lua\", \"...\"]\n",
		&["lua/client/a.lua", "lua/client/x.lua", "lua/server/x.lua"],
	);
	assert_eq!(
		files(&plan, Role::Client),
		["lua/client/x.lua", "lua/client/a.lua"]
	);
	assert_eq!(files(&plan, Role::Server), ["lua/server/x.lua"]);
}

#[test]
fn include_adds_files_outside_the_roots_after_the_root_files_in_the_role_of_its_key() {
	let (_, plan, warnings) = plan_of(
		"[lua]\ninclude = { client = [\"extra/*.lua\"] }\n",
		&["lua/client/a.lua", "extra/e.lua"],
	);
	assert!(warnings.is_empty());
	assert_eq!(
		files(&plan, Role::Client),
		["lua/client/a.lua", "extra/e.lua"]
	);
	assert_eq!(plan.run_list(Role::Shared).count(), 0);
}

#[test]
fn exclude_removes_files_and_roots_add_laid_out_folders() {
	let (_, plan, warnings) = plan_of(
		"[lua]\nroots = [\"lua\", \"more\"]\nexclude = [\"**/test_*.lua\"]\n",
		&[
			"lua/shared/a.lua",
			"lua/shared/test_a.lua",
			"more/shared/b.lua",
		],
	);
	assert!(warnings.is_empty(), "{warnings:?}");
	assert_eq!(
		files(&plan, Role::Shared),
		["lua/shared/a.lua", "more/shared/b.lua"]
	);
}

#[test]
fn a_later_root_replaces_the_file_of_an_earlier_one_at_the_same_path() {
	let (_, plan, _) = plan_of(
		"[lua]\nroots = [\"lua\", \"more\"]\n",
		&["lua/shared/a.lua", "lua/shared/b.lua", "more/shared/a.lua"],
	);
	assert_eq!(
		files(&plan, Role::Shared),
		["more/shared/a.lua", "lua/shared/b.lua"]
	);
}

#[test]
fn demand_globs_take_files_out_of_the_run_list() {
	let (_, plan, _) = plan_of(
		"[lua]\ndemand = [\"lua/client/lazy/**\"]\n",
		&["lua/client/a.lua", "lua/client/lazy/b.lua"],
	);
	assert_eq!(files(&plan, Role::Client), ["lua/client/a.lua"]);
	let waiting: Vec<_> = plan
		.demand_list(Role::Client)
		.map(|f| f.key.clone())
		.collect();
	assert_eq!(waiting, ["lazy/b.lua"]);
}

// ---- the release gate ----

fn shipped_folder(name: &str, module_toml: &str, lua_files: &[&str]) -> std::path::PathBuf {
	static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
	let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	let root = std::env::temp_dir().join(format!(
		"pz-modules-gate-{name}-{}-{call}",
		std::process::id()
	));
	let _ = std::fs::remove_dir_all(&root);
	let folder = root.join("demo");
	std::fs::create_dir_all(&folder).unwrap();
	std::fs::write(folder.join("module.toml"), module_toml).unwrap();
	for file in lua_files {
		let path = folder.join(file);
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, "-- x\n").unwrap();
	}
	root
}

#[test]
fn the_release_gate_passes_a_clean_module() {
	let root = shipped_folder("clean", BASE, &["lua/client/a.lua"]);
	assert_eq!(check_shipped_modules(&root), Vec::<String>::new());
}

#[test]
fn the_release_gate_fails_on_any_warning_of_a_shipped_module() {
	let root = shipped_folder(
		"warn",
		&format!("{BASE}[lua]\norder = [\"lua/client/gone.lua\"]\n"),
		&["lua/client/a.lua"],
	);
	let problems = check_shipped_modules(&root);
	assert_eq!(problems.len(), 1);
	assert!(problems[0].contains("matches no file"), "{problems:?}");
}

#[test]
fn the_release_gate_fails_on_a_refused_module_and_on_the_only_with_warning() {
	let root = shipped_folder("refused", &BASE.replace("api = 1", "api = 9"), &[]);
	assert!(check_shipped_modules(&root)[0].contains("refused"));
	let root = shipped_folder(
		"onlywith",
		&format!("{BASE}only_with = [\"vanilla\"]\n"),
		&[],
	);
	assert!(check_shipped_modules(&root)[0].contains("only_with"));
}
