//! Extras of stoves, fireplaces, washing machines, generators and other machines
//! (spec save.chunks.objects.001, C9b).

use super::furniture::{read_optional_sprite, write_optional_sprite};
use crate::animal::{AnimalRecord, HutchAnimals};
use crate::error::SaveResult;
use crate::item::{ItemKindSource, ItemOrRaw};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_u8};

/// A stove.
#[derive(Debug, Clone, PartialEq)]
pub struct Stove {
	/// Switched on.
	pub activated: bool,
	/// Timer in seconds.
	pub seconds_timer: i32,
	/// Maximum temperature.
	pub max_temperature: f32,
	/// Not yet turned on for the first time.
	pub first_turn_on: bool,
	/// Broken.
	pub broken: bool,
}

impl Stove {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			activated: reader.flag()?,
			seconds_timer: reader.i32()?,
			max_temperature: reader.f32()?,
			first_turn_on: reader.flag()?,
			broken: reader.flag()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.activated);
		writer.i32(self.seconds_timer);
		writer.f32(self.max_temperature);
		writer.flag(self.first_turn_on);
		writer.flag(self.broken);
	}
}

/// A fireplace.
#[derive(Debug, Clone, PartialEq)]
pub struct Fireplace {
	/// Fuel in minutes.
	pub fuel_minutes: i32,
	/// Burning.
	pub lit: bool,
	/// Last update.
	pub last_update: f32,
	/// Minutes since it went out.
	pub minutes_since_extinguished: i32,
}

impl Fireplace {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			fuel_minutes: reader.i32()?,
			lit: reader.flag()?,
			last_update: reader.f32()?,
			minutes_since_extinguished: reader.i32()?,
		})
	}

	pub(super) fn read_alone(reader: &mut Reader) -> SaveResult<Self> {
		Self::read(reader)
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.i32(self.fuel_minutes);
		writer.flag(self.lit);
		writer.f32(self.last_update);
		writer.i32(self.minutes_since_extinguished);
	}
}

/// A barbecue.
#[derive(Debug, Clone, PartialEq)]
pub struct Barbecue {
	/// A propane tank is attached.
	pub has_propane_tank: bool,
	/// The fire state.
	pub fire: Fireplace,
	/// Sprite id with the tank.
	pub normal_sprite: Option<i32>,
	/// Sprite id without the tank.
	pub no_tank_sprite: Option<i32>,
}

impl Barbecue {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			has_propane_tank: reader.flag()?,
			fire: Fireplace::read(reader)?,
			normal_sprite: read_optional_sprite(reader)?,
			no_tank_sprite: read_optional_sprite(reader)?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.has_propane_tank);
		self.fire.write(writer);
		write_optional_sprite(writer, self.normal_sprite);
		write_optional_sprite(writer, self.no_tank_sprite);
	}
}

/// A clothes washer's state.
#[derive(Debug, Clone, PartialEq)]
pub struct Washer {
	/// Running.
	pub activated: bool,
	/// Last update.
	pub last_update: f32,
}

impl Washer {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			activated: reader.flag()?,
			last_update: reader.f32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.activated);
		writer.f32(self.last_update);
	}
}

/// A clothes dryer's state.
#[derive(Debug, Clone, PartialEq)]
pub struct Dryer {
	/// Running.
	pub activated: bool,
}

impl Dryer {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			activated: reader.flag()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.activated);
	}
}

/// A washer and a dryer in one object.
#[derive(Debug, Clone, PartialEq)]
pub struct WasherDryer {
	/// Which half is active: 0 for the washer, 1 for the dryer (combined machine only).
	pub active_half: Option<u8>,
	/// The washer.
	pub washer: Washer,
	/// The dryer.
	pub dryer: Dryer,
}

impl WasherDryer {
	pub(super) fn read(reader: &mut Reader, combined: bool) -> SaveResult<Self> {
		let active_half = read_when(combined, || reader.u8())?;
		Ok(Self {
			active_half,
			washer: Washer::read(reader)?,
			dryer: Dryer::read(reader)?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		if let Some(half) = self.active_half {
			writer.u8(half);
		}
		self.washer.write(writer);
		self.dryer.write(writer);
	}
}

/// A generator.
#[derive(Debug, Clone, PartialEq)]
pub struct Generator {
	/// Connected to a power network.
	pub connected: bool,
	/// Running.
	pub activated: bool,
	/// Fuel.
	pub fuel: f32,
	/// Condition.
	pub condition: i32,
	/// Last hour processed.
	pub last_hour: i32,
}

impl Generator {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			connected: reader.flag()?,
			activated: reader.flag()?,
			fuel: reader.f32()?,
			condition: reader.i32()?,
			last_hour: reader.i32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.connected);
		writer.flag(self.activated);
		writer.f32(self.fuel);
		writer.i32(self.condition);
		writer.i32(self.last_hour);
	}
}

/// A placed trap (no golden example; layout from the spec only).
#[derive(Debug, Clone, PartialEq)]
pub struct Trap {
	/// Sensor range.
	pub sensor_range: i32,
	/// Fire chance.
	pub fire_chance: i32,
	/// Fire energy.
	pub fire_energy: i32,
	/// Fire range.
	pub fire_range: i32,
	/// Explosion power.
	pub explosion_power: i32,
	/// Explosion range.
	pub explosion_range: i32,
	/// Explosion duration.
	pub explosion_duration: i32,
	/// Explosion start.
	pub explosion_start: f32,
	/// Smoke range.
	pub smoke_range: i32,
	/// Noise range.
	pub noise_range: i32,
	/// Noise duration.
	pub noise_duration: i32,
	/// Noise start.
	pub noise_start: f32,
	/// Extra damage.
	pub extra_damage: f32,
	/// Remote control id.
	pub remote_id: i32,
	/// Timer.
	pub timer: i32,
	/// Countdown sound.
	pub countdown_sound: SaveString,
	/// Explosion sound.
	pub explosion_sound: SaveString,
	/// The trap's item.
	pub item: Option<ItemOrRaw>,
}

impl Trap {
	pub(super) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let mut trap = Self {
			sensor_range: reader.i32()?,
			fire_chance: reader.i32()?,
			fire_energy: reader.i32()?,
			fire_range: reader.i32()?,
			explosion_power: reader.i32()?,
			explosion_range: reader.i32()?,
			explosion_duration: reader.i32()?,
			explosion_start: reader.f32()?,
			smoke_range: reader.i32()?,
			noise_range: reader.i32()?,
			noise_duration: reader.i32()?,
			noise_start: reader.f32()?,
			extra_damage: reader.f32()?,
			remote_id: reader.i32()?,
			timer: reader.i32()?,
			countdown_sound: reader.text()?,
			explosion_sound: reader.text()?,
			item: None,
		};
		let has_item = reader.flag()?;
		trap.item = read_when(has_item, || ItemOrRaw::read(reader, kinds))?;
		Ok(trap)
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		for value in [
			self.sensor_range,
			self.fire_chance,
			self.fire_energy,
			self.fire_range,
			self.explosion_power,
			self.explosion_range,
			self.explosion_duration,
		] {
			writer.i32(value);
		}
		writer.f32(self.explosion_start);
		for value in [self.smoke_range, self.noise_range, self.noise_duration] {
			writer.i32(value);
		}
		writer.f32(self.noise_start);
		writer.f32(self.extra_damage);
		writer.i32(self.remote_id);
		writer.i32(self.timer);
		writer.text(&self.countdown_sound)?;
		writer.text(&self.explosion_sound)?;
		write_optional_item(writer, &self.item)
	}
}

fn write_optional_item(writer: &mut Writer, item: &Option<ItemOrRaw>) -> SaveResult<()> {
	writer.flag(item.is_some());
	match item {
		Some(item) => item.write(writer),
		None => Ok(()),
	}
}

/// A car battery charger (no golden example; layout from the spec only).
#[derive(Debug, Clone, PartialEq)]
pub struct BatteryCharger {
	/// The item being charged.
	pub item: Option<ItemOrRaw>,
	/// The battery.
	pub battery: Option<ItemOrRaw>,
	/// Switched on.
	pub activated: bool,
	/// Last update.
	pub last_update: f32,
	/// Charge rate.
	pub charge_rate: f32,
}

impl BatteryCharger {
	pub(super) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let has_item = reader.flag()?;
		let item = read_when(has_item, || ItemOrRaw::read(reader, kinds))?;
		let has_battery = reader.flag()?;
		let battery = read_when(has_battery, || ItemOrRaw::read(reader, kinds))?;
		Ok(Self {
			item,
			battery,
			activated: reader.flag()?,
			last_update: reader.f32()?,
			charge_rate: reader.f32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		write_optional_item(writer, &self.item)?;
		write_optional_item(writer, &self.battery)?;
		writer.flag(self.activated);
		writer.f32(self.last_update);
		writer.f32(self.charge_rate);
		Ok(())
	}
}

/// A fire burning on a square (no golden example; layout from the spec only).
#[derive(Debug, Clone, PartialEq)]
pub struct Fire {
	/// Life.
	pub life: i32,
	/// Spread delay.
	pub spread_delay: i32,
	/// Life stage minus one.
	pub life_stage_minus_one: i32,
	/// Stage timer.
	pub stage_timer: i32,
	/// Stage duration.
	pub stage_duration: i32,
	/// Energy.
	pub energy: i32,
	/// Flame particles.
	pub flame_particles: i32,
	/// Spread timer.
	pub spread_timer: i32,
	/// Age.
	pub age: i32,
	/// Never burns out.
	pub permanent: bool,
	/// Light radius.
	pub light_radius: u8,
	/// Gives off smoke.
	pub smoke: bool,
	/// Wall-clock time when saved.
	pub saved_time: i64,
}

impl Fire {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			life: reader.i32()?,
			spread_delay: reader.i32()?,
			life_stage_minus_one: reader.i32()?,
			stage_timer: reader.i32()?,
			stage_duration: reader.i32()?,
			energy: reader.i32()?,
			flame_particles: reader.i32()?,
			spread_timer: reader.i32()?,
			age: reader.i32()?,
			permanent: reader.flag()?,
			light_radius: reader.u8()?,
			smoke: reader.flag()?,
			saved_time: reader.i64()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		for value in [
			self.life,
			self.spread_delay,
			self.life_stage_minus_one,
			self.stage_timer,
			self.stage_duration,
			self.energy,
			self.flame_particles,
			self.spread_timer,
			self.age,
		] {
			writer.i32(value);
		}
		writer.flag(self.permanent);
		writer.u8(self.light_radius);
		writer.flag(self.smoke);
		writer.i64(self.saved_time);
	}
}

/// One nest box of a hutch.
#[derive(Debug, Clone, PartialEq)]
pub struct NestBox {
	/// Eggs in the box.
	pub eggs: Vec<ItemOrRaw>,
	/// The animal sitting in the box, if any.
	pub animal: Option<AnimalRecord>,
}

/// The state of the first square of a hutch.
#[derive(Debug, Clone, PartialEq)]
pub struct HutchBody {
	/// Sprite name.
	pub sprite_name: SaveString,
	/// Door open.
	pub open: bool,
	/// Egg door open.
	pub egg_door_open: bool,
	/// Saved position.
	pub saved_position: [i32; 3],
	/// The animals inside the hutch.
	pub animals: HutchAnimals,
	/// Dirt in the hutch.
	pub hutch_dirt: f32,
	/// Dirt in the nests.
	pub nest_dirt: f32,
	/// The nest boxes.
	pub nest_boxes: Vec<NestBox>,
}

/// An animal hutch. The second square of a two-square hutch stores only the link.
#[derive(Debug, Clone, PartialEq)]
pub struct Hutch {
	/// Position of the linked square.
	pub linked_position: [i32; 3],
	/// The full state, absent on the second half.
	pub body: Option<HutchBody>,
}

impl Hutch {
	pub(super) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let linked_position = [reader.i32()?, reader.i32()?, reader.i32()?];
		if linked_position[0] > 0 && linked_position[1] > 0 {
			return Ok(Self {
				linked_position,
				body: None,
			});
		}
		let sprite_name = reader.text()?;
		let open = reader.flag()?;
		let egg_door_open = reader.flag()?;
		let saved_position = [reader.i32()?, reader.i32()?, reader.i32()?];
		let animals = HutchAnimals::read(reader)?;
		let hutch_dirt = reader.f32()?;
		let nest_dirt = reader.f32()?;
		let box_count = reader.u8()? as usize;
		let nest_boxes = reader.list(box_count, |r| read_nest_box(r, kinds))?;
		let body = HutchBody {
			sprite_name,
			open,
			egg_door_open,
			saved_position,
			animals,
			hutch_dirt,
			nest_dirt,
			nest_boxes,
		};
		Ok(Self {
			linked_position,
			body: Some(body),
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		self.linked_position
			.iter()
			.for_each(|&axis| writer.i32(axis));
		let Some(body) = &self.body else {
			return Ok(());
		};
		writer.text(&body.sprite_name)?;
		writer.flag(body.open);
		writer.flag(body.egg_door_open);
		body.saved_position
			.iter()
			.for_each(|&axis| writer.i32(axis));
		body.animals.write(writer)?;
		writer.f32(body.hutch_dirt);
		writer.f32(body.nest_dirt);
		writer.u8(count_u8(body.nest_boxes.len(), "nest boxes")?);
		for nest_box in &body.nest_boxes {
			writer.u8(count_u8(nest_box.eggs.len(), "eggs in a nest box")?);
			for egg in &nest_box.eggs {
				egg.write(writer)?;
			}
			match &nest_box.animal {
				Some(animal) => {
					writer.flag(true);
					animal.write(writer)?;
				}
				None => writer.flag(false),
			}
		}
		Ok(())
	}
}

fn read_nest_box(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<NestBox> {
	let egg_count = reader.u8()? as usize;
	let eggs = reader.list(egg_count, |r| ItemOrRaw::read(r, kinds))?;
	let animal = match reader.flag()? {
		true => Some(AnimalRecord::read(reader)?),
		false => None,
	};
	Ok(NestBox { eggs, animal })
}
