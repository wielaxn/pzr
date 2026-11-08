//! The natural-ground (erosion) state saved with each square and with the chunk
//! (spec save.chunks.erosion.001, C14 and C15).

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::{Reader, read_when};
use crate::writer::{Writer, count_u8, flag_word};

const SQUARE_INITIALISED: u64 = 1;
const SQUARE_DO_NOTHING: u64 = 1 << 1;
const ONE_REGION: u64 = 1 << 2;
const TWO_REGIONS: u64 = 1 << 3;
const THREE_REGIONS: u64 = 1 << 4;
const FOUR_REGIONS: u64 = 1 << 5;
const MANY_REGIONS: u64 = 1 << 6;
const SQUARE_BITS: u64 = 0x7F;
/// Region counts that have their own flag bit; five or more use a count byte.
const MAX_REGIONS_IN_FLAGS: usize = 4;

const REGION_DO_NOTHING: u64 = 1;
const REGION_HAS_SPAWNED: u64 = 1 << 1;
const REGION_BLOOM_SHOWN: u64 = 1 << 2;
const STAGE_1: u64 = 1 << 3;
const STAGE_2: u64 = 1 << 4;
const STAGE_3: u64 = 1 << 5;
const STAGE_4: u64 = 1 << 6;
const STAGE_FOLLOWS: u64 = 1 << 7;
/// The first stage that needs the extra byte.
const FIRST_STAGE_WITH_BYTE: u8 = 5;

/// The natural-ground state of a square.
#[derive(Debug, Clone, PartialEq)]
pub enum NaturalGround {
	/// Not erosion-initialised (typical for floors inside buildings).
	Uninitialised,
	/// Initialised: three position-derived values and the region records.
	Initialised(SquareErosion),
}

/// The erosion state of an initialised square.
#[derive(Debug, Clone, PartialEq)]
pub struct SquareErosion {
	/// The square never gets erosion objects.
	pub do_nothing: bool,
	/// Noise value.
	pub noise: i8,
	/// Soil class.
	pub soil_class: i8,
	/// Magic number.
	pub magic_number: i8,
	/// The regions, in file order.
	pub regions: Vec<ErosionRegion>,
}

/// What a region record holds beyond the common fields, by (region, category).
#[derive(Debug, Clone, PartialEq)]
pub enum ErosionKind {
	/// Trees, region 0 category 0.
	Tree {
		/// Game object.
		game_object: u8,
		/// Maximum stage.
		max_stage: u8,
		/// Spawn time.
		spawn_time: i16,
	},
	/// Bushes, region 0 category 1.
	Bush {
		/// Game object.
		game_object: u8,
		/// Maximum stage.
		max_stage: u8,
		/// Spawn time.
		spawn_time: i16,
	},
	/// Plants, region 0 category 2.
	Plant {
		/// Game object.
		game_object: u8,
		/// Spawn time.
		spawn_time: i16,
	},
	/// Ground cover, region 0 category 3.
	GroundCover {
		/// Game object.
		game_object: u8,
		/// Maximum stage.
		max_stage: u8,
		/// Spawn time.
		spawn_time: i16,
		/// Not grass.
		not_grass: bool,
	},
	/// Street cracks, region 1 category 0.
	StreetCrack {
		/// Game object.
		game_object: u8,
		/// Maximum stage.
		max_stage: u8,
		/// Spawn time.
		spawn_time: i16,
		/// Current id.
		current_id: i32,
		/// Has grass.
		has_grass: bool,
	},
	/// Wall vines, region 2 category 0.
	WallVine {
		/// Game object.
		game_object: u8,
		/// Maximum stage.
		max_stage: u8,
		/// Spawn time.
		spawn_time: i16,
		/// Current id.
		current_id: i32,
		/// The top piece, if there is one.
		top: Option<WallVineTop>,
	},
	/// Wall cracks, region 2 category 1.
	WallCrack {
		/// Game object.
		game_object: u8,
		/// Spawn time.
		spawn_time: i16,
		/// Current id.
		current_id: i32,
		/// Alpha.
		alpha: f32,
		/// The top piece, if there is one.
		top: Option<WallCrackTop>,
	},
	/// Flower bed, region 3 category 0.
	FlowerBed {
		/// Game object.
		game_object: u8,
	},
}

/// The top piece of a wall vine.
#[derive(Debug, Clone, PartialEq)]
pub struct WallVineTop {
	/// Game object.
	pub game_object: u8,
	/// Spawn time.
	pub spawn_time: i16,
	/// Current id.
	pub current_id: i32,
}

/// The top piece of a wall crack.
#[derive(Debug, Clone, PartialEq)]
pub struct WallCrackTop {
	/// Game object.
	pub game_object: u8,
	/// Spawn time.
	pub spawn_time: i16,
	/// Current id.
	pub current_id: i32,
	/// Alpha.
	pub alpha: f32,
}

/// One region record.
#[derive(Debug, Clone, PartialEq)]
pub struct ErosionRegion {
	/// Season shown.
	pub season_shown: u8,
	/// Does nothing.
	pub do_nothing: bool,
	/// Has spawned.
	pub has_spawned: bool,
	/// Bloom shown.
	pub bloom_shown: bool,
	/// Growth stage (0 for none).
	pub stage: u8,
	/// The kind-specific fields.
	pub kind: ErosionKind,
}

impl NaturalGround {
	/// Reads the natural-ground state of a square.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let flags = reader.u8()? as u64;
		if flags == 0 {
			return Ok(Self::Uninitialised);
		}
		reader.check_flags("square erosion", flags, SQUARE_BITS)?;
		if flags & SQUARE_INITIALISED == 0 {
			return Err(reader.error(SaveErrorKind::Invalid(
				"erosion flags without the initialised bit",
			)));
		}
		let noise = reader.i8()?;
		let soil_class = reader.i8()?;
		let magic_number = reader.i8()?;
		let count = region_count(reader, flags)?;
		let regions = reader.list(count, read_region)?;
		Ok(Self::Initialised(SquareErosion {
			do_nothing: flags & SQUARE_DO_NOTHING != 0,
			noise,
			soil_class,
			magic_number,
			regions,
		}))
	}

	/// Writes the natural-ground state.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		let Self::Initialised(erosion) = self else {
			writer.u8(0);
			return Ok(());
		};
		let count = erosion.regions.len();
		writer.u8(flag_word(&[
			(SQUARE_INITIALISED, true),
			(SQUARE_DO_NOTHING, erosion.do_nothing),
			(ONE_REGION, count == 1),
			(TWO_REGIONS, count == 2),
			(THREE_REGIONS, count == 3),
			(FOUR_REGIONS, count == 4),
			(MANY_REGIONS, count > MAX_REGIONS_IN_FLAGS),
		]) as u8);
		writer.i8(erosion.noise);
		writer.i8(erosion.soil_class);
		writer.i8(erosion.magic_number);
		if count > MAX_REGIONS_IN_FLAGS {
			writer.u8(count_u8(count, "erosion regions")?);
		}
		erosion
			.regions
			.iter()
			.try_for_each(|region| write_region(writer, region))
	}
}

fn region_count(reader: &mut Reader, flags: u64) -> SaveResult<usize> {
	Ok(
		match flags & (ONE_REGION | TWO_REGIONS | THREE_REGIONS | FOUR_REGIONS | MANY_REGIONS) {
			0 => 0,
			ONE_REGION => 1,
			TWO_REGIONS => 2,
			THREE_REGIONS => 3,
			FOUR_REGIONS => 4,
			MANY_REGIONS => {
				let count = reader.u8()? as usize;
				if count <= MAX_REGIONS_IN_FLAGS {
					return Err(reader.error(SaveErrorKind::Invalid("region count byte below 5")));
				}
				count
			}
			_ => return Err(reader.error(SaveErrorKind::Invalid("two region count bits set"))),
		},
	)
}

fn stage_bits(stage: u8) -> u64 {
	match stage {
		0 => 0,
		1 => STAGE_1,
		2 => STAGE_2,
		3 => STAGE_3,
		4 => STAGE_4,
		_ => STAGE_FOLLOWS,
	}
}

fn read_region(reader: &mut Reader) -> SaveResult<ErosionRegion> {
	let region = reader.u8()?;
	let category = reader.u8()?;
	let season_shown = reader.u8()?;
	let flags = reader.u8()? as u64;
	let stage = read_stage(reader, flags)?;
	let kind = read_kind(reader, region, category)?;
	Ok(ErosionRegion {
		season_shown,
		do_nothing: flags & REGION_DO_NOTHING != 0,
		has_spawned: flags & REGION_HAS_SPAWNED != 0,
		bloom_shown: flags & REGION_BLOOM_SHOWN != 0,
		stage,
		kind,
	})
}

fn read_stage(reader: &mut Reader, flags: u64) -> SaveResult<u8> {
	let low_stage_bits = flags & (STAGE_1 | STAGE_2 | STAGE_3 | STAGE_4);
	let stage = match low_stage_bits {
		0 if flags & STAGE_FOLLOWS == 0 => 0,
		0 => reader.u8()?,
		STAGE_1 => 1,
		STAGE_2 => 2,
		STAGE_3 => 3,
		STAGE_4 => 4,
		_ => return Err(reader.error(SaveErrorKind::Invalid("two growth stage bits set"))),
	};
	let canonical = stage_bits(stage);
	if canonical != (flags & (STAGE_1 | STAGE_2 | STAGE_3 | STAGE_4 | STAGE_FOLLOWS)) {
		return Err(reader.error(SaveErrorKind::Invalid(
			"growth stage not stored the usual way",
		)));
	}
	Ok(stage)
}

fn read_kind(reader: &mut Reader, region: u8, category: u8) -> SaveResult<ErosionKind> {
	Ok(match (region, category) {
		(0, 0) => ErosionKind::Tree {
			game_object: reader.u8()?,
			max_stage: reader.u8()?,
			spawn_time: reader.i16()?,
		},
		(0, 1) => ErosionKind::Bush {
			game_object: reader.u8()?,
			max_stage: reader.u8()?,
			spawn_time: reader.i16()?,
		},
		(0, 2) => ErosionKind::Plant {
			game_object: reader.u8()?,
			spawn_time: reader.i16()?,
		},
		(0, 3) => ErosionKind::GroundCover {
			game_object: reader.u8()?,
			max_stage: reader.u8()?,
			spawn_time: reader.i16()?,
			not_grass: reader.flag()?,
		},
		(1, 0) => ErosionKind::StreetCrack {
			game_object: reader.u8()?,
			max_stage: reader.u8()?,
			spawn_time: reader.i16()?,
			current_id: reader.i32()?,
			has_grass: reader.flag()?,
		},
		(2, 0) => read_wall_vine(reader)?,
		(2, 1) => read_wall_crack(reader)?,
		(3, 0) => ErosionKind::FlowerBed {
			game_object: reader.u8()?,
		},
		_ => {
			return Err(reader.error(SaveErrorKind::Invalid(
				"unknown erosion region and category",
			)));
		}
	})
}

fn read_wall_vine(reader: &mut Reader) -> SaveResult<ErosionKind> {
	let game_object = reader.u8()?;
	let max_stage = reader.u8()?;
	let spawn_time = reader.i16()?;
	let current_id = reader.i32()?;
	let has_top = reader.flag()?;
	let top = read_when(has_top, || {
		Ok(WallVineTop {
			game_object: reader.u8()?,
			spawn_time: reader.i16()?,
			current_id: reader.i32()?,
		})
	})?;
	Ok(ErosionKind::WallVine {
		game_object,
		max_stage,
		spawn_time,
		current_id,
		top,
	})
}

fn read_wall_crack(reader: &mut Reader) -> SaveResult<ErosionKind> {
	let game_object = reader.u8()?;
	let spawn_time = reader.i16()?;
	let current_id = reader.i32()?;
	let alpha = reader.f32()?;
	let has_top = reader.flag()?;
	let top = read_when(has_top, || {
		Ok(WallCrackTop {
			game_object: reader.u8()?,
			spawn_time: reader.i16()?,
			current_id: reader.i32()?,
			alpha: reader.f32()?,
		})
	})?;
	Ok(ErosionKind::WallCrack {
		game_object,
		spawn_time,
		current_id,
		alpha,
		top,
	})
}

fn write_region(writer: &mut Writer, region: &ErosionRegion) -> SaveResult<()> {
	let (id, category) = region.kind.region_and_category();
	writer.u8(id);
	writer.u8(category);
	writer.u8(region.season_shown);
	writer.u8((flag_word(&[
		(REGION_DO_NOTHING, region.do_nothing),
		(REGION_HAS_SPAWNED, region.has_spawned),
		(REGION_BLOOM_SHOWN, region.bloom_shown),
	]) | stage_bits(region.stage)) as u8);
	if region.stage >= FIRST_STAGE_WITH_BYTE {
		writer.u8(region.stage);
	}
	region.kind.write(writer);
	Ok(())
}

impl ErosionKind {
	fn region_and_category(&self) -> (u8, u8) {
		match self {
			Self::Tree { .. } => (0, 0),
			Self::Bush { .. } => (0, 1),
			Self::Plant { .. } => (0, 2),
			Self::GroundCover { .. } => (0, 3),
			Self::StreetCrack { .. } => (1, 0),
			Self::WallVine { .. } => (2, 0),
			Self::WallCrack { .. } => (2, 1),
			Self::FlowerBed { .. } => (3, 0),
		}
	}

	fn write(&self, writer: &mut Writer) {
		match self {
			Self::Tree {
				game_object,
				max_stage,
				spawn_time,
			}
			| Self::Bush {
				game_object,
				max_stage,
				spawn_time,
			} => {
				writer.u8(*game_object);
				writer.u8(*max_stage);
				writer.i16(*spawn_time);
			}
			Self::Plant {
				game_object,
				spawn_time,
			} => {
				writer.u8(*game_object);
				writer.i16(*spawn_time);
			}
			Self::GroundCover {
				game_object,
				max_stage,
				spawn_time,
				not_grass,
			} => {
				writer.u8(*game_object);
				writer.u8(*max_stage);
				writer.i16(*spawn_time);
				writer.flag(*not_grass);
			}
			Self::StreetCrack {
				game_object,
				max_stage,
				spawn_time,
				current_id,
				has_grass,
			} => {
				writer.u8(*game_object);
				writer.u8(*max_stage);
				writer.i16(*spawn_time);
				writer.i32(*current_id);
				writer.flag(*has_grass);
			}
			Self::WallVine {
				game_object,
				max_stage,
				spawn_time,
				current_id,
				top,
			} => {
				writer.u8(*game_object);
				writer.u8(*max_stage);
				writer.i16(*spawn_time);
				writer.i32(*current_id);
				writer.flag(top.is_some());
				if let Some(top) = top {
					writer.u8(top.game_object);
					writer.i16(top.spawn_time);
					writer.i32(top.current_id);
				}
			}
			Self::WallCrack {
				game_object,
				spawn_time,
				current_id,
				alpha,
				top,
			} => {
				writer.u8(*game_object);
				writer.i16(*spawn_time);
				writer.i32(*current_id);
				writer.f32(*alpha);
				writer.flag(top.is_some());
				if let Some(top) = top {
					writer.u8(top.game_object);
					writer.i16(top.spawn_time);
					writer.i32(top.current_id);
					writer.f32(top.alpha);
				}
			}
			Self::FlowerBed { game_object } => writer.u8(*game_object),
		}
	}
}

/// The chunk-wide erosion state (spec C15).
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkErosion {
	/// Tick stamp.
	pub tick_stamp: i32,
	/// Epoch.
	pub epoch: i32,
	/// Moisture.
	pub moisture: f32,
	/// Minerals.
	pub minerals: f32,
	/// Soil.
	pub soil: u8,
}

impl ChunkErosion {
	/// Reads the chunk erosion state: an initialised byte, then the fields if it is 1.
	pub fn read(reader: &mut Reader) -> SaveResult<Option<Self>> {
		let initialised = reader.flag()?;
		read_when(initialised, || {
			Ok(Self {
				tick_stamp: reader.i32()?,
				epoch: reader.i32()?,
				moisture: reader.f32()?,
				minerals: reader.f32()?,
				soil: reader.u8()?,
			})
		})
	}

	/// Writes the chunk erosion state (or the uninitialised byte).
	pub fn write(state: &Option<Self>, writer: &mut Writer) {
		writer.flag(state.is_some());
		if let Some(erosion) = state {
			writer.i32(erosion.tick_stamp);
			writer.i32(erosion.epoch);
			writer.f32(erosion.moisture);
			writer.f32(erosion.minerals);
			writer.u8(erosion.soil);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn round_trip(bytes: &[u8]) -> NaturalGround {
		let mut reader = Reader::new(bytes);
		let ground = NaturalGround::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		let mut writer = Writer::new();
		ground.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), bytes);
		ground
	}

	#[test]
	fn a_zero_byte_is_uninitialised() {
		assert_eq!(round_trip(&[0]), NaturalGround::Uninitialised);
	}

	#[test]
	fn initialised_square_without_regions() {
		let ground = round_trip(&[1, 5, 250, 7]);
		let NaturalGround::Initialised(erosion) = ground else {
			panic!("initialised")
		};
		assert_eq!(
			(erosion.noise, erosion.soil_class, erosion.magic_number),
			(5, -6, 7)
		);
	}

	#[test]
	fn one_ground_cover_region_with_stage_two() {
		// flags: initialised + one region; region 0 category 3, season 1, flags stage 2 (16)
		let ground = round_trip(&[1 | 4, 0, 0, 0, 0, 3, 1, 16, 9, 4, 0, 12, 1]);
		let NaturalGround::Initialised(erosion) = ground else {
			panic!("initialised")
		};
		assert_eq!(erosion.regions[0].stage, 2);
		assert!(matches!(
			erosion.regions[0].kind,
			ErosionKind::GroundCover {
				not_grass: true,
				..
			}
		));
	}

	#[test]
	fn stage_five_uses_a_byte() {
		let region = [3u8, 0, 0, 128, 7, 9];
		let mut reader = Reader::new(&region);
		let parsed = read_region(&mut reader).unwrap();
		assert_eq!(parsed.stage, 7);
		assert_eq!(parsed.kind, ErosionKind::FlowerBed { game_object: 9 });
	}

	#[test]
	fn an_unknown_region_category_is_refused() {
		let mut reader = Reader::new(&[9, 9, 0, 0]);
		assert!(read_region(&mut reader).is_err());
	}

	#[test]
	fn chunk_erosion_round_trips() {
		let state = Some(ChunkErosion {
			tick_stamp: 1,
			epoch: 2,
			moisture: 0.5,
			minerals: 0.25,
			soil: 3,
		});
		let mut writer = Writer::new();
		ChunkErosion::write(&state, &mut writer);
		let bytes = writer.into_bytes();
		assert_eq!(ChunkErosion::read(&mut Reader::new(&bytes)).unwrap(), state);
		assert_eq!(ChunkErosion::read(&mut Reader::new(&[0])).unwrap(), None);
	}
}
