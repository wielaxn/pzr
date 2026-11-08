//! The visual record: how a piece of clothing or a body part looks (spec save.items.record.001, I10).

use crate::error::SaveResult;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_u8, flag_word};

const HAS_TINT: u64 = 1;
const HAS_BASE_TEXTURE: u64 = 2;
const HAS_TEXTURE_CHOICE: u64 = 4;
const HAS_HUE: u64 = 8;
const HAS_DECAL: u64 = 16;
const ALL_FLAGS: u64 = 31;

/// The look of a clothing item or character body part.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemVisual {
	/// The clothing type's full name.
	pub full_type: SaveString,
	/// The alternate model name.
	pub alternate_model: SaveString,
	/// The clothing item name.
	pub clothing_item: SaveString,
	/// Tint colour (red, green, blue).
	pub tint: Option<[u8; 3]>,
	/// Base texture index.
	pub base_texture: Option<i8>,
	/// Texture choice index.
	pub texture_choice: Option<i8>,
	/// Hue shift.
	pub hue: Option<f32>,
	/// Decal name.
	pub decal: Option<SaveString>,
	/// Blood amount per body area.
	pub blood: Vec<i8>,
	/// Dirt amount per body area.
	pub dirt: Vec<i8>,
	/// Holes per body area.
	pub holes: Vec<i8>,
	/// Basic patches per body area.
	pub basic_patches: Vec<i8>,
	/// Denim patches per body area.
	pub denim_patches: Vec<i8>,
	/// Leather patches per body area.
	pub leather_patches: Vec<i8>,
}

impl ItemVisual {
	/// Reads a visual record.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let flags = reader.u8()? as u64;
		reader.check_flags("visual", flags, ALL_FLAGS)?;
		let full_type = reader.text()?;
		let alternate_model = reader.text()?;
		let clothing_item = reader.text()?;
		Ok(Self {
			full_type,
			alternate_model,
			clothing_item,
			tint: read_when(flags & HAS_TINT != 0, || reader.byte_array())?,
			base_texture: read_when(flags & HAS_BASE_TEXTURE != 0, || reader.i8())?,
			texture_choice: read_when(flags & HAS_TEXTURE_CHOICE != 0, || reader.i8())?,
			hue: read_when(flags & HAS_HUE != 0, || reader.f32())?,
			decal: read_when(flags & HAS_DECAL != 0, || reader.text())?,
			blood: read_area_values(reader)?,
			dirt: read_area_values(reader)?,
			holes: read_area_values(reader)?,
			basic_patches: read_area_values(reader)?,
			denim_patches: read_area_values(reader)?,
			leather_patches: read_area_values(reader)?,
		})
	}

	/// Writes the visual record.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(flag_word(&[
			(HAS_TINT, self.tint.is_some()),
			(HAS_BASE_TEXTURE, self.base_texture.is_some()),
			(HAS_TEXTURE_CHOICE, self.texture_choice.is_some()),
			(HAS_HUE, self.hue.is_some()),
			(HAS_DECAL, self.decal.is_some()),
		]) as u8);
		writer.text(&self.full_type)?;
		writer.text(&self.alternate_model)?;
		writer.text(&self.clothing_item)?;
		if let Some(tint) = self.tint {
			writer.bytes(&tint);
		}
		if let Some(texture) = self.base_texture {
			writer.i8(texture);
		}
		if let Some(choice) = self.texture_choice {
			writer.i8(choice);
		}
		if let Some(hue) = self.hue {
			writer.f32(hue);
		}
		if let Some(decal) = &self.decal {
			writer.text(decal)?;
		}
		for values in [
			&self.blood,
			&self.dirt,
			&self.holes,
			&self.basic_patches,
			&self.denim_patches,
			&self.leather_patches,
		] {
			write_area_values(writer, values)?;
		}
		Ok(())
	}
}

fn read_area_values(reader: &mut Reader) -> SaveResult<Vec<i8>> {
	let count = reader.u8()? as usize;
	reader.list(count, |r| r.i8())
}

fn write_area_values(writer: &mut Writer, values: &[i8]) -> SaveResult<()> {
	writer.u8(count_u8(values.len(), "visual area values")?);
	for &value in values {
		writer.i8(value);
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn visual_with_tint_and_arrays_round_trips() {
		let bytes = [
			1, 0, 2, b'a', b'b', 0, 0, 0, 1, b'c', 10, 20, 30, 2, 5, 6, 0, 0, 1, 9, 0, 0,
		];
		let mut reader = Reader::new(&bytes);
		let visual = ItemVisual::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		assert_eq!(visual.tint, Some([10, 20, 30]));
		assert_eq!(visual.blood, vec![5, 6]);
		assert_eq!(visual.basic_patches, vec![9]);
		let mut writer = Writer::new();
		visual.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}

	#[test]
	fn an_unlisted_visual_flag_is_refused() {
		assert!(ItemVisual::read(&mut Reader::new(&[32, 0, 0, 0, 0, 0, 0])).is_err());
	}
}
