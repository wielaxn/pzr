use std::collections::HashMap;

use super::Clip;

/// Clips by name. The name is the animation set's name inside the file, not the file name (spec animation-clips AC4).
///
/// Five stock files define a name that another file defines too. Which definition the game keeps is not measured (question R-clipdup), so
/// this library keeps the first one added and counts the others; the caller adds files in a fixed order (sorted by path) to make the choice
/// repeatable.
#[derive(Debug, Default)]
pub struct ClipLibrary {
	clips: Vec<Clip>,
	by_name: HashMap<String, usize>,
	duplicates: usize,
}

impl ClipLibrary {
	/// An empty library.
	pub fn new() -> Self {
		Self::default()
	}

	/// Adds a clip; returns false (and drops the clip) when its name is already taken.
	pub fn add(&mut self, clip: Clip) -> bool {
		let key = clip.name.to_ascii_lowercase();
		if self.by_name.contains_key(&key) {
			self.duplicates += 1;
			return false;
		}
		self.by_name.insert(key, self.clips.len());
		self.clips.push(clip);
		true
	}

	/// The clip of that name, matched ignoring case.
	pub fn get(&self, name: &str) -> Option<&Clip> {
		let index = self.by_name.get(&name.to_ascii_lowercase())?;
		self.clips.get(*index)
	}

	/// How many clips the library holds.
	pub fn len(&self) -> usize {
		self.clips.len()
	}

	/// True when the library holds no clip.
	pub fn is_empty(&self) -> bool {
		self.clips.is_empty()
	}

	/// How many clips were dropped because their name was already taken.
	pub fn duplicate_names(&self) -> usize {
		self.duplicates
	}

	/// All clips in the order they were added.
	pub fn iter(&self) -> impl Iterator<Item = &Clip> {
		self.clips.iter()
	}
}
