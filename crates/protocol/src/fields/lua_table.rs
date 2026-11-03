//! Lua tables sent as data: the world-save form and the network form (spec E4.1 and E4.2).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Deepest nesting accepted (spec E4.1; the limit is **source only** in the spec).
pub const MAX_TABLE_DEPTH: usize = 256;

const TYPE_TEXT: u8 = 0;
const TYPE_NUMBER: u8 = 1;
const TYPE_TABLE: u8 = 2;
const TYPE_FLAG: u8 = 3;
const TYPE_DIRECTION: u8 = 5;

/// Which of the two table forms is being read. They differ in the value types allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableForm {
    /// Spawn regions and object mod data (spec E4.1): text, number, table, boolean.
    WorldSave,
    /// Global-object and Lua command tables (spec E4.2): the same plus map direction (type 5). Inventory items (4)
    /// and dead bodies (6) are not specified and are not decoded.
    Network,
}

/// One key or value of a table.
#[derive(Debug, Clone, PartialEq)]
pub enum TableValue {
    /// Type 0: a string.
    Text(String),
    /// Type 1: a 64-bit float (every Lua number).
    Number(f64),
    /// Type 2: a nested table.
    Table(LuaTable),
    /// Type 3: a boolean byte.
    Flag(Flag),
    /// Type 5 (network form only): a map direction.
    Direction(u8),
}

/// A Lua table: a count, then (key, value) pairs in the sender's order, which carries no meaning (spec E4.1).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LuaTable {
    /// Entries in wire order.
    pub entries: Vec<(TableValue, TableValue)>,
}

impl LuaTable {
    /// Reads a table of the given form.
    pub fn read(r: &mut Reader, form: TableForm) -> Result<Self> {
        Self::read_at_depth(r, form, 0)
    }

    pub(crate) fn read_at_depth(r: &mut Reader, form: TableForm, depth: usize) -> Result<Self> {
        if depth > MAX_TABLE_DEPTH {
            return Err(ProtocolError::NestingTooDeep);
        }
        let count = r.count_i32()?;
        let entries = r.list(count, |r| {
            let key = TableValue::read(r, form, depth)?;
            let value = TableValue::read(r, form, depth)?;
            Ok((key, value))
        })?;
        Ok(Self { entries })
    }

    /// Writes the table.
    pub fn write(&self, w: &mut Writer) {
        w.count_i32(self.entries.len(), "table entries");
        for (key, value) in &self.entries {
            key.write(w);
            value.write(w);
        }
    }
}

impl TableValue {
    fn read(r: &mut Reader, form: TableForm, depth: usize) -> Result<Self> {
        let type_code = r.u8()?;
        match (type_code, form) {
            (TYPE_TEXT, _) => Ok(Self::Text(r.string()?)),
            (TYPE_NUMBER, _) => Ok(Self::Number(r.f64()?)),
            (TYPE_TABLE, _) => Ok(Self::Table(LuaTable::read_at_depth(r, form, depth + 1)?)),
            (TYPE_FLAG, _) => Ok(Self::Flag(r.flag()?)),
            (TYPE_DIRECTION, TableForm::Network) => Ok(Self::Direction(r.u8()?)),
            _ => Err(ProtocolError::UnsupportedVariant {
                what: "table value type",
                value: u32::from(type_code),
            }),
        }
    }

    fn write(&self, w: &mut Writer) {
        match self {
            Self::Text(text) => {
                w.u8(TYPE_TEXT);
                w.string(text);
            }
            Self::Number(number) => {
                w.u8(TYPE_NUMBER);
                w.f64(*number);
            }
            Self::Table(table) => {
                w.u8(TYPE_TABLE);
                table.write(w);
            }
            Self::Flag(flag) => {
                w.u8(TYPE_FLAG);
                w.flag(*flag);
            }
            Self::Direction(direction) => {
                w.u8(TYPE_DIRECTION);
                w.u8(*direction);
            }
        }
    }
}
