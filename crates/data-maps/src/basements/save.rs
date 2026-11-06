//! The saved placement file `map_basements.bin` (spec map-extras.md B9): the placements of a world and the
//! buildings they made. A world whose save holds this file uses it and draws nothing.
//!
//! Big-endian: magic `BSMT`, the numbers 251 and 1, the placement count and the placements (x, y, z as 32-bit
//! numbers, width and height as 16-bit, the stamp name as a 16-bit length and UTF-8 text), the building count and
//! the buildings (a 16-bit room count, then per room a 16-bit name length and text, the level as one signed
//! byte, a 16-bit rectangle count and the rectangles as four 16-bit numbers x, y, width, height in world
//! squares). Checked on 60 saves of the original: all read to the last byte, and writing them back gives the
//! same bytes.

use crate::MapFileError;

const MAGIC: &[u8; 4] = b"BSMT";
/// The two numbers after the magic.
const FORMAT_NUMBERS: [i32; 2] = [251, 1];

/// A placed stamp as the placement file stores it (B9): the stamp's corner, its lowest level, the size shown
/// (a basement's building bounds; an access stamp's written size) and the stamp file stem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
	pub x: i32,
	pub y: i32,
	pub z: i32,
	pub width: i32,
	pub height: i32,
	pub name: String,
}

/// A room of a saved building.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedRoom {
	pub name: String,
	pub level: i8,
	/// x, y, width, height in world squares.
	pub rects: Vec<(u16, u16, u16, u16)>,
}

/// A building a placement made, as saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedBuilding {
	pub rooms: Vec<SavedRoom>,
}

/// The whole file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedBasements {
	pub placements: Vec<Placement>,
	pub buildings: Vec<SavedBuilding>,
}

struct Cursor<'a> {
	bytes: &'a [u8],
	at: usize,
}

impl<'a> Cursor<'a> {
	fn take(&mut self, count: usize) -> Option<&'a [u8]> {
		let end = self.at.checked_add(count)?;
		let slice = self.bytes.get(self.at..end)?;
		self.at = end;
		Some(slice)
	}

	fn i32(&mut self) -> Option<i32> {
		self.take(4)
			.map(|b| i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
	}

	fn u16(&mut self) -> Option<u16> {
		self.take(2).map(|b| u16::from_be_bytes([b[0], b[1]]))
	}

	fn i8(&mut self) -> Option<i8> {
		self.take(1).map(|b| b[0] as i8)
	}

	fn text(&mut self) -> Option<String> {
		let length = usize::from(self.u16()?);
		Some(String::from_utf8_lossy(self.take(length)?).into_owned())
	}

	/// A count that cannot exceed what the rest of the file could hold at `least_bytes` each.
	fn count(&mut self, from_u16: bool, least_bytes: usize) -> Option<usize> {
		let count = if from_u16 {
			usize::from(self.u16()?)
		} else {
			usize::try_from(self.i32()?).ok()?
		};
		(count.checked_mul(least_bytes)? <= self.bytes.len() - self.at).then_some(count)
	}
}

/// B9: reads a placement file. A wrong magic or numbers, a truncated file, or bytes after the buildings are
/// errors. Never panics.
pub fn read_saved_basements(bytes: &[u8]) -> Result<SavedBasements, MapFileError> {
	let short = |what: &str| MapFileError::new(format!("placement file ends inside {what}"));
	let mut cursor = Cursor { bytes, at: 0 };
	if cursor.take(MAGIC.len()) != Some(MAGIC) {
		return Err(MapFileError::new("not a placement file (no BSMT)"));
	}
	for expected in FORMAT_NUMBERS {
		if cursor.i32() != Some(expected) {
			return Err(MapFileError::new("unsupported placement file version"));
		}
	}
	let mut saved = SavedBasements::default();
	let placement_count = cursor
		.count(false, 18)
		.ok_or_else(|| short("the placement count"))?;
	for _ in 0..placement_count {
		saved
			.placements
			.push(read_placement(&mut cursor).ok_or_else(|| short("a placement"))?);
	}
	let building_count = cursor
		.count(false, 2)
		.ok_or_else(|| short("the building count"))?;
	for _ in 0..building_count {
		saved
			.buildings
			.push(read_building(&mut cursor).ok_or_else(|| short("a building"))?);
	}
	if cursor.at != bytes.len() {
		return Err(MapFileError::new("bytes after the last building"));
	}
	Ok(saved)
}

fn read_placement(cursor: &mut Cursor<'_>) -> Option<Placement> {
	Some(Placement {
		x: cursor.i32()?,
		y: cursor.i32()?,
		z: cursor.i32()?,
		width: i32::from(cursor.u16()?),
		height: i32::from(cursor.u16()?),
		name: cursor.text()?,
	})
}

fn read_building(cursor: &mut Cursor<'_>) -> Option<SavedBuilding> {
	let room_count = cursor.count(true, 5)?;
	let mut rooms = Vec::with_capacity(room_count);
	for _ in 0..room_count {
		let name = cursor.text()?;
		let level = cursor.i8()?;
		let rect_count = cursor.count(true, 8)?;
		let mut rects = Vec::with_capacity(rect_count);
		for _ in 0..rect_count {
			rects.push((cursor.u16()?, cursor.u16()?, cursor.u16()?, cursor.u16()?));
		}
		rooms.push(SavedRoom { name, level, rects });
	}
	Some(SavedBuilding { rooms })
}

/// B9: the bytes of a placement file. Numbers that do not fit their field (a size above 65535, a name longer
/// than 65535 bytes, more than 65535 rooms in a building) are written cut to the field.
pub fn write_saved_basements(saved: &SavedBasements) -> Vec<u8> {
	let mut out = Vec::new();
	out.extend(MAGIC);
	for number in FORMAT_NUMBERS {
		out.extend(number.to_be_bytes());
	}
	out.extend((saved.placements.len() as i32).to_be_bytes());
	for placement in &saved.placements {
		for number in [placement.x, placement.y, placement.z] {
			out.extend(number.to_be_bytes());
		}
		out.extend(clamp_u16(placement.width).to_be_bytes());
		out.extend(clamp_u16(placement.height).to_be_bytes());
		write_text(&mut out, &placement.name);
	}
	out.extend((saved.buildings.len() as i32).to_be_bytes());
	for building in &saved.buildings {
		out.extend(clamp_len(building.rooms.len()).to_be_bytes());
		for room in building.rooms.iter().take(usize::from(u16::MAX)) {
			write_text(&mut out, &room.name);
			out.push(room.level as u8);
			out.extend(clamp_len(room.rects.len()).to_be_bytes());
			for rect in room.rects.iter().take(usize::from(u16::MAX)) {
				for part in [rect.0, rect.1, rect.2, rect.3] {
					out.extend(part.to_be_bytes());
				}
			}
		}
	}
	out
}

fn clamp_u16(number: i32) -> u16 {
	number.clamp(0, i32::from(u16::MAX)) as u16
}

fn clamp_len(length: usize) -> u16 {
	length.min(usize::from(u16::MAX)) as u16
}

fn write_text(out: &mut Vec<u8>, text: &str) {
	let bytes = text.as_bytes();
	let length = bytes.len().min(usize::from(u16::MAX));
	out.extend((length as u16).to_be_bytes());
	out.extend(&bytes[..length]);
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sample() -> SavedBasements {
		SavedBasements {
			placements: vec![
				Placement {
					x: 13605,
					y: 4788,
					z: -1,
					width: 8,
					height: 8,
					name: "lot_cellar".into(),
				},
				Placement {
					x: 13612,
					y: 4786,
					z: 0,
					width: 1,
					height: 2,
					name: "ba_house".into(),
				},
			],
			buildings: vec![SavedBuilding {
				rooms: vec![
					SavedRoom {
						name: "storage".into(),
						level: -1,
						rects: vec![(13609, 4788, 4, 8), (13605, 4788, 4, 4)],
					},
					SavedRoom {
						name: "growroom".into(),
						level: -2,
						rects: vec![],
					},
				],
			}],
		}
	}

	#[test]
	fn a_file_reads_back_and_writes_the_same_bytes() {
		let bytes = write_saved_basements(&sample());
		assert_eq!(&bytes[..4], b"BSMT");
		assert_eq!(read_saved_basements(&bytes).unwrap(), sample());
		assert_eq!(
			write_saved_basements(&read_saved_basements(&bytes).unwrap()),
			bytes
		);
	}

	#[test]
	fn an_empty_file_has_the_twenty_bytes_of_a_world_without_basements() {
		let bytes = write_saved_basements(&SavedBasements::default());
		assert_eq!(bytes.len(), 20);
		assert_eq!(
			read_saved_basements(&bytes).unwrap(),
			SavedBasements::default()
		);
	}

	#[test]
	fn damaged_files_are_errors_and_never_panics() {
		let good = write_saved_basements(&sample());
		for cut in 0..good.len() {
			assert!(read_saved_basements(&good[..cut]).is_err(), "cut at {cut}");
		}
		let mut extra = good.clone();
		extra.push(0);
		assert!(read_saved_basements(&extra).is_err());
		let mut wrong_magic = good.clone();
		wrong_magic[0] = b'X';
		assert!(read_saved_basements(&wrong_magic).is_err());
		let mut wrong_number = good.clone();
		wrong_number[7] = 9;
		assert!(read_saved_basements(&wrong_number).is_err());
		let mut huge = good;
		huge[12..16].copy_from_slice(&i32::MAX.to_be_bytes());
		assert!(read_saved_basements(&huge).is_err());
		assert!(read_saved_basements(&[]).is_err());
	}

	#[test]
	fn values_beyond_a_field_are_cut_when_written() {
		let mut saved = sample();
		saved.placements[0].width = 70_000;
		let back = read_saved_basements(&write_saved_basements(&saved)).unwrap();
		assert_eq!(back.placements[0].width, 65_535);
	}
}
