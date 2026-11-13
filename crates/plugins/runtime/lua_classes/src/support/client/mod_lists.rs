//! The named lists of active mods (`ActiveMods.getById`): the ids `default`, `currentGame` and `loaded`, each with its mods and its map order
//! (spec/ui/core-and-misc-api.md N10). The list `default` starts from the file `mods/default.txt` of the cache folder (spec/ui/boot-and-flow.md B8).

use std::path::Path;

// pzr:dev D250 mods are not read: the lists hold only what `mods/default.txt` names and no mod folder is looked up
/// The folder and file the default list is kept in, below the cache folder (B8).
const DEFAULT_LIST_FILE: &str = "mods/default.txt";
/// The id of the list the mod screen edits.
pub const DEFAULT_LIST: &str = "default";
/// The id of the list of the set actually loaded in the current Lua world.
pub const LOADED_LIST: &str = "loaded";
/// The version a list file must hold to be read (B8: another version reads as empty).
const LIST_FILE_VERSION: &str = "1";

/// The mods and the map order of one list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModList {
	pub mods: Vec<String>,
	pub maps: Vec<String>,
}

impl ModList {
	/// Reads the script format of `mods/default.txt`: `VERSION = 1`, a block `mods` of `mod = id` lines and a block `maps` of `map = name` lines.
	/// A file of another version reads as empty (B8).
	pub fn from_file_text(text: &str) -> ModList {
		let mut list = ModList::default();
		let mut version_ok = false;
		for line in text.lines() {
			let line = line.trim().trim_end_matches(',').trim();
			let Some((key, value)) = line.split_once('=') else {
				continue;
			};
			let (key, value) = (key.trim(), value.trim());
			match key {
				"VERSION" => version_ok = value == LIST_FILE_VERSION,
				"mod" if !value.is_empty() => list.mods.push(value.to_owned()),
				"map" if !value.is_empty() => list.maps.push(value.to_owned()),
				_ => {}
			}
		}
		if version_ok {
			list
		} else {
			ModList::default()
		}
	}

	/// Whether the mod `id` is in the list.
	pub fn is_active(
		&self,
		id: &str,
	) -> bool {
		self.mods.iter().any(|mod_id| mod_id == id)
	}

	/// Puts the mod at the end of the list, or takes it out.
	pub fn set_active(
		&mut self,
		id: &str,
		active: bool,
	) {
		let present = self.is_active(id);
		if active && !present {
			self.mods.push(id.to_owned());
		} else if !active && present {
			self.mods.retain(|mod_id| mod_id != id);
		}
	}
}

/// All the lists the Lua asked for, by id. A list is an object of the class `ActiveMods` named by its position here.
#[derive(Debug, Default)]
pub struct ModLists {
	lists: Vec<(String, ModList)>,
	ready: bool,
}

impl ModLists {
	/// Reads the file of the default list from the cache folder once, and makes the loaded set the same (the activation at boot, B1 step 7).
	pub fn start_from(
		&mut self,
		cache_dir: Option<&Path>,
	) {
		if self.ready {
			return;
		}
		self.ready = true;
		let text = cache_dir
			.map(|dir| dir.join(DEFAULT_LIST_FILE))
			.and_then(|path| std::fs::read_to_string(path).ok())
			.unwrap_or_default();
		let default = ModList::from_file_text(&text);
		self.lists.push((DEFAULT_LIST.to_owned(), default.clone()));
		self.lists.push((LOADED_LIST.to_owned(), default));
	}

	/// The position of the list named `id` (compared ignoring case after trimming); an unknown id makes an empty list that stays.
	pub fn index_of(
		&mut self,
		id: &str,
	) -> usize {
		let wanted = id.trim().to_lowercase();
		if let Some(at) = self.lists.iter().position(|(name, _)| *name == wanted) {
			return at;
		}
		self.lists.push((wanted, ModList::default()));
		self.lists.len() - 1
	}

	pub fn list(
		&self,
		index: usize,
	) -> Option<&ModList> {
		self.lists.get(index).map(|(_, list)| list)
	}

	pub fn list_mut(
		&mut self,
		index: usize,
	) -> Option<&mut ModList> {
		self.lists.get_mut(index).map(|(_, list)| list)
	}

	/// Whether the mods of the list differ from the loaded set (order matters): the menu then resets the Lua before a game (B14b).
	pub fn requires_reset(
		&self,
		index: usize,
	) -> bool {
		let loaded =
			self.lists.iter().find(|(name, _)| name == LOADED_LIST).map(|(_, list)| &list.mods);
		self.list(index).map(|list| &list.mods) != loaded
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_default_file_is_read_in_its_script_format() {
		let text =
			"VERSION = 1,\nmods\n{\n\tmod = a,\n\tmod = b,\n}\nmaps\n{\n\tmap = Muldraugh,\n}\n";
		let list = ModList::from_file_text(text);
		assert_eq!(list.mods, ["a", "b"]);
		assert_eq!(list.maps, ["Muldraugh"]);
	}

	#[test]
	fn another_version_reads_as_empty() {
		assert_eq!(
			ModList::from_file_text("VERSION = 2,\nmods\n{\n\tmod = a,\n}\n"),
			ModList::default()
		);
		assert_eq!(ModList::from_file_text(""), ModList::default());
	}

	#[test]
	fn ids_compare_ignoring_case_and_unknown_ids_make_a_list() {
		let mut lists = ModLists::default();
		lists.start_from(None);
		let current = lists.index_of(" CurrentGame ");
		assert_eq!(lists.index_of("currentgame"), current);
		assert_ne!(current, lists.index_of(DEFAULT_LIST));
	}

	#[test]
	fn a_list_that_differs_from_the_loaded_set_needs_a_reset() {
		let mut lists = ModLists::default();
		lists.start_from(None);
		let current = lists.index_of("currentGame");
		assert!(!lists.requires_reset(current));
		lists.list_mut(current).unwrap().set_active("a", true);
		assert!(lists.requires_reset(current));
	}
}
