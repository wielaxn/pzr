//! Draws the pictures of the floor items a picture's squares name, once each, into the sprite library.

use std::path::Path;

use super::{ItemLooks, ItemModels, floor_item_from_name, item_picture};
use crate::sprites::SpriteLibrary;

/// Makes the picture of every floor item name in `names` that the library has none for. A name whose item type has no model, or whose model
/// cannot be read, gets no picture and is remembered, so the item is not drawn and not asked for again.
pub fn draw_item_pictures<'a>(
	names: impl IntoIterator<Item = &'a str>,
	library: &mut SpriteLibrary,
	looks: &ItemLooks,
	models: &mut ItemModels,
	install: &Path,
) {
	for name in names {
		let Some(item) = floor_item_from_name(name, (0, 0, 0)) else {
			continue;
		};
		library.drawn_alone(name, || {
			let look = looks.get(&item.full_type)?;
			let model = models.model_of(install, look)?;
			item_picture(&item, look, &model)
		});
	}
}
