//! The chunk file: head, 64 square columns and the chunk-wide tails
//! (spec save.chunks.container.001, C1, C2 and C15 to C19).

use super::erosion::ChunkErosion;
use super::square::Square;
use crate::crc32::crc32;
use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::item::ItemKindSource;
use crate::reader::{Reader, read_when};
use crate::writer::{Writer, count_i16, count_i32};

/// The save version this crate reads and writes (spec save.version.001).
pub const SAVE_VERSION: i32 = 251;
/// Squares along one side of a chunk.
pub const CHUNK_SIDE: usize = 8;
/// Columns in a chunk file.
pub const COLUMNS_PER_CHUNK: usize = CHUNK_SIDE * CHUNK_SIDE;
/// Bytes of the head that are not covered by the checksum: debug byte, version, length, checksum.
const HEAD_BYTES: usize = 17;
const LENGTH_OFFSET: usize = 5;
const CRC_OFFSET: usize = 9;
/// Bit of the level mask for level 0; level -1 is the bit below it.
const LEVEL_ZERO_MASK_BIT: i32 = 32;
/// Blending side mask meaning every side was modified.
const ALL_SIDES_MODIFIED: u8 = 0x0F;
/// The writer keeps at most this many floor blood splats.
const MAX_FLOOR_BLOOD_SPLATS: usize = 1000;

/// World-generation blending state of the chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blending {
	/// Blending is done for the whole chunk.
	pub done_full: bool,
	/// One bit per side that was modified (0x0F is all).
	pub modified_sides: u8,
	/// Blending is done for part of the chunk.
	pub done_partial: bool,
	/// Depth per side; stored only when some side was not modified and blending is partly done.
	pub depth: Option<[i8; 4]>,
}

/// Attachment state of the chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentState {
	/// Attachments are done for the whole chunk.
	pub done_full: bool,
	/// The state bits (low five bits).
	pub state: u8,
	/// Squares that are attached in part.
	pub partial_squares: Vec<[i32; 3]>,
}

/// A blood splat on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorBloodSplat {
	/// Position inside the chunk (x, y, z), each as the position times 255 / 8.
	pub position: [u8; 3],
	/// Splat type.
	pub splat_type: i8,
	/// World age in hours.
	pub world_age: f32,
	/// Sprite index.
	pub index: i8,
}

/// A generator whose area of effect touches the chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratorPosition {
	/// Square x.
	pub x: i32,
	/// Square y.
	pub y: i32,
	/// Level.
	pub z: i8,
}

/// A square and the level it is on.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelSquare {
	/// The level (-1 is a basement).
	pub level: i32,
	/// The square.
	pub square: Square,
}

/// The squares at one (x, y) of the chunk, lowest level first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SquareColumn {
	/// The squares that exist, by ascending level.
	pub squares: Vec<LevelSquare>,
}

/// A map chunk as saved: 8 by 8 columns of squares and the chunk-wide state.
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkFile {
	/// World-generation blending.
	pub blending: Blending,
	/// Attachment state.
	pub attachments: AttachmentState,
	/// Highest level that has a square.
	pub highest_level: i32,
	/// Lowest level that has a square.
	pub lowest_level: i32,
	/// Blood on the floor.
	pub floor_blood: Vec<FloorBloodSplat>,
	/// The 64 columns, x outermost then y.
	pub columns: Vec<SquareColumn>,
	/// Chunk erosion state, if initialised.
	pub erosion: Option<ChunkErosion>,
	/// Generators touching the chunk.
	pub generators: Vec<GeneratorPosition>,
	/// World hour of the next loot respawn, or -1 when the option is off.
	pub loot_respawn_hour: i32,
	/// Ids of rooms whose containers already got their loot.
	pub spawned_rooms: Vec<i64>,
}

impl ChunkFile {
	/// Reads a whole chunk file, checking its length and checksum.
	pub fn decode(data: &[u8], kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		read_head(&mut reader, data)?;
		let blending = read_blending(&mut reader)?;
		let attachments = read_attachments(&mut reader)?;
		let highest_level = reader.i32()?;
		let lowest_level = reader.i32()?;
		let splat_count = reader.length_i32("floor blood splat count")?;
		let floor_blood = reader.list(splat_count, read_splat)?;
		let columns = reader.list(COLUMNS_PER_CHUNK, |r| read_column(r, kinds))?;
		let erosion = ChunkErosion::read(&mut reader)?;
		let generator_count = reader.i16()?.max(0) as usize;
		let generators = reader.list(generator_count, read_generator)?;
		if reader.i16()? != 0 {
			return Err(reader.error(SaveErrorKind::Unsupported("vehicles inside a chunk file")));
		}
		let loot_respawn_hour = reader.i32()?;
		let room_count = reader.i16()?.max(0) as usize;
		let spawned_rooms = reader.list(room_count, |r| r.i64())?;
		reader.expect_end()?;
		Ok(Self {
			blending,
			attachments,
			highest_level,
			lowest_level,
			floor_blood,
			columns,
			erosion,
			generators,
			loot_respawn_hour,
			spawned_rooms,
		})
	}

	/// Writes the chunk file, computing its length and checksum last.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		if self.columns.len() != COLUMNS_PER_CHUNK {
			return Err(SaveError::while_writing(SaveErrorKind::Invalid(
				"a chunk needs exactly 64 columns",
			)));
		}
		if self.floor_blood.len() > MAX_FLOOR_BLOOD_SPLATS {
			return Err(crate::writer::too_many(
				"floor blood splats",
				self.floor_blood.len(),
			));
		}
		let mut writer = Writer::new();
		writer.u8(0);
		writer.i32(SAVE_VERSION);
		writer.i32(0);
		writer.i64(0);
		write_blending(&mut writer, &self.blending)?;
		write_attachments(&mut writer, &self.attachments)?;
		writer.i32(self.highest_level);
		writer.i32(self.lowest_level);
		writer.i32(count_i32(self.floor_blood.len(), "floor blood splats")?);
		self.floor_blood
			.iter()
			.for_each(|splat| write_splat(&mut writer, splat));
		for column in &self.columns {
			write_column(&mut writer, column)?;
		}
		ChunkErosion::write(&self.erosion, &mut writer);
		writer.i16(count_i16(self.generators.len(), "generators")?);
		for generator in &self.generators {
			writer.i32(generator.x);
			writer.i32(generator.y);
			writer.i8(generator.z);
		}
		writer.i16(0);
		writer.i32(self.loot_respawn_hour);
		writer.i16(count_i16(self.spawned_rooms.len(), "spawned rooms")?);
		self.spawned_rooms.iter().for_each(|&room| writer.i64(room));
		let total = count_i32(writer.len(), "chunk file bytes")?;
		let checksum = crc32(&writer.as_bytes()[HEAD_BYTES..]);
		writer.patch_i32(LENGTH_OFFSET, total);
		writer.patch_i64(CRC_OFFSET, checksum as i64);
		Ok(writer.into_bytes())
	}

	/// Sets the highest and lowest level fields from the squares present.
	pub fn recompute_level_range(&mut self) {
		let levels = self
			.columns
			.iter()
			.flat_map(|column| column.squares.iter().map(|s| s.level));
		let (lowest, highest) = levels.fold((i32::MAX, i32::MIN), |(low, high), level| {
			(low.min(level), high.max(level))
		});
		if lowest <= highest {
			self.lowest_level = lowest;
			self.highest_level = highest;
		}
	}
}

fn read_head(reader: &mut Reader, data: &[u8]) -> SaveResult<()> {
	if reader.u8()? != 0 {
		return Err(reader.error(SaveErrorKind::Unsupported(
			"chunk file written with the debug flag",
		)));
	}
	let version = reader.i32()?;
	if version != SAVE_VERSION {
		return Err(SaveError::at(1, SaveErrorKind::UnsupportedVersion(version)));
	}
	let stored_length = reader.i32()?;
	if stored_length < 0 || stored_length as usize != data.len() {
		return Err(SaveError::at(
			LENGTH_OFFSET,
			SaveErrorKind::BadLength {
				stored: stored_length.max(0) as usize,
				found: data.len(),
			},
		));
	}
	let stored_crc = reader.i64()?;
	let computed = crc32(&data[HEAD_BYTES..]);
	if stored_crc != computed as i64 {
		return Err(SaveError::at(
			CRC_OFFSET,
			SaveErrorKind::CrcMismatch {
				stored: stored_crc as u32,
				computed,
			},
		));
	}
	Ok(())
}

fn read_blending(reader: &mut Reader) -> SaveResult<Blending> {
	let done_full = reader.flag()?;
	let modified_sides = reader.u8()?;
	let done_partial = reader.flag()?;
	let depth = read_when(depth_is_stored(modified_sides, done_partial), || {
		Ok([reader.i8()?, reader.i8()?, reader.i8()?, reader.i8()?])
	})?;
	Ok(Blending {
		done_full,
		modified_sides,
		done_partial,
		depth,
	})
}

fn depth_is_stored(modified_sides: u8, done_partial: bool) -> bool {
	modified_sides != ALL_SIDES_MODIFIED && done_partial
}

fn write_blending(writer: &mut Writer, blending: &Blending) -> SaveResult<()> {
	writer.flag(blending.done_full);
	writer.u8(blending.modified_sides);
	writer.flag(blending.done_partial);
	let stored = depth_is_stored(blending.modified_sides, blending.done_partial);
	match (&blending.depth, stored) {
		(Some(depth), true) => depth.iter().for_each(|&d| writer.i8(d)),
		(None, false) => {}
		_ => {
			return Err(SaveError::while_writing(SaveErrorKind::Invalid(
				"blending depth does not match its flags",
			)));
		}
	}
	Ok(())
}

fn read_attachments(reader: &mut Reader) -> SaveResult<AttachmentState> {
	let done_full = reader.flag()?;
	let state = reader.u8()?;
	let count = reader.i16()?.max(0) as usize;
	let partial_squares = reader.list(count, |r| Ok([r.i32()?, r.i32()?, r.i32()?]))?;
	Ok(AttachmentState {
		done_full,
		state,
		partial_squares,
	})
}

fn write_attachments(writer: &mut Writer, attachments: &AttachmentState) -> SaveResult<()> {
	writer.flag(attachments.done_full);
	writer.u8(attachments.state);
	writer.i16(count_i16(
		attachments.partial_squares.len(),
		"partly attached squares",
	)?);
	for square in &attachments.partial_squares {
		square.iter().for_each(|&axis| writer.i32(axis));
	}
	Ok(())
}

fn read_splat(reader: &mut Reader) -> SaveResult<FloorBloodSplat> {
	Ok(FloorBloodSplat {
		position: reader.byte_array()?,
		splat_type: reader.i8()?,
		world_age: reader.f32()?,
		index: reader.i8()?,
	})
}

fn write_splat(writer: &mut Writer, splat: &FloorBloodSplat) {
	writer.bytes(&splat.position);
	writer.i8(splat.splat_type);
	writer.f32(splat.world_age);
	writer.i8(splat.index);
}

fn read_generator(reader: &mut Reader) -> SaveResult<GeneratorPosition> {
	Ok(GeneratorPosition {
		x: reader.i32()?,
		y: reader.i32()?,
		z: reader.i8()?,
	})
}

fn read_column(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<SquareColumn> {
	let mask = reader.i64()? as u64;
	let mut squares = Vec::new();
	for bit in 0..u64::BITS as i32 {
		if mask >> bit & 1 != 0 {
			let square = Square::read(reader, kinds)?;
			squares.push(LevelSquare {
				level: bit - LEVEL_ZERO_MASK_BIT,
				square,
			});
		}
	}
	Ok(SquareColumn { squares })
}

fn write_column(writer: &mut Writer, column: &SquareColumn) -> SaveResult<()> {
	let mut mask = 0u64;
	let mut previous = i32::MIN;
	for entry in &column.squares {
		let bit = entry.level + LEVEL_ZERO_MASK_BIT;
		if !(0..u64::BITS as i32).contains(&bit) || entry.level <= previous {
			return Err(SaveError::while_writing(SaveErrorKind::Invalid(
				"square levels must be ascending and between -32 and 31",
			)));
		}
		previous = entry.level;
		mask |= 1 << bit;
	}
	writer.i64(mask as i64);
	column
		.squares
		.iter()
		.try_for_each(|entry| entry.square.write(writer))
}
