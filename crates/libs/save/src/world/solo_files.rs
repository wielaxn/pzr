//! The files a single-player world has at its top level beyond the server's: the world version and map list, the generation parameters and the game
//! clock (spec save.layout.sp.001 as measured on a stock solo world; live-start LS27 and LS29), and the small fixed files that hold nothing yet.
//!
//! Layouts as measured on a stock solo folder: `map_ver.bin` is the save version and the text of the map list (an i32 count of characters, then UTF-16
//! units, big endian); `map_worldgen.bin` is `WGEN`, the version, the seed text (u16 length and bytes) and four i32 cell offsets; `map_t.bin` is `GMTM`,
//! the version, the clock fields below and the clock's mod-data table (its strings are an i32 character count and UTF-16, as in `map_ver.bin`).

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::Reader;
use crate::writer::{Writer, count_i32, count_u16};

/// The save version of the pinned build.
pub const SAVE_VERSION: i32 = 251;
/// `statistics.bin` with no statistic: a count of zero (as the server's file).
pub const EMPTY_STATISTICS: [u8; 4] = [0, 0, 0, 0];
const WORLD_GENERATION_MAGIC: [u8; 4] = *b"WGEN";
const GAME_TIME_MAGIC: [u8; 4] = *b"GMTM";
/// The cell offsets of the generation file in every measured solo world: (-250, -250) and (250, 250).
pub const DEFAULT_CELL_OFFSETS: [i32; 4] = [-250, -250, 250, 250];
/// The field of the clock record whose value was 750 in every measured world; its meaning is not known, so it is written as measured.
const CLOCK_UNKNOWN_FIELD: i32 = 750;
/// The multiplier the clock record starts with in every measured world.
const CLOCK_MULTIPLIER: f32 = 1.0;
/// The clock record's other counters (nights survived and the like), zero in a world that has just started.
const CLOCK_ZERO_COUNTERS: usize = 3;

/// `map_ver.bin`: the maps the world is made from, joined with `;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapVersionFile {
	pub maps: String,
}

impl MapVersionFile {
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.i32(SAVE_VERSION);
		let units: Vec<u16> = self.maps.encode_utf16().collect();
		writer.i32(count_i32(units.len(), "map list characters")?);
		for unit in units {
			writer.u16(unit);
		}
		Ok(writer.into_bytes())
	}

	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		let _version = reader.i32()?;
		let count = reader.length_i32("map list characters")?;
		let units: Vec<u16> = reader.list(count, |r| r.u16())?;
		reader.expect_end()?;
		let maps = String::from_utf16(&units)
			.map_err(|_| reader.error(SaveErrorKind::Invalid("map list that is not text")))?;
		Ok(Self { maps })
	}
}

/// `map_worldgen.bin`: the seed of the world generator and the cell offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldGenerationFile {
	pub seed: String,
	pub cell_offsets: [i32; 4],
}

impl WorldGenerationFile {
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.bytes(&WORLD_GENERATION_MAGIC);
		writer.i32(SAVE_VERSION);
		writer.u16(count_u16(self.seed.len(), "world seed length")?);
		writer.bytes(self.seed.as_bytes());
		for offset in self.cell_offsets {
			writer.i32(offset);
		}
		Ok(writer.into_bytes())
	}

	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		expect_magic(&mut reader, &WORLD_GENERATION_MAGIC)?;
		let _version = reader.i32()?;
		let length = usize::from(reader.u16()?);
		let bytes: Vec<u8> = reader.list(length, |r| r.u8())?;
		let seed = String::from_utf8(bytes)
			.map_err(|_| reader.error(SaveErrorKind::Invalid("seed that is not text")))?;
		let mut cell_offsets = [0; 4];
		for offset in &mut cell_offsets {
			*offset = reader.i32()?;
		}
		reader.expect_end()?;
		Ok(Self { seed, cell_offsets })
	}
}

/// The date and time of day of the world's clock, as `map_t.bin` keeps them: the day and month count from zero.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockRecord {
	/// The nights survived. The first of the three counters after the date held 0 in every measured fresh world; this build keeps the nights there.
	pub nights: i32,
	pub time_of_day: f32,
	/// The time of day one update before, which the file keeps beside it.
	pub last_time_of_day: f32,
	pub day: i32,
	pub month: i32,
	pub year: i32,
}

// pzr:dev D674 the first of the three counters after the date holds the nights survived; the clock's mod-data table is written empty and the stock's tail is not written
impl ClockRecord {
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.bytes(&GAME_TIME_MAGIC);
		writer.i32(SAVE_VERSION);
		writer.f32(CLOCK_MULTIPLIER);
		writer.i32(0);
		writer.i32(CLOCK_UNKNOWN_FIELD);
		writer.f32(self.time_of_day);
		writer.f32(self.last_time_of_day);
		writer.i32(self.day);
		writer.i32(self.month);
		writer.i32(self.year);
		writer.i32(self.nights);
		for _ in 1..CLOCK_ZERO_COUNTERS {
			writer.i32(0);
		}
		// the clock's mod-data table: present and empty (the stock keeps the radio channels it made here, which this world does not make)
		writer.flag(true);
		writer.i32(0);
		Ok(writer.into_bytes())
	}

	/// Reads the clock fields; the mod-data table and whatever the stock writes after it are not read.
	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		expect_magic(&mut reader, &GAME_TIME_MAGIC)?;
		let _version = reader.i32()?;
		let _multiplier = reader.f32()?;
		let _zero = reader.i32()?;
		let _unknown = reader.i32()?;
		let time_of_day = reader.f32()?;
		let last_time_of_day = reader.f32()?;
		let day = reader.i32()?;
		let month = reader.i32()?;
		let year = reader.i32()?;
		let nights = reader.i32()?;
		for _ in 1..CLOCK_ZERO_COUNTERS {
			let _counter = reader.i32()?;
		}
		Ok(Self { nights, time_of_day, last_time_of_day, day, month, year })
	}
}

fn expect_magic(
	reader: &mut Reader,
	magic: &[u8; 4],
) -> SaveResult<()> {
	let found: Vec<u8> = reader.list(4, |r| r.u8())?;
	if found == magic {
		Ok(())
	} else {
		Err(reader.error(SaveErrorKind::Invalid("file with the wrong magic bytes")))
	}
}

/// What a fresh stock solo world holds in its small files that carry nothing yet: (file name, bytes), as measured. `statistics.bin` is not here: the stock
/// keeps one counted statistic in it after a walk (the distance), and an empty list of statistics is the 4 bytes of the server's file.
pub const EMPTY_SOLO_FILES: [(&str, &[u8]); 4] = [
	("reanimated.bin", &[0, 0, 0, 251, 0, 0, 0, 0]),
	("map_symbols.bin", &[b'W', b'M', b'S', b'Y', 0, 0, 0, 251, 0, 2, 0, 0, 0, 0, 0]),
	("map.bin", &[0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 32]),
	("metadata.bin", &[0, 0, 0, 251, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
];

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_map_list_round_trips_as_utf16() {
		let file = MapVersionFile { maps: "Muldraugh, KY".to_owned() };
		let bytes = file.encode().unwrap();
		assert_eq!(&bytes[..8], &[0, 0, 0, 251, 0, 0, 0, 13]);
		assert_eq!(MapVersionFile::decode(&bytes).unwrap(), file);
	}

	#[test]
	fn the_generation_file_is_the_stocks_layout() {
		let file = WorldGenerationFile { seed: "lgslNzwdpQwIbKuc".to_owned(), cell_offsets: DEFAULT_CELL_OFFSETS };
		let bytes = file.encode().unwrap();
		assert_eq!(bytes.len(), 42);
		assert_eq!(&bytes[..10], b"WGEN\0\0\0\xfb\0\x10");
		assert_eq!(WorldGenerationFile::decode(&bytes).unwrap(), file);
	}

	#[test]
	fn the_clock_round_trips() {
		let record = ClockRecord {
			nights: 3,
			time_of_day: 9.117,
			last_time_of_day: 9.1171,
			day: 8,
			month: 6,
			year: 1993,
		};
		let bytes = record.encode().unwrap();
		assert_eq!(&bytes[..4], b"GMTM");
		assert_eq!(ClockRecord::decode(&bytes).unwrap(), record);
	}
}
