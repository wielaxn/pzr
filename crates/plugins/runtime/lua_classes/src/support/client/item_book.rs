//! The item scripts the client's Lua can look up by name (`getScriptManager():FindItem("Base.Axe")`), and the objects handed out for them.
//! An item object names its script by the position of the script in the catalog.

use std::collections::HashMap;

use pz_data_items::items::{ItemCatalog, ItemScript};

/// The item scripts of one client.
#[derive(Default)]
pub struct ItemBook {
	catalog: ItemCatalog,
	position_of: HashMap<String, usize>,
}

impl ItemBook {
	/// Replaces the scripts.
	pub fn use_catalog(
		&mut self,
		catalog: ItemCatalog,
	) {
		self.position_of =
			catalog.all().iter().enumerate().map(|(at, item)| (item.full_type(), at)).collect();
		self.catalog = catalog;
	}

	/// The position of the script with this full type (`Base.Axe`); a type without a module is looked up in `Base`.
	pub fn position_of(
		&self,
		full_type: &str,
	) -> Option<usize> {
		let script = self.catalog.get(full_type)?;
		self.position_of.get(&script.full_type()).copied()
	}

	/// The script at a position.
	pub fn script(
		&self,
		position: usize,
	) -> Option<&ItemScript> {
		self.catalog.all().get(position)
	}

	/// The full types of all scripts, in catalog order.
	pub fn full_types(&self) -> Vec<String> {
		self.catalog.all().iter().map(|item| item.full_type()).collect()
	}

	/// How many scripts there are.
	pub fn script_count(&self) -> usize {
		self.catalog.all().len()
	}

	/// The positions of the scripts that carry a tag, given in stored form (`base:ismemento`), in the order of their first definition.
	pub fn positions_with_tag(
		&self,
		tag: &str,
	) -> Vec<usize> {
		self.catalog
			.all()
			.iter()
			.enumerate()
			.filter(|(_, item)| item.has_tag(tag))
			.map(|(at, _)| at)
			.collect()
	}
}

/// The start of the name of an item's icon texture (spec/ui/textures.md X18, X23).
pub const ICON_TEXTURE_PREFIX: &str = "Item_";
const ICON_KEY: &str = "icon";
const NO_ICON: &str = "None";
/// The ending a picture name may carry.
const PICTURE_ENDING: &str = ".png";

/// The name of the texture of an item's icon, `Item_<icon>`: the icon the script names (without an ending `.png`), else the first icon it lists for its
/// texture (the stock gives `Item_Hammer` to an item that names no icon and lists `Hammer` first; oracle row `ui.tex.icon.001`). None when the script has no icon.
pub fn icon_texture_name(script: &ItemScript) -> Option<String> {
	let named = script.key_text(ICON_KEY).filter(|icon| *icon != NO_ICON);
	let icon = named.or_else(|| script.icons_for_texture().first().map(String::as_str))?;
	Some(format!("{ICON_TEXTURE_PREFIX}{}", icon.strip_suffix(PICTURE_ENDING).unwrap_or(icon)))
}
