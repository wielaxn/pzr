//! The creation functions of the item scripts (spec/sim/item-oncreate.md) on our engine: a few items of each family are made and their names, mod data
//! and fields read back. The full comparison with the stock's draws is `python3 tests/oracle/items/check_s1.py --probe s1_oncreate --ours OUT`; these
//! tests need the install and the prepared surface list, and do nothing without them.

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ProbeFiles, ProbeHost, ProbeSet, SurfaceList};
use serde_json::Value as Json;

const SURFACE_LIST: &str = ".local/lua-api/surface.txt";

/// The lines a probe source emits and the host's log, with the sandbox options set first; none when the install or the surface list is missing.
fn run_source(
	source: &str,
	sandbox: &[(&str, f64)],
) -> Option<(Vec<Json>, Vec<String>)> {
	let (host, files) = booted_host()?;
	for (name, value) in sandbox {
		host.set_sandbox_number(name, *value).expect("the option exists");
	}
	let run = host.run(&files.driver_source, source).expect("the probe runs");
	let lines = run.lines.iter().map(|line| serde_json::from_str(line).expect("JSON")).collect();
	Some((lines, run.log))
}

/// A booted probe host and the driver files; none when the install or the surface list is missing.
fn booted_host() -> Option<(ProbeHost, ProbeFiles)> {
	let install = oracle_install().ok().filter(|path| path.join("media/lua/shared").is_dir())?;
	let list = repo_root().join(SURFACE_LIST);
	let surface = SurfaceList::read_file_or_empty(&list).ok().filter(|s| !s.classes.is_empty())?;
	let files = ProbeFiles::read(&ProbeFiles::folder_of(&repo_root()), ProbeSet::Hooks)
		.expect("the driver");
	let host = ProbeHost::boot(&install, &surface).expect("the probe host boots");
	Some((host, files))
}

fn rows<'a>(
	lines: &'a [Json],
	tag: &'a str,
) -> impl Iterator<Item = &'a Json> {
	lines.iter().filter(move |line| line["tag"] == tag)
}

/// A Lua source that makes `count` items of `full_type` and emits one row of `tag` for each, with the fields the expression `fields` builds from `it`.
fn making(
	tag: &str,
	full_type: &str,
	count: u32,
	fields: &str,
) -> String {
	format!(
		"local ctx = ...\nfor i = 1, {count} do\n  local it = instanceItem(\"{full_type}\")\n  local row = {fields}\n  row.tag = \"{tag}\"\n  ctx.emit(row)\nend\n"
	)
}

#[test]
fn a_subject_book_takes_a_title_of_its_subjects_and_names_itself_after_it() {
	let source = making(
		"book",
		"Base.Book",
		20,
		"{name = it:getName(), title = it:getModData().literatureTitle}",
	);
	let Some((lines, log)) = run_source(&source, &[]) else {
		return;
	};
	assert!(!log.iter().any(|line| line.contains("creation function")), "{log:?}");
	for row in rows(&lines, "book") {
		let title = row["title"].as_str().expect("a title key");
		assert!(title.starts_with("IGUI_BookTitle_"), "{title}");
		assert!(row["name"].as_str().expect("a name").starts_with("Book: "), "{row}");
	}
}

#[test]
fn a_recipe_magazine_keeps_its_full_type_as_its_title() {
	let source =
		making("magazine", "Base.ArmorMag1", 3, "{title = it:getModData().literatureTitle}");
	let Some((lines, _)) = run_source(&source, &[]) else {
		return;
	};
	assert!(rows(&lines, "magazine").all(|row| row["title"] == "Base.ArmorMag1"));
}

#[test]
fn an_old_magazine_is_dated_before_the_start_year_and_a_new_one_in_it() {
	let old = making("old", "Base.Magazine", 300, "{title = it:getModData().literatureTitle}");
	let new = making("new", "Base.Magazine_New", 100, "{title = it:getModData().literatureTitle}");
	let Some((lines, _)) = run_source(&format!("{old}\n{new}"), &[]) else {
		return;
	};
	let date_of = |row: &Json| -> (i32, i32) {
		let parts: Vec<&str> = row["title"].as_str().expect("a title").rsplit('_').collect();
		(parts[0].parse().expect("a year"), parts[1].parse().expect("a month"))
	};
	for row in rows(&lines, "old") {
		let (year, month) = date_of(row);
		assert!((1970..=1992).contains(&year), "{row}");
		assert!((1..=12).contains(&month), "{row}");
	}
	for row in rows(&lines, "new") {
		let (year, month) = date_of(row);
		assert_eq!(year, 1993, "{row}");
		assert!((1..=7).contains(&month), "{row}");
	}
}

#[test]
fn the_start_year_option_moves_the_dates_and_the_clock_does_not() {
	let source =
		making("new", "Base.Magazine_New", 40, "{title = it:getModData().literatureTitle}");
	let Some((lines, _)) = run_source(&source, &[("StartYear", 3.0)]) else {
		return;
	};
	assert!(rows(&lines, "new").all(|row| row["title"].as_str().expect("title").contains("_1995")));
}

#[test]
fn the_fishing_functions_run_unchanged_and_the_slicing_test_follows_the_weight() {
	let source = "local ctx = ...\n\
		local fish = instanceItem(\"Base.BlackCrappie\")\n\
		ctx.emit({tag = \"fish\", name = fish:getName(), calories = fish:getCalories()})\n\
		for _, weight in ipairs({0.5, 0.6, 0.61, 0.7}) do\n\
		  fish:setActualWeight(weight)\n\
		  fish:setCustomWeight(true)\n\
		  ctx.emit({tag = \"cut\", weight = weight, answer = RecipeCodeOnTest.cutFish(fish, nil)})\n\
		end\n\
		local rod = instanceItem(\"Base.FishingRod\")\n\
		ctx.emit({tag = \"rod\", line = rod:getModData().fishing_LineType, hook = rod:getModData().fishing_HookType})\n\
		ctx.emit({tag = \"chum\", name = instanceItem(\"Base.Chum\"):getName()})\n";
	let Some((lines, log)) = run_source(source, &[]) else {
		return;
	};
	assert!(!log.iter().any(|line| line.contains("creation function")), "{log:?}");
	let answers: Vec<bool> = rows(&lines, "cut").map(|row| row["answer"] == true).collect();
	assert_eq!(answers, [false, false, true, true]);
	assert!(
		rows(&lines, "rod").all(|row| row["line"].as_str().is_some_and(|l| l.starts_with("Base.")))
	);
	assert_eq!(rows(&lines, "chum").next().expect("a chum row")["name"], "Chum Base");
	assert!(rows(&lines, "fish").next().expect("a fish row")["name"].as_str().is_some());
}

#[test]
fn the_shipped_lua_registers_the_name_lists_of_the_spec() {
	let Some((host, _)) = booted_host() else {
		return;
	};
	assert_eq!(host.survivor_name_counts(), (993, 1320, 3799));
}

#[test]
fn an_id_card_names_a_person_and_locks_itself_to_a_number() {
	let source = making(
		"card",
		"Base.IDcard_Female",
		30,
		"{name = it:getName(), locked = it:getLockedBy()}",
	);
	let Some((lines, _)) = run_source(&source, &[]) else {
		return;
	};
	for row in rows(&lines, "card") {
		assert!(row["name"].as_str().expect("a name").starts_with("ID Card: "), "{row}");
		let locked: u32 = row["locked"].as_str().expect("locked by").parse().expect("a number");
		assert!(locked < 1_000_000);
	}
}

#[test]
fn a_creation_function_that_names_no_function_does_nothing() {
	let source = making("plain", "Base.Apple", 2, "{name = it:getName()}");
	let Some((lines, log)) = run_source(&source, &[]) else {
		return;
	};
	assert_eq!(rows(&lines, "plain").count(), 2);
	assert!(!log.iter().any(|line| line.contains("creation function")));
}
