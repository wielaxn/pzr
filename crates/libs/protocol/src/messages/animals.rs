//! Animal synchronisation packets (ids 61 and 62, server to client; spec sync-animals AN1 to AN3).

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// Record flag bit: the idle action name follows.
const FLAG_IDLE: u16 = 2;
/// Record flag bit: the type and breed follow.
const FLAG_INIT: u16 = 4;
/// Record flag bit: the pregnancy time follows.
const FLAG_PREGNANT: u16 = 16;
/// Record flag bit: the milk amount and last milking follow.
const FLAG_MILK: u16 = 32;
/// Record flag bit: the wool amount follows.
const FLAG_WOOL: u16 = 64;
/// Record flag bit: the acceptance follows.
const FLAG_ACCEPTANCE: u16 = 128;
/// Record flag bit: the name follows.
const FLAG_NAME: u16 = 256;
/// Record flag bit: the mother follows.
const FLAG_MOTHER: u16 = 512;
/// Record flag bit: the largest milk amount follows.
const FLAG_DEBUG: u16 = 1024;
/// Record flag bit: the fertilized time follows.
const FLAG_FERTILIZED: u16 = 2048;
/// Record flag bit: the last impregnation follows.
const FLAG_IMPREGNATE: u16 = 4096;

const LOCATION_HUTCH: u8 = 1;
const LOCATION_VEHICLE: u8 = 2;
const LOCATION_HOOK: u8 = 4;

/// Prediction type whose path goal follows.
const PREDICTION_WITH_PATH: u8 = 2;

/// Where an animal is predicted to go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalPrediction {
	/// Prediction type.
	pub kind: u8,
	/// Position.
	pub position: [f32; 3],
	/// Facing direction.
	pub direction: f32,
	/// Moving direction.
	pub move_direction: f32,
	/// Speed.
	pub speed: f32,
	/// Distance.
	pub distance: u8,
	/// Path goal, present for kind 2.
	pub path_goal: Option<[f32; 2]>,
}

impl AnimalPrediction {
	fn read(r: &mut Reader) -> Result<Self> {
		let kind = r.u8()?;
		let position = [r.f32()?, r.f32()?, r.f32()?];
		let direction = r.f32()?;
		let move_direction = r.f32()?;
		let speed = r.f32()?;
		let distance = r.u8()?;
		let path_goal = if kind == PREDICTION_WITH_PATH {
			Some([r.f32()?, r.f32()?])
		} else {
			None
		};
		Ok(Self {
			kind,
			position,
			direction,
			move_direction,
			speed,
			distance,
			path_goal,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.u8(self.kind);
		for value in self.position {
			w.f32(value);
		}
		w.f32(self.direction);
		w.f32(self.move_direction);
		w.f32(self.speed);
		w.u8(self.distance);
		if let Some(goal) = self.path_goal {
			w.f32(goal[0]);
			w.f32(goal[1]);
		}
	}
}

/// The square an animal stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimalSquare {
	/// Tile x.
	pub x: i32,
	/// Tile y.
	pub y: i32,
	/// Level.
	pub z: i8,
}

/// Milk state of an animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalMilk {
	/// Milk amount.
	pub milk: f32,
	/// When it was last milked.
	pub last_milked: i64,
}

/// The fields of a record that follow in a fixed order after the flag-controlled ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalVitals {
	/// Age.
	pub age: i32,
	/// Weight.
	pub weight: f32,
	/// Stress.
	pub stress: i8,
	/// Thirst.
	pub thirst: i8,
	/// Hunger.
	pub hunger: i8,
	/// Health.
	pub health: i8,
}

/// The optional fields of a record that is not on a hook; which ones are present follows from the flags.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimalExtras {
	/// Milk, with the milk flag.
	pub milk: Option<AnimalMilk>,
	/// Wool, with the wool flag.
	pub wool: Option<f32>,
	/// Acceptance, with the acceptance flag.
	pub acceptance: Option<i8>,
	/// Pregnancy time, with the pregnant flag.
	pub pregnant_time: Option<i32>,
	/// Name, with the name flag.
	pub name: Option<String>,
	/// Mother, with the mother flag.
	pub mother: Option<i16>,
	/// Largest milk amount, with the debug flag.
	pub max_milk: Option<f32>,
	/// Fertilized time, with the fertilized flag.
	pub fertilized_time: Option<i32>,
	/// Last impregnation, with the impregnate flag.
	pub last_impregnate: Option<i8>,
	/// Age, weight and the four condition bytes.
	pub vitals: Option<AnimalVitals>,
}

/// The type and breed of an animal sent whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimalKind {
	/// Animal type.
	pub animal_type: String,
	/// Breed.
	pub breed: String,
}

/// The record of one animal inside a packet.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalRecord {
	/// Flag bits that say which optional fields follow.
	pub flags: i16,
	/// Variables.
	pub variables: u8,
	/// State.
	pub state: u8,
	/// Location: 0 world, 1 hutch, 2 vehicle, 3 container, 4 hook.
	pub location: u8,
	/// Vehicle id, for location 2.
	pub vehicle: Option<i16>,
	/// Nest box and hutch position, for location 1.
	pub hutch: Option<(i8, i8)>,
	/// The prediction.
	pub prediction: AnimalPrediction,
	/// Idle action, with the idle flag.
	pub idle_action: Option<String>,
	/// Type and breed, with the init flag.
	pub kind: Option<AnimalKind>,
	/// Square, with the idle or init flag.
	pub square: Option<AnimalSquare>,
	/// The fields that follow unless the animal is on a hook.
	pub extras: AnimalExtras,
}

fn has(flags: i16, bit: u16) -> bool {
	(flags as u16) & bit != 0
}

fn read_when<T>(
	present: bool,
	r: &mut Reader,
	read: impl FnOnce(&mut Reader) -> Result<T>,
) -> Result<Option<T>> {
	if present { read(r).map(Some) } else { Ok(None) }
}

impl AnimalRecord {
	fn read(r: &mut Reader) -> Result<Self> {
		let flags = r.i16()?;
		let variables = r.u8()?;
		let state = r.u8()?;
		let location = r.u8()?;
		let vehicle = read_when(location == LOCATION_VEHICLE, r, |r| r.i16())?;
		let hutch = read_when(location == LOCATION_HUTCH, r, |r| Ok((r.i8()?, r.i8()?)))?;
		let prediction = AnimalPrediction::read(r)?;
		let idle_action = read_when(has(flags, FLAG_IDLE), r, |r| r.string())?;
		let kind = read_when(has(flags, FLAG_INIT), r, |r| {
			Ok(AnimalKind {
				animal_type: r.string()?,
				breed: r.string()?,
			})
		})?;
		let square = read_when(has(flags, FLAG_IDLE | FLAG_INIT), r, |r| {
			Ok(AnimalSquare {
				x: r.i32()?,
				y: r.i32()?,
				z: r.i8()?,
			})
		})?;
		let extras = if location == LOCATION_HOOK {
			AnimalExtras::default()
		} else {
			AnimalExtras::read(flags, r)?
		};
		Ok(Self {
			flags,
			variables,
			state,
			location,
			vehicle,
			hutch,
			prediction,
			idle_action,
			kind,
			square,
			extras,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.i16(self.flags);
		w.u8(self.variables);
		w.u8(self.state);
		w.u8(self.location);
		if let Some(vehicle) = self.vehicle {
			w.i16(vehicle);
		}
		if let Some((nest_box, position)) = self.hutch {
			w.i8(nest_box);
			w.i8(position);
		}
		self.prediction.write(w);
		if let Some(action) = &self.idle_action {
			w.string(action);
		}
		if let Some(kind) = &self.kind {
			w.string(&kind.animal_type);
			w.string(&kind.breed);
		}
		if let Some(square) = self.square {
			w.i32(square.x);
			w.i32(square.y);
			w.i8(square.z);
		}
		self.extras.write(w);
	}
}

impl AnimalExtras {
	fn read(flags: i16, r: &mut Reader) -> Result<Self> {
		let milk = read_when(has(flags, FLAG_MILK), r, |r| {
			Ok(AnimalMilk {
				milk: r.f32()?,
				last_milked: r.i64()?,
			})
		})?;
		let wool = read_when(has(flags, FLAG_WOOL), r, |r| r.f32())?;
		let acceptance = read_when(has(flags, FLAG_ACCEPTANCE), r, |r| r.i8())?;
		let pregnant_time = read_when(has(flags, FLAG_PREGNANT), r, |r| r.i32())?;
		let name = read_when(has(flags, FLAG_NAME), r, |r| r.string())?;
		let mother = read_when(has(flags, FLAG_MOTHER), r, |r| r.i16())?;
		let max_milk = read_when(has(flags, FLAG_DEBUG), r, |r| r.f32())?;
		let fertilized_time = read_when(has(flags, FLAG_FERTILIZED), r, |r| r.i32())?;
		let last_impregnate = read_when(has(flags, FLAG_IMPREGNATE), r, |r| r.i8())?;
		let vitals = Some(AnimalVitals {
			age: r.i32()?,
			weight: r.f32()?,
			stress: r.i8()?,
			thirst: r.i8()?,
			hunger: r.i8()?,
			health: r.i8()?,
		});
		Ok(Self {
			milk,
			wool,
			acceptance,
			pregnant_time,
			name,
			mother,
			max_milk,
			fertilized_time,
			last_impregnate,
			vitals,
		})
	}

	fn write(&self, w: &mut Writer) {
		if let Some(milk) = self.milk {
			w.f32(milk.milk);
			w.i64(milk.last_milked);
		}
		if let Some(wool) = self.wool {
			w.f32(wool);
		}
		if let Some(acceptance) = self.acceptance {
			w.i8(acceptance);
		}
		if let Some(time) = self.pregnant_time {
			w.i32(time);
		}
		if let Some(name) = &self.name {
			w.string(name);
		}
		if let Some(mother) = self.mother {
			w.i16(mother);
		}
		if let Some(max_milk) = self.max_milk {
			w.f32(max_milk);
		}
		if let Some(time) = self.fertilized_time {
			w.i32(time);
		}
		if let Some(last) = self.last_impregnate {
			w.i8(last);
		}
		if let Some(vitals) = self.vitals {
			w.i32(vitals.age);
			w.f32(vitals.weight);
			for condition in [vitals.stress, vitals.thirst, vitals.hunger, vitals.health] {
				w.i8(condition);
			}
		}
	}
}

/// An animal the server sends whole: its record and its save bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestedAnimal {
	/// Animal id.
	pub id: i16,
	/// The record.
	pub record: AnimalRecord,
	/// The animal save record that follows the record.
	pub save: Vec<u8>,
}

/// An animal whose record changed.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatedAnimal {
	/// Animal id.
	pub id: i16,
	/// The record.
	pub record: AnimalRecord,
}

/// The animal update (id 61 reliable, id 62 unreliable, server to client): removed ids, animals sent whole, animals updated.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalSync {
	/// Ids of animals the client removes.
	pub deleted: Vec<i16>,
	/// Animals the client asked for.
	pub requested: Vec<RequestedAnimal>,
	/// Animals whose record changed.
	pub updated: Vec<UpdatedAnimal>,
}

impl AnimalSync {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let count = r.count_i32()?;
		let deleted = r.list(count, |r| r.i16())?;
		let count = r.count_i32()?;
		let requested = r.list(count, |r| {
			let id = r.i16()?;
			let save_length = r.count_i32()?;
			let record = AnimalRecord::read(r)?;
			let save = r.take(save_length)?.to_vec();
			Ok(RequestedAnimal { id, record, save })
		})?;
		let count = r.count_i32()?;
		let updated = r.list(count, |r| {
			Ok(UpdatedAnimal {
				id: r.i16()?,
				record: AnimalRecord::read(r)?,
			})
		})?;
		Ok(Self {
			deleted,
			requested,
			updated,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.count_i32(self.deleted.len(), "deleted animals");
		for &id in &self.deleted {
			w.i16(id);
		}
		w.count_i32(self.requested.len(), "requested animals");
		for animal in &self.requested {
			w.i16(animal.id);
			w.count_i32(animal.save.len(), "animal save");
			animal.record.write(w);
			w.bytes(&animal.save);
		}
		w.count_i32(self.updated.len(), "updated animals");
		for animal in &self.updated {
			w.i16(animal.id);
			animal.record.write(w);
		}
	}
}
