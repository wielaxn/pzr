//! One square of a chunk: natural ground, objects, mod data and the seen byte
//! (spec save.chunks.squares.001, C3 and C4).

use super::erosion::NaturalGround;
use crate::body::{DeadBody, read_body_list, write_body_list};
use crate::error::{SaveErrorKind, SaveResult};
use crate::item::ItemKindSource;
use crate::lua_table::LuaTable;
use crate::object::SquareObject;
use crate::reader::{Reader, read_when};
use crate::writer::{Writer, count_u16, flag_word};

const HAS_OBJECTS: u64 = 1;
const TWO_OBJECTS: u64 = 1 << 1;
const THREE_OBJECTS: u64 = 1 << 2;
const MANY_OBJECTS: u64 = 1 << 3;
const OVERLAY_DONE: u64 = 1 << 4;
const HAS_ROOF: u64 = 1 << 5;
const HAS_EXTRA_BLOCK: u64 = 1 << 6;
const HEADER_BITS: u64 = 0x7F;
/// The smallest object count that is stored as a count rather than by its own flag bit.
const FIRST_COUNTED_OBJECT_TOTAL: usize = 4;

const DEAD_BODIES: u64 = 1;
const MOD_DATA: u64 = 1 << 1;
const BURNT_OUT: u64 = 1 << 2;
const TRAP_POSITION: u64 = 1 << 3;
const SHEET_ROPE: u64 = 1 << 4;
const EXTRA_BITS: u64 = 0x1F;

/// The rarely used parts of a square.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SquareExtras {
	/// The dead bodies on the square. A present but empty list is kept apart from none.
	pub dead_bodies: Option<Vec<DeadBody>>,
	/// The square's mod data.
	pub mod_data: Option<LuaTable>,
	/// The square burnt out.
	pub burnt_out: bool,
	/// Position of a trap (x, y, z).
	pub trap_position: Option<[i32; 3]>,
	/// A sheet rope hangs here.
	pub sheet_rope: bool,
}

impl SquareExtras {
	fn flags(&self) -> u64 {
		flag_word(&[
			(DEAD_BODIES, self.dead_bodies.is_some()),
			(MOD_DATA, self.mod_data.is_some()),
			(BURNT_OUT, self.burnt_out),
			(TRAP_POSITION, self.trap_position.is_some()),
			(SHEET_ROPE, self.sheet_rope),
		])
	}
}

/// A square that exists in the chunk.
#[derive(Debug, Clone, PartialEq)]
pub struct Square {
	/// Natural-ground (erosion) state.
	pub natural_ground: NaturalGround,
	/// Objects in drawing order.
	pub objects: Vec<SquareObject>,
	/// The overlay pass is done.
	pub overlay_done: bool,
	/// The square has a roof.
	pub has_roof: bool,
	/// Mod data, burnt-out and trap marks.
	pub extras: SquareExtras,
	/// Which players have seen the square (0 on a dedicated server).
	pub seen: u8,
}

impl Square {
	/// Reads a square record.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let natural_ground = NaturalGround::read(reader)?;
		let header = reader.u8()? as u64;
		reader.check_flags("square header", header, HEADER_BITS)?;
		let objects = read_objects(reader, header, kinds)?;
		let extras = match header & HAS_EXTRA_BLOCK != 0 {
			true => read_extras(reader, kinds)?,
			false => SquareExtras::default(),
		};
		Ok(Self {
			natural_ground,
			objects,
			overlay_done: header & OVERLAY_DONE != 0,
			has_roof: header & HAS_ROOF != 0,
			extras,
			seen: reader.u8()?,
		})
	}

	/// Writes a square record.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		self.natural_ground.write(writer)?;
		let count = self.objects.len();
		let extra_flags = self.extras.flags();
		writer.u8(flag_word(&[
			(HAS_OBJECTS, count >= 1),
			(TWO_OBJECTS, count == 2),
			(THREE_OBJECTS, count == 3),
			(MANY_OBJECTS, count >= FIRST_COUNTED_OBJECT_TOTAL),
			(OVERLAY_DONE, self.overlay_done),
			(HAS_ROOF, self.has_roof),
			(HAS_EXTRA_BLOCK, extra_flags != 0),
		]) as u8);
		if count >= FIRST_COUNTED_OBJECT_TOTAL {
			writer.u16(count_u16(count, "square objects")?);
		}
		for object in &self.objects {
			object.write(writer)?;
		}
		if extra_flags != 0 {
			writer.u8(extra_flags as u8);
			if let Some(bodies) = &self.extras.dead_bodies {
				write_body_list(writer, bodies)?;
			}
			if let Some(table) = &self.extras.mod_data {
				table.write(writer)?;
			}
			if let Some(position) = self.extras.trap_position {
				position.iter().for_each(|&axis| writer.i32(axis));
			}
		}
		writer.u8(self.seen);
		Ok(())
	}
}

fn read_objects(
	reader: &mut Reader,
	header: u64,
	kinds: &dyn ItemKindSource,
) -> SaveResult<Vec<SquareObject>> {
	let count_bits = header & (TWO_OBJECTS | THREE_OBJECTS | MANY_OBJECTS);
	if header & HAS_OBJECTS == 0 {
		return match count_bits {
			0 => Ok(Vec::new()),
			_ => Err(reader.error(SaveErrorKind::Invalid("object count bits without objects"))),
		};
	}
	let count = match count_bits {
		0 => 1,
		TWO_OBJECTS => 2,
		THREE_OBJECTS => 3,
		MANY_OBJECTS => {
			let count = reader.u16()? as usize;
			if count < FIRST_COUNTED_OBJECT_TOTAL {
				return Err(reader.error(SaveErrorKind::Invalid("counted object total below 4")));
			}
			count
		}
		_ => return Err(reader.error(SaveErrorKind::Invalid("two object count bits set"))),
	};
	reader.list(count, |r| SquareObject::read(r, kinds))
}

fn read_extras(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<SquareExtras> {
	let flags = reader.u8()? as u64;
	reader.check_flags("square extra block", flags, EXTRA_BITS)?;
	if flags == 0 {
		return Err(reader.error(SaveErrorKind::Invalid("extra block present but empty")));
	}
	Ok(SquareExtras {
		dead_bodies: read_when(flags & DEAD_BODIES != 0, || read_body_list(reader, kinds))?,
		mod_data: read_when(flags & MOD_DATA != 0, || LuaTable::read(reader))?,
		burnt_out: flags & BURNT_OUT != 0,
		trap_position: read_when(flags & TRAP_POSITION != 0, || {
			Ok([reader.i32()?, reader.i32()?, reader.i32()?])
		})?,
		sheet_rope: flags & SHEET_ROPE != 0,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::item::KindTable;

	fn round_trip(bytes: &[u8]) -> Square {
		let kinds = KindTable::default();
		let mut reader = Reader::new(bytes);
		let square = Square::read(&mut reader, &kinds).unwrap();
		reader.expect_end().unwrap();
		let mut writer = Writer::new();
		square.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), bytes);
		square
	}

	/// A plain tile object with sprite 5.
	const PLAIN_OBJECT: [u8; 8] = [0, 1, 0, 0, 0, 0, 5, 0];

	#[test]
	fn one_object_square() {
		let mut bytes = vec![0, HAS_OBJECTS as u8 | OVERLAY_DONE as u8];
		bytes.extend_from_slice(&PLAIN_OBJECT);
		bytes.push(0);
		let square = round_trip(&bytes);
		assert_eq!(square.objects.len(), 1);
		assert!(square.overlay_done && !square.has_roof);
	}

	#[test]
	fn four_objects_are_counted_with_a_u16() {
		let mut bytes = vec![0, (HAS_OBJECTS | MANY_OBJECTS) as u8, 0, 4];
		for _ in 0..4 {
			bytes.extend_from_slice(&PLAIN_OBJECT);
		}
		bytes.push(0);
		assert_eq!(round_trip(&bytes).objects.len(), 4);
	}

	#[test]
	fn extra_block_holds_mod_data_and_trap_position() {
		let mut bytes = vec![0, (HAS_OBJECTS | HAS_EXTRA_BLOCK) as u8];
		bytes.extend_from_slice(&PLAIN_OBJECT);
		bytes.push((MOD_DATA | TRAP_POSITION) as u8);
		bytes.extend_from_slice(&[0, 0, 0, 0]);
		for axis in [10i32, 20, 0] {
			bytes.extend_from_slice(&axis.to_be_bytes());
		}
		bytes.push(0);
		let square = round_trip(&bytes);
		assert_eq!(square.extras.trap_position, Some([10, 20, 0]));
	}
}
