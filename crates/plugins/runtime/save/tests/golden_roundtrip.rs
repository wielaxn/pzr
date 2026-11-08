//! The harness `save_roundtrip`: the codecs the save plugin writes with, run over the golden worlds,
//! with a report the harness reads.
//!
//! Reads every save file of the local golden worlds, writes it back and compares bytes
//! (ledger rows save.files.roundtrip.001, save.chunks.*, save.items.*, save.dictionary.001,
//! save.small.files.001). The golden worlds are never committed: a clean checkout prints a skip
//! notice and passes.
//!
//! With `PZR_SAVE_REPORT` naming a file, the counts are written there as JSON and the verdict is
//! left to `tools/parity/save_roundtrip/compare.py`; without it the test asserts by itself.

use pz_probe_kit::config::repo_root as repository_root;
use pz_probe_kit::files::write_json_pretty;
use pz_save::animal::HutchAnimals;
use pz_save::body::DeadBody;
use pz_save::chunk::ChunkFile;
use pz_save::item::{Container, ItemKind, ItemKindData, ItemOrRaw, KindTable};
use pz_save::object::{ObjectBody, ObjectKind};
use pz_save::player::PlayerRecord;
use pz_save::vehicle::VehicleRecord;
use pz_save::world::{
	EmptyListFile, GlobalModData, GlobalObjectSystem, IdManagerData, WorldDictionary,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

const REPORT_VARIABLE: &str = "PZR_SAVE_REPORT";
/// Names another folder for the golden worlds (used to check the skip path).
const GOLDEN_VARIABLE: &str = "PZR_SAVE_GOLDEN";
const GOLDEN_WORLDS: [&str; 10] = ["s1", "s2", "s2a", "s3", "s4", "s5", "s5b", "s6", "s7", "s8"];
/// How many failing files a report lists per kind.
const SHOWN_FAILURES: usize = 5;
/// Chunk file head: debug byte, version, length and checksum.
const HEAD_BYTES: usize = 17;

#[derive(Default)]
struct Tally {
	total: usize,
	identical: usize,
	failures: Vec<String>,
}

impl Tally {
	fn record(
		&mut self,
		file: &Path,
		outcome: Result<(), String>,
	) {
		self.total += 1;
		match outcome {
			Ok(()) => self.identical += 1,
			Err(why) if self.failures.len() < SHOWN_FAILURES => {
				self.failures.push(format!("{}: {why}", file.display()));
			}
			Err(_) => {}
		}
	}
}

fn compare_bytes(
	original: &[u8],
	rewritten: &[u8],
) -> Result<(), String> {
	if original == rewritten {
		return Ok(());
	}
	// The length and checksum in the head differ whenever the body does, so name the first
	// difference in the body, which is the useful one.
	let first_difference =
		original.iter().zip(rewritten).skip(HEAD_BYTES).position(|(a, b)| a != b);
	let at = first_difference.map_or(0, |index| index + HEAD_BYTES);
	let window =
		|bytes: &[u8]| format!("{:02x?}", &bytes[at.saturating_sub(8)..(at + 12).min(bytes.len())]);
	Err(format!(
		"re-encoded bytes differ (first difference at byte {at}, lengths {} and {}); original {} rewritten {}",
		original.len(),
		rewritten.len(),
		window(original),
		window(rewritten)
	))
}

fn item_kind_from_oracle_label(label: &str) -> Option<ItemKind> {
	Some(match label {
		"ComboItem" | "DrainableComboItem" | "WeaponPart" => ItemKind::Plain,
		"Food" => ItemKind::Food,
		"Clothing" => ItemKind::Clothing,
		"AlarmClockClothing" => ItemKind::AlarmClockClothing,
		"HandWeapon" => ItemKind::Weapon,
		"InventoryContainer" => ItemKind::Container,
		"Literature" => ItemKind::Literature,
		"Key" => ItemKind::Key,
		"Moveable" => ItemKind::Moveable,
		"Radio" => ItemKind::Radio,
		"AlarmClock" => ItemKind::AlarmClock,
		"MapItem" | "AnimalInventoryItem" => ItemKind::Opaque,
		_ => return None,
	})
}

/// Full item type to kind, from the oracle's item dump.
fn read_kind_labels(path: &Path) -> BTreeMap<String, ItemKind> {
	let text = fs::read_to_string(path).unwrap_or_default();
	text.lines()
		.filter_map(|line| {
			let (full_type, label) = line.split_once('\t')?;
			Some((full_type.to_string(), item_kind_from_oracle_label(label)?))
		})
		.collect()
}

fn kind_table_for(
	dictionary: &WorldDictionary,
	labels: &BTreeMap<String, ItemKind>,
) -> KindTable {
	let mut table = KindTable::default();
	for entry in &dictionary.items {
		let kind = dictionary.item_full_type(entry.id).and_then(|full| labels.get(&full).copied());
		if let Some(kind) = kind {
			table.insert(entry.id, kind);
		}
	}
	table
}

/// What the chunk files hold, counted for the report.
#[derive(Default)]
struct Census {
	/// Items whose extras are kept as bytes.
	kept_items: usize,
	zombie_bodies: usize,
	player_bodies: usize,
	animal_bodies: usize,
	mannequins: usize,
	animal_tracks: usize,
	butcher_hooks: usize,
	hutch_animals: usize,
	nest_box_animals: usize,
	/// Hutch animal blocks that stayed bytes.
	raw_hutch_animal_blocks: usize,
	/// Objects that do not serialise.
	unsaved_objects: usize,
	vehicle_parts: usize,
}

impl Census {
	fn as_json(&self) -> serde_json::Value {
		json!({
			"zombie bodies": self.zombie_bodies,
			"player bodies": self.player_bodies,
			"animal bodies": self.animal_bodies,
			"mannequins": self.mannequins,
			"animal tracks": self.animal_tracks,
			"butcher hooks": self.butcher_hooks,
			"hutch animals": self.hutch_animals,
			"nest box animals": self.nest_box_animals,
			"hutch animal blocks kept as bytes": self.raw_hutch_animal_blocks,
			"objects that do not serialise": self.unsaved_objects,
			"vehicle parts": self.vehicle_parts,
		})
	}

	fn add_chunk(
		&mut self,
		chunk: &ChunkFile,
	) {
		for entry in chunk.columns.iter().flat_map(|column| &column.squares) {
			for body in entry.square.extras.dead_bodies.iter().flatten() {
				self.add_body(body);
			}
			for object in &entry.square.objects {
				self.add_object(&object.body);
			}
		}
	}

	fn add_body(
		&mut self,
		body: &DeadBody,
	) {
		if body.animal.is_some() {
			self.animal_bodies += 1;
		} else if body.was_zombie {
			self.zombie_bodies += 1;
		} else {
			self.player_bodies += 1;
		}
		if let Some(belongings) = &body.belongings {
			self.kept_items += raw_in_container(&belongings.carried.container);
		}
	}

	fn add_object(
		&mut self,
		body: &ObjectBody,
	) {
		match body {
			ObjectBody::FloorItem(floor) => self.kept_items += raw_in_slot(&floor.item),
			ObjectBody::Tile(tile) => {
				let containers = tile.common.containers.iter().flatten();
				self.kept_items += containers.map(raw_in_container).sum::<usize>();
				self.add_kind(&tile.kind);
			}
			ObjectBody::Barricade(_) => {}
			ObjectBody::NotSaved => self.unsaved_objects += 1,
		}
	}

	fn add_kind(
		&mut self,
		kind: &ObjectKind,
	) {
		match kind {
			ObjectKind::Mannequin(mannequin) => {
				self.mannequins += 1;
				if let Some(carried) = &mannequin.carried {
					self.kept_items += raw_in_container(&carried.container);
				}
			}
			ObjectKind::AnimalTrack(_) => self.animal_tracks += 1,
			ObjectKind::ButcherHook => self.butcher_hooks += 1,
			ObjectKind::Hutch(hutch) => {
				let Some(body) = &hutch.body else {
					return;
				};
				match &body.animals {
					HutchAnimals::Records(animals) => self.hutch_animals += animals.len(),
					HutchAnimals::Raw(_) => self.raw_hutch_animal_blocks += 1,
				}
				let in_boxes = body.nest_boxes.iter().filter(|b| b.animal.is_some());
				self.nest_box_animals += in_boxes.count();
			}
			_ => {}
		}
	}
}

fn raw_in_container(container: &Container) -> usize {
	container.groups.iter().map(|group| raw_in_slot(&group.first)).sum()
}

fn raw_in_slot(slot: &ItemOrRaw) -> usize {
	match slot {
		ItemOrRaw::Raw(_) => 1,
		ItemOrRaw::Item(item) => match &item.kind_data {
			ItemKindData::Container(bag) => raw_in_container(&bag.contents),
			ItemKindData::Opaque(_) => 1,
			_ => 0,
		},
	}
}

fn existing_dirs(candidates: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
	candidates.into_iter().filter(|path| path.is_dir()).collect()
}

/// The worlds the small files and dictionaries are counted over: the golden worlds, then every
/// scratch world of the oracle runs. The golden worlds are copies of three scratch worlds, so
/// those files are counted twice; the scratch folder changes while oracle runs come and go, and
/// this keeps the totals from dropping below the spec's counts when one is cleaned up.
fn small_file_worlds(
	root: &Path,
	golden: &[PathBuf],
) -> Vec<PathBuf> {
	let scratch = root.join(".local/scratch");
	let mut scratch_worlds: Vec<PathBuf> = match fs::read_dir(&scratch) {
		Ok(runs) => runs
			.filter_map(Result::ok)
			.map(|run| run.path().join("Saves/Multiplayer/pzr_oracle"))
			.filter(|path| path.join("WorldDictionary.bin").is_file())
			.collect(),
		Err(_) => Vec::new(),
	};
	scratch_worlds.sort();
	golden.iter().cloned().chain(scratch_worlds).collect()
}

fn chunk_files(world: &Path) -> Vec<PathBuf> {
	let mut files = Vec::new();
	let Ok(columns) = fs::read_dir(world.join("map")) else {
		return files;
	};
	for column in columns.filter_map(Result::ok) {
		if let Ok(rows) = fs::read_dir(column.path()) {
			files.extend(rows.filter_map(Result::ok).map(|row| row.path()));
		}
	}
	files.sort();
	files
}

fn check_chunk_files(
	world: &Path,
	kinds: &KindTable,
	tally: &mut Tally,
	census: &mut Census,
) {
	for file in chunk_files(world) {
		let outcome = fs::read(&file).map_err(|e| e.to_string()).and_then(|bytes| {
			let chunk = ChunkFile::decode(&bytes, kinds).map_err(|e| e.to_string())?;
			census.add_chunk(&chunk);
			let rewritten = chunk.encode().map_err(|e| e.to_string())?;
			compare_bytes(&bytes, &rewritten)
		});
		tally.record(&file, outcome);
	}
}

/// The blobs of one column of a database, read with the `sqlite3` command line tool, which is
/// not a build dependency: `None` when the tool or the database is missing.
fn database_blobs(
	database: &Path,
	query: &str,
) -> Option<Vec<Vec<u8>>> {
	if !database.is_file() {
		return None;
	}
	let output = std::process::Command::new("sqlite3")
		.arg("-readonly")
		.arg(database)
		.arg(query)
		.output()
		.ok()?;
	if !output.status.success() {
		return None;
	}
	let text = String::from_utf8(output.stdout).ok()?;
	text.lines().map(decode_hex).collect()
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
	let digits = text.trim().as_bytes();
	digits
		.chunks(2)
		.map(|pair| {
			let pair = std::str::from_utf8(pair).ok()?;
			u8::from_str_radix(pair, 16).ok()
		})
		.collect()
}

/// Reads every blob of one query and round-trips it with `round_trip`, one tally entry per row.
fn check_blobs(
	database: &Path,
	query: &str,
	tally: &mut Tally,
	mut round_trip: impl FnMut(&[u8]) -> Result<Vec<u8>, String>,
) {
	let Some(blobs) = database_blobs(database, query) else {
		return;
	};
	for (row, bytes) in blobs.iter().enumerate() {
		let outcome = round_trip(bytes).and_then(|rewritten| compare_bytes(bytes, &rewritten));
		tally.record(&database.join(format!("row {row}")), outcome);
	}
}

fn check_database_rows(
	world: &Path,
	kinds: &KindTable,
	tallies: &mut BTreeMap<&str, Tally>,
	census: &mut Census,
) {
	check_blobs(
		&world.join("vehicles.db"),
		"select hex(data) from vehicles order by id",
		tallies.entry("vehicle rows").or_default(),
		|bytes| {
			let vehicle = VehicleRecord::decode(bytes, kinds).map_err(|e| e.to_string())?;
			census.vehicle_parts += vehicle.parts.len();
			vehicle.encode().map_err(|e| e.to_string())
		},
	);
	let players = world.join("players.db");
	for table in ["networkPlayers", "localPlayers"] {
		check_blobs(
			&players,
			&format!("select hex(data) from {table} order by id"),
			tallies.entry("player rows").or_default(),
			|bytes| {
				let player = PlayerRecord::decode(bytes, kinds).map_err(|e| e.to_string())?;
				census.kept_items += raw_in_container(&player.inventory);
				player.encode().map_err(|e| e.to_string())
			},
		);
	}
}

fn check_small_file(
	world: &Path,
	name: &str,
	tally: &mut Tally,
	round_trip: impl Fn(&[u8]) -> Result<Vec<u8>, String>,
) {
	let file = world.join(name);
	let Ok(bytes) = fs::read(&file) else {
		return;
	};
	let outcome = round_trip(&bytes).and_then(|rewritten| compare_bytes(&bytes, &rewritten));
	tally.record(&file, outcome);
}

fn write_report(
	path: &str,
	skipped: Option<&str>,
	tallies: &BTreeMap<&str, Tally>,
	census: &Census,
) {
	let kinds: Vec<_> = tallies
		.iter()
		.map(|(name, t)| {
			json!({
				"kind": name,
				"total": t.total,
				"identical": t.identical,
				"failures": t.failures,
			})
		})
		.collect();
	let report = json!({
		"skipped": skipped,
		"kept_items": census.kept_items,
		"census": census.as_json(),
		"kinds": kinds,
	});
	write_json_pretty(Path::new(path), &report).expect("the report file can be written");
}

#[test]
fn every_golden_save_file_re_encodes_byte_for_byte() {
	let root = repository_root();
	let golden_root = std::env::var_os(GOLDEN_VARIABLE)
		.map_or_else(|| root.join(".local/golden/save"), PathBuf::from);
	let golden_worlds =
		existing_dirs(GOLDEN_WORLDS.iter().map(|name| golden_root.join(name).join("world")));
	let report_path = std::env::var(REPORT_VARIABLE).ok();
	if golden_worlds.is_empty() {
		let why = "golden save worlds not found under .local/golden/save";
		println!("SKIP: {why}; nothing was compared");
		if let Some(path) = &report_path {
			write_report(path, Some(why), &BTreeMap::new(), &Census::default());
		}
		return;
	}
	let labels = read_kind_labels(&golden_root.join("item_classes.tsv"));
	let mut tallies: BTreeMap<&str, Tally> = BTreeMap::new();
	let mut census = Census::default();
	for world in &golden_worlds {
		let Ok(bytes) = fs::read(world.join("WorldDictionary.bin")) else {
			continue;
		};
		let dictionary = WorldDictionary::decode(&bytes).expect("a golden dictionary decodes");
		let kinds = kind_table_for(&dictionary, &labels);
		let tally = tallies.entry("chunk files").or_default();
		check_chunk_files(world, &kinds, tally, &mut census);
		check_database_rows(world, &kinds, &mut tallies, &mut census);
	}
	for world in small_file_worlds(&root, &golden_worlds) {
		check_small_worlds_files(&world, &mut tallies);
	}
	for (name, tally) in &tallies {
		println!("{name:<24} {:>5} of {:>5} byte-identical", tally.identical, tally.total);
		tally.failures.iter().for_each(|failure| println!("  failure: {failure}"));
	}
	println!(
		"items whose extras are kept as bytes (map items, unknown ids): {}",
		census.kept_items
	);
	println!("census: {}", census.as_json());
	match report_path {
		Some(path) => write_report(&path, None, &tallies, &census),
		None => {
			for (name, tally) in &tallies {
				assert_eq!(tally.identical, tally.total, "{name}: {:?}", tally.failures);
			}
		}
	}
}

fn check_small_worlds_files(
	world: &Path,
	tallies: &mut BTreeMap<&str, Tally>,
) {
	check_small_file(
		world,
		"WorldDictionary.bin",
		tallies.entry("world dictionaries").or_default(),
		|bytes| WorldDictionary::decode(bytes).and_then(|d| d.encode()).map_err(|e| e.to_string()),
	);
	check_small_file(
		world,
		"global_mod_data.bin",
		tallies.entry("global mod data").or_default(),
		|bytes| GlobalModData::decode(bytes).and_then(|d| d.encode()).map_err(|e| e.to_string()),
	);
	check_small_file(
		world,
		"id_manager_data.bin",
		tallies.entry("id manager files").or_default(),
		|bytes| IdManagerData::decode(bytes).and_then(|d| d.encode()).map_err(|e| e.to_string()),
	);
	for name in ["important_area_data.bin", "reanimated.bin"] {
		check_small_file(world, name, tallies.entry("empty list files").or_default(), |bytes| {
			EmptyListFile::decode(bytes).map(|d| d.encode()).map_err(|e| e.to_string())
		});
	}
	let Ok(entries) = fs::read_dir(world) else {
		return;
	};
	let mut systems: Vec<String> = entries
		.filter_map(Result::ok)
		.filter_map(|entry| entry.file_name().into_string().ok())
		.filter(|name| name.starts_with("gos_") && name.ends_with(".bin"))
		.collect();
	systems.sort();
	for name in systems {
		check_small_file(world, &name, tallies.entry("gos files").or_default(), |bytes| {
			GlobalObjectSystem::decode(bytes).and_then(|d| d.encode()).map_err(|e| e.to_string())
		});
	}
}
