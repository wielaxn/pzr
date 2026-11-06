//! The tile definitions of the oracle's tile dump, as the catalog of a flat world.
//!
//! The dump (`.local/golden/tiles_dump/<run>/snapshots.jsonl`, rows of kind `sprite`) lists every sprite's flags, properties and
//! tile type. The vision rules read a door's open state from its sprite, but the listings also carry the state the game holds
//! (`op=`), so the probe adds two variants of every door and curtain sprite, one per state, and picks the one the listing says.

use std::collections::HashMap;
use std::path::Path;

use pz_world::ObjectKind;
use pz_world::TileCatalog;
use pz_world::fake::flat_catalog;
use serde_json::Value;

const OPEN_FLAG: &str = "open";
const CLOSED_CURTAIN_PROPERTY: &str = "IsClosedState";
/// The listing names a curtain the scene closed with the game's toggle by its class, with no sprite; the scenes put them on a north edge.
pub const SPRITELESS_CURTAIN: &str = "Curtain";
const SPRITELESS_CURTAIN_FLAG: &str = "attachedN";

/// One sprite of the dump.
#[derive(Debug, Clone)]
pub struct SpriteDef {
	pub name: String,
	pub flags: Vec<String>,
	pub properties: Vec<String>,
	pub tile_type: String,
}

impl SpriteDef {
	/// The kind of object a tile of this definition makes (the first matches of the world's tile roles, enough for sight).
	pub fn object_kind(&self) -> ObjectKind {
		let has_flag = |flag: &str| self.flags.iter().any(|f| f == flag);
		match self.tile_type.as_str() {
			"doorN" | "doorW" => ObjectKind::Door,
			"curtainN" | "curtainS" | "curtainE" | "curtainW" => ObjectKind::Curtain,
			_ if has_flag("windowN") || has_flag("windowW") => ObjectKind::Window,
			_ => ObjectKind::Plain,
		}
	}

	fn is_door(&self) -> bool {
		self.object_kind() == ObjectKind::Door
	}

	fn is_curtain(&self) -> bool {
		self.object_kind() == ObjectKind::Curtain
	}

	/// The name of the variant of this sprite in the given state (open for a door means the flag `open`; for a curtain it
	/// means no `IsClosedState`).
	pub fn variant_name(name: &str, open: bool) -> String {
		format!("{name}#o{}", u8::from(open))
	}

	fn variant(&self, open: bool) -> SpriteDef {
		let mut def = self.clone();
		def.name = SpriteDef::variant_name(&self.name, open);
		if self.is_door() {
			def.flags.retain(|flag| flag != OPEN_FLAG);
			if open {
				def.flags.push(OPEN_FLAG.to_owned());
			}
		} else {
			def.properties.retain(|key| key != CLOSED_CURTAIN_PROPERTY);
			if !open {
				def.properties.push(CLOSED_CURTAIN_PROPERTY.to_owned());
			}
		}
		def
	}
}

/// The newest tile dump under `.local/golden/tiles_dump`.
pub fn newest_dump(repo: &Path) -> Result<std::path::PathBuf, String> {
	let folder = repo.join(".local/golden/tiles_dump");
	let mut runs: Vec<_> = std::fs::read_dir(&folder)
		.map_err(|e| format!("cannot read {}: {e}", folder.display()))?
		.filter_map(|entry| entry.ok())
		.map(|entry| entry.path().join("snapshots.jsonl"))
		.filter(|path| path.exists())
		.collect();
	runs.sort();
	runs.pop()
		.ok_or_else(|| format!("no tile dump under {}", folder.display()))
}

/// Every sprite of a dump, plus the state variants of the doors and curtains.
pub fn load_sprite_defs(dump: &Path) -> Result<Vec<SpriteDef>, String> {
	let text = std::fs::read_to_string(dump)
		.map_err(|e| format!("cannot read {}: {e}", dump.display()))?;
	let mut defs = Vec::new();
	for line in text
		.lines()
		.filter(|line| line.contains("\"kind\":\"sprite\""))
	{
		let row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
		let name = row["name"].as_str().unwrap_or_default();
		if name.is_empty() {
			continue;
		}
		let strings = |value: &Value| -> Vec<String> {
			value
				.as_array()
				.map(|items| {
					items
						.iter()
						.filter_map(|i| i.as_str().map(str::to_owned))
						.collect()
				})
				.unwrap_or_default()
		};
		let properties = row["props"]
			.as_array()
			.map(|pairs| {
				pairs
					.iter()
					.filter_map(|p| p[0].as_str().map(str::to_owned))
					.collect()
			})
			.unwrap_or_default();
		let tile_type = row["values"]["getTileType"]
			.as_str()
			.and_then(|text| text.split_once(':'))
			.map(|(_, name)| name.to_owned())
			.unwrap_or_default();
		defs.push(SpriteDef {
			name: name.to_owned(),
			flags: strings(&row["flags"]),
			properties,
			tile_type,
		});
	}
	let variants: Vec<SpriteDef> = defs
		.iter()
		.filter(|def| def.is_door() || def.is_curtain())
		.flat_map(|def| [def.variant(false), def.variant(true)])
		.collect();
	defs.extend(variants);
	let spriteless = SpriteDef {
		name: SPRITELESS_CURTAIN.to_owned(),
		flags: vec![SPRITELESS_CURTAIN_FLAG.to_owned()],
		properties: Vec::new(),
		tile_type: "curtainN".to_owned(),
	};
	defs.extend([spriteless.variant(false), spriteless.variant(true)]);
	Ok(defs)
}

/// The tile catalog of the definitions, and the kind of object each sprite name makes.
pub fn catalog_of(defs: &[SpriteDef]) -> (TileCatalog, HashMap<String, ObjectKind>) {
	let tiles: Vec<(&str, Vec<&str>, Vec<&str>)> = defs
		.iter()
		.map(|def| {
			(
				def.name.as_str(),
				def.flags.iter().map(String::as_str).collect(),
				def.properties.iter().map(String::as_str).collect(),
			)
		})
		.collect();
	let borrowed: Vec<(&str, &[&str], &[&str])> = tiles
		.iter()
		.map(|(name, flags, properties)| (*name, flags.as_slice(), properties.as_slice()))
		.collect();
	let kinds = defs
		.iter()
		.map(|def| (def.name.clone(), def.object_kind()))
		.collect();
	(flat_catalog(&borrowed), kinds)
}
