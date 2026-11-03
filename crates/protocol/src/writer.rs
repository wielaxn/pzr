//! Writing primitive fields (spec E2). A value that does not fit its wire width marks the writer as failed; the
//! error comes out of [`Writer::finish`], so message encoders stay a plain list of fields.

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;

/// Largest value of a 24-bit transport counter (spec T5.2).
const MAX_U24: u32 = 0x00FF_FFFF;

/// Builds message bytes. Numbers are big endian unless the method name says otherwise.
#[derive(Debug, Default)]
pub struct Writer {
    bytes: Vec<u8>,
    error: Option<ProtocolError>,
}

impl Writer {
    /// An empty writer.
    pub fn new() -> Self {
        Self::default()
    }

    /// The bytes, or the first error met while writing.
    pub fn finish(self) -> Result<Vec<u8>> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(self.bytes),
        }
    }

    fn fail(&mut self, error: ProtocolError) {
        self.error.get_or_insert(error);
    }

    /// Raw bytes, as given.
    pub fn bytes(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// One unsigned byte.
    pub fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    /// One signed byte.
    pub fn i8(&mut self, value: i8) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Unsigned 16-bit number.
    pub fn u16(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Signed 16-bit number.
    pub fn i16(&mut self, value: i16) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Unsigned 32-bit number.
    pub fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Signed 32-bit number.
    pub fn i32(&mut self, value: i32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Unsigned 64-bit number.
    pub fn u64(&mut self, value: u64) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// Signed 64-bit number.
    pub fn i64(&mut self, value: i64) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// 32-bit float, bit pattern kept exactly.
    pub fn f32(&mut self, value: f32) {
        self.u32(value.to_bits());
    }

    /// 64-bit float, bit pattern kept exactly.
    pub fn f64(&mut self, value: f64) {
        self.u64(value.to_bits());
    }

    /// 24-bit little-endian number (spec T5.2).
    pub fn u24_le(&mut self, value: u32) {
        if value > MAX_U24 {
            self.fail(ProtocolError::TooLong {
                what: "24-bit counter",
            });
            return;
        }
        self.bytes.extend_from_slice(&value.to_le_bytes()[..3]);
    }

    /// A boolean byte, as kept.
    pub fn flag(&mut self, value: Flag) {
        self.u8(value.0);
    }

    /// A boolean byte that decides which fields follow: 0 or 1.
    pub fn strict_flag(&mut self, value: bool) {
        self.u8(u8::from(value));
    }

    /// A string: i16 byte length, then the bytes.
    pub fn string(&mut self, value: &str) {
        let Ok(length) = i16::try_from(value.len()) else {
            self.fail(ProtocolError::TooLong { what: "string" });
            return;
        };
        self.i16(length);
        self.bytes(value.as_bytes());
    }

    /// A list length as i32.
    pub fn count_i32(&mut self, count: usize, what: &'static str) {
        match i32::try_from(count) {
            Ok(count) => self.i32(count),
            Err(_) => self.fail(ProtocolError::TooLong { what }),
        }
    }

    /// A list length as i16.
    pub fn count_i16(&mut self, count: usize, what: &'static str) {
        match i16::try_from(count) {
            Ok(count) => self.i16(count),
            Err(_) => self.fail(ProtocolError::TooLong { what }),
        }
    }

    /// A list length as u16.
    pub fn count_u16(&mut self, count: usize, what: &'static str) {
        match u16::try_from(count) {
            Ok(count) => self.u16(count),
            Err(_) => self.fail(ProtocolError::TooLong { what }),
        }
    }

    /// A list length as u8.
    pub fn count_u8(&mut self, count: usize, what: &'static str) {
        match u8::try_from(count) {
            Ok(count) => self.u8(count),
            Err(_) => self.fail(ProtocolError::TooLong { what }),
        }
    }

    /// Records a failure found by the caller (a field combination the wire cannot express).
    pub fn reject(&mut self, error: ProtocolError) {
        self.fail(error);
    }
}
