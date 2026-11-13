//! The sprites the Lua looks up by name (`IsoSpriteManager.getSprite`) and the property containers of them (spec/sim/live-start.md LS31): a sprite is made
//! the first time its name is asked for, with the properties and flags the tile definitions give it when they are loaded, and the Lua's changes to its
//! properties stay (spec/data/tile-definitions.md L3, L4).

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::rc::Rc;

/// Where the properties of the tile definitions come from: the sprite name table the build read.
pub trait SpriteDefinitions: Debug {
	/// The properties of the sprite of this name, each flag as a name with an empty text; none for a name the definitions do not have.
	fn properties_of(
		&self,
		name: &str,
	) -> Option<BTreeMap<String, String>>;
}

/// One sprite: its name and its properties, a name and a text value each (a flag has an empty text).
#[derive(Clone, Debug, Default)]
pub struct SpriteEntry {
	pub name: String,
	pub properties: BTreeMap<String, String>,
}

/// The sprites made so far; a sprite's number is its place in the list.
#[derive(Clone, Debug, Default)]
pub struct SpriteBook {
	sprites: Vec<SpriteEntry>,
	definitions: Option<Rc<dyn SpriteDefinitions>>,
}

impl SpriteBook {
	/// Gives the sprites the properties of the tile definitions: the ones made so far take them in place of what they had, the ones made later start
	/// with them.
	pub fn use_definitions(
		&mut self,
		definitions: Rc<dyn SpriteDefinitions>,
	) {
		for sprite in &mut self.sprites {
			if let Some(properties) = definitions.properties_of(&sprite.name) {
				sprite.properties = properties;
			}
		}
		self.definitions = Some(definitions);
	}

	/// The number of the sprite of this name, made when it has none yet.
	pub fn number_of(
		&mut self,
		name: &str,
	) -> usize {
		if let Some(at) = self.sprites.iter().position(|sprite| sprite.name == name) {
			return at;
		}
		let properties = self
			.definitions
			.as_ref()
			.and_then(|definitions| definitions.properties_of(name))
			.unwrap_or_default();
		self.sprites.push(SpriteEntry {
			name: name.to_owned(),
			properties,
		});
		self.sprites.len() - 1
	}

	pub fn get(
		&self,
		number: usize,
	) -> Option<&SpriteEntry> {
		self.sprites.get(number)
	}

	pub fn get_mut(
		&mut self,
		number: usize,
	) -> Option<&mut SpriteEntry> {
		self.sprites.get_mut(number)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_name_asked_twice_is_the_same_sprite() {
		let mut book = SpriteBook::default();
		let first = book.number_of("floors_01_0");
		let other = book.number_of("walls_01_0");
		assert_ne!(first, other);
		assert_eq!(book.number_of("floors_01_0"), first);
		book.get_mut(first).unwrap().properties.insert("IsMoveAble".to_owned(), String::new());
		assert!(book.get(first).unwrap().properties.contains_key("IsMoveAble"));
	}

	#[derive(Debug)]
	struct OneSprite;

	impl SpriteDefinitions for OneSprite {
		fn properties_of(
			&self,
			name: &str,
		) -> Option<BTreeMap<String, String>> {
			(name == "walls_01_0")
				.then(|| BTreeMap::from([("Material".to_owned(), "Wood".to_owned())]))
		}
	}

	#[test]
	fn a_sprite_made_after_the_definitions_load_has_their_properties() {
		let mut book = SpriteBook::default();
		let before = book.number_of("walls_01_0");
		book.use_definitions(Rc::new(OneSprite));
		let after = book.number_of("walls_01_0");
		let unknown = book.number_of("zzz_missing_0");
		assert_eq!(after, before);
		assert!(book.get(before).unwrap().properties.contains_key("Material"));
		assert!(book.get(unknown).unwrap().properties.is_empty());
		let mut fresh = SpriteBook::default();
		fresh.use_definitions(Rc::new(OneSprite));
		let made = fresh.number_of("walls_01_0");
		assert_eq!(
			fresh.get(made).unwrap().properties.get("Material").map(String::as_str),
			Some("Wood")
		);
	}

	#[test]
	fn a_number_that_was_never_made_is_no_sprite() {
		assert!(SpriteBook::default().get(3).is_none());
	}
}
