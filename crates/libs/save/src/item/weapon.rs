//! What a weapon adds to the common item record (spec save.items.record.001, I9).

use crate::error::SaveResult;
use crate::item::{Item, ItemKindSource};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i8, flag_word};

const MAX_RANGE: u64 = 1;
const MIN_RANGE: u64 = 1 << 1;
const CLIP_SIZE: u64 = 1 << 2;
const MIN_DAMAGE: u64 = 1 << 3;
const MAX_DAMAGE: u64 = 1 << 4;
const RECOIL_DELAY: u64 = 1 << 5;
const AIMING_TIME: u64 = 1 << 6;
const RELOAD_TIME: u64 = 1 << 7;
const HIT_CHANCE: u64 = 1 << 8;
const MIN_ANGLE: u64 = 1 << 9;
const ATTACHMENTS: u64 = 1 << 10;
const FIRE_MODE: u64 = 1 << 11;
const CYCLIC_RATE_MULTIPLIER: u64 = 1 << 12;
const EXPLOSION_TIMER: u64 = 1 << 16;
const MAX_ANGLE: u64 = 1 << 17;
const BLOOD_LEVEL: u64 = 1 << 18;
const MAGAZINE_INSERTED: u64 = 1 << 19;
const ROUND_CHAMBERED: u64 = 1 << 20;
const JAMMED: u64 = 1 << 21;
const WEAPON_SPRITE: u64 = 1 << 22;
const MIN_SIGHT_RANGE: u64 = 1 << 23;
const MAX_SIGHT_RANGE: u64 = 1 << 24;
/// Bits 13 to 15 carry no field in this build.
const LISTED_BITS: u64 = 0x1FF_FFFF & !(0x7 << 13);

/// A weapon's own state. Absent options mean the item script's value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Weapon {
	/// Maximum range.
	pub max_range: Option<f32>,
	/// Minimum range (ranged weapons).
	pub min_range: Option<f32>,
	/// Magazine size.
	pub clip_size: Option<i32>,
	/// Minimum damage.
	pub min_damage: Option<f32>,
	/// Maximum damage.
	pub max_damage: Option<f32>,
	/// Recoil delay.
	pub recoil_delay: Option<i32>,
	/// Aiming time.
	pub aiming_time: Option<i32>,
	/// Reload time.
	pub reload_time: Option<i32>,
	/// Hit chance.
	pub hit_chance: Option<i32>,
	/// Minimum angle.
	pub min_angle: Option<f32>,
	/// Attached weapon parts, saved as unsized item bodies.
	pub attachments: Option<Vec<Item>>,
	/// Fire mode name.
	pub fire_mode: Option<SaveString>,
	/// Cyclic rate multiplier.
	pub cyclic_rate_multiplier: Option<f32>,
	/// Explosion timer.
	pub explosion_timer: Option<i32>,
	/// Maximum angle.
	pub max_angle: Option<f32>,
	/// Blood level.
	pub blood_level: Option<f32>,
	/// A magazine is inserted.
	pub magazine_inserted: bool,
	/// A round is chambered.
	pub round_chambered: bool,
	/// The weapon is jammed.
	pub jammed: bool,
	/// Weapon sprite name.
	pub weapon_sprite: Option<SaveString>,
	/// Minimum sight range.
	pub min_sight_range: Option<f32>,
	/// Maximum sight range.
	pub max_sight_range: Option<f32>,
}

impl Weapon {
	/// Reads the weapon extras: a u32 word that is always written, then its fields.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let word = reader.u32()? as u64;
		reader.check_flags("weapon word", word, LISTED_BITS)?;
		let has = |bit: u64| word & bit != 0;
		Ok(Self {
			max_range: read_when(has(MAX_RANGE), || reader.f32())?,
			min_range: read_when(has(MIN_RANGE), || reader.f32())?,
			clip_size: read_when(has(CLIP_SIZE), || reader.i32())?,
			min_damage: read_when(has(MIN_DAMAGE), || reader.f32())?,
			max_damage: read_when(has(MAX_DAMAGE), || reader.f32())?,
			recoil_delay: read_when(has(RECOIL_DELAY), || reader.i32())?,
			aiming_time: read_when(has(AIMING_TIME), || reader.i32())?,
			reload_time: read_when(has(RELOAD_TIME), || reader.i32())?,
			hit_chance: read_when(has(HIT_CHANCE), || reader.i32())?,
			min_angle: read_when(has(MIN_ANGLE), || reader.f32())?,
			attachments: read_when(has(ATTACHMENTS), || {
				let count = reader.i8()?.max(0) as usize;
				reader.list(count, |r| Item::read_unsized(r, kinds))
			})?,
			fire_mode: read_when(has(FIRE_MODE), || reader.text())?,
			cyclic_rate_multiplier: read_when(has(CYCLIC_RATE_MULTIPLIER), || reader.f32())?,
			explosion_timer: read_when(has(EXPLOSION_TIMER), || reader.i32())?,
			max_angle: read_when(has(MAX_ANGLE), || reader.f32())?,
			blood_level: read_when(has(BLOOD_LEVEL), || reader.f32())?,
			magazine_inserted: has(MAGAZINE_INSERTED),
			round_chambered: has(ROUND_CHAMBERED),
			jammed: has(JAMMED),
			weapon_sprite: read_when(has(WEAPON_SPRITE), || reader.text())?,
			min_sight_range: read_when(has(MIN_SIGHT_RANGE), || reader.f32())?,
			max_sight_range: read_when(has(MAX_SIGHT_RANGE), || reader.f32())?,
		})
	}

	fn word(&self) -> u32 {
		flag_word(&[
			(MAX_RANGE, self.max_range.is_some()),
			(MIN_RANGE, self.min_range.is_some()),
			(CLIP_SIZE, self.clip_size.is_some()),
			(MIN_DAMAGE, self.min_damage.is_some()),
			(MAX_DAMAGE, self.max_damage.is_some()),
			(RECOIL_DELAY, self.recoil_delay.is_some()),
			(AIMING_TIME, self.aiming_time.is_some()),
			(RELOAD_TIME, self.reload_time.is_some()),
			(HIT_CHANCE, self.hit_chance.is_some()),
			(MIN_ANGLE, self.min_angle.is_some()),
			(ATTACHMENTS, self.attachments.is_some()),
			(FIRE_MODE, self.fire_mode.is_some()),
			(
				CYCLIC_RATE_MULTIPLIER,
				self.cyclic_rate_multiplier.is_some(),
			),
			(EXPLOSION_TIMER, self.explosion_timer.is_some()),
			(MAX_ANGLE, self.max_angle.is_some()),
			(BLOOD_LEVEL, self.blood_level.is_some()),
			(MAGAZINE_INSERTED, self.magazine_inserted),
			(ROUND_CHAMBERED, self.round_chambered),
			(JAMMED, self.jammed),
			(WEAPON_SPRITE, self.weapon_sprite.is_some()),
			(MIN_SIGHT_RANGE, self.min_sight_range.is_some()),
			(MAX_SIGHT_RANGE, self.max_sight_range.is_some()),
		]) as u32
	}

	/// Writes the weapon extras.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u32(self.word());
		for value in [self.max_range, self.min_range].into_iter().flatten() {
			writer.f32(value);
		}
		if let Some(size) = self.clip_size {
			writer.i32(size);
		}
		for value in [self.min_damage, self.max_damage].into_iter().flatten() {
			writer.f32(value);
		}
		for value in [
			self.recoil_delay,
			self.aiming_time,
			self.reload_time,
			self.hit_chance,
		]
		.into_iter()
		.flatten()
		{
			writer.i32(value);
		}
		if let Some(angle) = self.min_angle {
			writer.f32(angle);
		}
		if let Some(parts) = &self.attachments {
			writer.i8(count_i8(parts.len(), "weapon attachments")?);
			for part in parts {
				part.write_unsized(writer)?;
			}
		}
		if let Some(mode) = &self.fire_mode {
			writer.text(mode)?;
		}
		self.write_late_fields(writer)
	}

	fn write_late_fields(&self, writer: &mut Writer) -> SaveResult<()> {
		if let Some(rate) = self.cyclic_rate_multiplier {
			writer.f32(rate);
		}
		if let Some(timer) = self.explosion_timer {
			writer.i32(timer);
		}
		for value in [self.max_angle, self.blood_level].into_iter().flatten() {
			writer.f32(value);
		}
		if let Some(sprite) = &self.weapon_sprite {
			writer.text(sprite)?;
		}
		for value in [self.min_sight_range, self.max_sight_range]
			.into_iter()
			.flatten()
		{
			writer.f32(value);
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::item::KindTable;

	#[test]
	fn weapon_without_fields_is_a_zero_word() {
		let kinds = KindTable::default();
		let mut reader = Reader::new(&[0, 0, 0, 0]);
		let weapon = Weapon::read(&mut reader, &kinds).unwrap();
		assert_eq!(weapon, Weapon::default());
		let mut writer = Writer::new();
		weapon.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), &[0, 0, 0, 0]);
	}

	#[test]
	fn ranges_and_states_round_trip() {
		let weapon = Weapon {
			max_range: Some(2.0),
			clip_size: Some(10),
			recoil_delay: Some(5),
			fire_mode: Some("Single".into()),
			max_sight_range: Some(9.0),
			jammed: true,
			..Default::default()
		};
		let mut writer = Writer::new();
		weapon.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let kinds = KindTable::default();
		let mut reader = Reader::new(&bytes);
		assert_eq!(Weapon::read(&mut reader, &kinds).unwrap(), weapon);
		reader.expect_end().unwrap();
	}

	#[test]
	fn bits_between_the_listed_ones_are_refused() {
		let kinds = KindTable::default();
		let word = (1u32 << 13).to_be_bytes();
		assert!(Weapon::read(&mut Reader::new(&word), &kinds).is_err());
	}
}
