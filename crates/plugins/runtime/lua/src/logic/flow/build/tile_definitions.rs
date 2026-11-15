//! The tile definitions as the Lua's sprites see them (spec/data/tile-definitions.md): the properties of a sprite by name, from the sprite table the
//! build read.

use std::collections::BTreeMap;
use std::sync::Arc;

use pz_data_tiles::{FLAG_TYPES, SpriteTable};
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;

/// The sprite table, shared with the world the build makes.
#[derive(Debug)]
pub struct TileDefinitions(pub Arc<SpriteTable>);

impl SpriteDefinitions for TileDefinitions {
	fn properties_of(
		&self,
		name: &str,
	) -> Option<BTreeMap<String, String>> {
		let sprite = self.0.sprites.get(name)?;
		let mut properties = (*sprite.properties).clone();
		for flag in sprite.flags.iter() {
			let flag_name = FLAG_TYPES[*flag];
			properties.entry(flag_name.to_owned()).or_default();
		}
		Some(properties)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_tiles::Sprite;

	#[test]
	fn a_sprites_flags_become_properties_with_an_empty_text() {
		let mut sprite = Sprite::for_tile("walls_01_0", 3);
		sprite.set_flag("solid");
		sprite.properties.insert("Material".to_owned(), "Wood".to_owned());
		let mut table = SpriteTable::default();
		table.sprites.insert("walls_01_0".to_owned(), sprite);
		let definitions = TileDefinitions(Arc::new(table));
		let properties = definitions.properties_of("walls_01_0").unwrap();
		assert_eq!(properties.get("Material").map(String::as_str), Some("Wood"));
		assert_eq!(properties.get("solid").map(String::as_str), Some(""));
		assert!(definitions.properties_of("nowhere_0").is_none());
	}
}
