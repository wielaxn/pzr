//! Reading primitive fields from a byte slice (spec E2). Every read checks the length first, so truncated or garbage
//! input returns an error and never panics.

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;

/// A cursor over bytes. Numbers are big endian unless the method name says otherwise (spec E2.2 to E2.5).
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    /// Starts reading at the first byte.
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    /// Bytes read so far.
    pub fn position(&self) -> usize {
        self.position
    }

    /// Bytes not read yet.
    pub fn remaining(&self) -> usize {
        self.data.len() - self.position
    }

    /// Takes the next `count` bytes.
    pub fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        if count > self.remaining() {
            return Err(ProtocolError::Truncated {
                needed: count,
                available: self.remaining(),
            });
        }
        let bytes = &self.data[self.position..self.position + count];
        self.position += count;
        Ok(bytes)
    }

    /// Takes everything that is left (an open-ended tail or body).
    pub fn rest(&mut self) -> &'a [u8] {
        let bytes = &self.data[self.position..];
        self.position = self.data.len();
        bytes
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    /// One unsigned byte.
    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }

    /// One signed byte.
    pub fn i8(&mut self) -> Result<i8> {
        Ok(i8::from_be_bytes(self.array()?))
    }

    /// Unsigned 16-bit number.
    pub fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    /// Signed 16-bit number.
    pub fn i16(&mut self) -> Result<i16> {
        Ok(i16::from_be_bytes(self.array()?))
    }

    /// Unsigned 32-bit number.
    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    /// Signed 32-bit number.
    pub fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.array()?))
    }

    /// Unsigned 64-bit number.
    pub fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_be_bytes(self.array()?))
    }

    /// Signed 64-bit number.
    pub fn i64(&mut self) -> Result<i64> {
        Ok(i64::from_be_bytes(self.array()?))
    }

    /// 32-bit float, bit pattern kept exactly.
    pub fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    /// 64-bit float, bit pattern kept exactly.
    pub fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_bits(self.u64()?))
    }

    /// 24-bit little-endian number (transport counters, spec T5.2).
    pub fn u24_le(&mut self) -> Result<u32> {
        let [a, b, c] = self.array::<3>()?;
        Ok(u32::from_le_bytes([a, b, c, 0]))
    }

    /// A boolean byte, kept as sent (spec E2.6).
    pub fn flag(&mut self) -> Result<Flag> {
        Ok(Flag(self.u8()?))
    }

    /// A boolean byte that decides which fields follow: only 0 and 1 are accepted, so the value re-encodes exactly.
    pub fn strict_flag(&mut self, what: &'static str) -> Result<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(ProtocolError::InvalidValue(what)),
        }
    }

    /// A string: i16 byte length, then UTF-8 bytes (spec E2.7).
    pub fn string(&mut self) -> Result<String> {
        let length = self.i16()?;
        let length = usize::try_from(length)
            .map_err(|_| ProtocolError::InvalidValue("negative string length"))?;
        let bytes = self.take(length)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| ProtocolError::InvalidUtf8)
    }

    /// A list length of the given width, which must not be negative.
    pub fn count_i32(&mut self) -> Result<usize> {
        let count = self.i32()?;
        usize::try_from(count).map_err(|_| ProtocolError::InvalidValue("negative count"))
    }

    /// A list length stored as i16, which must not be negative.
    pub fn count_i16(&mut self) -> Result<usize> {
        let count = self.i16()?;
        usize::try_from(count).map_err(|_| ProtocolError::InvalidValue("negative count"))
    }

    /// Reads `count` elements. Space is reserved only for what the input can still hold, so a huge count in garbage
    /// input fails on the first missing element instead of allocating.
    pub fn list<T>(
        &mut self,
        count: usize,
        mut element: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let mut items = Vec::with_capacity(count.min(self.remaining()));
        for _ in 0..count {
            items.push(element(self)?);
        }
        Ok(items)
    }

    /// Fails when bytes are left over.
    pub fn finish(&self) -> Result<()> {
        match self.remaining() {
            0 => Ok(()),
            count => Err(ProtocolError::TrailingBytes { count }),
        }
    }
}
