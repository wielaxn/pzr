//! The Lua table ("mod data") record and the entity block (spec save.encoding.001, E7 and E8).

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::Reader;
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32, count_u8};

const TYPE_TEXT: u8 = 0;
const TYPE_NUMBER: u8 = 1;
const TYPE_TABLE: u8 = 2;
const TYPE_BOOLEAN: u8 = 3;

/// A key of a Lua table: text or a number.
#[derive(Debug, Clone, PartialEq)]
pub enum LuaKey {
	/// A text key.
	Text(SaveString),
	/// A numeric key.
	Number(f64),
}

/// A value of a Lua table.
#[derive(Debug, Clone, PartialEq)]
pub enum LuaValue {
	/// A text value.
	Text(SaveString),
	/// A numeric value.
	Number(f64),
	/// A nested table.
	Table(LuaTable),
	/// A true or false value.
	Boolean(bool),
}

/// A Lua table as saved. The entries keep the order they were read in, which is the original's
/// hash-table order and is not canonical.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LuaTable {
	/// The key and value pairs in file order.
	pub entries: Vec<(LuaKey, LuaValue)>,
}

impl LuaTable {
	/// Reads a table: i32 entry count, then key and value as a type byte and payload.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let count = reader.length_i32("lua table entry count")?;
		let entries = reader.list(count, |r| Ok((read_key(r)?, read_value(r)?)))?;
		Ok(Self { entries })
	}

	/// Writes the table.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(count_i32(self.entries.len(), "lua table entries")?);
		for (key, value) in &self.entries {
			write_key(writer, key)?;
			write_value(writer, value)?;
		}
		Ok(())
	}
}

fn read_key(reader: &mut Reader) -> SaveResult<LuaKey> {
	match reader.u8()? {
		TYPE_TEXT => Ok(LuaKey::Text(reader.text()?)),
		TYPE_NUMBER => Ok(LuaKey::Number(reader.f64()?)),
		_ => Err(reader.error(SaveErrorKind::Invalid(
			"lua table key is neither text nor number",
		))),
	}
}

fn read_value(reader: &mut Reader) -> SaveResult<LuaValue> {
	match reader.u8()? {
		TYPE_TEXT => Ok(LuaValue::Text(reader.text()?)),
		TYPE_NUMBER => Ok(LuaValue::Number(reader.f64()?)),
		TYPE_TABLE => Ok(LuaValue::Table(LuaTable::read(reader)?)),
		TYPE_BOOLEAN => Ok(LuaValue::Boolean(reader.flag()?)),
		_ => Err(reader.error(SaveErrorKind::Invalid("unknown lua table value type"))),
	}
}

fn write_key(writer: &mut Writer, key: &LuaKey) -> SaveResult<()> {
	match key {
		LuaKey::Text(text) => {
			writer.u8(TYPE_TEXT);
			writer.text(text)
		}
		LuaKey::Number(number) => {
			writer.u8(TYPE_NUMBER);
			writer.f64(*number);
			Ok(())
		}
	}
}

fn write_value(writer: &mut Writer, value: &LuaValue) -> SaveResult<()> {
	match value {
		LuaValue::Text(text) => {
			writer.u8(TYPE_TEXT);
			writer.text(text)
		}
		LuaValue::Number(number) => {
			writer.u8(TYPE_NUMBER);
			writer.f64(*number);
			Ok(())
		}
		LuaValue::Table(table) => {
			writer.u8(TYPE_TABLE);
			table.write(writer)
		}
		LuaValue::Boolean(flag) => {
			writer.u8(TYPE_BOOLEAN);
			writer.flag(*flag);
			Ok(())
		}
	}
}

/// One component of an entity block. The payload is not specified yet and stays as bytes
/// (spec questions save.entity.components.001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityComponent {
	/// The component's type id.
	pub type_id: u16,
	/// The component's own bytes.
	pub payload: Vec<u8>,
}

/// The component data attached to an object, item, floor item or vehicle part.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EntityBlock {
	/// The components in file order.
	pub components: Vec<EntityComponent>,
}

/// Bytes of the component type id inside a component's length.
const COMPONENT_TYPE_BYTES: usize = 2;

impl EntityBlock {
	/// Reads an entity block: u8 component count, then per component an i32 length, a u16 type id
	/// and the payload (the length covers the type id and the payload).
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let count = reader.u8()? as usize;
		let components = reader.list(count, |r| {
			let length = r.length_i32("entity component length")?;
			if length < COMPONENT_TYPE_BYTES {
				return Err(r.error(SaveErrorKind::Invalid(
					"entity component shorter than its type id",
				)));
			}
			let type_id = r.u16()?;
			let payload = r.bytes(length - COMPONENT_TYPE_BYTES)?.to_vec();
			Ok(EntityComponent { type_id, payload })
		})?;
		Ok(Self { components })
	}

	/// Writes the block.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(count_u8(self.components.len(), "entity components")?);
		for component in &self.components {
			writer.i32(count_i32(
				component.payload.len() + COMPONENT_TYPE_BYTES,
				"entity component bytes",
			)?);
			writer.u16(component.type_id);
			writer.bytes(&component.payload);
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn round_trip(table: &LuaTable) -> Vec<u8> {
		let mut writer = Writer::new();
		table.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(&LuaTable::read(&mut reader).unwrap(), table);
		reader.expect_end().unwrap();
		bytes
	}

	#[test]
	fn nested_table_with_every_value_type_round_trips() {
		let inner = LuaTable {
			entries: vec![(LuaKey::Number(1.0), LuaValue::Boolean(true))],
		};
		let table = LuaTable {
			entries: vec![
				(LuaKey::Text("name".into()), LuaValue::Text("crate".into())),
				(LuaKey::Text("n".into()), LuaValue::Number(2.5)),
				(LuaKey::Number(7.0), LuaValue::Table(inner)),
			],
		};
		round_trip(&table);
	}

	#[test]
	fn table_layout_is_count_then_typed_pairs() {
		let table = LuaTable {
			entries: vec![(LuaKey::Text("a".into()), LuaValue::Boolean(true))],
		};
		let bytes = round_trip(&table);
		assert_eq!(bytes, vec![0, 0, 0, 1, 0, 0, 1, b'a', 3, 1]);
	}

	#[test]
	fn a_boolean_key_is_refused() {
		let bytes = [0, 0, 0, 1, 3, 1, 3, 1];
		assert!(LuaTable::read(&mut Reader::new(&bytes)).is_err());
	}

	#[test]
	fn entity_block_keeps_component_bytes() {
		let bytes = [2, 0, 0, 0, 5, 0, 9, 1, 2, 3, 0, 0, 0, 2, 0, 4];
		let mut reader = Reader::new(&bytes);
		let block = EntityBlock::read(&mut reader).unwrap();
		reader.expect_end().unwrap();
		assert_eq!(
			block.components[0],
			EntityComponent {
				type_id: 9,
				payload: vec![1, 2, 3]
			}
		);
		assert_eq!(
			block.components[1],
			EntityComponent {
				type_id: 4,
				payload: vec![]
			}
		);
		let mut writer = Writer::new();
		block.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &bytes);
	}

	#[test]
	fn a_component_shorter_than_its_type_id_is_refused() {
		let bytes = [1, 0, 0, 0, 1, 0];
		assert!(EntityBlock::read(&mut Reader::new(&bytes)).is_err());
	}
}
