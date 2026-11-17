//! The item registry of a world folder: the number each item type has in the saved files, and the dictionary file that names them (spec/save/world-dictionary.md W1,
//! W2). The stock assigns its numbers in an order this build does not know (QUESTIONS save.dictionary.order.001), so a world of ours numbers the item scripts in the
//! order the install defines them; the dictionary file it writes says so, which is all a reader needs.

use std::collections::HashMap;

use pz_items::environment::ItemEnvironment;
use pz_save::SaveString;
use pz_save::item::{ItemKind, ItemKindSource, KindTable};
use pz_save::world::{DICTIONARY_VERSION, DictionaryEntry, WorldDictionary};

/// The mod that registers the game's own scripts.
const VANILLA_MOD: &str = "pz-vanilla";
/// The prefix the script type of an item carries (`base:food`).
const SCRIPT_TYPE_PREFIX: &str = "base:";
const MODULE_SEPARATOR: char = '.';

// pzr:dev D676 the item types are numbered in the install's script order and the dictionary lists the item types only
/// The numbers of the item types of one world.
pub struct ItemRegistry {
	full_types: Vec<String>,
	numbers: HashMap<String, i16>,
	kinds: KindTable,
	modules: Vec<String>,
}

impl ItemRegistry {
	/// Numbers the items of the install's scripts in their order.
	pub fn from_scripts(scripts: &ItemEnvironment) -> ItemRegistry {
		let mut full_types = Vec::new();
		let mut numbers = HashMap::new();
		let mut kinds = KindTable::default();
		let mut modules: Vec<String> = Vec::new();
		for (index, script) in scripts.catalog.all().iter().enumerate() {
			let Ok(number) = i16::try_from(index) else {
				break;
			};
			let full_type = script.full_type();
			if !modules.iter().any(|module| module == script.module()) {
				modules.push(script.module().to_owned());
			}
			kinds.insert(number, kind_of(script.item_type()));
			numbers.insert(full_type.clone(), number);
			full_types.push(full_type);
		}
		ItemRegistry {
			full_types,
			numbers,
			kinds,
			modules,
		}
	}

	/// The number of an item type; none for a type the scripts do not define.
	pub fn number_of(
		&self,
		full_type: &str,
	) -> Option<i16> {
		self.numbers.get(full_type).copied()
	}

	/// The item type a number stands for.
	pub fn full_type_of(
		&self,
		number: i16,
	) -> Option<&str> {
		self.full_types.get(usize::try_from(number).ok()?).map(String::as_str)
	}

	/// The kinds the item records of this world are read with.
	pub fn kinds(&self) -> &dyn ItemKindSource {
		&self.kinds
	}

	/// The kind of the item with this number.
	pub fn kind_of_number(
		&self,
		number: i16,
	) -> ItemKind {
		self.kinds.kind_of(number).unwrap_or(ItemKind::Plain)
	}

	/// The dictionary file of this registry: the item types only, no entity, object name or sprite name.
	pub fn dictionary(&self) -> WorldDictionary {
		let items: Vec<DictionaryEntry> = self
			.full_types
			.iter()
			.enumerate()
			.map(|(number, full_type)| self.entry(number as i16, full_type))
			.collect();
		WorldDictionary {
			version: DICTIONARY_VERSION,
			next_registry_id: items.len() as i16,
			next_object_name_id: 0,
			next_sprite_name_id: 0,
			mods: vec![SaveString::from(VANILLA_MOD)],
			modules: self.modules.iter().map(|module| SaveString::from(module.as_str())).collect(),
			items,
			entities: Vec::new(),
			object_names: Vec::new(),
			sprite_names: Vec::new(),
			string_registers: Vec::new(),
			script_registers: Vec::new(),
		}
	}

	fn entry(
		&self,
		number: i16,
		full_type: &str,
	) -> DictionaryEntry {
		let (module, name) = full_type.split_once(MODULE_SEPARATOR).unwrap_or(("", full_type));
		let module_index = self.modules.iter().position(|held| held == module).unwrap_or(0);
		DictionaryEntry {
			id: number,
			module: module_index as i16,
			name: SaveString::from(name),
			exists_in_vanilla: true,
			obsolete: false,
			removed: false,
			mod_index: None,
			overridden_by: None,
		}
	}
}

/// The kind of item record an item script's type makes.
fn kind_of(script_type: Option<&str>) -> ItemKind {
	let name = script_type.map(|text| text.strip_prefix(SCRIPT_TYPE_PREFIX).unwrap_or(text));
	name.and_then(ItemKind::from_script_type).unwrap_or(ItemKind::Plain)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_script_type_gives_the_kind_of_record() {
		assert_eq!(kind_of(Some("base:food")), ItemKind::Food);
		assert_eq!(kind_of(Some("base:weapon")), ItemKind::Weapon);
		assert_eq!(kind_of(Some("Clothing")), ItemKind::Clothing);
		assert_eq!(kind_of(None), ItemKind::Plain);
	}
}
