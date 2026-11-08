//! The sound scripts' view: what a game sound name plays. Built by the client from the data catalogue
//! (`spec/data/sounds.md`) and handed in, so this crate needs no data crate.

use std::collections::HashMap;

/// The volume group a sound plays in (spec data.sounds.parse.001, S3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundMaster {
	/// Ordinary sound effects.
	Primary,
	/// Ambience.
	Ambient,
	/// Music.
	Music,
	/// Vehicle engines.
	VehicleEngine,
}

impl SoundMaster {
	/// The master as the scripts write it.
	pub fn name(self) -> &'static str {
		match self {
			SoundMaster::Primary => "Primary",
			SoundMaster::Ambient => "Ambient",
			SoundMaster::Music => "Music",
			SoundMaster::VehicleEngine => "VehicleEngine",
		}
	}

	/// The master for a script's text; exact case, none for anything else.
	pub fn from_name(name: &str) -> Option<SoundMaster> {
		[SoundMaster::Primary, SoundMaster::Ambient, SoundMaster::Music, SoundMaster::VehicleEngine]
			.into_iter()
			.find(|master| master.name() == name)
	}
}

/// One thing a sound can play: an event of the banks or a loose sound file.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundClip {
	/// The name of an event, written without the `event:/` prefix.
	pub event: Option<String>,
	/// A loose sound file.
	pub file: Option<String>,
	/// Volume the script gives the clip.
	pub volume: f32,
	/// Pitch the script gives the clip.
	pub pitch: f32,
	/// Distance the script gives as the nearest, if it does.
	pub distance_min: Option<i32>,
	/// Distance the script gives as the farthest, if it does.
	pub distance_max: Option<i32>,
	/// Whether the script asks for the clip to stop at once rather than fade.
	pub stop_immediate: bool,
}

impl SoundClip {
	/// A clip that plays an event, every other setting at its default.
	pub fn event(name: &str) -> SoundClip {
		SoundClip {
			event: Some(name.to_owned()),
			file: None,
			volume: 1.0,
			pitch: 1.0,
			distance_min: None,
			distance_max: None,
			stop_immediate: false,
		}
	}

	/// A clip that plays a loose file, every other setting at its default.
	pub fn file(path: &str) -> SoundClip {
		SoundClip {
			event: None,
			file: Some(path.to_owned()),
			..SoundClip::event("")
		}
	}
}

/// A game sound name and the clips it can play.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundScript {
	/// The name Lua and the engine play it by.
	pub name: String,
	/// The script's grouping (`Item`, `Player`, `UI` ...).
	pub category: String,
	/// Whether it loops until stopped.
	pub looped: bool,
	/// The volume group it plays in.
	pub master: SoundMaster,
	/// Whether the sound is heard from a place.
	pub is_3d: bool,
	/// Most sounds one emitter may play at once from this script; -1 for no limit. Stored, not enforced: whether the game
	/// or the event enforces it is an open question (docs/design/audio.md, section 11).
	pub max_instances_per_emitter: i32,
	/// What it can play; one is chosen uniformly at random each time.
	pub clips: Vec<SoundClip>,
}

impl SoundScript {
	/// A sound with the script defaults: category `General`, not looped, master `Primary`, positional, no limit, no clips.
	pub fn new(name: &str) -> SoundScript {
		SoundScript {
			name: name.to_owned(),
			category: "General".to_owned(),
			looped: false,
			master: SoundMaster::Primary,
			is_3d: true,
			max_instances_per_emitter: -1,
			clips: Vec::new(),
		}
	}
}

/// Every game sound that has at least one clip, keyed by name.
#[derive(Debug, Clone, Default)]
pub struct SoundTable {
	scripts: Vec<SoundScript>,
	by_name: HashMap<String, usize>,
}

impl SoundTable {
	/// An empty table.
	pub fn new() -> SoundTable {
		SoundTable::default()
	}

	/// Adds a sound. One with no clip is not in the table; one with a name already there replaces it in its place (S10).
	pub fn insert(
		&mut self,
		script: SoundScript,
	) {
		if script.clips.is_empty() {
			return;
		}
		if let Some(&index) = self.by_name.get(&script.name) {
			self.scripts[index] = script;
			return;
		}
		self.by_name.insert(script.name.clone(), self.scripts.len());
		self.scripts.push(script);
	}

	/// The sound of a name.
	pub fn get(
		&self,
		name: &str,
	) -> Option<&SoundScript> {
		self.by_name.get(name).map(|&index| &self.scripts[index])
	}

	/// Whether the table has a sound of this name.
	pub fn is_known(
		&self,
		name: &str,
	) -> bool {
		self.by_name.contains_key(name)
	}

	/// How many sounds the table holds.
	pub fn len(&self) -> usize {
		self.scripts.len()
	}

	/// Whether the table holds no sound.
	pub fn is_empty(&self) -> bool {
		self.scripts.is_empty()
	}

	/// The distinct categories, sorted by text.
	pub fn categories(&self) -> Vec<&str> {
		let mut categories: Vec<&str> =
			self.scripts.iter().map(|script| script.category.as_str()).collect();
		categories.sort_unstable();
		categories.dedup();
		categories
	}

	/// The names of a category's sounds in table order.
	pub fn sounds_in_category(
		&self,
		category: &str,
	) -> Vec<&str> {
		self.scripts
			.iter()
			.filter(|script| script.category == category)
			.map(|script| script.name.as_str())
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn script(
		name: &str,
		category: &str,
		events: &[&str],
	) -> SoundScript {
		let mut script = SoundScript::new(name);
		script.category = category.to_owned();
		script.clips = events.iter().map(|event| SoundClip::event(event)).collect();
		script
	}

	#[test]
	fn a_sound_with_no_clip_is_not_in_the_table() {
		let mut table = SoundTable::new();
		table.insert(script("Silent", "Item", &[]));
		assert!(!table.is_known("Silent"));
		assert!(table.is_empty());
	}

	#[test]
	fn a_sound_inserted_again_replaces_the_earlier_one_in_its_place() {
		let mut table = SoundTable::new();
		table.insert(script("A", "Item", &["One"]));
		table.insert(script("B", "Item", &["Two"]));
		table.insert(script("A", "Player", &["Three"]));
		assert_eq!(table.len(), 2);
		assert_eq!(table.get("A").map(|s| s.category.as_str()), Some("Player"));
		assert_eq!(table.sounds_in_category("Item"), vec!["B"]);
	}

	#[test]
	fn categories_are_sorted_and_lists_follow_table_order() {
		let mut table = SoundTable::new();
		table.insert(script("C", "Zombie", &["x"]));
		table.insert(script("B", "Item", &["x"]));
		table.insert(script("A", "Item", &["x"]));
		assert_eq!(table.categories(), vec!["Item", "Zombie"]);
		assert_eq!(table.sounds_in_category("Item"), vec!["B", "A"]);
	}

	#[test]
	fn masters_are_written_with_exact_case() {
		assert_eq!(SoundMaster::from_name("VehicleEngine"), Some(SoundMaster::VehicleEngine));
		assert_eq!(SoundMaster::from_name("primary"), None);
		assert_eq!(SoundMaster::Ambient.name(), "Ambient");
	}
}
