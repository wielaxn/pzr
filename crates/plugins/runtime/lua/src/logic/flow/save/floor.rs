//! The items lying on the floors of the world, in a file of their own beside the stock's files: `pzr_floor_items.bin`.
//!
//! The stock keeps them as objects in the chunk files; this build writes no chunk files yet (queue SAVE-CHUNKS), so the items the player dropped would be lost.
//! The file holds, per item, its square, its place in the square, the world age it was dropped at and the item's record, in the codecs of the save format.

use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{FloorPlacement, FloorSquare, ItemStore};
use pz_save::item::ItemOrRaw;
use pz_save::{Reader, SaveResult, Writer};

use super::items::{item_record, restore_item};
use super::registry::ItemRegistry;

/// The name of the file in the world's folder.
// pzr:ext D672 the floor items are kept in `pzr_floor_items.bin` until the chunk files are written; the stock ignores the file
pub const FLOOR_ITEMS_FILE: &str = "pzr_floor_items.bin";
/// The version of the file's layout.
const FILE_VERSION: i32 = 1;

/// The bytes of the file for the items on the floors of the store.
pub fn encode(
	store: &ItemStore,
	registry: &ItemRegistry,
) -> SaveResult<Vec<u8>> {
	let mut entries: Vec<(FloorSquare, pz_items::inventory::FloorItem)> = store
		.floor_squares()
		.flat_map(|(square, items)| items.iter().map(move |item| (square, *item)))
		.collect();
	entries.sort_by_key(|(square, _)| (square.z, square.y, square.x));
	let mut writer = Writer::new();
	writer.i32(FILE_VERSION);
	let kept: Vec<_> = entries
		.iter()
		.filter_map(|(square, placed)| Some((square, placed, item_record(store, placed.item, registry)?)))
		.collect();
	writer.i32(kept.len() as i32);
	for (square, placed, record) in kept {
		writer.i32(square.x);
		writer.i32(square.y);
		writer.i32(square.z);
		writer.f32(placed.x);
		writer.f32(placed.y);
		writer.f32(placed.z);
		writer.f64(placed.drop_time);
		ItemOrRaw::Item(Box::new(record)).write(&mut writer)?;
	}
	Ok(writer.into_bytes())
}

/// Puts the items of the file on the floors of the store, in the file's order; an item that cannot be made is left out.
pub fn restore(
	bytes: &[u8],
	scripts: &ItemEnvironment,
	store: &mut ItemStore,
	registry: &ItemRegistry,
) -> SaveResult<usize> {
	let mut reader = Reader::new(bytes);
	let _version = reader.i32()?;
	let count = reader.length_i32("floor item count")?;
	let mut restored = 0;
	for _ in 0..count {
		let square = FloorSquare {
			x: reader.i32()?,
			y: reader.i32()?,
			z: reader.i32()?,
		};
		let placement = FloorPlacement::at(reader.f32()?, reader.f32()?, reader.f32()?, reader.f64()?);
		let ItemOrRaw::Item(record) = ItemOrRaw::read(&mut reader, registry.kinds())? else {
			continue;
		};
		if let Ok(item) = restore_item(&record, scripts, store, registry) {
			store.place_on_floor_with(square, item, placement);
			restored += 1;
		}
	}
	Ok(restored)
}
