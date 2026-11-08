//! Objects the player builds: walls, doors, containers, floors (spec save.chunks.objects.001, C9b, class 18).

use crate::error::SaveResult;
use crate::lua_table::LuaTable;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// Properties that are a yes or no and carry no data, as bits of the record's flag word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayerBuiltTraits(pub u64);

impl PlayerBuiltTraits {
	/// Open.
	pub const OPEN: u64 = 1;
	/// Locked.
	pub const LOCKED: u64 = 1 << 1;
	/// Faces north.
	pub const NORTH: u64 = 1 << 2;
	/// Is a door.
	pub const DOOR: u64 = 1 << 9;
	/// Is a door frame.
	pub const DOOR_FRAME: u64 = 1 << 10;
	/// Is a corner.
	pub const CORNER: u64 = 1 << 11;
	/// Is a staircase.
	pub const STAIRS: u64 = 1 << 12;
	/// Is a container.
	pub const CONTAINER: u64 = 1 << 13;
	/// Is a floor.
	pub const FLOOR: u64 = 1 << 14;
	/// Can be barricaded.
	pub const CAN_BARRICADE: u64 = 1 << 15;
	/// Can be walked through.
	pub const PASSABLE: u64 = 1 << 16;
	/// Can be dismantled.
	pub const DISMANTLABLE: u64 = 1 << 17;
	/// Can be plastered.
	pub const CAN_PLASTER: u64 = 1 << 18;
	/// Can be painted.
	pub const PAINTABLE: u64 = 1 << 19;
	/// Blocks the square.
	pub const BLOCKS_SQUARE: u64 = 1 << 23;
	/// Zombies can thump it.
	pub const THUMPABLE: u64 = 1 << 24;
	/// Can be hopped over.
	pub const HOPPABLE: u64 = 1 << 25;
	/// Locked by a key.
	pub const LOCKED_BY_KEY: u64 = 1 << 34;
	/// Locked by a padlock.
	pub const LOCKED_BY_PADLOCK: u64 = 1 << 35;
	/// Can take a padlock.
	pub const CAN_PADLOCK: u64 = 1 << 36;
	/// Has fuel.
	pub const HAS_FUEL: u64 = 1 << 40;
	/// Its light is on.
	pub const LIGHT_ON: u64 = 1 << 41;

	const ALL: u64 = Self::OPEN
		| Self::LOCKED
		| Self::NORTH
		| Self::DOOR
		| Self::DOOR_FRAME
		| Self::CORNER
		| Self::STAIRS
		| Self::CONTAINER
		| Self::FLOOR
		| Self::CAN_BARRICADE
		| Self::PASSABLE
		| Self::DISMANTLABLE
		| Self::CAN_PLASTER
		| Self::PAINTABLE
		| Self::BLOCKS_SQUARE
		| Self::THUMPABLE
		| Self::HOPPABLE
		| Self::LOCKED_BY_KEY
		| Self::LOCKED_BY_PADLOCK
		| Self::CAN_PADLOCK
		| Self::HAS_FUEL
		| Self::LIGHT_ON;

	/// True if the property is set.
	pub fn has(self, bit: u64) -> bool {
		self.0 & bit != 0
	}

	/// Sets or clears a property.
	pub fn set(&mut self, bit: u64, on: bool) {
		if on {
			self.0 |= bit;
		} else {
			self.0 &= !bit;
		}
	}
}

const MAX_HEALTH: u64 = 1 << 3;
const HEALTH: u64 = 1 << 4;
const CLOSED_SPRITE: u64 = 1 << 5;
const OPEN_SPRITE: u64 = 1 << 6;
const THUMP_DAMAGE: u64 = 1 << 7;
const CROSS_SPEED: u64 = 1 << 20;
const LUA_TABLE: u64 = 1 << 21;
const MOD_DATA: u64 = 1 << 22;
const LIGHT_LIFE: u64 = 1 << 26;
const LIGHT_RADIUS: u64 = 1 << 27;
const LIGHT_X: u64 = 1 << 28;
const LIGHT_Y: u64 = 1 << 29;
const LIGHT_FUEL_ITEM: u64 = 1 << 30;
const LIFE_DELTA: u64 = 1 << 31;
const LIFE_LEFT: u64 = 1 << 32;
const KEY_ID: u64 = 1 << 33;
const CODE: u64 = 1 << 37;
const THUMP_SOUND: u64 = 1 << 38;
const LAST_UPDATE_HOURS: u64 = 1 << 39;
const BUILD_MATERIALS: u64 = 1 << 42;
const DATA_BITS: u64 = MAX_HEALTH
	| HEALTH
	| CLOSED_SPRITE
	| OPEN_SPRITE
	| THUMP_DAMAGE
	| CROSS_SPEED
	| LUA_TABLE
	| MOD_DATA
	| LIGHT_LIFE
	| LIGHT_RADIUS
	| LIGHT_X
	| LIGHT_Y
	| LIGHT_FUEL_ITEM
	| LIFE_DELTA
	| LIFE_LEFT
	| KEY_ID
	| CODE
	| THUMP_SOUND
	| LAST_UPDATE_HOURS
	| BUILD_MATERIALS;

/// A player-built object (wall, door, container, floor).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlayerBuilt {
	/// Yes or no properties.
	pub traits: PlayerBuiltTraits,
	/// Maximum health.
	pub max_health: Option<i32>,
	/// Health.
	pub health: Option<i32>,
	/// Sprite id when closed.
	pub closed_sprite: Option<i32>,
	/// Sprite id when open.
	pub open_sprite: Option<i32>,
	/// Damage from thumping.
	pub thump_damage: Option<i32>,
	/// Crossing speed.
	pub cross_speed: Option<f32>,
	/// A Lua table saved with the object.
	pub lua_table: Option<LuaTable>,
	/// The object's mod data.
	pub mod_data: Option<LuaTable>,
	/// Life of the light.
	pub light_life: Option<i32>,
	/// Radius of the light.
	pub light_radius: Option<i32>,
	/// Light x position.
	pub light_x: Option<i32>,
	/// Light y position.
	pub light_y: Option<i32>,
	/// Registry id of the light's fuel item.
	pub light_fuel_item: Option<i16>,
	/// Change of life per update.
	pub life_delta: Option<f32>,
	/// Life left.
	pub life_left: Option<f32>,
	/// Key id.
	pub key_id: Option<i32>,
	/// Lock code.
	pub code: Option<i32>,
	/// Sound when thumped.
	pub thump_sound: Option<SaveString>,
	/// Last update in hours.
	pub last_update_hours: Option<f32>,
	/// Materials used to build it.
	pub build_materials: Option<LuaTable>,
}

impl PlayerBuilt {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let word = reader.i64()? as u64;
		reader.check_flags(
			"player-built flags",
			word,
			PlayerBuiltTraits::ALL | DATA_BITS,
		)?;
		let has = |bit: u64| word & bit != 0;
		Ok(Self {
			traits: PlayerBuiltTraits(word & PlayerBuiltTraits::ALL),
			max_health: read_when(has(MAX_HEALTH), || reader.i32())?,
			health: read_when(has(HEALTH), || reader.i32())?,
			closed_sprite: read_when(has(CLOSED_SPRITE), || reader.i32())?,
			open_sprite: read_when(has(OPEN_SPRITE), || reader.i32())?,
			thump_damage: read_when(has(THUMP_DAMAGE), || reader.i32())?,
			cross_speed: read_when(has(CROSS_SPEED), || reader.f32())?,
			lua_table: read_when(has(LUA_TABLE), || LuaTable::read(reader))?,
			mod_data: read_when(has(MOD_DATA), || LuaTable::read(reader))?,
			light_life: read_when(has(LIGHT_LIFE), || reader.i32())?,
			light_radius: read_when(has(LIGHT_RADIUS), || reader.i32())?,
			light_x: read_when(has(LIGHT_X), || reader.i32())?,
			light_y: read_when(has(LIGHT_Y), || reader.i32())?,
			light_fuel_item: read_when(has(LIGHT_FUEL_ITEM), || reader.i16())?,
			life_delta: read_when(has(LIFE_DELTA), || reader.f32())?,
			life_left: read_when(has(LIFE_LEFT), || reader.f32())?,
			key_id: read_when(has(KEY_ID), || reader.i32())?,
			code: read_when(has(CODE), || reader.i32())?,
			thump_sound: read_when(has(THUMP_SOUND), || reader.text())?,
			last_update_hours: read_when(has(LAST_UPDATE_HOURS), || reader.f32())?,
			build_materials: read_when(has(BUILD_MATERIALS), || LuaTable::read(reader))?,
		})
	}

	fn word(&self) -> u64 {
		let present = [
			(MAX_HEALTH, self.max_health.is_some()),
			(HEALTH, self.health.is_some()),
			(CLOSED_SPRITE, self.closed_sprite.is_some()),
			(OPEN_SPRITE, self.open_sprite.is_some()),
			(THUMP_DAMAGE, self.thump_damage.is_some()),
			(CROSS_SPEED, self.cross_speed.is_some()),
			(LUA_TABLE, self.lua_table.is_some()),
			(MOD_DATA, self.mod_data.is_some()),
			(LIGHT_LIFE, self.light_life.is_some()),
			(LIGHT_RADIUS, self.light_radius.is_some()),
			(LIGHT_X, self.light_x.is_some()),
			(LIGHT_Y, self.light_y.is_some()),
			(LIGHT_FUEL_ITEM, self.light_fuel_item.is_some()),
			(LIFE_DELTA, self.life_delta.is_some()),
			(LIFE_LEFT, self.life_left.is_some()),
			(KEY_ID, self.key_id.is_some()),
			(CODE, self.code.is_some()),
			(THUMP_SOUND, self.thump_sound.is_some()),
			(LAST_UPDATE_HOURS, self.last_update_hours.is_some()),
			(BUILD_MATERIALS, self.build_materials.is_some()),
		];
		crate::writer::flag_word(&present) | (self.traits.0 & PlayerBuiltTraits::ALL)
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i64(self.word() as i64);
		for value in [
			self.max_health,
			self.health,
			self.closed_sprite,
			self.open_sprite,
			self.thump_damage,
		]
		.into_iter()
		.flatten()
		{
			writer.i32(value);
		}
		if let Some(speed) = self.cross_speed {
			writer.f32(speed);
		}
		for table in [&self.lua_table, &self.mod_data].into_iter().flatten() {
			table.write(writer)?;
		}
		for value in [
			self.light_life,
			self.light_radius,
			self.light_x,
			self.light_y,
		]
		.into_iter()
		.flatten()
		{
			writer.i32(value);
		}
		if let Some(fuel) = self.light_fuel_item {
			writer.i16(fuel);
		}
		for value in [self.life_delta, self.life_left].into_iter().flatten() {
			writer.f32(value);
		}
		for value in [self.key_id, self.code].into_iter().flatten() {
			writer.i32(value);
		}
		if let Some(sound) = &self.thump_sound {
			writer.text(sound)?;
		}
		if let Some(hours) = self.last_update_hours {
			writer.f32(hours);
		}
		if let Some(materials) = &self.build_materials {
			materials.write(writer)?;
		}
		Ok(())
	}
}
