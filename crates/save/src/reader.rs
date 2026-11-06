//! Big-endian reading of save records (spec save.encoding.001, E1 to E4).

use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::save_string::SaveString;

/// A cursor over the bytes of one save file or one length-framed part of it.
#[derive(Clone)]
pub struct Reader<'a> {
	data: &'a [u8],
	position: usize,
	/// Offset of `data[0]` in the whole file, so errors name file offsets.
	base: usize,
}

impl<'a> Reader<'a> {
	/// A reader over a whole file.
	pub fn new(data: &'a [u8]) -> Self {
		Self {
			data,
			position: 0,
			base: 0,
		}
	}

	/// Offset in the whole file of the next byte to read.
	pub fn offset(&self) -> usize {
		self.base + self.position
	}

	/// How many bytes are left.
	pub fn remaining(&self) -> usize {
		self.data.len() - self.position
	}

	/// True when every byte has been read.
	pub fn is_at_end(&self) -> bool {
		self.remaining() == 0
	}

	/// An error at the current offset.
	pub fn error(&self, kind: SaveErrorKind) -> SaveError {
		SaveError::at(self.offset(), kind)
	}

	/// Fails with `TrailingBytes` unless the record was read to its last byte.
	pub fn expect_end(&self) -> SaveResult<()> {
		match self.remaining() {
			0 => Ok(()),
			left => Err(self.error(SaveErrorKind::TrailingBytes(left))),
		}
	}

	/// Fails with `UnlistedFlag` when `flags` has a bit outside `known`.
	pub fn check_flags(&self, record: &'static str, flags: u64, known: u64) -> SaveResult<()> {
		match flags & !known {
			0 => Ok(()),
			bits => Err(self.error(SaveErrorKind::UnlistedFlag { record, bits })),
		}
	}

	/// The next `count` bytes.
	pub fn bytes(&mut self, count: usize) -> SaveResult<&'a [u8]> {
		if count > self.remaining() {
			let wanted = count - self.remaining();
			return Err(self.error(SaveErrorKind::UnexpectedEnd { wanted }));
		}
		let slice = &self.data[self.position..self.position + count];
		self.position += count;
		Ok(slice)
	}

	/// Everything that is left.
	pub fn rest(&mut self) -> &'a [u8] {
		let slice = &self.data[self.position..];
		self.position = self.data.len();
		slice
	}

	/// A reader over the next `count` bytes, which are consumed here.
	pub fn sub_reader(&mut self, count: usize) -> SaveResult<Reader<'a>> {
		let base = self.offset();
		let data = self.bytes(count)?;
		Ok(Reader {
			data,
			position: 0,
			base,
		})
	}

	/// A length-framed part: an i32 byte length, then that many bytes.
	pub fn sized_block(&mut self) -> SaveResult<Reader<'a>> {
		let length = self.length_i32("block length")?;
		self.sub_reader(length)
	}

	fn array<const N: usize>(&mut self) -> SaveResult<[u8; N]> {
		let mut out = [0u8; N];
		out.copy_from_slice(self.bytes(N)?);
		Ok(out)
	}

	/// One unsigned byte.
	pub fn u8(&mut self) -> SaveResult<u8> {
		Ok(self.array::<1>()?[0])
	}

	/// One signed byte.
	pub fn i8(&mut self) -> SaveResult<i8> {
		Ok(self.u8()? as i8)
	}

	/// Big-endian u16.
	pub fn u16(&mut self) -> SaveResult<u16> {
		Ok(u16::from_be_bytes(self.array()?))
	}

	/// Big-endian i16.
	pub fn i16(&mut self) -> SaveResult<i16> {
		Ok(i16::from_be_bytes(self.array()?))
	}

	/// Big-endian u32.
	pub fn u32(&mut self) -> SaveResult<u32> {
		Ok(u32::from_be_bytes(self.array()?))
	}

	/// Big-endian i32.
	pub fn i32(&mut self) -> SaveResult<i32> {
		Ok(i32::from_be_bytes(self.array()?))
	}

	/// Big-endian i64.
	pub fn i64(&mut self) -> SaveResult<i64> {
		Ok(i64::from_be_bytes(self.array()?))
	}

	/// Big-endian IEEE binary32.
	pub fn f32(&mut self) -> SaveResult<f32> {
		Ok(f32::from_bits(self.u32()?))
	}

	/// Big-endian IEEE binary64.
	pub fn f64(&mut self) -> SaveResult<f64> {
		Ok(f64::from_bits(self.i64()? as u64))
	}

	/// A boolean byte: any non-zero value is true (spec save.bool.bytes.001, E4). The stock
	/// writer only ever writes 0 or 1, so a file from the game round-trips; a hand-edited file with
	/// another value reads as true and is written back as 1.
	pub fn flag(&mut self) -> SaveResult<bool> {
		Ok(self.u8()? != 0)
	}

	/// A string: an i16 byte length, then that many bytes (spec save.encoding.001, E3).
	pub fn text(&mut self) -> SaveResult<SaveString> {
		let length = self.i16()?;
		if length < 0 {
			return Err(self.error(SaveErrorKind::Invalid("negative string length")));
		}
		Ok(SaveString(self.bytes(length as usize)?.to_vec()))
	}

	/// An i32 that is a count or length, which must not be negative.
	pub fn length_i32(&mut self, what: &'static str) -> SaveResult<usize> {
		let value = self.i32()?;
		if value < 0 {
			return Err(self.error(SaveErrorKind::Invalid(what)));
		}
		Ok(value as usize)
	}

	/// `N` unsigned bytes (colours, tints).
	pub fn byte_array<const N: usize>(&mut self) -> SaveResult<[u8; N]> {
		self.array()
	}

	/// `N` big-endian f32 values.
	pub fn f32_array<const N: usize>(&mut self) -> SaveResult<[f32; N]> {
		let mut values = [0.0; N];
		for value in &mut values {
			*value = self.f32()?;
		}
		Ok(values)
	}

	/// A list led by a u8 count.
	pub fn list_u8<T>(
		&mut self,
		read_one: impl FnMut(&mut Self) -> SaveResult<T>,
	) -> SaveResult<Vec<T>> {
		let count = self.u8()? as usize;
		self.list(count, read_one)
	}

	/// A list led by an i16 count, which must not be negative.
	pub fn list_i16<T>(
		&mut self,
		read_one: impl FnMut(&mut Self) -> SaveResult<T>,
	) -> SaveResult<Vec<T>> {
		let count = self.i16()?;
		if count < 0 {
			return Err(self.error(SaveErrorKind::Invalid("negative list count")));
		}
		self.list(count as usize, read_one)
	}

	/// A list led by an i32 count, which must not be negative.
	pub fn list_i32<T>(
		&mut self,
		what: &'static str,
		read_one: impl FnMut(&mut Self) -> SaveResult<T>,
	) -> SaveResult<Vec<T>> {
		let count = self.length_i32(what)?;
		self.list(count, read_one)
	}

	/// `count` items read one after the other.
	pub fn list<T>(
		&mut self,
		count: usize,
		mut read_one: impl FnMut(&mut Self) -> SaveResult<T>,
	) -> SaveResult<Vec<T>> {
		// Every item takes at least one byte, so a count above the bytes left is corrupt; refusing
		// it here stops a bad count from reserving gigabytes.
		if count > self.remaining() {
			return Err(self.error(SaveErrorKind::UnexpectedEnd {
				wanted: count - self.remaining(),
			}));
		}
		let mut items = Vec::with_capacity(count);
		for _ in 0..count {
			items.push(read_one(self)?);
		}
		Ok(items)
	}
}

/// Reads a value only when `present` is true.
pub fn read_when<T>(present: bool, read: impl FnOnce() -> SaveResult<T>) -> SaveResult<Option<T>> {
	if present { read().map(Some) } else { Ok(None) }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn numbers_are_big_endian() {
		let mut r = Reader::new(&[0x12, 0x34, 0x00, 0x00, 0x01, 0x00, 0xFF, 0xFE]);
		assert_eq!(r.u16().unwrap(), 0x1234);
		assert_eq!(r.i32().unwrap(), 256);
		assert_eq!(r.i16().unwrap(), -2);
		assert!(r.is_at_end());
	}

	#[test]
	fn strings_have_an_i16_length_and_keep_bad_utf8() {
		let mut r = Reader::new(&[0, 3, b'a', 0xFF, b'c', 0, 0]);
		assert_eq!(r.text().unwrap().as_bytes(), &[b'a', 0xFF, b'c']);
		assert!(r.text().unwrap().as_bytes().is_empty());
	}

	#[test]
	fn negative_string_length_is_refused() {
		let mut r = Reader::new(&[0xFF, 0xFF]);
		assert!(matches!(
			r.text().unwrap_err().kind,
			SaveErrorKind::Invalid(_)
		));
	}

	#[test]
	fn reading_past_the_end_names_the_offset() {
		let mut r = Reader::new(&[1, 2, 3]);
		r.u8().unwrap();
		let error = r.i32().unwrap_err();
		assert_eq!(error.offset, 1);
		assert_eq!(error.kind, SaveErrorKind::UnexpectedEnd { wanted: 2 });
	}

	#[test]
	fn any_non_zero_boolean_byte_reads_as_true() {
		let mut r = Reader::new(&[0, 1, 2, 255]);
		assert!(!r.flag().unwrap());
		assert!(r.flag().unwrap());
		assert!(r.flag().unwrap());
		assert!(r.flag().unwrap());
	}

	#[test]
	fn counted_lists_read_their_items() {
		let mut r = Reader::new(&[2, 7, 8, 0, 1, 9, 0, 0, 0, 0]);
		assert_eq!(r.list_u8(|r| r.u8()).unwrap(), vec![7, 8]);
		assert_eq!(r.list_i16(|r| r.u8()).unwrap(), vec![9]);
		assert!(r.list_i32("test", |r| r.u8()).unwrap().is_empty());
	}

	#[test]
	fn a_negative_list_count_is_refused() {
		assert!(Reader::new(&[0xFF, 0xFF]).list_i16(|r| r.u8()).is_err());
		assert!(
			Reader::new(&[0xFF, 0xFF, 0xFF, 0xFF])
				.list_i32("test", |r| r.u8())
				.is_err()
		);
	}

	#[test]
	fn sized_block_errors_carry_file_offsets() {
		let mut r = Reader::new(&[9, 0, 0, 0, 2, 7, 8]);
		r.u8().unwrap();
		let mut block = r.sized_block().unwrap();
		block.u8().unwrap();
		block.u8().unwrap();
		assert_eq!(block.u8().unwrap_err().offset, 7);
	}

	#[test]
	fn unlisted_flag_bits_are_reported() {
		let r = Reader::new(&[]);
		assert!(r.check_flags("test", 0b101, 0b111).is_ok());
		let error = r.check_flags("test", 0b1001, 0b111).unwrap_err();
		assert_eq!(
			error.kind,
			SaveErrorKind::UnlistedFlag {
				record: "test",
				bits: 0b1000
			}
		);
	}

	#[test]
	fn an_absurd_count_is_refused_before_allocating() {
		let mut r = Reader::new(&[1, 2]);
		assert!(r.list(1_000_000, |r| r.u8()).is_err());
	}
}
