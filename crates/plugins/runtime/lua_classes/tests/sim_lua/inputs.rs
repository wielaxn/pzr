//! What the Lua runner needs besides the case lines: the item scripts, the option tables, the professions' boosts and
//! the stand-in for the shipped accept functions.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use pz_data_characters::character_definitions::{CharacterDefinition, DefinitionKind};
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{AcceptAnything, Item, ItemAcceptor, ItemCategory};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimInputs};
use pz_probe_kit::config::repo_root;
use pz_probe_kit::files::read_json_lines;
use pz_probe_kit::sim_cases::newest_run;
use serde_json::Value as Json;

/// How far from the bot the stub cell puts its room, and how large the room is.
const ROOM_DISTANCE: i32 = 5;
const ROOM_SIZE: i32 = 3;

/// The accept function the key ring names, standing in for the shipped Lua one: a key (category `Key`) passes.
/// (The engine does not yet call the shipped Lua accept functions: spec/QUESTIONS.md, lua.world-access.accept.001.)
pub struct ShippedAcceptFunctions;

impl ItemAcceptor for ShippedAcceptFunctions {
	fn accepts(
		&self,
		accept_function: &str,
		container_item: &Item,
		candidate: &Item,
	) -> bool {
		match accept_function {
			"AcceptItemFunction.KeyRing" => candidate.category() == ItemCategory::Key,
			_ => AcceptAnything.accepts(accept_function, container_item, candidate),
		}
	}
}

/// The inputs of a case file's run.
pub struct Inputs {
	pub item_data: Option<Arc<ItemEnvironment>>,
	pub professions: Vec<CharacterDefinition>,
}

impl Inputs {
	/// The inputs for cases that need no item scripts (professions only; empty when the script dump is absent).
	pub fn without_items() -> Inputs {
		Inputs {
			item_data: None,
			professions: professions(),
		}
	}

	/// The inputs for cases that make items: the scripts of the oracle copy named in `.local/config.toml`. The error
	/// says why they are not available.
	pub fn with_items() -> Result<Inputs, String> {
		let install = pz_probe_kit::config::oracle_install()?;
		let data = ItemEnvironment::load_install(&install)?;
		Ok(Inputs {
			item_data: Some(Arc::new(data)),
			professions: professions(),
		})
	}

	/// What the host is made from, for a bot standing at `bot`.
	pub fn sim_inputs(
		&self,
		bot: (i32, i32),
	) -> SimInputs {
		let from = (bot.0 + ROOM_DISTANCE, bot.1 + ROOM_DISTANCE);
		SimInputs {
			options: option_book(),
			professions: self.professions.clone(),
			cell: CellLayout {
				room_from: from,
				room_to: (from.0 + ROOM_SIZE - 1, from.1 + ROOM_SIZE - 1),
			},
		}
	}
}

/// The option tables of the specs (`spec/data/sandbox-options.tsv`, `server-options.tsv`).
fn option_book() -> OptionBook {
	let read = |name: &str| {
		let path = repo_root().join("spec/data").join(name);
		fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
	};
	OptionBook::from_tables(&read("sandbox-options.tsv"), &read("server-options.tsv"))
		.expect("the option tables parse")
}

/// The professions of the newest script dump of the install, in the order of the dump (empty when absent).
fn professions() -> Vec<CharacterDefinition> {
	let dir: PathBuf = repo_root().join(".local/golden/scripts_dump");
	let Some(lines) =
		newest_run(&dir).and_then(|run| read_json_lines(&run.join("snapshots.jsonl")))
	else {
		return Vec::new();
	};
	lines
		.iter()
		.filter(|line| line["kind"] == "profession")
		.filter_map(|line| {
			let mut definition =
				CharacterDefinition::new(DefinitionKind::Profession, line["name"].as_str()?);
			definition.xp_boosts = boosts_of(line);
			Some(definition)
		})
		.collect()
}

/// The `Perk=level` pieces of a profession line.
fn boosts_of(line: &Json) -> BTreeMap<String, i32> {
	let pieces = line["extra"]["xpBoosts"].as_array().cloned().unwrap_or_default();
	pieces
		.iter()
		.filter_map(|piece| piece.as_str()?.split_once('='))
		.filter_map(|(perk, level)| Some((perk.to_owned(), level.parse().ok()?)))
		.collect()
}
