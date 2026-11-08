//! The extras of clothing, alarm clocks, keys, books and furniture items
//! (spec save.items.record.001, I5, I7, I8, I12).

use crate::error::{SaveErrorKind, SaveResult};
use crate::item::device::LightFixture;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i8, count_i16, count_i32, flag_word};

const CLOTHING_SPRITE_NAME: u64 = 1;
const CLOTHING_DIRTINESS: u64 = 1 << 1;
const CLOTHING_BLOOD_LEVEL: u64 = 1 << 2;
const CLOTHING_WETNESS: u64 = 1 << 3;
const CLOTHING_LAST_WETNESS_UPDATE: u64 = 1 << 4;
const CLOTHING_PATCHES: u64 = 1 << 5;
const CLOTHING_BITS: u64 = (1 << 6) - 1;

/// A patch sewn over a hole in clothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClothingPatch {
	/// Index of the body part.
	pub body_part: i8,
	/// Tailoring level of whoever sewed it.
	pub tailoring_level: u8,
	/// Fabric type.
	pub fabric_type: u8,
	/// Scratch defence.
	pub scratch_defence: u8,
	/// Bite defence.
	pub bite_defence: u8,
	/// Hole covered.
	pub hole: u8,
	/// Condition the patch gives.
	pub condition_gain: i16,
}

/// A clothing item's own state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Clothing {
	/// Sprite name when it differs from the script's.
	pub sprite_name: Option<SaveString>,
	/// Dirtiness.
	pub dirtiness: Option<f32>,
	/// Blood level.
	pub blood_level: Option<f32>,
	/// Wetness.
	pub wetness: Option<f32>,
	/// When the wetness was last updated.
	pub last_wetness_update: Option<f32>,
	/// Patches.
	pub patches: Option<Vec<ClothingPatch>>,
}

impl Clothing {
	/// Reads the clothing extras (a header byte that is always written, then its fields).
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let header = reader.u8()? as u64;
		reader.check_flags("clothing header", header, CLOTHING_BITS)?;
		let has = |bit: u64| header & bit != 0;
		Ok(Self {
			sprite_name: read_when(has(CLOTHING_SPRITE_NAME), || reader.text())?,
			dirtiness: read_when(has(CLOTHING_DIRTINESS), || reader.f32())?,
			blood_level: read_when(has(CLOTHING_BLOOD_LEVEL), || reader.f32())?,
			wetness: read_when(has(CLOTHING_WETNESS), || reader.f32())?,
			last_wetness_update: read_when(has(CLOTHING_LAST_WETNESS_UPDATE), || reader.f32())?,
			patches: read_when(has(CLOTHING_PATCHES), || {
				let count = reader.i8()?.max(0) as usize;
				reader.list(count, read_patch)
			})?,
		})
	}

	/// Writes the clothing extras.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(flag_word(&[
			(CLOTHING_SPRITE_NAME, self.sprite_name.is_some()),
			(CLOTHING_DIRTINESS, self.dirtiness.is_some()),
			(CLOTHING_BLOOD_LEVEL, self.blood_level.is_some()),
			(CLOTHING_WETNESS, self.wetness.is_some()),
			(
				CLOTHING_LAST_WETNESS_UPDATE,
				self.last_wetness_update.is_some(),
			),
			(CLOTHING_PATCHES, self.patches.is_some()),
		]) as u8);
		if let Some(name) = &self.sprite_name {
			writer.text(name)?;
		}
		for value in [
			self.dirtiness,
			self.blood_level,
			self.wetness,
			self.last_wetness_update,
		]
		.into_iter()
		.flatten()
		{
			writer.f32(value);
		}
		if let Some(patches) = &self.patches {
			writer.i8(count_i8(patches.len(), "clothing patches")?);
			patches.iter().for_each(|patch| write_patch(writer, patch));
		}
		Ok(())
	}
}

fn read_patch(reader: &mut Reader) -> SaveResult<ClothingPatch> {
	Ok(ClothingPatch {
		body_part: reader.i8()?,
		tailoring_level: reader.u8()?,
		fabric_type: reader.u8()?,
		scratch_defence: reader.u8()?,
		bite_defence: reader.u8()?,
		hole: reader.u8()?,
		condition_gain: reader.i16()?,
	})
}

fn write_patch(writer: &mut Writer, patch: &ClothingPatch) {
	writer.i8(patch.body_part);
	writer.u8(patch.tailoring_level);
	writer.u8(patch.fabric_type);
	writer.u8(patch.scratch_defence);
	writer.u8(patch.bite_defence);
	writer.u8(patch.hole);
	writer.i16(patch.condition_gain);
}

/// An alarm clock's own state.
#[derive(Debug, Clone, PartialEq)]
pub struct AlarmClock {
	/// Hour the alarm is set to.
	pub alarm_hour: i32,
	/// Minutes the alarm is set to.
	pub alarm_minutes: i32,
	/// The alarm is set.
	pub alarm_set: bool,
	/// How long it has been ringing.
	pub ring_since: f32,
	/// Value that forces the clock not to ring.
	pub force_do_not_ring: i32,
}

impl AlarmClock {
	/// Reads the alarm clock extras.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			alarm_hour: reader.i32()?,
			alarm_minutes: reader.i32()?,
			alarm_set: reader.flag()?,
			ring_since: reader.f32()?,
			force_do_not_ring: reader.i32()?,
		})
	}

	/// Writes the alarm clock extras.
	pub fn write(&self, writer: &mut Writer) {
		writer.i32(self.alarm_hour);
		writer.i32(self.alarm_minutes);
		writer.flag(self.alarm_set);
		writer.f32(self.ring_since);
		writer.i32(self.force_do_not_ring);
	}
}

/// A key's own state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyData {
	/// The key id.
	pub key_id: i32,
	/// How many copies the key stands for.
	pub number_of_keys: i8,
}

impl KeyData {
	/// Reads the key extras.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			key_id: reader.i32()?,
			number_of_keys: reader.i8()?,
		})
	}

	/// Writes the key extras.
	pub fn write(&self, writer: &mut Writer) {
		writer.i32(self.key_id);
		writer.i8(self.number_of_keys);
	}
}

/// A furniture item that can be placed in the world, possibly with a light fitting.
#[derive(Debug, Clone, PartialEq)]
pub struct Moveable {
	/// The sprite shown when placed.
	pub world_sprite: SaveString,
	/// The light fitting, if the furniture is a light.
	pub light: Option<LightFixture>,
}

impl Moveable {
	/// Reads the moveable extras.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let world_sprite = reader.text()?;
		let is_light = reader.flag()?;
		let light = read_when(is_light, || LightFixture::read(reader))?;
		Ok(Self {
			world_sprite,
			light,
		})
	}

	/// Writes the moveable extras.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.world_sprite)?;
		writer.flag(self.light.is_some());
		match &self.light {
			Some(light) => light.write(writer),
			None => Ok(()),
		}
	}
}

const LITERATURE_PAGES: u64 = 1;
const LITERATURE_PAGES_SHORT: u64 = 1 << 1;
const LITERATURE_PAGES_INT: u64 = 1 << 2;
const LITERATURE_READ_PAGES: u64 = 1 << 3;
const LITERATURE_CAN_BE_WRITTEN_ON: u64 = 1 << 4;
const LITERATURE_CUSTOM_PAGES: u64 = 1 << 5;
const LITERATURE_LOCKED_BY: u64 = 1 << 6;
const LITERATURE_LEARNED_RECIPES: u64 = 1 << 7;
const LITERATURE_BITS: u64 = (1 << 8) - 1;

/// How many bytes the page counts of a book use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PageCountWidth {
	/// One byte.
	#[default]
	Byte,
	/// Two bytes.
	Short,
	/// Four bytes.
	Int,
}

/// A book, magazine or note.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Literature {
	/// The width both page counts are stored with (only the page count sets it).
	pub page_count_width: PageCountWidth,
	/// Number of pages.
	pub pages: Option<i32>,
	/// Pages already read.
	pub already_read_pages: Option<i32>,
	/// The player can write on it.
	pub can_be_written_on: bool,
	/// Texts written on the pages.
	pub custom_pages: Option<Vec<SaveString>>,
	/// Name of the character it is locked to.
	pub locked_by: Option<SaveString>,
	/// Recipes learned from it.
	pub learned_recipes: Option<Vec<SaveString>>,
}

impl Literature {
	/// Reads the literature extras.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let word = reader.u16()? as u64;
		reader.check_flags("literature word", word, LITERATURE_BITS)?;
		let has = |bit: u64| word & bit != 0;
		let width = match (
			has(LITERATURE_PAGES),
			has(LITERATURE_PAGES_SHORT),
			has(LITERATURE_PAGES_INT),
		) {
			(true, true, _) => PageCountWidth::Short,
			(true, false, true) => PageCountWidth::Int,
			_ => PageCountWidth::Byte,
		};
		if !has(LITERATURE_PAGES) && word & (LITERATURE_PAGES_SHORT | LITERATURE_PAGES_INT) != 0 {
			return Err(reader.error(SaveErrorKind::Invalid(
				"page size bits without a page count",
			)));
		}
		Ok(Self {
			page_count_width: width,
			pages: read_when(has(LITERATURE_PAGES), || read_page_count(reader, width))?,
			already_read_pages: read_when(has(LITERATURE_READ_PAGES), || {
				read_page_count(reader, width)
			})?,
			can_be_written_on: has(LITERATURE_CAN_BE_WRITTEN_ON),
			custom_pages: read_when(has(LITERATURE_CUSTOM_PAGES), || {
				let count = reader.length_i32("custom page count")?;
				reader.list(count, |r| r.text())
			})?,
			locked_by: read_when(has(LITERATURE_LOCKED_BY), || reader.text())?,
			learned_recipes: read_when(has(LITERATURE_LEARNED_RECIPES), || {
				let count = reader.i16()?.max(0) as usize;
				reader.list(count, |r| r.text())
			})?,
		})
	}

	/// Writes the literature extras.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		let width_bits = match (self.pages.is_some(), self.page_count_width) {
			(true, PageCountWidth::Short) => LITERATURE_PAGES_SHORT,
			(true, PageCountWidth::Int) => LITERATURE_PAGES_INT,
			_ => 0,
		};
		writer.u16(
			(flag_word(&[
				(LITERATURE_PAGES, self.pages.is_some()),
				(LITERATURE_READ_PAGES, self.already_read_pages.is_some()),
				(LITERATURE_CAN_BE_WRITTEN_ON, self.can_be_written_on),
				(LITERATURE_CUSTOM_PAGES, self.custom_pages.is_some()),
				(LITERATURE_LOCKED_BY, self.locked_by.is_some()),
				(LITERATURE_LEARNED_RECIPES, self.learned_recipes.is_some()),
			]) | width_bits) as u16,
		);
		let width = if self.pages.is_some() {
			self.page_count_width
		} else {
			PageCountWidth::Byte
		};
		for count in [self.pages, self.already_read_pages].into_iter().flatten() {
			write_page_count(writer, width, count);
		}
		if let Some(pages) = &self.custom_pages {
			writer.i32(count_i32(pages.len(), "custom pages")?);
			for page in pages {
				writer.text(page)?;
			}
		}
		if let Some(locked_by) = &self.locked_by {
			writer.text(locked_by)?;
		}
		if let Some(recipes) = &self.learned_recipes {
			writer.i16(count_i16(recipes.len(), "learned recipes")?);
			for recipe in recipes {
				writer.text(recipe)?;
			}
		}
		Ok(())
	}
}

fn read_page_count(reader: &mut Reader, width: PageCountWidth) -> SaveResult<i32> {
	Ok(match width {
		PageCountWidth::Byte => reader.i8()? as i32,
		PageCountWidth::Short => reader.i16()? as i32,
		PageCountWidth::Int => reader.i32()?,
	})
}

fn write_page_count(writer: &mut Writer, width: PageCountWidth, count: i32) {
	match width {
		PageCountWidth::Byte => writer.i8(count as i8),
		PageCountWidth::Short => writer.i16(count as i16),
		PageCountWidth::Int => writer.i32(count),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn clothing_with_a_patch_round_trips() {
		let clothing = Clothing {
			wetness: Some(0.5),
			patches: Some(vec![ClothingPatch {
				body_part: 3,
				tailoring_level: 2,
				fabric_type: 1,
				scratch_defence: 4,
				bite_defence: 5,
				hole: 6,
				condition_gain: -7,
			}]),
			..Default::default()
		};
		let mut writer = Writer::new();
		clothing.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(Clothing::read(&mut reader).unwrap(), clothing);
		reader.expect_end().unwrap();
	}

	#[test]
	fn an_empty_patch_table_is_kept_apart_from_no_table() {
		// spec save.empty.blocks.001, Z2
		let clothing = Clothing {
			patches: Some(vec![]),
			..Default::default()
		};
		let mut writer = Writer::new();
		clothing.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		assert!(bytes.len() > 1);
		let mut reader = Reader::new(&bytes);
		assert_eq!(Clothing::read(&mut reader).unwrap(), clothing);
		reader.expect_end().unwrap();
	}

	#[test]
	fn empty_clothing_header_is_one_zero_byte() {
		let mut writer = Writer::new();
		Clothing::default().write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &[0]);
	}

	#[test]
	fn book_page_counts_share_the_size_class() {
		// word: pages (1) + short (2) + already read (8), then two i16 values.
		let bytes = [0, 1 | 2 | 8, 0, 200, 0, 10];
		let mut reader = Reader::new(&bytes);
		let book = Literature::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		assert_eq!((book.pages, book.already_read_pages), (Some(200), Some(10)));
		let mut writer = Writer::new();
		book.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}

	#[test]
	fn read_pages_without_a_page_count_use_one_byte() {
		let bytes = [0, 8, 4];
		let book = Literature::read(&mut Reader::new(&bytes)).unwrap();
		assert_eq!(book.already_read_pages, Some(4));
		let mut writer = Writer::new();
		book.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}

	#[test]
	fn moveable_light_round_trips() {
		let mut bytes = vec![0, 1, b'x', 1, 1, 0, 0];
		for value in [1.0f32, 0.0, 1.0, 1.0, 1.0] {
			bytes.extend_from_slice(&value.to_be_bytes());
		}
		let mut reader = Reader::new(&bytes);
		let moveable = Moveable::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		let mut writer = Writer::new();
		moveable.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}
}
