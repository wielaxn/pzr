//! `tileDepthTextureAssignments.txt` (spec tile-definitions.md C7): a sprite that uses another sprite's depth
//! picture.

use std::collections::HashMap;

use super::grammar::{read_companion_text, read_version};

/// C2: the only version read.
const ONLY_VERSION: i32 = 1;
const VERSION_KEY: &str = "VERSION";

/// The assignments of one data set: sprite name to the sprite whose depth picture it uses.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DepthSet {
	pub source: String,
	assigned: HashMap<String, String>,
}

impl DepthSet {
	/// C7: the sprite whose depth picture a sprite uses, when the set has an entry for it.
	pub fn assigned(&self, sprite: &str) -> Option<&str> {
		self.assigned.get(sprite).map(String::as_str)
	}

	pub fn len(&self) -> usize {
		self.assigned.len()
	}

	pub fn is_empty(&self) -> bool {
		self.assigned.is_empty()
	}

	/// The sprite names with an entry, in no fixed order.
	pub fn sprites(&self) -> impl Iterator<Item = &str> {
		self.assigned.keys().map(String::as_str)
	}
}

/// C7: reads one file. Entries whose two names are equal, or whose right side is blank, are not stored; a later
/// entry for a name replaces an earlier one.
pub fn read_depth_assignments(source: &str, text: &str) -> (DepthSet, Vec<String>) {
	let mut set = DepthSet {
		source: source.to_owned(),
		assigned: HashMap::new(),
	};
	let Some(top) = read_companion_text(text) else {
		return (set, Vec::new());
	};
	if read_version(&top) != Some(ONLY_VERSION) {
		let problem =
			"depth assignments: the version is missing or not 1, nothing is read".to_owned();
		return (set, vec![problem]);
	}
	for (name, other) in top.pairs() {
		if name != VERSION_KEY && !other.is_empty() && name != other {
			set.assigned.insert(name, other);
		}
	}
	(set, Vec::new())
}

/// The assignment data sets in list order: the enabled mods in their order, then the stock set `game` last. A set
/// is looked up one at a time.
#[derive(Debug, Clone, Default)]
pub struct DepthManager {
	pub sets: Vec<DepthSet>,
}

impl DepthManager {
	/// C8: the first set that has the entry wins.
	pub fn assigned(&self, sprite: &str) -> Option<&str> {
		self.sets.iter().find_map(|set| set.assigned(sprite))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TEXT: &str = "depth { VERSION = 1, a_1 = a_0, b_5 = b_5, c_2 = , d_3 = a_0, a_1 = a_9, }";

	#[test]
	fn equal_names_and_blank_right_sides_are_not_stored_and_a_later_entry_wins() {
		let (set, problems) = read_depth_assignments("game", TEXT);
		assert!(problems.is_empty());
		assert_eq!(set.len(), 2);
		assert_eq!(set.assigned("a_1"), Some("a_9"));
		assert_eq!(set.assigned("d_3"), Some("a_0"));
		assert_eq!(set.assigned("b_5"), None);
		assert_eq!(set.assigned("c_2"), None);
		assert_eq!(set.assigned("VERSION"), None);
	}

	#[test]
	fn the_first_set_in_list_order_answers_and_other_versions_read_nothing() {
		let modded = read_depth_assignments("mod", "depth { VERSION = 1, a_1 = mod_0, }").0;
		let manager = DepthManager {
			sets: vec![modded, read_depth_assignments("game", TEXT).0],
		};
		assert_eq!(manager.assigned("a_1"), Some("mod_0"));
		assert_eq!(manager.assigned("d_3"), Some("a_0"));
		assert_eq!(manager.assigned("zz"), None);
		let (set, problems) = read_depth_assignments("game", "depth { VERSION = 2, a = b, }");
		assert!(set.is_empty() && problems.len() == 1);
		assert!(
			read_depth_assignments("game", "depth { a = b, }")
				.0
				.is_empty()
		);
		assert!(read_depth_assignments("game", "").0.is_empty());
	}
}
