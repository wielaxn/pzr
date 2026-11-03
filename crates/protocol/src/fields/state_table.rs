//! The in-game table form (spec E4.3): character state parameters.

use crate::error::{ProtocolError, Result};
use crate::fields::lua_table::{LuaTable, MAX_TABLE_DEPTH, TableForm};
use crate::fields::{Flag, StringMap};
use crate::reader::Reader;
use crate::writer::Writer;

const TYPE_INTEGER: u8 = 0;
const TYPE_TEXT: u8 = 1;
const TYPE_NUMBER: u8 = 2;
const TYPE_SAVE_TABLE: u8 = 3;
const TYPE_STATE_TABLE: u8 = 4;
const TYPE_FLAG: u8 = 5;
const TYPE_NULL: u8 = 27;
const TYPE_FLOAT: u8 = 28;
const TYPE_LONG: u8 = 29;
const TYPE_SHORT: u8 = 30;
const TYPE_BYTE: u8 = 31;
const TYPE_MAP_DIRECTION_INDEX: u8 = 32;
const TYPE_STATE_NAME: u8 = 33;
const TYPE_STATE_STAGE: u8 = 37;
const TYPE_STRING_MAP: u8 = 38;
const TYPE_INTEGER_ALT: u8 = 39;
const TYPE_INTEGER_PAIR: u8 = 40;

/// One key or value of a state table. The type codes 6 to 26, 34, 35 and 36 carry object references or component
/// saves that the spec does not define; a table holding one fails to decode and its packet stays undecoded.
#[derive(Debug, Clone, PartialEq)]
pub enum StateValue {
    /// Code 0: i32.
    Integer(i32),
    /// Code 1: string.
    Text(String),
    /// Code 2: f64.
    Number(f64),
    /// Code 3: a world-save form table.
    SaveTable(LuaTable),
    /// Code 4: a nested state table.
    State(StateTable),
    /// Code 5: boolean byte.
    Flag(Flag),
    /// Code 27: null, no bytes.
    Null,
    /// Code 28: f32.
    Float(f32),
    /// Code 29: i64.
    Long(i64),
    /// Code 30: i16.
    Short(i16),
    /// Code 31: u8.
    Byte(u8),
    /// Code 32: i32, a map direction index.
    MapDirectionIndex(i32),
    /// Code 33: string, a state name.
    StateName(String),
    /// Code 37: i32, a state stage.
    StateStage(i32),
    /// Code 38: a string map.
    StringMap(StringMap),
    /// Code 39: i32.
    IntegerAlt(i32),
    /// Code 40: two i32.
    IntegerPair(i32, i32),
}

/// A state table: a count, then (key, value) pairs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StateTable {
    /// Entries in wire order.
    pub entries: Vec<(StateValue, StateValue)>,
}

impl StateTable {
    /// Reads a state table.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Self::read_at_depth(r, 0)
    }

    fn read_at_depth(r: &mut Reader, depth: usize) -> Result<Self> {
        if depth > MAX_TABLE_DEPTH {
            return Err(ProtocolError::NestingTooDeep);
        }
        let count = r.count_i32()?;
        let entries = r.list(count, |r| {
            let key = StateValue::read(r, depth)?;
            let value = StateValue::read(r, depth)?;
            Ok((key, value))
        })?;
        Ok(Self { entries })
    }

    /// Writes the table.
    pub fn write(&self, w: &mut Writer) {
        w.count_i32(self.entries.len(), "state table entries");
        for (key, value) in &self.entries {
            key.write(w);
            value.write(w);
        }
    }
}

impl StateValue {
    fn read(r: &mut Reader, depth: usize) -> Result<Self> {
        let type_code = r.u8()?;
        Ok(match type_code {
            TYPE_INTEGER => Self::Integer(r.i32()?),
            TYPE_TEXT => Self::Text(r.string()?),
            TYPE_NUMBER => Self::Number(r.f64()?),
            TYPE_SAVE_TABLE => {
                Self::SaveTable(LuaTable::read_at_depth(r, TableForm::WorldSave, depth + 1)?)
            }
            TYPE_STATE_TABLE => Self::State(StateTable::read_at_depth(r, depth + 1)?),
            TYPE_FLAG => Self::Flag(r.flag()?),
            TYPE_NULL => Self::Null,
            TYPE_FLOAT => Self::Float(r.f32()?),
            TYPE_LONG => Self::Long(r.i64()?),
            TYPE_SHORT => Self::Short(r.i16()?),
            TYPE_BYTE => Self::Byte(r.u8()?),
            TYPE_MAP_DIRECTION_INDEX => Self::MapDirectionIndex(r.i32()?),
            TYPE_STATE_NAME => Self::StateName(r.string()?),
            TYPE_STATE_STAGE => Self::StateStage(r.i32()?),
            TYPE_STRING_MAP => Self::StringMap(StringMap::read(r)?),
            TYPE_INTEGER_ALT => Self::IntegerAlt(r.i32()?),
            TYPE_INTEGER_PAIR => Self::IntegerPair(r.i32()?, r.i32()?),
            other => {
                return Err(ProtocolError::UnsupportedVariant {
                    what: "state value type",
                    value: u32::from(other),
                });
            }
        })
    }

    fn type_code(&self) -> u8 {
        match self {
            Self::Integer(_) => TYPE_INTEGER,
            Self::Text(_) => TYPE_TEXT,
            Self::Number(_) => TYPE_NUMBER,
            Self::SaveTable(_) => TYPE_SAVE_TABLE,
            Self::State(_) => TYPE_STATE_TABLE,
            Self::Flag(_) => TYPE_FLAG,
            Self::Null => TYPE_NULL,
            Self::Float(_) => TYPE_FLOAT,
            Self::Long(_) => TYPE_LONG,
            Self::Short(_) => TYPE_SHORT,
            Self::Byte(_) => TYPE_BYTE,
            Self::MapDirectionIndex(_) => TYPE_MAP_DIRECTION_INDEX,
            Self::StateName(_) => TYPE_STATE_NAME,
            Self::StateStage(_) => TYPE_STATE_STAGE,
            Self::StringMap(_) => TYPE_STRING_MAP,
            Self::IntegerAlt(_) => TYPE_INTEGER_ALT,
            Self::IntegerPair(..) => TYPE_INTEGER_PAIR,
        }
    }

    fn write(&self, w: &mut Writer) {
        w.u8(self.type_code());
        match self {
            Self::Integer(v)
            | Self::MapDirectionIndex(v)
            | Self::StateStage(v)
            | Self::IntegerAlt(v) => w.i32(*v),
            Self::Text(v) | Self::StateName(v) => w.string(v),
            Self::Number(v) => w.f64(*v),
            Self::SaveTable(v) => v.write(w),
            Self::State(v) => v.write(w),
            Self::Flag(v) => w.flag(*v),
            Self::Null => {}
            Self::Float(v) => w.f32(*v),
            Self::Long(v) => w.i64(*v),
            Self::Short(v) => w.i16(*v),
            Self::Byte(v) => w.u8(*v),
            Self::StringMap(v) => v.write(w),
            Self::IntegerPair(a, b) => {
                w.i32(*a);
                w.i32(*b);
            }
        }
    }
}
