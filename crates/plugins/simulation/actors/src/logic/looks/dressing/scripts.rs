//! Which item script gives a clothing item file its item. spec: data.clothing.outfits.001 O6.

use std::collections::HashMap;

use pz_data_items::items::ItemCatalog;
use pz_items::clothing_cover::ClothingCover;

/// The item an outfit wears for a clothing item file: its full type and its body location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClothingScript {
	pub item_type: String,
	pub location: String,
}

/// The map from `ClothingItem` texts (exact, case sensitive) to the item scripts that name them.
#[derive(Debug, Clone, Default)]
pub struct ClothingScripts {
	by_clothing_item: HashMap<String, ClothingScript>,
	/// What each clothing item's script covers and defends, by the item's full type.
	covers: HashMap<String, ClothingCover>,
}

impl ClothingScripts {
	/// Adds a script; when two scripts use one clothing item name the later one wins. A script with no body
	/// location (neither `BodyLocation` nor `CanBeEquipped`) gives no item.
	pub fn add(
		&mut self,
		clothing_item: &str,
		item_type: &str,
		location: Option<&str>,
	) {
		let Some(location) = location.filter(|location| !location.is_empty()) else {
			self.by_clothing_item.remove(clothing_item);
			return;
		};
		self.by_clothing_item.insert(
			clothing_item.to_owned(),
			ClothingScript {
				item_type: item_type.to_owned(),
				location: location.to_owned(),
			},
		);
	}

	/// Reads the item scripts that name a clothing item, in catalog order.
	pub fn from_catalog(catalog: &ItemCatalog) -> ClothingScripts {
		let mut scripts = ClothingScripts::default();
		for item in catalog.all() {
			let Some(clothing_item) = item.clothing_item() else {
				continue;
			};
			let location = item
				.key_text("bodylocation")
				.or_else(|| item.key_text("canbeequipped"))
				.map(pz_data::script::trim_script);
			scripts.add(clothing_item, &item.full_type(), location);
			scripts.covers.insert(item.full_type(), ClothingCover::from_script(item));
		}
		scripts
	}

	/// The parts the item of this full type covers and its defenses, when the install's scripts have it.
	pub fn cover_of_type(
		&self,
		item_type: &str,
	) -> Option<&ClothingCover> {
		self.covers.get(item_type)
	}

	pub fn get(
		&self,
		clothing_item: &str,
	) -> Option<&ClothingScript> {
		self.by_clothing_item.get(clothing_item)
	}

	/// The clothing item file that the item with the full type (`Base.MakeUp_LipsRed`) names.
	pub fn clothing_item_of_type(
		&self,
		item_type: &str,
	) -> Option<&str> {
		self.by_clothing_item
			.iter()
			.find(|(_, script)| script.item_type == item_type)
			.map(|(clothing_item, _)| clothing_item.as_str())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn names_compare_exactly_and_the_later_script_wins() {
		let mut scripts = ClothingScripts::default();
		scripts.add("Shirt", "Base.ShirtA", Some("base:shirt"));
		scripts.add("Shirt", "Base.ShirtB", Some("base:shirt"));
		assert_eq!(scripts.get("Shirt").unwrap().item_type, "Base.ShirtB");
		assert!(scripts.get("shirt").is_none());
	}

	#[test]
	fn a_script_without_a_location_gives_no_item() {
		let mut scripts = ClothingScripts::default();
		scripts.add("Shirt", "Base.ShirtA", None);
		scripts.add("Hat", "Base.Hat", Some(""));
		assert!(scripts.get("Shirt").is_none() && scripts.get("Hat").is_none());
	}
}
