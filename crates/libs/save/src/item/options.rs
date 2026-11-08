//! The optional fields every item can carry, behind the item's second-level flag word
//! (spec save.items.record.001, I4b).

use crate::error::{SaveErrorKind, SaveResult};
use crate::lua_table::{EntityBlock, LuaTable};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32, flag_word};

const MOD_DATA: u64 = 1;
const ACTIVATED: u64 = 1 << 1;
const REPAIR_COUNT: u64 = 1 << 2;
const CUSTOM_NAME: u64 = 1 << 3;
const OPAQUE_DATA: u64 = 1 << 4;
const EXTRA_ITEMS: u64 = 1 << 5;
const CUSTOM_NAME_FLAG: u64 = 1 << 6;
const CUSTOM_WEIGHT: u64 = 1 << 7;
const KEY_ID: u64 = 1 << 8;
const REMOTE_CONTROL: u64 = 1 << 10;
const COLOUR: u64 = 1 << 11;
const WORKER_NAME: u64 = 1 << 12;
const WET_COOLDOWN: u64 = 1 << 13;
const FAVOURITE: u64 = 1 << 14;
const STASH_MAP: u64 = 1 << 15;
const INFECTED: u64 = 1 << 16;
const LOADED_AMMO: u64 = 1 << 17;
const ATTACHED_SLOT: u64 = 1 << 18;
const ATTACHED_SLOT_TYPE: u64 = 1 << 19;
const ATTACHED_TO_MODEL: u64 = 1 << 20;
const MAX_CAPACITY: u64 = 1 << 21;
const RECORDED_MEDIA_INDEX: u64 = 1 << 22;
const WORLD_SCALE: u64 = 1 << 24;
const INITIALISED: u64 = 1 << 25;
const ENTITY_BLOCK: u64 = 1 << 26;
const ANIMAL_TRACKS: u64 = 1 << 27;
const TEXTURE_NAME: u64 = 1 << 28;
const MODEL_INDEX: u64 = 1 << 29;
const WORLD_ROTATION: u64 = 1 << 30;

/// Bits with a field or a meaning in a version 251 file. Bit 512 carries nothing and bit 8388608
/// belongs to older files only, so both stay unlisted (spec primitives V2).
const LISTED_BITS: u64 = MOD_DATA
	| ACTIVATED
	| REPAIR_COUNT
	| CUSTOM_NAME
	| OPAQUE_DATA
	| EXTRA_ITEMS
	| CUSTOM_NAME_FLAG
	| CUSTOM_WEIGHT
	| KEY_ID
	| REMOTE_CONTROL
	| COLOUR
	| WORKER_NAME
	| WET_COOLDOWN
	| FAVOURITE
	| STASH_MAP
	| INFECTED
	| LOADED_AMMO
	| ATTACHED_SLOT
	| ATTACHED_SLOT_TYPE
	| ATTACHED_TO_MODEL
	| MAX_CAPACITY
	| RECORDED_MEDIA_INDEX
	| WORLD_SCALE
	| INITIALISED
	| ENTITY_BLOCK
	| TEXTURE_NAME
	| MODEL_INDEX
	| WORLD_ROTATION;

/// The remote control link of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteControl {
	/// The id of the linked device.
	pub id: i32,
	/// The range in squares.
	pub range: i32,
}

/// The optional properties of an item. An absent property means the item script's default.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemOptions {
	/// The item's mod data.
	pub mod_data: Option<LuaTable>,
	/// The item is switched on.
	pub activated: bool,
	/// How often the item was repaired.
	pub repair_count: Option<i16>,
	/// A custom name given by the player.
	pub custom_name: Option<SaveString>,
	/// Opaque item data (maps, notes).
	pub opaque_data: Option<Vec<u8>>,
	/// Registry ids of extra items.
	pub extra_item_ids: Option<Vec<i16>>,
	/// The item has a custom name (a flag with no data).
	pub custom_name_flag: bool,
	/// A custom weight.
	pub custom_weight: Option<f32>,
	/// The key id the item opens.
	pub key_id: Option<i32>,
	/// The remote control link.
	pub remote_control: Option<RemoteControl>,
	/// A colour (red, green, blue).
	pub colour: Option<[u8; 3]>,
	/// The worker name.
	pub worker_name: Option<SaveString>,
	/// The wet cooldown.
	pub wet_cooldown: Option<f32>,
	/// Marked as favourite.
	pub favourite: bool,
	/// The stash map name.
	pub stash_map: Option<SaveString>,
	/// The item is infected.
	pub infected: bool,
	/// The loaded ammunition count.
	pub loaded_ammo: Option<i32>,
	/// The attached slot.
	pub attached_slot: Option<i32>,
	/// The attached slot type.
	pub attached_slot_type: Option<SaveString>,
	/// The model the item is attached to.
	pub attached_to_model: Option<SaveString>,
	/// The maximum capacity.
	pub max_capacity: Option<i32>,
	/// The recorded media index.
	pub recorded_media_index: Option<i16>,
	/// The world scale.
	pub world_scale: Option<f32>,
	/// The item was initialised (set on every item the stock game writes).
	pub initialised: bool,
	/// Component data.
	pub entity: Option<EntityBlock>,
	/// A texture name when the icon differs from the script's.
	pub texture_name: Option<SaveString>,
	/// The model index.
	pub model_index: Option<i32>,
	/// The rotation on the floor (x, y, z).
	pub world_rotation: Option<[f32; 3]>,
}

impl ItemOptions {
	/// Reads the fields selected by the second-level word.
	pub fn read(reader: &mut Reader, word: u32) -> SaveResult<Self> {
		let word = word as u64;
		reader.check_flags("item second-level word", word, LISTED_BITS | ANIMAL_TRACKS)?;
		if word & ANIMAL_TRACKS != 0 {
			return Err(reader.error(SaveErrorKind::Unsupported("item animal tracks record")));
		}
		let has = |bit: u64| word & bit != 0;
		Ok(Self {
			mod_data: read_when(has(MOD_DATA), || LuaTable::read(reader))?,
			activated: has(ACTIVATED),
			repair_count: read_when(has(REPAIR_COUNT), || reader.i16())?,
			custom_name: read_when(has(CUSTOM_NAME), || reader.text())?,
			opaque_data: read_when(has(OPAQUE_DATA), || {
				let length = reader.length_i32("item opaque data length")?;
				Ok(reader.bytes(length)?.to_vec())
			})?,
			extra_item_ids: read_when(has(EXTRA_ITEMS), || {
				let count = reader.length_i32("extra item count")?;
				reader.list(count, |r| r.i16())
			})?,
			custom_name_flag: has(CUSTOM_NAME_FLAG),
			custom_weight: read_when(has(CUSTOM_WEIGHT), || reader.f32())?,
			key_id: read_when(has(KEY_ID), || reader.i32())?,
			remote_control: read_when(has(REMOTE_CONTROL), || {
				Ok(RemoteControl {
					id: reader.i32()?,
					range: reader.i32()?,
				})
			})?,
			colour: read_when(has(COLOUR), || reader.byte_array())?,
			worker_name: read_when(has(WORKER_NAME), || reader.text())?,
			wet_cooldown: read_when(has(WET_COOLDOWN), || reader.f32())?,
			favourite: has(FAVOURITE),
			stash_map: read_when(has(STASH_MAP), || reader.text())?,
			infected: has(INFECTED),
			loaded_ammo: read_when(has(LOADED_AMMO), || reader.i32())?,
			attached_slot: read_when(has(ATTACHED_SLOT), || reader.i32())?,
			attached_slot_type: read_when(has(ATTACHED_SLOT_TYPE), || reader.text())?,
			attached_to_model: read_when(has(ATTACHED_TO_MODEL), || reader.text())?,
			max_capacity: read_when(has(MAX_CAPACITY), || reader.i32())?,
			recorded_media_index: read_when(has(RECORDED_MEDIA_INDEX), || reader.i16())?,
			world_scale: read_when(has(WORLD_SCALE), || reader.f32())?,
			initialised: has(INITIALISED),
			entity: read_when(has(ENTITY_BLOCK), || EntityBlock::read(reader))?,
			texture_name: read_when(has(TEXTURE_NAME), || reader.text())?,
			model_index: read_when(has(MODEL_INDEX), || reader.i32())?,
			world_rotation: read_when(has(WORLD_ROTATION), || {
				Ok([reader.f32()?, reader.f32()?, reader.f32()?])
			})?,
		})
	}

	/// The second-level word that selects the fields present (0 when there are none).
	pub fn word(&self) -> u32 {
		flag_word(&[
			(MOD_DATA, self.mod_data.is_some()),
			(ACTIVATED, self.activated),
			(REPAIR_COUNT, self.repair_count.is_some()),
			(CUSTOM_NAME, self.custom_name.is_some()),
			(OPAQUE_DATA, self.opaque_data.is_some()),
			(EXTRA_ITEMS, self.extra_item_ids.is_some()),
			(CUSTOM_NAME_FLAG, self.custom_name_flag),
			(CUSTOM_WEIGHT, self.custom_weight.is_some()),
			(KEY_ID, self.key_id.is_some()),
			(REMOTE_CONTROL, self.remote_control.is_some()),
			(COLOUR, self.colour.is_some()),
			(WORKER_NAME, self.worker_name.is_some()),
			(WET_COOLDOWN, self.wet_cooldown.is_some()),
			(FAVOURITE, self.favourite),
			(STASH_MAP, self.stash_map.is_some()),
			(INFECTED, self.infected),
			(LOADED_AMMO, self.loaded_ammo.is_some()),
			(ATTACHED_SLOT, self.attached_slot.is_some()),
			(ATTACHED_SLOT_TYPE, self.attached_slot_type.is_some()),
			(ATTACHED_TO_MODEL, self.attached_to_model.is_some()),
			(MAX_CAPACITY, self.max_capacity.is_some()),
			(RECORDED_MEDIA_INDEX, self.recorded_media_index.is_some()),
			(WORLD_SCALE, self.world_scale.is_some()),
			(INITIALISED, self.initialised),
			(ENTITY_BLOCK, self.entity.is_some()),
			(TEXTURE_NAME, self.texture_name.is_some()),
			(MODEL_INDEX, self.model_index.is_some()),
			(WORLD_ROTATION, self.world_rotation.is_some()),
		]) as u32
	}

	/// Writes the fields, in bit order. The caller writes the word first.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		if let Some(table) = &self.mod_data {
			table.write(writer)?;
		}
		if let Some(count) = self.repair_count {
			writer.i16(count);
		}
		if let Some(name) = &self.custom_name {
			writer.text(name)?;
		}
		if let Some(data) = &self.opaque_data {
			writer.i32(count_i32(data.len(), "item opaque data bytes")?);
			writer.bytes(data);
		}
		if let Some(ids) = &self.extra_item_ids {
			writer.i32(count_i32(ids.len(), "extra items")?);
			ids.iter().for_each(|&id| writer.i16(id));
		}
		if let Some(weight) = self.custom_weight {
			writer.f32(weight);
		}
		if let Some(key) = self.key_id {
			writer.i32(key);
		}
		if let Some(remote) = &self.remote_control {
			writer.i32(remote.id);
			writer.i32(remote.range);
		}
		if let Some(colour) = self.colour {
			writer.bytes(&colour);
		}
		self.write_later_fields(writer)
	}

	fn write_later_fields(&self, writer: &mut Writer) -> SaveResult<()> {
		if let Some(name) = &self.worker_name {
			writer.text(name)?;
		}
		if let Some(cooldown) = self.wet_cooldown {
			writer.f32(cooldown);
		}
		if let Some(map) = &self.stash_map {
			writer.text(map)?;
		}
		if let Some(ammo) = self.loaded_ammo {
			writer.i32(ammo);
		}
		if let Some(slot) = self.attached_slot {
			writer.i32(slot);
		}
		if let Some(slot_type) = &self.attached_slot_type {
			writer.text(slot_type)?;
		}
		if let Some(model) = &self.attached_to_model {
			writer.text(model)?;
		}
		if let Some(capacity) = self.max_capacity {
			writer.i32(capacity);
		}
		if let Some(index) = self.recorded_media_index {
			writer.i16(index);
		}
		if let Some(scale) = self.world_scale {
			writer.f32(scale);
		}
		if let Some(entity) = &self.entity {
			entity.write(writer)?;
		}
		if let Some(texture) = &self.texture_name {
			writer.text(texture)?;
		}
		if let Some(index) = self.model_index {
			writer.i32(index);
		}
		if let Some(rotation) = self.world_rotation {
			rotation.iter().for_each(|&angle| writer.f32(angle));
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn word_lists_the_fields_present() {
		let options = ItemOptions {
			favourite: true,
			wet_cooldown: Some(0.0),
			..Default::default()
		};
		assert_eq!(options.word(), (FAVOURITE | WET_COOLDOWN) as u32);
	}

	#[test]
	fn fields_come_back_in_bit_order() {
		let options = ItemOptions {
			custom_name: Some("Axe".into()),
			custom_weight: Some(1.5),
			wet_cooldown: Some(2.0),
			initialised: true,
			..Default::default()
		};
		let mut writer = Writer::new();
		options.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(
			ItemOptions::read(&mut reader, options.word()).unwrap(),
			options
		);
		reader.expect_end().unwrap();
	}

	#[test]
	fn bit_512_is_unlisted() {
		let error = ItemOptions::read(&mut Reader::new(&[]), 512).unwrap_err();
		assert!(matches!(error.kind, SaveErrorKind::UnlistedFlag { .. }));
	}

	#[test]
	fn animal_tracks_are_unsupported() {
		let error = ItemOptions::read(&mut Reader::new(&[]), ANIMAL_TRACKS as u32).unwrap_err();
		assert!(matches!(error.kind, SaveErrorKind::Unsupported(_)));
	}
}
