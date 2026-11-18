//! The items lying on the squares of a played game, as the pictures need them: which item, where on its square, how high and turned how far.

use std::collections::HashMap;

use pz_items::inventory::{ItemId, ItemStore};
use pz_render_shared::floor_items::FloorItem;
use pz_world::HighlightLook;

/// Every item on a floor of the store. The order of the squares is not defined, so the list is sorted by square and keeps each square's order
/// (the picture of a square draws its items in the order they were put down).
pub fn floor_items_of(
	store: &ItemStore,
	highlighted: &HashMap<ItemId, HighlightLook>,
) -> Vec<FloorItem> {
	let mut items: Vec<FloorItem> = store
		.floor_squares()
		.flat_map(|(square, lying)| {
			lying.iter().map(move |placed| {
				let item = store.item(placed.item);
				FloorItem {
					square: (square.x, square.y, square.z),
					full_type: item.full_type().to_owned(),
					offset: (f64::from(placed.x), f64::from(placed.y)),
					height: f64::from(placed.z),
					turn_degrees: item.fields().world_z_rotation().map_or(0.0, f64::from),
					highlight: highlighted.get(&placed.item).copied(),
				}
			})
		})
		.collect();
	// a stable sort keeps the order of one square's items
	items.sort_by_key(|item| item.square);
	items
}
