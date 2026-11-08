//! Big-endian writing of save records, the mirror of [`crate::reader::Reader`].

use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::save_string::SaveString;

/// An output buffer for one save file.
#[derive(Default)]
pub struct Writer {
	buffer: Vec<u8>,
}

impl Writer {
	/// An empty buffer.
	pub fn new() -> Self {
		Self::default()
	}

	/// The bytes written so far.
	pub fn into_bytes(self) -> Vec<u8> {
		self.buffer
	}

	/// The bytes written so far.
	pub fn as_bytes(&self) -> &[u8] {
		&self.buffer
	}

	/// How many bytes have been written.
	pub fn len(&self) -> usize {
		self.buffer.len()
	}

	/// True before anything is written.
	pub fn is_empty(&self) -> bool {
		self.buffer.is_empty()
	}

	/// Appends raw bytes.
	pub fn bytes(&mut self, bytes: &[u8]) {
		self.buffer.extend_from_slice(bytes);
	}

	/// One unsigned byte.
	pub fn u8(&mut self, value: u8) {
		self.buffer.push(value);
	}

	/// One signed byte.
	pub fn i8(&mut self, value: i8) {
		self.buffer.push(value as u8);
	}

	/// Big-endian u16.
	pub fn u16(&mut self, value: u16) {
		self.bytes(&value.to_be_bytes());
	}

	/// Big-endian i16.
	pub fn i16(&mut self, value: i16) {
		self.bytes(&value.to_be_bytes());
	}

	/// Big-endian u32.
	pub fn u32(&mut self, value: u32) {
		self.bytes(&value.to_be_bytes());
	}

	/// Big-endian i32.
	pub fn i32(&mut self, value: i32) {
		self.bytes(&value.to_be_bytes());
	}

	/// Big-endian i64.
	pub fn i64(&mut self, value: i64) {
		self.bytes(&value.to_be_bytes());
	}

	/// Big-endian IEEE binary32, bit for bit.
	pub fn f32(&mut self, value: f32) {
		self.u32(value.to_bits());
	}

	/// Big-endian IEEE binary64, bit for bit.
	pub fn f64(&mut self, value: f64) {
		self.i64(value.to_bits() as i64);
	}

	/// A boolean byte, 0 or 1.
	pub fn flag(&mut self, value: bool) {
		self.u8(value as u8);
	}

	/// A flag byte (1 when there is a value), then the value.
	pub fn optional<T>(&mut self, value: Option<T>, write_value: impl FnOnce(&mut Self, T)) {
		self.flag(value.is_some());
		if let Some(value) = value {
			write_value(self, value);
		}
	}

	/// The values one after the other, big-endian.
	pub fn f32_array(&mut self, values: &[f32]) {
		values.iter().for_each(|&value| self.f32(value));
	}

	/// A list led by a u8 count.
	pub fn list_u8<T>(
		&mut self,
		items: &[T],
		what: &'static str,
		write_one: impl FnMut(&mut Self, &T) -> SaveResult<()>,
	) -> SaveResult<()> {
		self.u8(count_u8(items.len(), what)?);
		self.each(items, write_one)
	}

	/// A list led by an i16 count.
	pub fn list_i16<T>(
		&mut self,
		items: &[T],
		what: &'static str,
		write_one: impl FnMut(&mut Self, &T) -> SaveResult<()>,
	) -> SaveResult<()> {
		self.i16(count_i16(items.len(), what)?);
		self.each(items, write_one)
	}

	/// A list led by an i32 count.
	pub fn list_i32<T>(
		&mut self,
		items: &[T],
		what: &'static str,
		write_one: impl FnMut(&mut Self, &T) -> SaveResult<()>,
	) -> SaveResult<()> {
		self.i32(count_i32(items.len(), what)?);
		self.each(items, write_one)
	}

	/// A list of plain values led by a u8 count.
	pub fn values_u8<T: Copy>(
		&mut self,
		values: &[T],
		what: &'static str,
		mut write_value: impl FnMut(&mut Self, T),
	) -> SaveResult<()> {
		self.u8(count_u8(values.len(), what)?);
		values.iter().for_each(|&value| write_value(self, value));
		Ok(())
	}

	/// A list of plain values led by an i16 count.
	pub fn values_i16<T: Copy>(
		&mut self,
		values: &[T],
		what: &'static str,
		mut write_value: impl FnMut(&mut Self, T),
	) -> SaveResult<()> {
		self.i16(count_i16(values.len(), what)?);
		values.iter().for_each(|&value| write_value(self, value));
		Ok(())
	}

	/// A list of plain values led by an i32 count.
	pub fn values_i32<T: Copy>(
		&mut self,
		values: &[T],
		what: &'static str,
		mut write_value: impl FnMut(&mut Self, T),
	) -> SaveResult<()> {
		self.i32(count_i32(values.len(), what)?);
		values.iter().for_each(|&value| write_value(self, value));
		Ok(())
	}

	fn each<T>(
		&mut self,
		items: &[T],
		mut write_one: impl FnMut(&mut Self, &T) -> SaveResult<()>,
	) -> SaveResult<()> {
		items.iter().try_for_each(|item| write_one(self, item))
	}

	/// A string: i16 byte length, then the bytes.
	pub fn text(&mut self, text: &SaveString) -> SaveResult<()> {
		let length = i16::try_from(text.as_bytes().len())
			.map_err(|_| too_many("string bytes", text.0.len()))?;
		self.i16(length);
		self.bytes(text.as_bytes());
		Ok(())
	}

	/// A length-framed part: writes an i32 byte length, runs `write_body`, and fills the length in.
	pub fn sized_block(
		&mut self,
		write_body: impl FnOnce(&mut Self) -> SaveResult<()>,
	) -> SaveResult<()> {
		let length_at = self.len();
		self.i32(0);
		write_body(self)?;
		let length = self.len() - length_at - 4;
		let length = i32::try_from(length).map_err(|_| too_many("block bytes", length))?;
		self.buffer[length_at..length_at + 4].copy_from_slice(&length.to_be_bytes());
		Ok(())
	}

	/// Overwrites four bytes already written (used for the chunk file length).
	pub fn patch_i32(&mut self, at: usize, value: i32) {
		self.buffer[at..at + 4].copy_from_slice(&value.to_be_bytes());
	}

	/// Overwrites eight bytes already written (used for the chunk file checksum).
	pub fn patch_i64(&mut self, at: usize, value: i64) {
		self.buffer[at..at + 8].copy_from_slice(&value.to_be_bytes());
	}
}

/// The error for a list that does not fit its count field.
pub fn too_many(what: &'static str, count: usize) -> SaveError {
	SaveError::while_writing(SaveErrorKind::TooMany { what, count })
}

/// A list length as a u8 count.
pub fn count_u8(length: usize, what: &'static str) -> SaveResult<u8> {
	u8::try_from(length).map_err(|_| too_many(what, length))
}

/// A list length as an i8 count.
pub fn count_i8(length: usize, what: &'static str) -> SaveResult<i8> {
	i8::try_from(length).map_err(|_| too_many(what, length))
}

/// A list length as a u16 count.
pub fn count_u16(length: usize, what: &'static str) -> SaveResult<u16> {
	u16::try_from(length).map_err(|_| too_many(what, length))
}

/// A list length as an i16 count.
pub fn count_i16(length: usize, what: &'static str) -> SaveResult<i16> {
	i16::try_from(length).map_err(|_| too_many(what, length))
}

/// A list length as an i32 count.
pub fn count_i32(length: usize, what: &'static str) -> SaveResult<i32> {
	i32::try_from(length).map_err(|_| too_many(what, length))
}

/// Builds a flag word from (bit, is-set) pairs.
pub fn flag_word(bits: &[(u64, bool)]) -> u64 {
	bits.iter()
		.filter(|(_, set)| *set)
		.fold(0, |word, (bit, _)| word | bit)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn numbers_are_written_big_endian() {
		let mut w = Writer::new();
		w.u16(0x1234);
		w.i32(256);
		w.i16(-2);
		assert_eq!(w.as_bytes(), &[0x12, 0x34, 0, 0, 1, 0, 0xFF, 0xFE]);
	}

	#[test]
	fn sized_block_gets_its_length_filled_in() {
		let mut w = Writer::new();
		w.sized_block(|w| {
			w.u8(7);
			w.u8(8);
			Ok(())
		})
		.unwrap();
		assert_eq!(w.as_bytes(), &[0, 0, 0, 2, 7, 8]);
	}

	#[test]
	fn a_string_that_is_too_long_is_refused() {
		let mut w = Writer::new();
		let long = SaveString(vec![b'x'; 40_000]);
		assert!(matches!(
			w.text(&long).unwrap_err().kind,
			SaveErrorKind::TooMany { .. }
		));
	}

	#[test]
	fn floats_keep_their_exact_bits() {
		let mut w = Writer::new();
		w.f32(f32::from_bits(0x7FC0_1234));
		assert_eq!(w.as_bytes(), &[0x7F, 0xC0, 0x12, 0x34]);
	}

	#[test]
	fn counted_lists_write_their_count_first() {
		let mut w = Writer::new();
		w.values_u8(&[7u8, 8], "test", Writer::u8).unwrap();
		w.values_i16(&[9u8], "test", Writer::u8).unwrap();
		w.values_i32(&[] as &[u8], "test", Writer::u8).unwrap();
		assert_eq!(w.as_bytes(), &[2, 7, 8, 0, 1, 9, 0, 0, 0, 0]);
	}

	#[test]
	fn lists_of_records_write_their_count_first() {
		let mut w = Writer::new();
		let write_one = |w: &mut Writer, &v: &u8| {
			w.u8(v);
			Ok(())
		};
		w.list_u8(&[7u8, 8], "test", write_one).unwrap();
		w.list_i16(&[9u8], "test", write_one).unwrap();
		w.list_i32(&[], "test", write_one).unwrap();
		assert_eq!(w.as_bytes(), &[2, 7, 8, 0, 1, 9, 0, 0, 0, 0]);
	}

	#[test]
	fn flag_word_collects_set_bits() {
		assert_eq!(flag_word(&[(1, true), (2, false), (8, true)]), 9);
	}
}
