//! The part every ordinary object starts with: sprite, extra sprites, names, containers and mod data
//! (spec save.chunks.objects.001, C9a).

use crate::error::{SaveErrorKind, SaveResult};
use crate::item::{Container, ItemKindSource};
use crate::lua_table::{EntityBlock, LuaTable};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_u8, flag_word};

const HAS_ATTACHED_SPRITES: u64 = 1;
const ONE_ATTACHED_SPRITE: u64 = 1 << 1;
const HAS_NAMES: u64 = 1 << 2;
const HAS_CUSTOM_COLOUR: u64 = 1 << 3;
const DO_NOT_SYNC: u64 = 1 << 4;
const OUTLINE_ON_MOUSEOVER: u64 = 1 << 5;
const HAS_SECOND_WORD: u64 = 1 << 6;
const HEADER_BITS: u64 = 0x7F;

const SPRITE_HAS_OFFSET_AND_TINT: u64 = 1 << 1;
const SPRITE_FLIPPED: u64 = 1 << 2;
const SPRITE_COPIES_TARGET_ALPHA: u64 = 1 << 3;
const SPRITE_HAS_ALPHA: u64 = 1 << 4;
const SPRITE_BITS: u64 = 0x1E;

const NAME_IS_GRASS: u64 = 1 << 1;
const NAME_ID: u64 = 1 << 2;
const NAME_TEXT: u64 = 1 << 3;
const SPRITE_NAME_ID: u64 = 1 << 4;
const SPRITE_NAME_TEXT: u64 = 1 << 5;
const NAME_BITS: u64 = 0x3E;

const WALL_BLOOD: u64 = 1;
const CONTAINERS: u64 = 1 << 1;
const MOD_DATA: u64 = 1 << 2;
const SPECIAL_TOOLTIP: u64 = 1 << 3;
const KEY_ID: u64 = 1 << 4;
const USES_EXTERNAL_WATER: u64 = 1 << 5;
const SHEET_ROPE: u64 = 1 << 6;
const RENDER_Y_OFFSET: u64 = 1 << 7;
const OVERLAY_SPRITE: u64 = 1 << 8;
const OVERLAY_SPRITE_IS_TEXT: u64 = 1 << 9;
const OVERLAY_COLOUR: u64 = 1 << 10;
const MOVED_THUMPABLE: u64 = 1 << 11;
const ENTITY_BLOCK: u64 = 1 << 12;
const SPRITE_MODEL_NAME: u64 = 1 << 13;
const SECOND_WORD_BITS: u64 = (1 << 14) - 1;

/// The most blood splats a wall object saves.
const MAX_WALL_BLOOD_SPLATS: usize = 32;

/// A sprite drawn on top of an object.
#[derive(Debug, Clone, PartialEq)]
pub struct AttachedSprite {
	/// Sprite id.
	pub sprite: i32,
	/// Drawn flipped.
	pub flipped: bool,
	/// Copies the alpha of the object it sits on.
	pub copies_target_alpha: bool,
	/// Offset (x, y, z) and tint (red, green, blue), if set.
	pub offset_and_tint: Option<([f32; 3], [u8; 3])>,
	/// Alpha, if set.
	pub alpha: Option<f32>,
}

/// How an object is named.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectName {
	/// An id from the world dictionary's object names.
	Id(i8),
	/// The name as text.
	Text(SaveString),
}

/// How an object's sprite is named.
#[derive(Debug, Clone, PartialEq)]
pub enum SpriteName {
	/// An id from the world dictionary's sprite names.
	Id(i32),
	/// The name as text.
	Text(SaveString),
}

/// The names an object carries.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ObjectNames {
	/// The object's name is "Grass" (no data stored).
	pub is_grass: bool,
	/// The object name.
	pub name: Option<ObjectName>,
	/// The sprite name.
	pub sprite_name: Option<SpriteName>,
}

/// A blood splat on a wall.
#[derive(Debug, Clone, PartialEq)]
pub struct WallBloodSplat {
	/// World age in hours when the splat appeared.
	pub world_age: f32,
	/// Sprite id.
	pub sprite: i32,
}

/// The sprite drawn over an object (a damage or paint overlay).
#[derive(Debug, Clone, PartialEq)]
pub enum OverlaySprite {
	/// A sprite id.
	Id(i32),
	/// A sprite name.
	Name(SaveString),
}

/// What every ordinary object stores first.
#[derive(Debug, Clone, PartialEq)]
pub struct CommonObject {
	/// Sprite id (-1 for none).
	pub sprite: i32,
	/// Sprites drawn on top. The stock writer sometimes stores an empty list, which differs from none.
	pub attached_sprites: Option<Vec<AttachedSprite>>,
	/// Names.
	pub names: Option<ObjectNames>,
	/// Custom colour (red, green, blue).
	pub custom_colour: Option<[u8; 3]>,
	/// Not synchronised to clients.
	pub do_not_sync: bool,
	/// Outlined on mouseover.
	pub outline_on_mouseover: bool,
	/// Blood splats on the wall.
	pub wall_blood: Option<Vec<WallBloodSplat>>,
	/// Containers of the object.
	pub containers: Option<Vec<Container>>,
	/// The object's mod data.
	pub mod_data: Option<LuaTable>,
	/// Shows a special tooltip.
	pub special_tooltip: bool,
	/// Key id.
	pub key_id: Option<i32>,
	/// Uses external water.
	pub uses_external_water: bool,
	/// Health of a sheet rope.
	pub sheet_rope_health: Option<f32>,
	/// Vertical render offset.
	pub render_y_offset: Option<f32>,
	/// Overlay sprite.
	pub overlay_sprite: Option<OverlaySprite>,
	/// Overlay colour (red, green, blue, alpha).
	pub overlay_colour: Option<[u8; 4]>,
	/// A moved thumpable.
	pub moved_thumpable: bool,
	/// Component data.
	pub entity: Option<EntityBlock>,
	/// Sprite model name.
	pub sprite_model_name: Option<SaveString>,
}

impl CommonObject {
	/// Reads the common part.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let sprite = reader.i32()?;
		let header = reader.u8()? as u64;
		reader.check_flags("object header", header, HEADER_BITS)?;
		let has = |bit: u64| header & bit != 0;
		if has(ONE_ATTACHED_SPRITE) && !has(HAS_ATTACHED_SPRITES) {
			return Err(reader.error(SaveErrorKind::Invalid(
				"single attached sprite bit without sprites",
			)));
		}
		let attached_sprites = read_when(has(HAS_ATTACHED_SPRITES), || {
			let count = if has(ONE_ATTACHED_SPRITE) {
				1
			} else {
				reader.u8()? as usize
			};
			reader.list(count, read_attached_sprite)
		})?;
		let names = read_when(has(HAS_NAMES), || read_names(reader))?;
		let custom_colour = read_when(has(HAS_CUSTOM_COLOUR), || reader.byte_array())?;
		let mut object = Self {
			sprite,
			attached_sprites,
			names,
			custom_colour,
			do_not_sync: has(DO_NOT_SYNC),
			outline_on_mouseover: has(OUTLINE_ON_MOUSEOVER),
			..Self::plain(sprite)
		};
		if has(HAS_SECOND_WORD) {
			let word = reader.u16()? as u64;
			object.read_second_word(reader, word, kinds)?;
		}
		Ok(object)
	}

	/// An object with only a sprite.
	pub fn plain(sprite: i32) -> Self {
		Self {
			sprite,
			attached_sprites: None,
			names: None,
			custom_colour: None,
			do_not_sync: false,
			outline_on_mouseover: false,
			wall_blood: None,
			containers: None,
			mod_data: None,
			special_tooltip: false,
			key_id: None,
			uses_external_water: false,
			sheet_rope_health: None,
			render_y_offset: None,
			overlay_sprite: None,
			overlay_colour: None,
			moved_thumpable: false,
			entity: None,
			sprite_model_name: None,
		}
	}

	fn read_second_word(
		&mut self,
		reader: &mut Reader,
		word: u64,
		kinds: &dyn ItemKindSource,
	) -> SaveResult<()> {
		reader.check_flags("object second-level word", word, SECOND_WORD_BITS)?;
		let has = |bit: u64| word & bit != 0;
		if has(OVERLAY_SPRITE_IS_TEXT) && !has(OVERLAY_SPRITE) {
			return Err(reader.error(SaveErrorKind::Invalid(
				"overlay text bit without an overlay",
			)));
		}
		self.wall_blood = read_when(has(WALL_BLOOD), || {
			let count = reader.u8()? as usize;
			reader.list(count, |r| {
				Ok(WallBloodSplat {
					world_age: r.f32()?,
					sprite: r.i32()?,
				})
			})
		})?;
		self.containers = read_when(has(CONTAINERS), || {
			let count = reader.u8()? as usize;
			reader.list(count, |r| Container::read(r, kinds))
		})?;
		self.mod_data = read_when(has(MOD_DATA), || LuaTable::read(reader))?;
		self.special_tooltip = has(SPECIAL_TOOLTIP);
		self.key_id = read_when(has(KEY_ID), || reader.i32())?;
		self.uses_external_water = has(USES_EXTERNAL_WATER);
		self.sheet_rope_health = read_when(has(SHEET_ROPE), || reader.f32())?;
		self.render_y_offset = read_when(has(RENDER_Y_OFFSET), || reader.f32())?;
		self.overlay_sprite = read_when(has(OVERLAY_SPRITE), || {
			if has(OVERLAY_SPRITE_IS_TEXT) {
				Ok(OverlaySprite::Name(reader.text()?))
			} else {
				Ok(OverlaySprite::Id(reader.i32()?))
			}
		})?;
		self.overlay_colour = read_when(has(OVERLAY_COLOUR), || reader.byte_array())?;
		self.moved_thumpable = has(MOVED_THUMPABLE);
		self.entity = read_when(has(ENTITY_BLOCK), || EntityBlock::read(reader))?;
		self.sprite_model_name = read_when(has(SPRITE_MODEL_NAME), || reader.text())?;
		Ok(())
	}

	fn second_word(&self) -> u64 {
		flag_word(&[
			(WALL_BLOOD, self.wall_blood.is_some()),
			(CONTAINERS, self.containers.is_some()),
			(MOD_DATA, self.mod_data.is_some()),
			(SPECIAL_TOOLTIP, self.special_tooltip),
			(KEY_ID, self.key_id.is_some()),
			(USES_EXTERNAL_WATER, self.uses_external_water),
			(SHEET_ROPE, self.sheet_rope_health.is_some()),
			(RENDER_Y_OFFSET, self.render_y_offset.is_some()),
			(OVERLAY_SPRITE, self.overlay_sprite.is_some()),
			(
				OVERLAY_SPRITE_IS_TEXT,
				matches!(self.overlay_sprite, Some(OverlaySprite::Name(_))),
			),
			(OVERLAY_COLOUR, self.overlay_colour.is_some()),
			(MOVED_THUMPABLE, self.moved_thumpable),
			(ENTITY_BLOCK, self.entity.is_some()),
			(SPRITE_MODEL_NAME, self.sprite_model_name.is_some()),
		])
	}

	/// Writes the common part.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		let second_word = self.second_word();
		let sprites = self.attached_sprites.as_deref();
		let sprite_count = sprites.map(<[AttachedSprite]>::len);
		writer.i32(self.sprite);
		writer.u8(flag_word(&[
			(HAS_ATTACHED_SPRITES, sprites.is_some()),
			(ONE_ATTACHED_SPRITE, sprite_count == Some(1)),
			(HAS_NAMES, self.names.is_some()),
			(HAS_CUSTOM_COLOUR, self.custom_colour.is_some()),
			(DO_NOT_SYNC, self.do_not_sync),
			(OUTLINE_ON_MOUSEOVER, self.outline_on_mouseover),
			(HAS_SECOND_WORD, second_word != 0),
		]) as u8);
		if let Some(sprites) = sprites {
			if sprites.len() != 1 {
				writer.u8(count_u8(sprites.len(), "attached sprites")?);
			}
			sprites
				.iter()
				.for_each(|sprite| write_attached_sprite(writer, sprite));
		}
		if let Some(names) = &self.names {
			write_names(writer, names)?;
		}
		if let Some(colour) = self.custom_colour {
			writer.bytes(&colour);
		}
		if second_word != 0 {
			writer.u16(second_word as u16);
			self.write_second_word_fields(writer)?;
		}
		Ok(())
	}

	fn write_second_word_fields(&self, writer: &mut Writer) -> SaveResult<()> {
		if let Some(splats) = &self.wall_blood {
			if splats.len() > MAX_WALL_BLOOD_SPLATS {
				return Err(crate::writer::too_many("wall blood splats", splats.len()));
			}
			writer.u8(splats.len() as u8);
			for splat in splats {
				writer.f32(splat.world_age);
				writer.i32(splat.sprite);
			}
		}
		if let Some(containers) = &self.containers {
			writer.u8(count_u8(containers.len(), "object containers")?);
			for container in containers {
				container.write(writer)?;
			}
		}
		if let Some(table) = &self.mod_data {
			table.write(writer)?;
		}
		if let Some(key) = self.key_id {
			writer.i32(key);
		}
		for value in [self.sheet_rope_health, self.render_y_offset]
			.into_iter()
			.flatten()
		{
			writer.f32(value);
		}
		match &self.overlay_sprite {
			Some(OverlaySprite::Id(id)) => writer.i32(*id),
			Some(OverlaySprite::Name(name)) => writer.text(name)?,
			None => {}
		}
		if let Some(colour) = self.overlay_colour {
			writer.bytes(&colour);
		}
		if let Some(entity) = &self.entity {
			entity.write(writer)?;
		}
		if let Some(name) = &self.sprite_model_name {
			writer.text(name)?;
		}
		Ok(())
	}
}

fn read_attached_sprite(reader: &mut Reader) -> SaveResult<AttachedSprite> {
	let sprite = reader.i32()?;
	let flags = reader.u8()? as u64;
	reader.check_flags("attached sprite", flags, SPRITE_BITS)?;
	let has = |bit: u64| flags & bit != 0;
	Ok(AttachedSprite {
		sprite,
		flipped: has(SPRITE_FLIPPED),
		copies_target_alpha: has(SPRITE_COPIES_TARGET_ALPHA),
		offset_and_tint: read_when(has(SPRITE_HAS_OFFSET_AND_TINT), || {
			Ok((
				[reader.f32()?, reader.f32()?, reader.f32()?],
				reader.byte_array()?,
			))
		})?,
		alpha: read_when(has(SPRITE_HAS_ALPHA), || reader.f32())?,
	})
}

fn write_attached_sprite(writer: &mut Writer, sprite: &AttachedSprite) {
	writer.i32(sprite.sprite);
	writer.u8(flag_word(&[
		(SPRITE_HAS_OFFSET_AND_TINT, sprite.offset_and_tint.is_some()),
		(SPRITE_FLIPPED, sprite.flipped),
		(SPRITE_COPIES_TARGET_ALPHA, sprite.copies_target_alpha),
		(SPRITE_HAS_ALPHA, sprite.alpha.is_some()),
	]) as u8);
	if let Some((offset, tint)) = &sprite.offset_and_tint {
		offset.iter().for_each(|&axis| writer.f32(axis));
		writer.bytes(tint);
	}
	if let Some(alpha) = sprite.alpha {
		writer.f32(alpha);
	}
}

fn read_names(reader: &mut Reader) -> SaveResult<ObjectNames> {
	let flags = reader.u8()? as u64;
	reader.check_flags("object names", flags, NAME_BITS)?;
	let has = |bit: u64| flags & bit != 0;
	if (has(NAME_ID) && has(NAME_TEXT)) || (has(SPRITE_NAME_ID) && has(SPRITE_NAME_TEXT)) {
		return Err(reader.error(SaveErrorKind::Invalid("a name stored as both id and text")));
	}
	let name = match (has(NAME_ID), has(NAME_TEXT)) {
		(true, _) => Some(ObjectName::Id(reader.i8()?)),
		(_, true) => Some(ObjectName::Text(reader.text()?)),
		_ => None,
	};
	let sprite_name = match (has(SPRITE_NAME_ID), has(SPRITE_NAME_TEXT)) {
		(true, _) => Some(SpriteName::Id(reader.i32()?)),
		(_, true) => Some(SpriteName::Text(reader.text()?)),
		_ => None,
	};
	Ok(ObjectNames {
		is_grass: has(NAME_IS_GRASS),
		name,
		sprite_name,
	})
}

fn write_names(writer: &mut Writer, names: &ObjectNames) -> SaveResult<()> {
	writer.u8(flag_word(&[
		(NAME_IS_GRASS, names.is_grass),
		(NAME_ID, matches!(names.name, Some(ObjectName::Id(_)))),
		(NAME_TEXT, matches!(names.name, Some(ObjectName::Text(_)))),
		(
			SPRITE_NAME_ID,
			matches!(names.sprite_name, Some(SpriteName::Id(_))),
		),
		(
			SPRITE_NAME_TEXT,
			matches!(names.sprite_name, Some(SpriteName::Text(_))),
		),
	]) as u8);
	match &names.name {
		Some(ObjectName::Id(id)) => writer.i8(*id),
		Some(ObjectName::Text(text)) => writer.text(text)?,
		None => {}
	}
	match &names.sprite_name {
		Some(SpriteName::Id(id)) => writer.i32(*id),
		Some(SpriteName::Text(text)) => writer.text(text)?,
		None => {}
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::item::KindTable;

	fn round_trip(bytes: &[u8]) -> CommonObject {
		let kinds = KindTable::default();
		let mut reader = Reader::new(bytes);
		let object = CommonObject::read(&mut reader, &kinds).unwrap();
		reader.expect_end().unwrap();
		let mut writer = Writer::new();
		object.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), bytes);
		object
	}

	#[test]
	fn bare_object_is_a_sprite_and_a_zero_header() {
		let object = round_trip(&[0, 0, 1, 2, 0]);
		assert_eq!(object.sprite, 258);
		assert_eq!(object.attached_sprites, None);
	}

	#[test]
	fn one_attached_sprite_has_no_count_byte() {
		// header: attached (1) + exactly one (2)
		let object = round_trip(&[0, 0, 0, 5, 3, 0, 0, 0, 9, 0b0100]);
		let sprites = object.attached_sprites.unwrap();
		assert_eq!(sprites.len(), 1);
		assert!(sprites[0].flipped);
	}

	#[test]
	fn an_empty_attached_sprite_list_is_kept_apart_from_no_list() {
		let object = round_trip(&[0, 0, 0, 5, 1, 0]);
		assert_eq!(object.attached_sprites, Some(Vec::new()));
	}

	#[test]
	fn two_attached_sprites_have_a_count_byte() {
		round_trip(&[0, 0, 0, 5, 1, 2, 0, 0, 0, 9, 0, 0, 0, 0, 10, 0]);
	}

	#[test]
	fn name_ids_and_texts_come_back() {
		// header names (4); flags: name id (4) + sprite name text (32)
		let object = round_trip(&[0, 0, 0, 0, 4, 4 | 32, 7, 0, 1, b'x']);
		let names = object.names.unwrap();
		assert_eq!(names.name, Some(ObjectName::Id(7)));
		assert_eq!(names.sprite_name, Some(SpriteName::Text("x".into())));
	}

	#[test]
	fn second_word_fields_follow_in_bit_order() {
		// header 64; word: mod data (4) + key id (16) + render offset (128)
		let object = round_trip(&[
			0,
			0,
			0,
			0,
			64,
			0,
			4 | 16 | 128,
			0,
			0,
			0,
			0,
			0,
			0,
			0,
			77,
			0x3F,
			0x80,
			0,
			0,
		]);
		assert_eq!(object.key_id, Some(77));
		assert_eq!(object.render_y_offset, Some(1.0));
		assert!(object.mod_data.is_some());
	}

	#[test]
	fn unlisted_header_bit_is_refused() {
		let kinds = KindTable::default();
		let error = CommonObject::read(&mut Reader::new(&[0, 0, 0, 0, 128]), &kinds).unwrap_err();
		assert!(matches!(error.kind, SaveErrorKind::UnlistedFlag { .. }));
	}

	#[test]
	fn present_but_empty_lists_are_kept_apart_from_absent_ones() {
		// attached sprites: header bit 1 with count 0 (spec save.empty.blocks.001, Z1)
		let object = round_trip(&[0, 0, 0, 5, 1, 0]);
		assert_eq!(object.attached_sprites, Some(vec![]));
		// wall blood splats: header bit 64, second word bit 1 with count 0 (Z3)
		let object = round_trip(&[0, 0, 0, 5, 64, 0, 1, 0]);
		assert_eq!(object.wall_blood, Some(vec![]));
	}
}
