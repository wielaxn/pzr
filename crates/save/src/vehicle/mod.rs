//! A vehicle: the blob of a `vehicles.db` row (spec save.db.vehicles.001, D2 and D3).

mod part;

pub use part::{PartDoor, PartLight, PartWindow, VehiclePart};

use crate::animal::AnimalRecord;
use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::item::{ItemKindSource, ItemOrRaw};
use crate::lua_table::LuaTable;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// The serialise byte of a saved vehicle.
const SERIALISED: u8 = 1;
/// The class id of a vehicle, the only one a vehicle row holds.
const CLASS_VEHICLE: u8 = 33;

/// The animals on a vehicle (a trailer). If the block cannot be decoded its bytes are kept.
#[derive(Debug, Clone, PartialEq)]
pub enum VehicleAnimals {
	/// The decoded block: `None` for a vehicle without animals, otherwise the records.
	Records(Option<Vec<AnimalRecord>>),
	/// The block as found.
	Raw(Vec<u8>),
}

impl VehicleAnimals {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		let mut block = reader.sized_block()?;
		let mut attempt = block.clone();
		match Self::read_records(&mut attempt) {
			Ok(animals) => Ok(Self::Records(animals)),
			Err(_) => Ok(Self::Raw(block.rest().to_vec())),
		}
	}

	fn read_records(block: &mut Reader) -> SaveResult<Option<Vec<AnimalRecord>>> {
		let has_animals = block.flag()?;
		let animals = read_when(has_animals, || {
			block.list_i32("vehicle animal count", AnimalRecord::read)
		})?;
		block.expect_end()?;
		Ok(animals)
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.sized_block(|w| match self {
			Self::Records(None) => {
				w.flag(false);
				Ok(())
			}
			Self::Records(Some(animals)) => {
				w.flag(true);
				w.list_i32(animals, "vehicle animals", |w, animal| animal.write(w))
			}
			Self::Raw(bytes) => {
				w.bytes(bytes);
				Ok(())
			}
		})
	}
}

/// A vehicle towing another one.
#[derive(Debug, Clone, PartialEq)]
pub struct Towing {
	/// The towed vehicle's id.
	pub towed_vehicle_id: i32,
	/// This vehicle's attachment name.
	pub own_attachment: SaveString,
	/// The other vehicle's attachment name.
	pub other_attachment: SaveString,
	/// The row-constraint z offset.
	pub constraint_z_offset: f32,
}

/// How damaged a body part of the vehicle looks.
#[derive(Debug, Clone, PartialEq)]
pub struct BloodIntensity {
	/// The part name.
	pub part: SaveString,
	/// The amount.
	pub amount: i8,
}

/// The engine and body numbers that follow the script name.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineAndBody {
	/// Front end durability.
	pub front_end_durability: i32,
	/// Rear end durability.
	pub rear_end_durability: i32,
	/// Current front durability.
	pub current_front_durability: i32,
	/// Current rear durability.
	pub current_rear_durability: i32,
	/// Engine loudness.
	pub engine_loudness: i32,
	/// Engine quality.
	pub engine_quality: i32,
	/// The key's id.
	pub key_id: i32,
}

/// The switches that follow the engine numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleSwitches {
	/// A key has been spawned.
	pub key_spawned: bool,
	/// Headlights on.
	pub headlights_on: bool,
	/// Created.
	pub created: bool,
	/// Horn on.
	pub horn_on: bool,
	/// Back-move sound on.
	pub back_move_sound_on: bool,
	/// Light-bar light mode (a small number, not a flag).
	pub lightbar_light_mode: u8,
	/// Light-bar siren mode (a small number, not a flag).
	pub lightbar_siren_mode: u8,
}

/// One saved vehicle.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleRecord {
	/// Display offsets (x, y).
	pub display_offsets: [f32; 2],
	/// Position (x, y, z).
	pub position: [f32; 3],
	/// Facing.
	pub direction: i32,
	/// Mod data.
	pub mod_data: Option<LuaTable>,
	/// Physics z.
	pub physics_z: f32,
	/// Rotation as a quaternion (x, y, z, w).
	pub rotation: [f32; 4],
	/// The vehicle script (`Base.CarNormal`).
	pub script_name: SaveString,
	/// Skin index.
	pub skin_index: i32,
	/// The engine is running.
	pub engine_running: bool,
	/// Engine and body numbers.
	pub engine_and_body: EngineAndBody,
	/// Switches.
	pub switches: VehicleSwitches,
	/// The parts.
	pub parts: Vec<VehiclePart>,
	/// Key on the door.
	pub key_on_door: bool,
	/// Hotwired.
	pub hotwired: bool,
	/// Hotwire is broken.
	pub hotwire_broken: bool,
	/// Keys in the ignition.
	pub keys_in_ignition: bool,
	/// Rust.
	pub rust: f32,
	/// Colour hue.
	pub hue: f32,
	/// Colour saturation.
	pub saturation: f32,
	/// Colour value.
	pub value: f32,
	/// Engine power.
	pub engine_power: i32,
	/// The id vehicle packets use.
	pub vehicle_id: i16,
	/// Mechanical id.
	pub mechanical_id: i32,
	/// Alarmed.
	pub alarmed: bool,
	/// Alarm start time.
	pub alarm_start_time: f64,
	/// The alarm sound chosen.
	pub alarm_sound: SaveString,
	/// Siren start time.
	pub siren_start_time: f64,
	/// The key currently in use.
	pub current_key: Option<ItemOrRaw>,
	/// Blood intensity per body part.
	pub blood: Vec<BloodIntensity>,
	/// Towing.
	pub towing: Option<Towing>,
	/// The id of the vehicle towing this one.
	pub towed_by_id: i32,
	/// Regulator speed.
	pub regulator_speed: f32,
	/// Previously entered.
	pub previously_entered: bool,
	/// Previously moved.
	pub previously_moved: bool,
	/// A key drop was attempted.
	pub attempted_key_drop: bool,
	/// Animals on board.
	pub animals: VehicleAnimals,
}

impl VehicleRecord {
	/// Reads a vehicle blob; it must end exactly at the end of the record.
	pub fn decode(bytes: &[u8], kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let mut reader = Reader::new(bytes);
		let vehicle = Self::read(&mut reader, kinds)?;
		reader.expect_end()?;
		Ok(vehicle)
	}

	/// Writes the blob.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		self.write(&mut writer)?;
		Ok(writer.into_bytes())
	}

	fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		if reader.u8()? != SERIALISED {
			return Err(reader.error(SaveErrorKind::Invalid(
				"saved vehicle that does not serialise",
			)));
		}
		let class_offset = reader.offset();
		let class = reader.u8()?;
		if class != CLASS_VEHICLE {
			return Err(SaveError::at(
				class_offset,
				SaveErrorKind::UnknownObjectClass(class),
			));
		}
		let display_offsets = reader.f32_array()?;
		let position = reader.f32_array()?;
		let direction = reader.i32()?;
		let mod_data = read_when(reader.flag()?, || LuaTable::read(reader))?;
		let physics_z = reader.f32()?;
		let rotation = reader.f32_array()?;
		let script_name = reader.text()?;
		let skin_index = reader.i32()?;
		let engine_running = reader.flag()?;
		let engine_and_body = EngineAndBody::read(reader)?;
		let switches = VehicleSwitches::read(reader)?;
		let parts = reader.list_i16(|r| VehiclePart::read(r, kinds))?;
		let key_on_door = reader.flag()?;
		let hotwired = reader.flag()?;
		let hotwire_broken = reader.flag()?;
		let keys_in_ignition = reader.flag()?;
		let [rust, hue, saturation, value] = reader.f32_array()?;
		let engine_power = reader.i32()?;
		let vehicle_id = reader.i16()?;
		let mechanical_id = reader.i32()?;
		let alarmed = reader.flag()?;
		let alarm_start_time = reader.f64()?;
		let alarm_sound = reader.text()?;
		let siren_start_time = reader.f64()?;
		let current_key = read_when(reader.flag()?, || ItemOrRaw::read(reader, kinds))?;
		let blood = reader.list_u8(|r| {
			Ok(BloodIntensity {
				part: r.text()?,
				amount: r.i8()?,
			})
		})?;
		let towing = read_when(reader.flag()?, || Towing::read(reader))?;
		Ok(Self {
			display_offsets,
			position,
			direction,
			mod_data,
			physics_z,
			rotation,
			script_name,
			skin_index,
			engine_running,
			engine_and_body,
			switches,
			parts,
			key_on_door,
			hotwired,
			hotwire_broken,
			keys_in_ignition,
			rust,
			hue,
			saturation,
			value,
			engine_power,
			vehicle_id,
			mechanical_id,
			alarmed,
			alarm_start_time,
			alarm_sound,
			siren_start_time,
			current_key,
			blood,
			towing,
			towed_by_id: reader.i32()?,
			regulator_speed: reader.f32()?,
			previously_entered: reader.flag()?,
			previously_moved: reader.flag()?,
			attempted_key_drop: reader.flag()?,
			animals: VehicleAnimals::read(reader)?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(SERIALISED);
		writer.u8(CLASS_VEHICLE);
		writer.f32_array(&self.display_offsets);
		writer.f32_array(&self.position);
		writer.i32(self.direction);
		writer.flag(self.mod_data.is_some());
		if let Some(table) = &self.mod_data {
			table.write(writer)?;
		}
		writer.f32(self.physics_z);
		writer.f32_array(&self.rotation);
		writer.text(&self.script_name)?;
		writer.i32(self.skin_index);
		writer.flag(self.engine_running);
		self.engine_and_body.write(writer);
		self.switches.write(writer);
		writer.list_i16(&self.parts, "vehicle parts", |w, part| part.write(w))?;
		writer.flag(self.key_on_door);
		writer.flag(self.hotwired);
		writer.flag(self.hotwire_broken);
		writer.flag(self.keys_in_ignition);
		writer.f32_array(&[self.rust, self.hue, self.saturation, self.value]);
		writer.i32(self.engine_power);
		writer.i16(self.vehicle_id);
		writer.i32(self.mechanical_id);
		writer.flag(self.alarmed);
		writer.f64(self.alarm_start_time);
		writer.text(&self.alarm_sound)?;
		writer.f64(self.siren_start_time);
		writer.flag(self.current_key.is_some());
		if let Some(key) = &self.current_key {
			key.write(writer)?;
		}
		writer.list_u8(&self.blood, "vehicle blood intensities", |w, entry| {
			w.text(&entry.part)?;
			w.i8(entry.amount);
			Ok(())
		})?;
		writer.flag(self.towing.is_some());
		if let Some(towing) = &self.towing {
			towing.write(writer)?;
		}
		writer.i32(self.towed_by_id);
		writer.f32(self.regulator_speed);
		writer.flag(self.previously_entered);
		writer.flag(self.previously_moved);
		writer.flag(self.attempted_key_drop);
		self.animals.write(writer)
	}
}

impl Towing {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			towed_vehicle_id: reader.i32()?,
			own_attachment: reader.text()?,
			other_attachment: reader.text()?,
			constraint_z_offset: reader.f32()?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(self.towed_vehicle_id);
		writer.text(&self.own_attachment)?;
		writer.text(&self.other_attachment)?;
		writer.f32(self.constraint_z_offset);
		Ok(())
	}
}

impl EngineAndBody {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			front_end_durability: reader.i32()?,
			rear_end_durability: reader.i32()?,
			current_front_durability: reader.i32()?,
			current_rear_durability: reader.i32()?,
			engine_loudness: reader.i32()?,
			engine_quality: reader.i32()?,
			key_id: reader.i32()?,
		})
	}

	fn write(&self, writer: &mut Writer) {
		for value in [
			self.front_end_durability,
			self.rear_end_durability,
			self.current_front_durability,
			self.current_rear_durability,
			self.engine_loudness,
			self.engine_quality,
			self.key_id,
		] {
			writer.i32(value);
		}
	}
}

impl VehicleSwitches {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			key_spawned: reader.flag()?,
			headlights_on: reader.flag()?,
			created: reader.flag()?,
			horn_on: reader.flag()?,
			back_move_sound_on: reader.flag()?,
			lightbar_light_mode: reader.u8()?,
			lightbar_siren_mode: reader.u8()?,
		})
	}

	fn write(&self, writer: &mut Writer) {
		for flag in [
			self.key_spawned,
			self.headlights_on,
			self.created,
			self.horn_on,
			self.back_move_sound_on,
		] {
			writer.flag(flag);
		}
		writer.u8(self.lightbar_light_mode);
		writer.u8(self.lightbar_siren_mode);
	}
}
