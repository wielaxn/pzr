//! The tile catalog of a world: every sprite name with its [`SpriteId`] and its tile definition.
//!
//! The catalog wraps the sprite table of `pz-data-tiles`, which the map rules change while chunks are made (map-files O5: making a
//! window changes the definitions of its sprites for the rest of the run). Names the table does not know (the empty picture
//! of a plant in winter, a picture an erosion rule names without a tile definition) are added on demand and have no
//! definition.

use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use crate::objects::TileSprites;
use pz_data_tiles::Sprite;

use super::facts::SpriteFacts;
use super::walk_facts::WalkFacts;
use crate::view::SpriteId;

/// All sprite names of a world and what their definitions say.
///
/// The facts of every defined sprite are worked out once and kept by sprite id (reading them out of the definition costs about
/// 144 ns a call, and every square built or edited asks for those of each of its objects). The definitions change in one
/// place only, when a window is made (O5): [`TileCatalog::table_mut`] hands out a guard that works the facts of the sprites
/// that were changed out again when it goes away, so a cached fact is never older than the definition it came from. The walking
/// facts a path finder reads ([`WalkFacts`]) are kept the same way.
#[derive(Debug, Clone)]
pub struct TileCatalog {
	table: TileSprites,
	table_len: u32,
	facts: Vec<SpriteFacts>,
	walk_facts: Vec<WalkFacts>,
	extra_names: Vec<String>,
	extra_ids: HashMap<String, SpriteId>,
}

impl TileCatalog {
	/// A catalog over the tile table of an install (or an invented one in tests).
	pub fn new(table: TileSprites) -> TileCatalog {
		let facts =
			(0..table.len() as u32).map(|key| SpriteFacts::of_sprite(table.sprite(key))).collect();
		let walk_facts =
			(0..table.len() as u32).map(|key| WalkFacts::of_sprite(table.sprite(key))).collect();
		TileCatalog {
			table_len: table.len() as u32,
			facts,
			walk_facts,
			table,
			extra_names: Vec::new(),
			extra_ids: HashMap::new(),
		}
	}

	/// A catalog over invented tile definitions, by name.
	pub fn from_definitions(definitions: HashMap<String, Sprite>) -> TileCatalog {
		TileCatalog::new(TileSprites::new(definitions))
	}

	/// The id of a name, when the name is known.
	pub fn id(
		&self,
		name: &str,
	) -> Option<SpriteId> {
		match self.table.key(name) {
			Some(key) => Some(SpriteId(key)),
			None => self.extra_ids.get(name).copied(),
		}
	}

	/// The id of a name, adding the name when it is new.
	pub fn intern(
		&mut self,
		name: &str,
	) -> SpriteId {
		if let Some(id) = self.id(name) {
			return id;
		}
		let id = SpriteId(self.table_len + self.extra_names.len() as u32);
		self.extra_names.push(name.to_owned());
		self.extra_ids.insert(name.to_owned(), id);
		id
	}

	/// The name of a sprite. The id must come from this catalog.
	pub fn name(
		&self,
		id: SpriteId,
	) -> &str {
		match id.0.checked_sub(self.table_len) {
			None => self.table.name(id.0),
			Some(extra) => &self.extra_names[extra as usize],
		}
	}

	/// The tile definition of a sprite; `None` for a name the table does not define.
	pub fn sprite(
		&self,
		id: SpriteId,
	) -> Option<&Sprite> {
		(id.0 < self.table_len).then(|| self.table.sprite(id.0))
	}

	/// The facts of a sprite's definition (none for a name without one).
	pub fn facts(
		&self,
		id: SpriteId,
	) -> SpriteFacts {
		self.facts.get(id.0 as usize).copied().unwrap_or(SpriteFacts::NONE)
	}

	/// The walking facts of a sprite's definition (none for a name without one).
	pub fn walk_facts(
		&self,
		id: SpriteId,
	) -> WalkFacts {
		self.walk_facts.get(id.0 as usize).copied().unwrap_or_default()
	}

	/// The sprite table in the form the map rules take.
	pub fn table(&self) -> &TileSprites {
		&self.table
	}

	/// The sprite table the map rules change while chunks are made. The facts of the sprites that change are worked out again
	/// when the guard is dropped.
	pub(crate) fn table_mut(&mut self) -> TableEdit<'_> {
		TableEdit {
			catalog: self,
		}
	}

	fn refresh_changed_facts(&mut self) {
		for key in self.table.take_changed() {
			self.facts[key as usize] = SpriteFacts::of_sprite(self.table.sprite(key));
			self.walk_facts[key as usize] = WalkFacts::of_sprite(self.table.sprite(key));
		}
	}
}

/// The sprite table borrowed for changes; the catalog's facts catch up when it is dropped.
pub(crate) struct TableEdit<'a> {
	catalog: &'a mut TileCatalog,
}

impl Deref for TableEdit<'_> {
	type Target = TileSprites;

	fn deref(&self) -> &TileSprites {
		&self.catalog.table
	}
}

impl DerefMut for TableEdit<'_> {
	fn deref_mut(&mut self) -> &mut TileSprites {
		&mut self.catalog.table
	}
}

impl Drop for TableEdit<'_> {
	fn drop(&mut self) {
		self.catalog.refresh_changed_facts();
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn catalog() -> TileCatalog {
		let mut solid = Sprite::for_tile("walls_0", 7);
		solid.set_flag("solid");
		let floor = Sprite::for_tile("floors_0", 8);
		TileCatalog::from_definitions(HashMap::from([
			("walls_0".to_owned(), solid),
			("floors_0".to_owned(), floor),
		]))
	}

	#[test]
	fn names_and_ids_agree_and_definitions_give_facts() {
		let catalog = catalog();
		let wall = catalog.id("walls_0").expect("known name");
		assert_eq!(catalog.name(wall), "walls_0");
		assert!(catalog.facts(wall).has(SpriteFacts::SOLID));
		let floor = catalog.id("floors_0").expect("known name");
		assert_ne!(wall, floor);
		assert_eq!(catalog.facts(floor), SpriteFacts::NONE);
		assert_eq!(catalog.id("nothing_0"), None);
	}

	#[test]
	fn a_name_without_a_definition_is_added_once_and_has_no_facts() {
		let mut catalog = catalog();
		let empty = catalog.intern("");
		assert_eq!(catalog.intern(""), empty);
		assert_eq!(catalog.name(empty), "");
		assert!(catalog.sprite(empty).is_none());
		assert_eq!(catalog.facts(empty), SpriteFacts::NONE);
		let other = catalog.intern("made_up_3");
		assert_ne!(other, empty);
		assert_eq!(catalog.id("made_up_3"), Some(other));
		assert_eq!(catalog.name(other), "made_up_3");
	}

	#[test]
	fn making_a_window_works_out_the_facts_of_the_sprites_it_changed_again() {
		let mut window = Sprite::for_tile("win_0", 1);
		window.set_flag("windowW");
		window.properties.insert("WindowW".to_owned(), String::new());
		window.properties.insert("SmashedTileOffset".to_owned(), "1".to_owned());
		let smashed = Sprite::for_tile("win_1", 2);
		let mut catalog = TileCatalog::from_definitions(HashMap::from([
			("win_0".to_owned(), window),
			("win_1".to_owned(), smashed),
		]));
		let (window, smashed) = (catalog.id("win_0").unwrap(), catalog.id("win_1").unwrap());
		assert_eq!(catalog.facts(smashed), SpriteFacts::NONE);
		let key = window.0;
		catalog.table_mut().make_window(key);
		assert!(catalog.facts(smashed).has(SpriteFacts::WEST_EDGE.wall_like));
		for id in [window, smashed] {
			let defined = SpriteFacts::of_sprite(catalog.sprite(id).unwrap());
			assert_eq!(catalog.facts(id), defined, "{}", catalog.name(id));
			let walking = WalkFacts::of_sprite(catalog.sprite(id).unwrap());
			assert_eq!(catalog.walk_facts(id), walking, "{}", catalog.name(id));
		}
		assert!(catalog.walk_facts(smashed).west.window);
	}
}
