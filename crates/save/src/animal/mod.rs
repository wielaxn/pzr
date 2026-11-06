//! Live animals saved inside a hutch, a nest box or a vehicle (spec save.animal.001).

mod genes;
mod hutch_block;
mod record;

pub use genes::{Allele, Gene};
pub use hutch_block::HutchAnimals;
pub use record::{Acceptance, AnimalRecord, species_bears_wool, species_lays_eggs};

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::Reader;
use crate::writer::Writer;

/// The serialise byte in front of an animal inside a hutch.
const SERIALISED: u8 = 1;
/// The class id in front of an animal inside a hutch.
const ANIMAL_CLASS: u8 = 36;

impl AnimalRecord {
	/// Reads an animal that starts with the serialise byte and class id (a hutch occupant).
	pub fn read_with_class(reader: &mut Reader) -> SaveResult<Self> {
		let serialised = reader.u8()?;
		let class = reader.u8()?;
		if serialised != SERIALISED || class != ANIMAL_CLASS {
			return Err(reader.error(SaveErrorKind::Invalid("animal record has another class")));
		}
		Self::read(reader)
	}

	/// Writes the serialise byte and class id, then the record.
	pub fn write_with_class(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(SERIALISED);
		writer.u8(ANIMAL_CLASS);
		self.write(writer)
	}
}
