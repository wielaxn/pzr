//! The container probe (`tests/oracle/items/s1_container_ops.lua`) on our engine: the rows that the spec writes down as measured
//! (spec/sim/inventory-engine.md CO1 to CO6, CO9 to CO12) come out as written. The stock's own rows are compared by
//! `python3 tests/oracle/items/check_s1.py --ours OUT`; this test needs only the install and the prepared surface list, and does nothing without them.

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ProbeFiles, ProbeHost, SurfaceList};
use serde_json::Value as Json;

const SURFACE_LIST: &str = ".local/lua-api/surface.txt";
const PROBE_FILE: &str = "s1_container_ops.lua";

/// The lines of the container probe, parsed; none when the install or the surface list is missing.
fn run_probe() -> Option<Vec<Json>> {
	let install = oracle_install().ok().filter(|path| path.join("media/lua/shared").is_dir())?;
	let list = repo_root().join(SURFACE_LIST);
	let surface = SurfaceList::read_file_or_empty(&list).ok().filter(|s| !s.classes.is_empty())?;
	let files = ProbeFiles::read_named(&ProbeFiles::folder_of(&repo_root()), &[PROBE_FILE])
		.expect("the probe file reads");
	let host = ProbeHost::boot(&install, &surface).expect("the probe host boots");
	let run = host.run(&files.driver_source, &files.joined_source).expect("the probe runs");
	Some(run.lines.iter().map(|line| serde_json::from_str(line).expect("a JSON line")).collect())
}

fn row<'a>(
	lines: &'a [Json],
	tag: &str,
) -> &'a Json {
	lines.iter().find(|line| line["tag"] == tag).unwrap_or_else(|| panic!("no row {tag}"))
}

#[test]
fn adding_by_text_makes_the_item_or_nothing() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(row(&lines, "add.byfull")["v"], "Base.Apple n=1");
	assert_eq!(row(&lines, "add.byshort")["v"], "Base.Apple n=2");
	for refused in ["add.lowercase", "add.unknown", "add.nil", "add.emptytext", "add.emptysuffix"] {
		assert_eq!(row(&lines, refused)["v"], "nil n=2", "{refused}");
	}
}

#[test]
fn adding_an_item_object_moves_it_and_refuses_a_bag_into_itself() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(row(&lines, "obj.addtwice")["n"], 1);
	let moved = row(&lines, "obj.move");
	assert_eq!(
		(moved["na"].as_i64(), moved["nb"].as_i64(), moved["in_b"].as_str()),
		(Some(0), Some(1), Some("t"))
	);
	assert_eq!(row(&lines, "obj.addbagintoself")["v"], "nil n=0");
	assert_eq!(row(&lines, "obj.addancestorintochild")["v"], "nil n=0");
	let nesting = row(&lines, "obj.nesting");
	assert_eq!(
		(nesting["inside"].as_str(), nesting["contains_recursive"].as_str()),
		(Some("f"), Some("t"))
	);
}

#[test]
fn removal_by_type_text_takes_a_use_and_leaves_the_item_listed_without_a_link() {
	let Some(lines) = run_probe() else {
		return;
	};
	let candle = row(&lines, "rem.drainable_by_type");
	assert_eq!(
		(candle["uses_before"].as_i64(), candle["uses_after"].as_i64()),
		(Some(333), Some(332))
	);
	assert_eq!(
		(candle["still_listed"].as_str(), candle["container_link"].as_str()),
		(Some("t"), Some("nil"))
	);
	let by_text = row(&lines, "rem.bytext.Remove")["state"].as_str().unwrap_or_default().to_owned();
	assert!(by_text.starts_with("Base.Apple:14:t:false Base.Candle:332:t:false"), "{by_text}");
	let one_of =
		row(&lines, "rem.bytext.RemoveOneOf")["state"].as_str().unwrap_or_default().to_owned();
	assert!(one_of.starts_with("Base.Apple:14:t:true Base.Candle:332:t:true"), "{one_of}");
}

#[test]
fn food_is_aged_in_the_container_it_leaves() {
	let Some(lines) = run_probe() else {
		return;
	};
	let age = |tag: &str| row(&lines, tag)["age"].as_str().unwrap_or_default().to_owned();
	assert_eq!(age("age.untouched"), "0.0000");
	assert_eq!(age("age.after_remove_from_box"), "1.0000");
	assert_eq!(age("age.moved_box_to_fridge"), "1.0000");
	assert_eq!(age("age.removed_from_fridge_two_days"), "1.4000");
	assert_eq!(age("age.item_waited_loose_then_added"), "0.0000");
}

#[test]
fn the_constructors_and_the_flags_start_as_measured() {
	let Some(lines) = run_probe() else {
		return;
	};
	let fresh = row(&lines, "flags.fresh");
	assert_eq!(
		(fresh["drawDirty"].as_str(), fresh["dirty"].as_str(), fresh["cap"].as_i64()),
		(Some("t"), Some("t"), Some(50))
	);
	assert_eq!(row(&lines, "flags.afterremove")["dirty"], "t");
	let floor = row(&lines, "ctor.floor");
	assert_eq!(
		(floor["type"].as_str(), floor["cap"].as_i64(), floor["explored"].as_str()),
		(Some("floor"), Some(50), Some("f"))
	);
	let kitchen = row(&lines, "ctor.named");
	assert_eq!(
		(
			kitchen["type"].as_str(),
			kitchen["parent_is_player"].as_str(),
			kitchen["square"].as_str()
		),
		(Some("kitchen"), Some("t"), Some("t"))
	);
}
