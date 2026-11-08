//! Extras of doors, windows, curtains, trees, light switches and other fixtures
//! (spec save.chunks.objects.001, C9b).

use crate::error::SaveResult;
use crate::item::LightFixture;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32, flag_word};

/// A curtain.
#[derive(Debug, Clone, PartialEq)]
pub struct Curtain {
	/// Drawn open.
	pub open: bool,
	/// Faces north.
	pub north: bool,
	/// Health.
	pub health: i32,
	/// Barricade strength.
	pub barricade_strength: i32,
	/// Sprite id of the other state.
	pub other_state_sprite: i32,
}

impl Curtain {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			open: reader.flag()?,
			north: reader.flag()?,
			health: reader.i32()?,
			barricade_strength: reader.i32()?,
			other_state_sprite: reader.i32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.open);
		writer.flag(self.north);
		writer.i32(self.health);
		writer.i32(self.barricade_strength);
		writer.i32(self.other_state_sprite);
	}
}

const CURTAIN_PRESENT: u64 = 1;
const CURTAIN_OPEN: u64 = 1 << 1;
const CURTAIN_INSIDE: u64 = 1 << 2;

/// A door.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
	/// Open.
	pub open: bool,
	/// Locked.
	pub locked: bool,
	/// Faces north.
	pub north: bool,
	/// Health.
	pub health: i32,
	/// Maximum health.
	pub max_health: i32,
	/// Sprite id when closed.
	pub closed_sprite: i32,
	/// Sprite id when open.
	pub open_sprite: i32,
	/// Key id.
	pub key_id: i32,
	/// Locked by a key.
	pub locked_by_key: bool,
	/// A curtain hangs on it.
	pub has_curtain: bool,
	/// The curtain is open.
	pub curtain_open: bool,
	/// The curtain is on the inside.
	pub curtain_inside: bool,
}

impl Door {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let open = reader.flag()?;
		let locked = reader.flag()?;
		let north = reader.flag()?;
		let health = reader.i32()?;
		let max_health = reader.i32()?;
		let closed_sprite = reader.i32()?;
		let open_sprite = reader.i32()?;
		let key_id = reader.i32()?;
		let locked_by_key = reader.flag()?;
		let curtain = reader.u8()? as u64;
		reader.check_flags(
			"door curtain",
			curtain,
			CURTAIN_PRESENT | CURTAIN_OPEN | CURTAIN_INSIDE,
		)?;
		Ok(Self {
			open,
			locked,
			north,
			health,
			max_health,
			closed_sprite,
			open_sprite,
			key_id,
			locked_by_key,
			has_curtain: curtain & CURTAIN_PRESENT != 0,
			curtain_open: curtain & CURTAIN_OPEN != 0,
			curtain_inside: curtain & CURTAIN_INSIDE != 0,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.open);
		writer.flag(self.locked);
		writer.flag(self.north);
		for value in [
			self.health,
			self.max_health,
			self.closed_sprite,
			self.open_sprite,
			self.key_id,
		] {
			writer.i32(value);
		}
		writer.flag(self.locked_by_key);
		writer.u8(flag_word(&[
			(CURTAIN_PRESENT, self.has_curtain),
			(CURTAIN_OPEN, self.curtain_open),
			(CURTAIN_INSIDE, self.curtain_inside),
		]) as u8);
	}
}

/// A window.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
	/// Open.
	pub open: bool,
	/// Faces north.
	pub north: bool,
	/// Health.
	pub health: i32,
	/// Locked.
	pub locked: bool,
	/// Permanently locked.
	pub permanently_locked: bool,
	/// Smashed.
	pub destroyed: bool,
	/// The glass has been removed.
	pub glass_removed: bool,
	/// Sprite id when open.
	pub open_sprite: Option<i32>,
	/// Sprite id when closed.
	pub closed_sprite: Option<i32>,
	/// Sprite id when smashed.
	pub smashed_sprite: Option<i32>,
	/// Sprite id when the glass is removed.
	pub glass_removed_sprite: Option<i32>,
	/// Maximum health.
	pub max_health: i32,
}

impl Window {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			open: reader.flag()?,
			north: reader.flag()?,
			health: reader.i32()?,
			locked: reader.flag()?,
			permanently_locked: reader.flag()?,
			destroyed: reader.flag()?,
			glass_removed: reader.flag()?,
			open_sprite: read_optional_sprite(reader)?,
			closed_sprite: read_optional_sprite(reader)?,
			smashed_sprite: read_optional_sprite(reader)?,
			glass_removed_sprite: read_optional_sprite(reader)?,
			max_health: reader.i32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.open);
		writer.flag(self.north);
		writer.i32(self.health);
		writer.flag(self.locked);
		writer.flag(self.permanently_locked);
		writer.flag(self.destroyed);
		writer.flag(self.glass_removed);
		for sprite in [
			self.open_sprite,
			self.closed_sprite,
			self.smashed_sprite,
			self.glass_removed_sprite,
		] {
			write_optional_sprite(writer, sprite);
		}
		writer.i32(self.max_health);
	}
}

/// A presence byte, then an i32 sprite id.
pub(super) fn read_optional_sprite(reader: &mut Reader) -> SaveResult<Option<i32>> {
	let present = reader.flag()?;
	read_when(present, || reader.i32())
}

/// Writes a presence byte, then the sprite id if present.
pub(super) fn write_optional_sprite(writer: &mut Writer, sprite: Option<i32>) {
	writer.flag(sprite.is_some());
	if let Some(sprite) = sprite {
		writer.i32(sprite);
	}
}

/// A tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
	/// How many logs it yields.
	pub log_yield: i8,
	/// Damage divided by ten.
	pub damage_tenths: i8,
}

/// A light switch.
#[derive(Debug, Clone, PartialEq)]
pub struct LightSwitch {
	/// It lights its room.
	pub lights_room: bool,
	/// The room id.
	pub room_id: i64,
	/// Switched on.
	pub on: bool,
	/// Battery, bulb and light colour, if the switch can be modified.
	pub fixture: Option<LightFixture>,
	/// Last minute stamp.
	pub last_minute_stamp: i64,
	/// Minutes the bulb has burned.
	pub bulb_burn_minutes: i32,
}

impl LightSwitch {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let lights_room = reader.flag()?;
		let room_id = reader.i64()?;
		let on = reader.flag()?;
		let can_be_modified = reader.flag()?;
		Ok(Self {
			lights_room,
			room_id,
			on,
			fixture: read_when(can_be_modified, || LightFixture::read(reader))?,
			last_minute_stamp: reader.i64()?,
			bulb_burn_minutes: reader.i32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.flag(self.lights_room);
		writer.i64(self.room_id);
		writer.flag(self.on);
		writer.flag(self.fixture.is_some());
		if let Some(fixture) = &self.fixture {
			fixture.write(writer)?;
		}
		writer.i64(self.last_minute_stamp);
		writer.i32(self.bulb_burn_minutes);
		Ok(())
	}
}

/// A compost bin.
#[derive(Debug, Clone, PartialEq)]
pub struct CompostBin {
	/// Compost amount.
	pub compost: f32,
	/// Last update.
	pub last_updated: f32,
	/// Health.
	pub health: i32,
	/// Maximum health.
	pub max_health: i32,
}

impl CompostBin {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			compost: reader.f32()?,
			last_updated: reader.f32()?,
			health: reader.i32()?,
			max_health: reader.i32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.f32(self.compost);
		writer.f32(self.last_updated);
		writer.i32(self.health);
		writer.i32(self.max_health);
	}
}

/// How much of one food type a feeding trough holds.
#[derive(Debug, Clone, PartialEq)]
pub struct TroughFood {
	/// Food type.
	pub food_type: SaveString,
	/// Amount.
	pub amount: f32,
}

/// A feeding trough for animals.
#[derive(Debug, Clone, PartialEq)]
pub struct FeedingTrough {
	/// Food held.
	pub foods: Vec<TroughFood>,
	/// Water held.
	pub water: f32,
	/// Position of the linked second square, if linked.
	pub linked: Option<(i32, i32)>,
	/// Faces north.
	pub north: bool,
}

impl FeedingTrough {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let count = reader.length_i32("trough food types")?;
		let foods = reader.list(count, |r| {
			Ok(TroughFood {
				food_type: r.text()?,
				amount: r.f32()?,
			})
		})?;
		let water = reader.f32()?;
		let is_linked = reader.flag()?;
		let linked = read_when(is_linked, || Ok((reader.i32()?, reader.i32()?)))?;
		Ok(Self {
			foods,
			water,
			linked,
			north: reader.flag()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(count_i32(self.foods.len(), "trough foods")?);
		for food in &self.foods {
			writer.text(&food.food_type)?;
			writer.f32(food.amount);
		}
		writer.f32(self.water);
		writer.flag(self.linked.is_some());
		if let Some((x, y)) = self.linked {
			writer.i32(x);
			writer.i32(y);
		}
		writer.flag(self.north);
		Ok(())
	}
}
