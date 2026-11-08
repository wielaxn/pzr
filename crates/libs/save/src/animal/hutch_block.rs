//! The animals inside a hutch: a length-framed block of a count and animal records
//! (spec save.animal.001, A1).

use super::AnimalRecord;
use crate::error::SaveResult;
use crate::reader::Reader;
use crate::writer::Writer;

/// The animals a hutch holds. If the block cannot be decoded (a species the field rules do not
/// know, for instance) its bytes are kept, so the file still re-encodes identically.
#[derive(Debug, Clone, PartialEq)]
pub enum HutchAnimals {
	/// The decoded animal records.
	Records(Vec<AnimalRecord>),
	/// The block as found.
	Raw(Vec<u8>),
}

impl HutchAnimals {
	/// Reads the block: i32 byte length, then u8 count and that many animal records.
	pub(crate) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let mut block = reader.sized_block()?;
		let mut attempt = block.clone();
		match Self::read_records(&mut attempt) {
			Ok(animals) => Ok(Self::Records(animals)),
			Err(_) => Ok(Self::Raw(block.rest().to_vec())),
		}
	}

	fn read_records(block: &mut Reader) -> SaveResult<Vec<AnimalRecord>> {
		let animals = block.list_u8(AnimalRecord::read_with_class)?;
		block.expect_end()?;
		Ok(animals)
	}

	/// Writes the block with its length.
	pub(crate) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.sized_block(|w| match self {
			Self::Records(animals) => w.list_u8(animals, "hutch animals", |w, animal| {
				animal.write_with_class(w)
			}),
			Self::Raw(bytes) => {
				w.bytes(bytes);
				Ok(())
			}
		})
	}
}
