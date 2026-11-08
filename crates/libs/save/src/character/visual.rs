//! The human visual: skin, hair, beard, blood, dirt and the body-part looks of a character
//! (spec save.character.head.001, D7).

use crate::error::SaveResult;
use crate::item::ItemVisual;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, flag_word};

const BEARD_COLOUR: u64 = 1 << 1;
const HAIR_COLOUR: u64 = 1 << 2;
const SKIN_COLOUR: u64 = 1 << 3;
const BEARD_MODEL: u64 = 1 << 4;
const HAIR_MODEL: u64 = 1 << 5;
const SKIN_TEXTURE_NAME: u64 = 1 << 6;
const FIRST_FLAG_BITS: u64 = 0x7E;

const NATURAL_BEARD_COLOUR: u64 = 1 << 1;
const NATURAL_HAIR_COLOUR: u64 = 1 << 2;
const SECOND_FLAG_BITS: u64 = 0x06;

/// How a character looks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HumanVisual {
	/// Hair colour (red, green, blue).
	pub hair_colour: Option<[u8; 3]>,
	/// Beard colour.
	pub beard_colour: Option<[u8; 3]>,
	/// Skin colour.
	pub skin_colour: Option<[u8; 3]>,
	/// Body hair index.
	pub body_hair: i8,
	/// Skin texture index.
	pub skin_texture: i8,
	/// How rotten the body is (-1 for a living character).
	pub zombie_rot_stage: i8,
	/// Skin texture name.
	pub skin_texture_name: Option<SaveString>,
	/// Beard model name.
	pub beard_model: Option<SaveString>,
	/// Hair model name.
	pub hair_model: Option<SaveString>,
	/// Blood amount per body part.
	pub blood: Vec<i8>,
	/// Dirt amount per body part.
	pub dirt: Vec<i8>,
	/// Holes per body part.
	pub holes: Vec<i8>,
	/// Looks of body parts that are items (scars, tattoos).
	pub body_visuals: Vec<ItemVisual>,
	/// The hair model used when no hat covers it.
	pub non_attached_hair: SaveString,
	/// Natural hair colour.
	pub natural_hair_colour: Option<[u8; 3]>,
	/// Natural beard colour.
	pub natural_beard_colour: Option<[u8; 3]>,
}

impl HumanVisual {
	pub(crate) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let flags = reader.u8()? as u64;
		reader.check_flags("human visual", flags, FIRST_FLAG_BITS)?;
		let hair_colour = read_when(flags & HAIR_COLOUR != 0, || reader.byte_array())?;
		let beard_colour = read_when(flags & BEARD_COLOUR != 0, || reader.byte_array())?;
		let skin_colour = read_when(flags & SKIN_COLOUR != 0, || reader.byte_array())?;
		let body_hair = reader.i8()?;
		let skin_texture = reader.i8()?;
		let zombie_rot_stage = reader.i8()?;
		let skin_texture_name = read_when(flags & SKIN_TEXTURE_NAME != 0, || reader.text())?;
		let beard_model = read_when(flags & BEARD_MODEL != 0, || reader.text())?;
		let hair_model = read_when(flags & HAIR_MODEL != 0, || reader.text())?;
		let blood = read_part_values(reader)?;
		let dirt = read_part_values(reader)?;
		let holes = read_part_values(reader)?;
		let body_visuals = reader.list_u8(ItemVisual::read)?;
		let non_attached_hair = reader.text()?;
		let natural_flags = reader.u8()? as u64;
		reader.check_flags(
			"human visual natural colours",
			natural_flags,
			SECOND_FLAG_BITS,
		)?;
		Ok(Self {
			hair_colour,
			beard_colour,
			skin_colour,
			body_hair,
			skin_texture,
			zombie_rot_stage,
			skin_texture_name,
			beard_model,
			hair_model,
			blood,
			dirt,
			holes,
			body_visuals,
			non_attached_hair,
			natural_hair_colour: read_when(natural_flags & NATURAL_HAIR_COLOUR != 0, || {
				reader.byte_array()
			})?,
			natural_beard_colour: read_when(natural_flags & NATURAL_BEARD_COLOUR != 0, || {
				reader.byte_array()
			})?,
		})
	}

	pub(crate) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(flag_word(&[
			(HAIR_COLOUR, self.hair_colour.is_some()),
			(BEARD_COLOUR, self.beard_colour.is_some()),
			(SKIN_COLOUR, self.skin_colour.is_some()),
			(SKIN_TEXTURE_NAME, self.skin_texture_name.is_some()),
			(BEARD_MODEL, self.beard_model.is_some()),
			(HAIR_MODEL, self.hair_model.is_some()),
		]) as u8);
		for colour in [self.hair_colour, self.beard_colour, self.skin_colour] {
			colour.iter().for_each(|rgb| writer.bytes(rgb));
		}
		writer.i8(self.body_hair);
		writer.i8(self.skin_texture);
		writer.i8(self.zombie_rot_stage);
		for name in [&self.skin_texture_name, &self.beard_model, &self.hair_model]
			.into_iter()
			.flatten()
		{
			writer.text(name)?;
		}
		for values in [&self.blood, &self.dirt, &self.holes] {
			writer.values_u8(values, "visual body part values", Writer::i8)?;
		}
		writer.list_u8(&self.body_visuals, "body visuals", |w, v| v.write(w))?;
		writer.text(&self.non_attached_hair)?;
		writer.u8(flag_word(&[
			(NATURAL_HAIR_COLOUR, self.natural_hair_colour.is_some()),
			(NATURAL_BEARD_COLOUR, self.natural_beard_colour.is_some()),
		]) as u8);
		for colour in [self.natural_hair_colour, self.natural_beard_colour] {
			colour.iter().for_each(|rgb| writer.bytes(rgb));
		}
		Ok(())
	}
}

fn read_part_values(reader: &mut Reader) -> SaveResult<Vec<i8>> {
	reader.list_u8(|r| r.i8())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn round_trip(visual: &HumanVisual) -> Vec<u8> {
		let mut writer = Writer::new();
		visual.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(&HumanVisual::read(&mut reader).unwrap(), visual);
		reader.expect_end().unwrap();
		bytes
	}

	#[test]
	fn visual_with_colours_models_and_arrays_round_trips() {
		let visual = HumanVisual {
			hair_colour: Some([1, 2, 3]),
			skin_colour: Some([4, 5, 6]),
			zombie_rot_stage: -1,
			skin_texture_name: Some("M_Mannequin_White".into()),
			hair_model: Some("Bald".into()),
			blood: vec![0, 9, 0],
			non_attached_hair: "Bald".into(),
			natural_beard_colour: Some([7, 8, 9]),
			..Default::default()
		};
		round_trip(&visual);
	}

	#[test]
	fn colours_are_written_in_hair_beard_skin_order() {
		let visual = HumanVisual {
			hair_colour: Some([1, 1, 1]),
			beard_colour: Some([2, 2, 2]),
			skin_colour: Some([3, 3, 3]),
			..Default::default()
		};
		let bytes = round_trip(&visual);
		assert_eq!(bytes[0], 0x0E);
		assert_eq!(&bytes[1..10], &[1, 1, 1, 2, 2, 2, 3, 3, 3]);
	}

	#[test]
	fn the_unused_first_flag_bit_is_refused() {
		let bytes = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
		assert!(HumanVisual::read(&mut Reader::new(&bytes)).is_err());
	}
}
