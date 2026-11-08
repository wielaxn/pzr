//! The genes of an animal, shared by animal bodies and live animals
//! (spec save.corpse.001 K6, save.animal.001 A2).

use crate::error::SaveResult;
use crate::reader::Reader;
use crate::save_string::SaveString;
use crate::writer::Writer;

/// One of the two copies of a gene.
#[derive(Debug, Clone, PartialEq)]
pub struct Allele {
	/// The gene's name (`strength`, `maxmilk`).
	pub name: SaveString,
	/// The value now.
	pub current_value: f32,
	/// The value it was born with, as a ratio.
	pub true_ratio: f32,
	/// Whether this copy wins over the other.
	pub dominant: bool,
	/// The genetic disorder it carries, empty for none.
	pub disorder: SaveString,
}

/// A gene: an id, a name and its two alleles.
#[derive(Debug, Clone, PartialEq)]
pub struct Gene {
	/// The gene's id.
	pub id: i32,
	/// The gene's name.
	pub name: SaveString,
	/// The first copy.
	pub first: Allele,
	/// The second copy.
	pub second: Allele,
}

impl Allele {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			name: reader.text()?,
			current_value: reader.f32()?,
			true_ratio: reader.f32()?,
			dominant: reader.flag()?,
			disorder: reader.text()?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.name)?;
		writer.f32(self.current_value);
		writer.f32(self.true_ratio);
		writer.flag(self.dominant);
		writer.text(&self.disorder)
	}
}

impl Gene {
	pub(crate) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			id: reader.i32()?,
			name: reader.text()?,
			first: Allele::read(reader)?,
			second: Allele::read(reader)?,
		})
	}

	pub(crate) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(self.id);
		writer.text(&self.name)?;
		self.first.write(writer)?;
		self.second.write(writer)
	}
}
