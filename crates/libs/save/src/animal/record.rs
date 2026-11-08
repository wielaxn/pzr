//! A live animal: where it is, its needs, species, genes, age, pregnancy, milk, wool, eggs and
//! trust (spec save.animal.001, A2).

use super::genes::Gene;
use crate::character::Statistics;
use crate::error::{SaveErrorKind, SaveResult};
use crate::lua_table::LuaTable;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// Species that lay eggs, so their record has an eggs-today field (spec A2; the engine should
/// read the animal definitions instead once they are available here).
const EGG_LAYING_SPECIES: [&[u8]; 2] = [b"hen", b"turkeyhen"];
/// Species that carry wool, so their record has a wool field (spec A2, source only).
const WOOL_BEARING_SPECIES: [&[u8]; 2] = [b"ewe", b"ram"];

/// Whether an animal of this species saves an eggs-today field.
pub fn species_lays_eggs(animal_type: &SaveString) -> bool {
	EGG_LAYING_SPECIES.contains(&animal_type.as_bytes())
}

/// Whether an animal of this species saves a wool field.
pub fn species_bears_wool(animal_type: &SaveString) -> bool {
	WOOL_BEARING_SPECIES.contains(&animal_type.as_bytes())
}

/// An animal that another animal trusts: a player's online id and how much.
#[derive(Debug, Clone, PartialEq)]
pub struct Acceptance {
	/// The player's online id.
	pub player: i16,
	/// How much the animal accepts the player.
	pub value: f32,
}

/// One live animal, as saved inside a hutch, a nest box or a vehicle.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalRecord {
	/// The animal zone's 128-bit id as two halves; 0 and 0 for no zone.
	pub zone_id: [i64; 2],
	/// Position (x, y, z).
	pub position: [f32; 3],
	/// Facing, 0 to 7.
	pub direction: i32,
	/// The 24 character statistics.
	pub statistics: Statistics,
	/// Species (`hen`, `cow`).
	pub animal_type: SaveString,
	/// Breed.
	pub breed: SaveString,
	/// The name the player gave it, empty when never named.
	pub custom_name: SaveString,
	/// Mod data.
	pub mod_data: LuaTable,
	/// The inventory item id.
	pub item_id: i32,
	/// Female.
	pub female: bool,
	/// The animal's own id.
	pub animal_id: i32,
	/// Genes.
	pub genes: Vec<Gene>,
	/// The tree it is tied to (x, y).
	pub attached_tree: Option<[i32; 2]>,
	/// Age in days.
	pub age: i32,
	/// Hours survived.
	pub hours_survived: f64,
	/// Wall-clock milliseconds when saved.
	pub saved_at_ms: i64,
	/// Body size.
	pub size: f32,
	/// Attach-back-to-mother value.
	pub attach_back_to_mother: i32,
	/// The mother's animal id.
	pub mother_id: Option<i32>,
	/// Pregnancy time, if pregnant.
	pub pregnancy_time: Option<i32>,
	/// Can give milk.
	pub can_have_milk: bool,
	/// Milk now.
	pub milk_quantity: f32,
	/// Most milk it can hold.
	pub max_milk: f32,
	/// Milk already taken.
	pub milk_removed: i32,
	/// Preferred hutch position (255 for an animal put in a nest box).
	pub preferred_hutch_position: u8,
	/// Wool, for species that carry it.
	pub wool: Option<f32>,
	/// Time of fertilisation.
	pub fertilized_time: i32,
	/// Fertilised.
	pub fertilized: bool,
	/// Eggs laid today, for species that lay eggs.
	pub eggs_today: Option<i32>,
	/// Stress.
	pub stress: f32,
	/// Who it trusts.
	pub acceptance: Vec<Acceptance>,
	/// Weight in kilograms.
	pub weight: f32,
	/// Time of the last pregnancy.
	pub last_pregnancy_time: i64,
	/// Last milk timer.
	pub last_milk_timer: i64,
	/// Time of the last impregnation.
	pub last_impregnate_time: i32,
	/// Health, 1 when healthy.
	pub health: f32,
	/// Virtual id.
	pub virtual_id: f64,
	/// Migration group, empty for domestic animals.
	pub migration_group: SaveString,
	/// Clutch size.
	pub clutch_size: i32,
	/// The butcher hook square it hangs from.
	pub on_hook: Option<[i32; 3]>,
	/// Pet timer.
	pub pet_timer: f32,
	/// Wild.
	pub wild: bool,
	/// The id packets use.
	pub online_id: i16,
}

impl AnimalRecord {
	/// Reads the record, without any serialise byte or class id in front.
	pub fn read(reader: &mut Reader) -> SaveResult<Self> {
		let zone_id = [reader.i64()?, reader.i64()?];
		let position = reader.f32_array()?;
		let direction = reader.i32()?;
		let statistics = Statistics::read(reader)?;
		let animal_type = reader.text()?;
		let breed = reader.text()?;
		let custom_name = reader.text()?;
		let mod_data = LuaTable::read(reader)?;
		let item_id = reader.i32()?;
		let female = reader.flag()?;
		let animal_id = reader.i32()?;
		let genes = reader.list_i32("animal gene count", Gene::read)?;
		let attached_tree = read_when(reader.flag()?, || Ok([reader.i32()?, reader.i32()?]))?;
		let age = reader.i32()?;
		let hours_survived = reader.f64()?;
		let saved_at_ms = reader.i64()?;
		let size = reader.f32()?;
		let attach_back_to_mother = reader.i32()?;
		let mother_id = read_when(reader.flag()?, || reader.i32())?;
		let pregnancy_time = read_when(reader.flag()?, || reader.i32())?;
		let can_have_milk = reader.flag()?;
		let milk_quantity = reader.f32()?;
		let max_milk = reader.f32()?;
		let milk_removed = reader.i32()?;
		let preferred_hutch_position = reader.u8()?;
		let wool = read_when(species_bears_wool(&animal_type), || reader.f32())?;
		let fertilized_time = reader.i32()?;
		let fertilized = reader.flag()?;
		let eggs_today = read_when(species_lays_eggs(&animal_type), || reader.i32())?;
		let stress = reader.f32()?;
		let acceptance = reader.list_i32("animal acceptance count", |r| {
			Ok(Acceptance {
				player: r.i16()?,
				value: r.f32()?,
			})
		})?;
		let weight = reader.f32()?;
		let last_pregnancy_time = reader.i64()?;
		let last_milk_timer = reader.i64()?;
		let last_impregnate_time = reader.i32()?;
		let health = reader.f32()?;
		let virtual_id = reader.f64()?;
		let migration_group = reader.text()?;
		let clutch_size = reader.i32()?;
		let on_hook = read_when(reader.flag()?, || {
			Ok([reader.i32()?, reader.i32()?, reader.i32()?])
		})?;
		let pet_timer = reader.f32()?;
		let wild = reader.flag()?;
		let online_id = reader.i16()?;
		Ok(Self {
			zone_id,
			position,
			direction,
			statistics,
			animal_type,
			breed,
			custom_name,
			mod_data,
			item_id,
			female,
			animal_id,
			genes,
			attached_tree,
			age,
			hours_survived,
			saved_at_ms,
			size,
			attach_back_to_mother,
			mother_id,
			pregnancy_time,
			can_have_milk,
			milk_quantity,
			max_milk,
			milk_removed,
			preferred_hutch_position,
			wool,
			fertilized_time,
			fertilized,
			eggs_today,
			stress,
			acceptance,
			weight,
			last_pregnancy_time,
			last_milk_timer,
			last_impregnate_time,
			health,
			virtual_id,
			migration_group,
			clutch_size,
			on_hook,
			pet_timer,
			wild,
			online_id,
		})
	}

	/// Writes the record, without any serialise byte or class id in front. The wool and eggs
	/// fields must be present exactly for the species that have them.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i64(self.zone_id[0]);
		writer.i64(self.zone_id[1]);
		writer.f32_array(&self.position);
		writer.i32(self.direction);
		self.statistics.write(writer);
		writer.text(&self.animal_type)?;
		writer.text(&self.breed)?;
		writer.text(&self.custom_name)?;
		self.mod_data.write(writer)?;
		writer.i32(self.item_id);
		writer.flag(self.female);
		writer.i32(self.animal_id);
		writer.list_i32(&self.genes, "animal genes", |w, gene| gene.write(w))?;
		writer.optional(self.attached_tree, |w, tree| {
			tree.iter().for_each(|&axis| w.i32(axis))
		});
		writer.i32(self.age);
		writer.f64(self.hours_survived);
		writer.i64(self.saved_at_ms);
		writer.f32(self.size);
		writer.i32(self.attach_back_to_mother);
		writer.optional(self.mother_id, |w, id| w.i32(id));
		writer.optional(self.pregnancy_time, |w, time| w.i32(time));
		writer.flag(self.can_have_milk);
		writer.f32(self.milk_quantity);
		writer.f32(self.max_milk);
		writer.i32(self.milk_removed);
		writer.u8(self.preferred_hutch_position);
		self.write_species_field(writer, self.wool, species_bears_wool, |w, wool| w.f32(wool))?;
		writer.i32(self.fertilized_time);
		writer.flag(self.fertilized);
		self.write_species_field(writer, self.eggs_today, species_lays_eggs, |w, eggs| {
			w.i32(eggs)
		})?;
		writer.f32(self.stress);
		writer.list_i32(&self.acceptance, "animal acceptance", |w, entry| {
			w.i16(entry.player);
			w.f32(entry.value);
			Ok(())
		})?;
		writer.f32(self.weight);
		writer.i64(self.last_pregnancy_time);
		writer.i64(self.last_milk_timer);
		writer.i32(self.last_impregnate_time);
		writer.f32(self.health);
		writer.f64(self.virtual_id);
		writer.text(&self.migration_group)?;
		writer.i32(self.clutch_size);
		writer.optional(self.on_hook, |w, hook| {
			hook.iter().for_each(|&axis| w.i32(axis))
		});
		writer.f32(self.pet_timer);
		writer.flag(self.wild);
		writer.i16(self.online_id);
		Ok(())
	}

	fn write_species_field<T: Copy>(
		&self,
		writer: &mut Writer,
		value: Option<T>,
		species_has_field: fn(&SaveString) -> bool,
		write_value: impl FnOnce(&mut Writer, T),
	) -> SaveResult<()> {
		match (species_has_field(&self.animal_type), value) {
			(true, Some(value)) => write_value(writer, value),
			(false, None) => {}
			_ => {
				return Err(crate::error::SaveError::while_writing(
					SaveErrorKind::Invalid("animal field does not match its species"),
				));
			}
		}
		Ok(())
	}
}
