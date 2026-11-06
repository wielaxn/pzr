//! Objects with their own body instead of the common part: items on the floor and barricades
//! (spec save.chunks.objects.001, C10 and C11).

use crate::error::SaveResult;
use crate::item::{ItemKindSource, ItemOrRaw};
use crate::lua_table::EntityBlock;
use crate::reader::{Reader, read_when};
use crate::writer::{Writer, count_u8, flag_word};

const IGNORE_REMOVAL_RULE: u64 = 1;
const HAS_ENTITY_BLOCK: u64 = 1 << 1;
const EXTENDED_PLACEMENT: u64 = 1 << 2;
const FLOOR_ITEM_BITS: u64 = 7;

/// An item lying on the floor of a square.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorItem {
	/// Offset inside the square (x, y, z).
	pub offset: [f32; 3],
	/// Two display offsets.
	pub display_offset: [f32; 2],
	/// The item.
	pub item: ItemOrRaw,
	/// World time in hours when it was dropped.
	pub drop_time: f64,
	/// Ignores the removal rule of the sandbox options.
	pub ignore_removal_rule: bool,
	/// Extended placement.
	pub extended_placement: bool,
	/// Component data.
	pub entity: Option<EntityBlock>,
}

impl FloorItem {
	pub(super) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let offset = [reader.f32()?, reader.f32()?, reader.f32()?];
		let display_offset = [reader.f32()?, reader.f32()?];
		let item = ItemOrRaw::read(reader, kinds)?;
		let drop_time = reader.f64()?;
		let flags = reader.u8()? as u64;
		reader.check_flags("floor item flags", flags, FLOOR_ITEM_BITS)?;
		Ok(Self {
			offset,
			display_offset,
			item,
			drop_time,
			ignore_removal_rule: flags & IGNORE_REMOVAL_RULE != 0,
			extended_placement: flags & EXTENDED_PLACEMENT != 0,
			entity: read_when(flags & HAS_ENTITY_BLOCK != 0, || EntityBlock::read(reader))?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		self.offset.iter().for_each(|&axis| writer.f32(axis));
		self.display_offset
			.iter()
			.for_each(|&axis| writer.f32(axis));
		self.item.write(writer)?;
		writer.f64(self.drop_time);
		writer.u8(flag_word(&[
			(IGNORE_REMOVAL_RULE, self.ignore_removal_rule),
			(HAS_ENTITY_BLOCK, self.entity.is_some()),
			(EXTENDED_PLACEMENT, self.extended_placement),
		]) as u8);
		if let Some(entity) = &self.entity {
			entity.write(writer)?;
		}
		Ok(())
	}
}

/// Boards and metal on a window or door.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Barricade {
	/// Direction index (0 to 7: N, NW, W, SW, S, SE, E, NE).
	pub direction: u8,
	/// Plank health, 1000 for a new plank and 0 for a missing one.
	pub plank_health: Vec<i16>,
	/// Metal plate health.
	pub metal_plate_health: i16,
	/// Metal bar health.
	pub metal_bar_health: i16,
}

impl Barricade {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let direction = reader.u8()?;
		let plank_count = reader.u8()? as usize;
		Ok(Self {
			direction,
			plank_health: reader.list(plank_count, |r| r.i16())?,
			metal_plate_health: reader.i16()?,
			metal_bar_health: reader.i16()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(self.direction);
		writer.u8(count_u8(self.plank_health.len(), "barricade planks")?);
		self.plank_health
			.iter()
			.for_each(|&health| writer.i16(health));
		writer.i16(self.metal_plate_health);
		writer.i16(self.metal_bar_health);
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn barricade_with_one_plank_up() {
		let bytes = [2, 4, 0x03, 0xE8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
		let mut reader = Reader::new(&bytes);
		let barricade = Barricade::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		assert_eq!(barricade.plank_health, vec![1000, 0, 0, 0]);
		let mut writer = Writer::new();
		barricade.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}
}
