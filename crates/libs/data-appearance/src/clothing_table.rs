//! The base game's clothing file table as the item rules read it: which clothing item file and guid an item
//! script's `ClothingItem` names (spec item-derived-properties.md D19). The merged table of the game and its
//! mods is [`super::guid_table`]; this one reads the base game's file alone and takes what it can recognise,
//! never panicking.

use std::collections::HashMap;

use super::guid_table::{CLOTHING_ITEM_EXTENSION, CLOTHING_ITEM_FOLDER};

/// The prefix the base game's table entries get (D19).
const BASE_GAME_GUID_PREFIX: &str = "game-";

/// A clothing item file listed in the file table (D19).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClothingAsset {
	/// The file name without `.xml`, spelled as the table spells it.
	pub name: String,
	/// The guid with its source prefix (`game-` for the base game).
	pub guid: String,
}

/// The clothing file table: clothing item files by lowercase path (D19).
#[derive(Debug, Clone, Default)]
pub struct ClothingTable {
	by_path: HashMap<String, ClothingAsset>,
}

impl ClothingTable {
	/// Reads the base game's `fileGuidTable.xml`: each `<files>` entry pairs a `<path>` with a `<guid>`.
	pub fn from_base_game_xml(text: &str) -> ClothingTable {
		let mut by_path = HashMap::new();
		for entry in text.split("<files>").skip(1) {
			let (Some(path), Some(guid)) =
				(element_text(entry, "path"), element_text(entry, "guid"))
			else {
				continue;
			};
			let Some(name) = clothing_file_name(path) else {
				continue;
			};
			let asset = ClothingAsset {
				name: name.to_owned(),
				guid: format!("{BASE_GAME_GUID_PREFIX}{guid}"),
			};
			by_path.insert(path.to_lowercase(), asset);
		}
		ClothingTable { by_path }
	}

	/// D19: the asset of a `ClothingItem` value, the path compared ignoring case.
	pub fn asset_for(&self, clothing_item: &str) -> Option<&ClothingAsset> {
		let path = format!("{CLOTHING_ITEM_FOLDER}{clothing_item}{CLOTHING_ITEM_EXTENSION}");
		self.by_path.get(&path.to_lowercase())
	}
}

fn clothing_file_name(path: &str) -> Option<&str> {
	let prefix = path.get(..CLOTHING_ITEM_FOLDER.len())?;
	if !prefix.eq_ignore_ascii_case(CLOTHING_ITEM_FOLDER) {
		return None;
	}
	let file = &path[CLOTHING_ITEM_FOLDER.len()..];
	let stem_end = file.len().checked_sub(CLOTHING_ITEM_EXTENSION.len())?;
	let extension = file.get(stem_end..)?;
	extension
		.eq_ignore_ascii_case(CLOTHING_ITEM_EXTENSION)
		.then(|| &file[..stem_end])
}

/// The trimmed text between `<tag>` and `</tag>`.
fn element_text<'t>(text: &'t str, tag: &str) -> Option<&'t str> {
	let open = format!("<{tag}>");
	let close = format!("</{tag}>");
	let start = text.find(&open)? + open.len();
	let end = start + text[start..].find(&close)?;
	Some(text[start..end].trim())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn clothing_assets_are_found_ignoring_case() {
		let xml = "<fileGuidTable><files><path>media/clothing/clothingItems/Hat_Red.xml</path>\
                   <guid>1234</guid></files><files><path>media/other/x.xml</path><guid>9</guid></files>";
		let table = ClothingTable::from_base_game_xml(xml);
		let asset = table.asset_for("hat_red").unwrap();
		assert_eq!(
			(asset.name.as_str(), asset.guid.as_str()),
			("Hat_Red", "game-1234")
		);
		assert!(table.asset_for("x").is_none());
	}
}
