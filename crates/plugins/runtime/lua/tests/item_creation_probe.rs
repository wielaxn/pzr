//! The item creation probe (`tests/oracle/items/s1_item_creation.lua`) on our engine: every section runs, and the rows that the spec writes down as
//! measured (spec/sim/inventory-engine.md CR1 to CR8, SU4) come out as written. The stock's own rows are compared by
//! `python3 tests/oracle/items/check_s1.py --ours OUT`; this test needs only the install and the prepared surface list, and does nothing without them.

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ProbeFiles, ProbeHost, ProbeSet, SurfaceList};
use serde_json::Value as Json;

const SURFACE_LIST: &str = ".local/lua-api/surface.txt";

/// The lines of the probe set, parsed; none when the install or the surface list is missing.
fn run_probe(set: ProbeSet) -> Option<Vec<Json>> {
	let install = oracle_install().ok().filter(|path| path.join("media/lua/shared").is_dir())?;
	let list = repo_root().join(SURFACE_LIST);
	let surface = SurfaceList::read_file_or_empty(&list).ok().filter(|s| !s.classes.is_empty())?;
	let files =
		ProbeFiles::read(&ProbeFiles::folder_of(&repo_root()), set).expect("the probe files read");
	let host = ProbeHost::boot(&install, &surface).expect("the probe host boots");
	let run = host.run(&files.driver_source, &files.joined_source).expect("the probe runs");
	Some(run.lines.iter().map(|line| serde_json::from_str(line).expect("a JSON line")).collect())
}

fn rows<'a>(
	lines: &'a [Json],
	tag: &'a str,
) -> impl Iterator<Item = &'a Json> {
	lines.iter().filter(move |line| line["tag"] == tag)
}

#[test]
fn every_section_of_the_creation_probe_runs() {
	let Some(lines) = run_probe(ProbeSet::ItemCreation) else {
		return;
	};
	let failed: Vec<&Json> = rows(&lines, "section_error").collect();
	assert!(failed.is_empty(), "sections that failed: {failed:?}");
	assert_eq!(lines.last().map(|line| &line["kind"]), Some(&Json::from("end")));
}

#[test]
fn all_scripts_make_an_item_and_the_categories_count_as_measured() {
	let Some(lines) = run_probe(ProbeSet::ItemCreation) else {
		return;
	};
	let all = rows(&lines, "new.all").next().expect("the new.all row");
	assert_eq!(all["scripts"], 5092);
	assert_eq!(all["not_made"], 0);
	assert_eq!(
		all["by_category"],
		"AlarmClock=18,Animal=1,Clothing=1395,Container=308,Food=722,Item=1663,Key=6,Literature=559,Weapon=409,WeaponPart=11"
	);
}

#[test]
fn type_texts_make_the_items_of_cr1_and_cr2() {
	let Some(lines) = run_probe(ProbeSet::ItemCreation) else {
		return;
	};
	let made = |text: &str| {
		let row = rows(&lines, "new.form").find(|row| row["text"] == text).expect("a new.form row");
		(
			row["made"].as_str().unwrap_or_default().to_owned(),
			row["fluid"].as_str().unwrap_or_default().to_owned(),
		)
	};
	assert_eq!(made("Base.Apple").0, "Base.Apple");
	assert_eq!(made("Apple").0, "Base.Apple");
	assert_eq!(made("base.apple").0, "nil");
	assert_eq!(made("Base.WaterBottleEmpty"), ("Base.WaterBottle".to_owned(), "0".to_owned()));
	assert_eq!(made("Base.AppleEmpty").0, "nil");
	assert_eq!(made("Moveables.Moveable").0, "Base.Moveable");
	assert_eq!(made("").0, "nil");
}

#[test]
fn new_items_have_the_measured_defaults() {
	let Some(lines) = run_probe(ProbeSet::ItemCreation) else {
		return;
	};
	let common = |item: &str| {
		rows(&lines, "new.common")
			.find(|row| row["item"] == item)
			.expect("a new.common row")
			.clone()
	};
	let nails = common("Base.Nails");
	assert_eq!((nails["count"].as_i64(), nails["cond"].as_i64()), (Some(5), Some(10)));
	assert_eq!(common("Base.Generator")["cond"], 100);
	let apple = common("Base.Apple");
	assert_eq!(
		(apple["uses"].as_str(), apple["name"].as_str()),
		(Some("16"), Some("Apple (Fresh)"))
	);
	assert_eq!(common("Base.Bag_Schoolbag")["cantbeequipped"], "base:back");
	assert_eq!(
		common("Base.WaterBottle")["unequipped"].as_f64().map(|w| (w * 100.0).round()),
		Some(110.0)
	);
	let ids = rows(&lines, "new.ids").next().expect("the new.ids row");
	assert_eq!(
		(ids["duplicates"].as_i64(), ids["min_ok"].as_str(), ids["max_ok"].as_str()),
		(Some(0), Some("t"), Some("t"))
	);
}

#[test]
fn the_creation_hooks_run_and_the_draws_differ_from_item_to_item() {
	let Some(lines) = run_probe(ProbeSet::ItemCreation) else {
		return;
	};
	let hook = |item: &str| {
		rows(&lines, "hook.result")
			.find(|row| row["item"] == item)
			.expect("a hook.result row")
			.clone()
	};
	assert_eq!(hook("Base.Newspaper")["moddata_keys"], "collectibleKey");
	assert_eq!(hook("Base.Magazine")["moddata_keys"], "literatureTitle");
	assert_eq!(hook("Base.FishingRod")["moddata_keys"], "fishing_HookType,fishing_LineType");
	assert_eq!(hook("Base.Hat_GasMask")["moddata_keys"], "filterType,usedDelta");
	assert_eq!(hook("Base.BookCarpentry1")["pages"], "220");
	assert!(rows(&lines, "hook.result").all(|row| row["initialised"] == "true"));
	let distinct = |tag: &str, key: &str| {
		rows(&lines, tag).next().expect("a row")[key].as_i64().expect("a count")
	};
	assert!(distinct("rand.clothing_texture", "tints") >= 90);
	assert!(distinct("rand.idcard", "names") >= 55);
	assert!(distinct("rand.padlock", "keyids") >= 45);
}

#[test]
fn set_actual_weight_is_honoured_where_the_weight_is_stored() {
	let Some(lines) = run_probe(ProbeSet::Inventory) else {
		return;
	};
	let after = |item: &str| {
		rows(&lines, "weight.set").find(|row| row["item"] == item).expect("a weight.set row")["after"].as_f64()
	};
	assert_eq!(after("Base.Nails"), Some(7.0));
	assert_eq!(after("Base.Bag_Schoolbag"), Some(7.0));
	assert_eq!(after("Base.Tshirt_DefaultTEXTURE_TINT"), Some(7.0));
	assert_eq!(after("Base.Hammer"), Some(1.5));
	assert_eq!(after("Base.Plank"), Some(3.0));
	assert_eq!(after("Base.Apple").map(|w| (w * 100.0).round()), Some(20.0));
}
