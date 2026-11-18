//! The shared order function against the measured mod rules (spec/mods/pzr-layout.md PM3.2; `spec/mods/load-rules.md` E-R1, E-R2, V-R1, A-R1): for
//! the 17 batches of the stock server run on the 233 installed workshop items (4,692 mod rows), the enabled list, the version folder, the id and the
//! availability of the mod manager equal the stock's, and the module loader's one list with no module and no soft edge returns the same mods in the
//! same order behind `vanilla`: 0 differences. This is the engine side of the harness `mods_load_baseline`.
//!
//! It reads the stock's goldens (`.local/golden/mods_load/batches`) and the workshop folder, which are not in the repository; without them the test
//! says so and passes nothing it did not check.
//!
//! The workshop folder is the live one: some items were updated after the stock's golden was recorded (2026-11-05), so a mod's version folder or
//! `versionMax` can differ from the golden for reasons that are not ours. The independent reference reader of the harness
//! (`tools/parity/mods_load_baseline/compare.py --self-test`, written from the spec in Python) reads the same folders; the test requires that our
//! rows differ from the golden exactly as many times as the reference reader's do (0 on an unchanged corpus), and that the loader's list equals the
//! mod manager's list in every batch.

#![cfg(unix)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_content::mods::world::ModWorld;
use pz_modules::{Session, SessionInputs, VanillaState, WorkshopMod, discover};

const ORACLE_MOD: &str = "pzr_oracle";
const END_MARKER: &str = "end-marker";

/// The golden's row of one mod folder: `None` when the stock found no mod there.
#[derive(Debug, PartialEq)]
struct GoldMod {
	id: String,
	available: bool,
	version_dir: String,
}

struct Batch {
	label: String,
	ids: Vec<String>,
	/// farm folder name to (item, folder)
	farm: Vec<(String, String, String)>,
	mods: Vec<(String, Option<GoldMod>)>,
	active: Vec<String>,
}

fn repo_root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.nth(3)
		.expect("the repository root")
		.to_owned()
}

fn workshop_folder() -> Option<PathBuf> {
	let home = std::env::var_os("HOME")?;
	let folder = Path::new(&home).join(".steam/steam/steamapps/workshop/content/108600");
	folder.is_dir().then_some(folder)
}

fn read_batch(folder: &Path) -> Option<Batch> {
	let meta: serde_json::Value =
		serde_json::from_slice(&std::fs::read(folder.join("meta.json")).ok()?).ok()?;
	if meta["wait_result"] != END_MARKER {
		return None;
	}
	let label = meta["label"].as_str()?.to_owned();
	if !label.starts_with('b') || label == "base0" {
		return None;
	}
	let ids = meta["ids"]
		.as_array()?
		.iter()
		.filter_map(|v| v.as_str().map(str::to_owned))
		.collect();
	let farm = meta["farm"]
		.as_object()?
		.iter()
		.map(|(name, v)| {
			(
				name.clone(),
				v["item"].as_str().unwrap_or_default().to_owned(),
				v["folder"].as_str().unwrap_or_default().to_owned(),
			)
		})
		.collect();
	let snapshots = std::fs::read_to_string(folder.join("snapshots.jsonl")).ok()?;
	let mut mods = Vec::new();
	let mut active = Vec::new();
	for line in snapshots.lines() {
		let row: serde_json::Value = serde_json::from_str(line).ok()?;
		if row["kind"] != "out" {
			continue;
		}
		let text = row["text"].as_str()?;
		if let Some(rest) = text.strip_prefix("MOD ") {
			mods.push(parse_mod_row(rest)?);
		} else if let Some(rest) = text.strip_prefix("DIR ") {
			mods.push((rest.rsplit_once(" -> ")?.0.to_owned(), None));
		} else if let Some(rest) = text.strip_prefix("ACTIVE ") {
			active = rest
				.split(',')
				.filter(|id| !id.is_empty() && *id != ORACLE_MOD)
				.map(str::to_owned)
				.collect();
		}
	}
	Some(Batch {
		label,
		ids,
		farm,
		mods,
		active,
	})
}

fn parse_mod_row(rest: &str) -> Option<(String, Option<GoldMod>)> {
	let (folder, fields) = rest.split_once(" | ")?;
	let id = fields
		.split_once("id=[")?
		.1
		.split_once("] name=[")?
		.0
		.to_owned();
	let available = fields.contains("available=true");
	let version_dir = fields
		.split_once("versionDir=")?
		.1
		.split_once(" source=")?
		.0
		.rsplit('/')
		.next()?
		.to_owned();
	Some((
		folder.to_owned(),
		Some(GoldMod {
			id,
			available,
			version_dir,
		}),
	))
}

/// The folder the stock kept for a repeated id is the first one in its table.
fn first_folder_per_repeated_id(mods: &[(String, Option<GoldMod>)]) -> HashMap<String, String> {
	let mut first: HashMap<&str, &str> = HashMap::new();
	let mut choice = HashMap::new();
	for (folder, gold) in mods {
		let Some(gold) = gold else { continue };
		match first.get(gold.id.as_str()) {
			Some(kept) => {
				choice
					.entry(gold.id.clone())
					.or_insert_with(|| (*kept).to_owned());
			}
			None => {
				first.insert(&gold.id, folder);
			}
		}
	}
	choice
}

fn farm_folder(batch: &Batch, workshop: &Path) -> PathBuf {
	let farm = std::env::temp_dir().join(format!(
		"pz-modules-farm-{}-{}",
		std::process::id(),
		batch.label
	));
	let _ = std::fs::remove_dir_all(&farm);
	std::fs::create_dir_all(&farm).unwrap();
	for (name, item, folder) in &batch.farm {
		std::os::unix::fs::symlink(
			workshop.join(item).join("mods").join(folder),
			farm.join(name),
		)
		.unwrap();
	}
	farm
}

/// The module loader's list for these enabled mods: the vanilla shim in state game, no module, the mods as nodes.
fn module_loader_order(world: &ModWorld, enabled: &[String]) -> Vec<String> {
	let shim_folder = std::env::temp_dir().join(format!("pz-modules-shim-{}", std::process::id()));
	let shim = shim_folder.join("vanilla");
	std::fs::create_dir_all(&shim).unwrap();
	std::fs::write(
		shim.join("module.toml"),
		"namespace = \"vanilla\"\nname = \"v\"\nversion = \"1\"\napi = 1\nkind = \"vanilla-shim\"\n",
	)
	.unwrap();
	let mut inputs = SessionInputs::default();
	inputs.settings.vanilla_state = VanillaState::Game;
	inputs.workshop_mods = enabled
		.iter()
		.map(|id| WorkshopMod {
			id: id.clone(),
			requires: world
				.by_id(id)
				.and_then(|f| f.info.as_ref())
				.and_then(|i| i.require.clone())
				.unwrap_or_default(),
		})
		.collect();
	let session = Session::build(&discover(&shim_folder), &inputs);
	session
		.order()
		.iter()
		.filter_map(|node| match node {
			pz_modules::manifest::NodeName::Mod(id) => Some(id.clone()),
			_ => None,
		})
		.collect()
}

#[test]
fn the_shared_order_function_agrees_with_the_mod_rules_and_the_reference_reader() {
	let batches_folder = repo_root().join(".local/golden/mods_load/batches");
	let Some(workshop) = workshop_folder() else {
		eprintln!(
			"module_order_matches_mod_rules: no workshop folder on this machine; nothing was checked"
		);
		return;
	};
	let Ok(entries) = std::fs::read_dir(&batches_folder) else {
		eprintln!(
			"module_order_matches_mod_rules: no golden at {}; nothing was checked",
			batches_folder.display()
		);
		return;
	};
	let mut folders: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
	folders.sort();
	let (mut batches, mut rows, mut differences, mut loader_differences) =
		(0usize, 0usize, Vec::new(), 0usize);
	for folder in folders {
		let Some(batch) = read_batch(&folder) else {
			continue;
		};
		let farm = farm_folder(&batch, &workshop);
		let world = ModWorld::scan(&farm, &first_folder_per_repeated_id(&batch.mods));
		let enabled = world.enabled_list(&batch.ids);
		batches += 1;
		if enabled != batch.active {
			differences.push(format!(
				"{}: enabled list {enabled:?} stock {:?}",
				batch.label, batch.active
			));
		}
		if module_loader_order(&world, &enabled) != enabled {
			loader_differences += 1;
			eprintln!(
				"{}: the module loader's order differs from the mod manager's list",
				batch.label
			);
		}
		for (name, gold) in &batch.mods {
			rows += 1;
			if name == ORACLE_MOD {
				continue;
			}
			compare_mod_row(&world, &batch.label, name, gold.as_ref(), &mut differences);
		}
		let _ = std::fs::remove_dir_all(&farm);
	}
	for line in &differences {
		eprintln!("DIFF {line}");
	}
	eprintln!(
		"module_order_matches_mod_rules: {batches} batches, {rows} mod rows, {} differences",
		differences.len()
	);
	assert!(
		batches > 0,
		"the golden holds no batch that reached its end"
	);
	assert_eq!(
		loader_differences, 0,
		"the module loader's order differs from the mod manager's list"
	);
	match reference_reader_differences() {
		Some(reference) => assert_eq!(
			differences.len(),
			reference,
			"our rows differ from the golden {} times, the reference reader's {reference}: {differences:?}",
			differences.len()
		),
		None => assert!(
			differences.is_empty(),
			"{} differences: {differences:?}",
			differences.len()
		),
	}
}

/// The number of differences the harness's Python reference reader finds between the same folders and the golden; `None` when Python is not there.
fn reference_reader_differences() -> Option<usize> {
	let output = std::process::Command::new("python3")
		.args([
			"-I",
			"tools/parity/mods_load_baseline/compare.py",
			"--self-test",
			"--show",
			"0",
		])
		.current_dir(repo_root())
		.output()
		.ok()?;
	let text = String::from_utf8_lossy(&output.stdout).into_owned();
	let line = text.lines().find(|l| l.starts_with("self-test:"))?;
	line.split_whitespace().rev().nth(1)?.parse().ok()
}

fn compare_mod_row(
	world: &ModWorld,
	label: &str,
	name: &str,
	gold: Option<&GoldMod>,
	differences: &mut Vec<String>,
) {
	let ours = world
		.folders
		.iter()
		.find(|f| f.directory == name)
		.filter(|f| f.info.is_some());
	let (Some(gold), Some(ours)) = (gold, ours) else {
		if gold.is_some() != ours.is_some() {
			differences.push(format!("{label} {name}: valid and invalid disagree"));
		}
		return;
	};
	let info = ours.info.as_ref().expect("filtered above");
	if info.id != gold.id {
		differences.push(format!("{label} {name}: id {} stock {}", info.id, gold.id));
	}
	if ours.version_folder != gold.version_dir {
		differences.push(format!(
			"{label} {name}: version folder {} stock {}",
			ours.version_folder, gold.version_dir
		));
	}
	let is_the_mod_for_its_id = world.by_id(&info.id).is_some_and(|f| f.directory == name);
	if is_the_mod_for_its_id && world.is_available(&info.id) != gold.available {
		differences.push(format!(
			"{label} {name}: availability {} stock {}",
			world.is_available(&info.id),
			gold.available
		));
	}
}
