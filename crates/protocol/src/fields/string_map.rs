//! Lists of string pairs (spec E4.6): server options, animation events, animation variables.

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// A count (i32) followed by that many (key, value) string pairs, in the sender's order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StringMap(pub Vec<(String, String)>);

impl StringMap {
    /// Reads a string map.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let count = r.count_i32()?;
        Ok(Self(r.list(count, |r| Ok((r.string()?, r.string()?)))?))
    }

    /// Writes a string map.
    pub fn write(&self, w: &mut Writer) {
        w.count_i32(self.0.len(), "string map");
        for (key, value) in &self.0 {
            w.string(key);
            w.string(value);
        }
    }
}
