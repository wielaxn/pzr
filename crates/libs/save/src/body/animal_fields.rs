//! The extra fields of an animal body and its visual (spec save.corpse.001, K6 and K7).

use crate::animal::Gene;
use crate::error::SaveResult;
use crate::reader::Reader;
use crate::save_string::SaveString;
use crate::writer::Writer;

/// What an animal body adds to the common body fields: species, genes, carcass.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalBodyFields {
	/// The animal type (`cow`, `hen`).
	pub animal_type: SaveString,
	/// Size of the animal.
	pub size: f32,
	/// Genes.
	pub genes: Vec<Gene>,
	/// Genetic disorders.
	pub disorders: Vec<SaveString>,
	/// The breed's display name.
	pub custom_name: SaveString,
	/// The carcass item, empty in every file seen.
	pub corpse_item: SaveString,
	/// Carcass weight in kilograms.
	pub weight: f32,
	/// The inventory icon of the dead animal.
	pub inventory_icon: SaveString,
	/// Shadow size (x, y, z).
	pub shadow: [f32; 3],
}

impl AnimalBodyFields {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			animal_type: reader.text()?,
			size: reader.f32()?,
			genes: reader.list_u8(Gene::read)?,
			disorders: reader.list_u8(|r| r.text())?,
			custom_name: reader.text()?,
			corpse_item: reader.text()?,
			weight: reader.f32()?,
			inventory_icon: reader.text()?,
			shadow: reader.f32_array()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.animal_type)?;
		writer.f32(self.size);
		writer.list_u8(&self.genes, "animal body genes", |w, gene| gene.write(w))?;
		writer.list_u8(&self.disorders, "animal body disorders", |w, text| {
			w.text(text)
		})?;
		writer.text(&self.custom_name)?;
		writer.text(&self.corpse_item)?;
		writer.f32(self.weight);
		writer.text(&self.inventory_icon)?;
		writer.f32_array(&self.shadow);
		Ok(())
	}
}

/// The skin and rot stage of an animal body.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalBodyVisual {
	/// The skin texture (`Cow_Black`).
	pub skin_texture: SaveString,
	/// How rotten: 0 fresh to 3.
	pub rot_stage: i8,
}

impl AnimalBodyVisual {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			skin_texture: reader.text()?,
			rot_stage: reader.i8()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.skin_texture)?;
		writer.i8(self.rot_stage);
		Ok(())
	}
}
