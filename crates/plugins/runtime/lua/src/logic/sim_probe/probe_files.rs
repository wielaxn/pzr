//! The probe files of `tests/oracle/items/`: which ones make a set, in which order they are joined, and the driver that gives them a `ctx`.

use std::fs;
use std::path::{Path, PathBuf};

/// The driver Lua that stands in for the stock server's driver mod (it gives the probes their `ctx`).
const DRIVER_FILE: &str = "engine_driver.lua";

/// A set of probes the stock ran as one script, in the order it joined them (spec/sim/inventory-engine.md, "Harness").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeSet {
	/// The four S1 probes: container operations, item creation, hands and worn items, the transfer and the floor.
	Inventory,
	/// Only the item creation probe.
	ItemCreation,
	/// One line for every item script of the build: what a new item of it holds.
	Snapshot,
	/// What the creation hooks of a few items draw, as counts.
	Hooks,
	/// The two S2 probes: the time and flags of the first slice's timed actions, then the actions run through the queue and the clock.
	Actions,
}

const ALL_SETS: [ProbeSet; 5] = [
	ProbeSet::Inventory,
	ProbeSet::ItemCreation,
	ProbeSet::Snapshot,
	ProbeSet::Hooks,
	ProbeSet::Actions,
];

impl ProbeSet {
	/// The file names of the set, in joining order.
	pub fn file_names(self) -> &'static [&'static str] {
		match self {
			ProbeSet::Inventory => &[
				"s1_container_ops.lua",
				"s1_item_creation.lua",
				"s1_equip_wear.lua",
				"s1_transfer.lua",
			],
			ProbeSet::ItemCreation => &["s1_item_creation.lua"],
			ProbeSet::Snapshot => &["s1_item_snapshot.lua"],
			ProbeSet::Hooks => &["s1_item_hooks.lua"],
			ProbeSet::Actions => &["s2_action_times.lua", "s2_action_effects.lua"],
		}
	}

	/// The name a set has on the command line.
	pub fn name(self) -> &'static str {
		match self {
			ProbeSet::Inventory => "inventory",
			ProbeSet::ItemCreation => "creation",
			ProbeSet::Snapshot => "snapshot",
			ProbeSet::Hooks => "hooks",
			ProbeSet::Actions => "actions",
		}
	}

	/// The set a command line names.
	pub fn from_name(name: &str) -> Option<ProbeSet> {
		ALL_SETS.into_iter().find(|set| set.name() == name)
	}
}

/// The text of the probes and of the driver, read from a folder.
pub struct ProbeFiles {
	/// The files of the set joined into one chunk, one line break between files.
	pub joined_source: String,
	/// The driver that runs the chunk.
	pub driver_source: String,
}

impl ProbeFiles {
	/// Reads the driver and the files of `set` from `folder`.
	pub fn read(
		folder: &Path,
		set: ProbeSet,
	) -> Result<ProbeFiles, String> {
		ProbeFiles::read_named(folder, set.file_names())
	}

	/// Reads the driver and the named files from `folder`, joined in the order given.
	pub fn read_named(
		folder: &Path,
		file_names: &[impl AsRef<str>],
	) -> Result<ProbeFiles, String> {
		let parts = file_names
			.iter()
			.map(|name| read_text(&folder.join(name.as_ref())))
			.collect::<Result<Vec<_>, _>>()?;
		Ok(ProbeFiles {
			joined_source: parts.join("\n"),
			driver_source: read_text(&folder.join(DRIVER_FILE))?,
		})
	}

	/// The folder of the probes in a checkout.
	pub fn folder_of(repo_root: &Path) -> PathBuf {
		repo_root.join("tests/oracle/items")
	}
}

fn read_text(path: &Path) -> Result<String, String> {
	fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}
