//! The small world-level files whose layout is fully specified (spec save.small.files.001):
//! global mod data, global object systems, id manager, important areas and reanimated players.

use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::lua_table::LuaTable;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32, count_u8};

/// The magic bytes at the start of a global object system file.
pub const GLOBAL_OBJECT_SYSTEM_MAGIC: [u8; 4] = *b"GLOS";

/// One named Lua table of `global_mod_data.bin`.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalModDataEntry {
	/// The tag mods look the table up by.
	pub tag: SaveString,
	/// The table.
	pub table: LuaTable,
}

/// `global_mod_data.bin`: named Lua tables kept by mods.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalModData {
	/// Save version.
	pub version: i32,
	/// The tables.
	pub entries: Vec<GlobalModDataEntry>,
}

impl GlobalModData {
	/// Reads the file.
	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		let version = reader.i32()?;
		let count = reader.length_i32("global mod data entry count")?;
		let entries = reader.list(count, |r| {
			let mut block = r.sized_block()?;
			let tag = block.text()?;
			let table = LuaTable::read(&mut block)?;
			block.expect_end()?;
			Ok(GlobalModDataEntry { tag, table })
		})?;
		reader.expect_end()?;
		Ok(Self { version, entries })
	}

	/// Writes the file.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.i32(self.version);
		writer.i32(count_i32(self.entries.len(), "global mod data entries")?);
		for entry in &self.entries {
			writer.sized_block(|w| {
				w.text(&entry.tag)?;
				entry.table.write(w)
			})?;
		}
		Ok(writer.into_bytes())
	}
}

/// An object of a global object system, with the Lua table that holds its saved keys.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalObject {
	/// Square x.
	pub x: i32,
	/// Square y.
	pub y: i32,
	/// Level.
	pub z: i8,
	/// The object's saved keys.
	pub table: Option<LuaTable>,
}

/// `gos_<system>.bin`: the state of one Lua global object system.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalObjectSystem {
	/// Save version.
	pub version: i32,
	/// The system's own saved keys.
	pub system_table: Option<LuaTable>,
	/// The objects.
	pub objects: Vec<GlobalObject>,
}

impl GlobalObjectSystem {
	/// Reads the file.
	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		if reader.bytes(GLOBAL_OBJECT_SYSTEM_MAGIC.len())? != GLOBAL_OBJECT_SYSTEM_MAGIC {
			return Err(SaveError::at(
				0,
				SaveErrorKind::Invalid("not a global object system file"),
			));
		}
		let version = reader.i32()?;
		let has_table = reader.flag()?;
		let system_table = read_when(has_table, || LuaTable::read(&mut reader))?;
		let count = reader.length_i32("global object count")?;
		let objects = reader.list(count, |r| {
			let (x, y, z) = (r.i32()?, r.i32()?, r.i8()?);
			let has_table = r.flag()?;
			Ok(GlobalObject {
				x,
				y,
				z,
				table: read_when(has_table, || LuaTable::read(r))?,
			})
		})?;
		reader.expect_end()?;
		Ok(Self {
			version,
			system_table,
			objects,
		})
	}

	/// Writes the file.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.bytes(&GLOBAL_OBJECT_SYSTEM_MAGIC);
		writer.i32(self.version);
		write_optional_table(&mut writer, &self.system_table)?;
		writer.i32(count_i32(self.objects.len(), "global objects")?);
		for object in &self.objects {
			writer.i32(object.x);
			writer.i32(object.y);
			writer.i8(object.z);
			write_optional_table(&mut writer, &object.table)?;
		}
		Ok(writer.into_bytes())
	}
}

fn write_optional_table(writer: &mut Writer, table: &Option<LuaTable>) -> SaveResult<()> {
	writer.flag(table.is_some());
	match table {
		Some(table) => table.write(writer),
		None => Ok(()),
	}
}

/// The last id handed out for one kind of permanent id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdKindState {
	/// Kind index.
	pub kind: u8,
	/// Last id used.
	pub last_id: i64,
}

/// `id_manager_data.bin`: the last unique id of each permanent id kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdManagerData {
	/// Save version.
	pub version: i32,
	/// One state per kind.
	pub kinds: Vec<IdKindState>,
}

impl IdManagerData {
	/// Reads the file.
	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		let version = reader.i32()?;
		let count = reader.u8()? as usize;
		let kinds = reader.list(count, |r| {
			Ok(IdKindState {
				kind: r.u8()?,
				last_id: r.i64()?,
			})
		})?;
		reader.expect_end()?;
		Ok(Self { version, kinds })
	}

	/// Writes the file.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.i32(self.version);
		writer.u8(count_u8(self.kinds.len(), "id kinds")?);
		for state in &self.kinds {
			writer.u8(state.kind);
			writer.i64(state.last_id);
		}
		Ok(writer.into_bytes())
	}
}

/// `important_area_data.bin` and `reanimated.bin`: a version and a list that is empty in every
/// golden world. The entry layouts are not known, so a file with entries is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyListFile {
	/// Save version.
	pub version: i32,
}

impl EmptyListFile {
	/// Reads the file.
	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		let version = reader.i32()?;
		if reader.i32()? != 0 {
			return Err(reader.error(SaveErrorKind::Unsupported(
				"entries in an important-area or reanimated list",
			)));
		}
		reader.expect_end()?;
		Ok(Self { version })
	}

	/// Writes the file.
	pub fn encode(&self) -> Vec<u8> {
		let mut writer = Writer::new();
		writer.i32(self.version);
		writer.i32(0);
		writer.into_bytes()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::lua_table::{LuaKey, LuaValue};

	#[test]
	fn global_mod_data_block_length_covers_tag_and_table() {
		let data = GlobalModData {
			version: 251,
			entries: vec![GlobalModDataEntry {
				tag: "Tag".into(),
				table: LuaTable::default(),
			}],
		};
		let bytes = data.encode().unwrap();
		// version, count, block length (2 + 3 tag bytes + 4 table count = 9), tag, empty table
		assert_eq!(&bytes[8..12], &[0, 0, 0, 9]);
		assert_eq!(GlobalModData::decode(&bytes).unwrap(), data);
	}

	#[test]
	fn global_mod_data_with_a_short_block_is_refused() {
		let bytes = [0, 0, 0, 251, 0, 0, 0, 1, 0, 0, 0, 3, 0, 1, b'T', 0, 0, 0, 0];
		assert!(GlobalModData::decode(&bytes).is_err());
	}

	#[test]
	fn empty_global_object_system_is_13_bytes() {
		let system = GlobalObjectSystem {
			version: 251,
			system_table: None,
			objects: Vec::new(),
		};
		let bytes = system.encode().unwrap();
		assert_eq!(bytes.len(), 13);
		assert_eq!(GlobalObjectSystem::decode(&bytes).unwrap(), system);
	}

	#[test]
	fn global_object_system_with_tables_round_trips() {
		let table = LuaTable {
			entries: vec![(LuaKey::Text("hp".into()), LuaValue::Number(3.0))],
		};
		let system = GlobalObjectSystem {
			version: 251,
			system_table: Some(LuaTable::default()),
			objects: vec![
				GlobalObject {
					x: 10_800,
					y: 9_000,
					z: 0,
					table: Some(table),
				},
				GlobalObject {
					x: 1,
					y: 2,
					z: -1,
					table: None,
				},
			],
		};
		assert_eq!(
			GlobalObjectSystem::decode(&system.encode().unwrap()).unwrap(),
			system
		);
	}

	#[test]
	fn a_wrong_magic_is_refused() {
		assert!(GlobalObjectSystem::decode(b"GLOX\0\0\0\xfb\0\0\0\0\0").is_err());
	}

	#[test]
	fn id_manager_lists_kind_and_last_id() {
		let data = IdManagerData {
			version: 251,
			kinds: vec![IdKindState {
				kind: 2,
				last_id: 77,
			}],
		};
		let bytes = data.encode().unwrap();
		assert_eq!(bytes.len(), 4 + 1 + 9);
		assert_eq!(IdManagerData::decode(&bytes).unwrap(), data);
	}

	#[test]
	fn empty_list_files_are_eight_bytes_and_entries_are_refused() {
		let bytes = EmptyListFile { version: 251 }.encode();
		assert_eq!(bytes, vec![0, 0, 0, 251, 0, 0, 0, 0]);
		assert_eq!(EmptyListFile::decode(&bytes).unwrap().version, 251);
		assert!(EmptyListFile::decode(&[0, 0, 0, 251, 0, 0, 0, 1]).is_err());
	}
}
