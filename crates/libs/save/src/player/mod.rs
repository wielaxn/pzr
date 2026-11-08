//! A player's saved character: the blob of a `players.db` row
//! (spec save.db.players.001, save.player.tail.001, D5 to D16).

mod body_damage;
mod experience;
mod player_only;
mod status;

pub use body_damage::{
	BODY_PART_COUNT, BODY_PART_NAMES, BodyDamage, BodyPart, ColdState, HealingTimers, ThermalNode,
	Thermoregulator, WoundFlags, WoundTimers,
};
pub use experience::{Experience, SkillExperience, SkillLevel, SkillMultiplier};
pub use player_only::{
	AdminFlags, ChatTag, CraftHistoryEntry, FitnessLists, MechanicsItem, Named, PlayerNutrition,
	PlayerOnly, VehicleSeat,
};
pub use status::{
	BookProgress, CHEAT_FLAG_COUNT, CheatFlag, CheatFlags, Effects, HeldItems, LiteratureRead,
	ReadingAndCheats,
};

use crate::character::{HumanVisual, Statistics, SurvivorDescription};
use crate::error::{SaveErrorKind, SaveResult};
use crate::item::{Container, ItemKindSource};
use crate::lua_table::LuaTable;
use crate::reader::{Reader, read_when};
use crate::writer::Writer;

/// The serialise byte of a saved player.
const SERIALISED: u8 = 1;
/// The class id of a player.
const CLASS_PLAYER: u8 = 1;

/// The player's moving-object head: where the character stands.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerHead {
	/// Display offsets (x, y).
	pub display_offsets: [f32; 2],
	/// Position in squares (x, y, z).
	pub position: [f32; 3],
	/// Facing, 0 to 7.
	pub direction: i32,
	/// Mod data.
	pub mod_data: Option<LuaTable>,
}

/// Drinks, medicine and reading: the state between the experience and the cheat flags.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitsAndKnowledge {
	/// Medicine effects and burning.
	pub effects: Effects,
	/// Books and pages read.
	pub books: Vec<BookProgress>,
	/// How much the player reduces infection.
	pub reduce_infection_power: f32,
	/// The recipes known.
	pub known_recipes: Vec<crate::save_string::SaveString>,
	/// The hour last slept.
	pub last_hour_slept: i32,
	/// Time since the last cigarette.
	pub time_since_last_smoke: f32,
	/// Beard growth timer.
	pub beard_growth_timer: f32,
	/// Hair growth timer.
	pub hair_growth_timer: f32,
}

/// A whole player blob.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerRecord {
	/// Position and facing.
	pub head: PlayerHead,
	/// Who the player is.
	pub description: Option<Box<SurvivorDescription>>,
	/// How the player looks.
	pub visual: HumanVisual,
	/// The inventory.
	pub inventory: Container,
	/// Asleep.
	pub asleep: bool,
	/// The hour the player is forced awake.
	pub forced_wake_up_time: f32,
	/// The 24 statistics.
	pub statistics: Statistics,
	/// Wounds, illness and body heat.
	pub body_damage: Box<BodyDamage>,
	/// Traits and skills.
	pub experience: Experience,
	/// The items in the hands.
	pub held_items: HeldItems,
	/// Medicine, reading and recipes.
	pub habits: HabitsAndKnowledge,
	/// Cheat flags and what was read.
	pub reading_and_cheats: ReadingAndCheats,
	/// The player-only part.
	pub player_only: Box<PlayerOnly>,
}

impl PlayerRecord {
	/// Reads a player blob; it must end exactly at the end of the record.
	pub fn decode(bytes: &[u8], kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let mut reader = Reader::new(bytes);
		let player = Self::read(&mut reader, kinds)?;
		reader.expect_end()?;
		Ok(player)
	}

	/// Writes the blob.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		self.write(&mut writer)?;
		Ok(writer.into_bytes())
	}

	fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let head = PlayerHead::read(reader)?;
		let description = read_when(reader.flag()?, || {
			SurvivorDescription::read(reader).map(Box::new)
		})?;
		let visual = HumanVisual::read(reader)?;
		let inventory = Container::read(reader, kinds)?;
		let asleep = reader.flag()?;
		let forced_wake_up_time = reader.f32()?;
		let statistics = Statistics::read(reader)?;
		let body_damage = Box::new(BodyDamage::read(reader)?);
		let experience = Experience::read(reader)?;
		let held_items = HeldItems::read(reader)?;
		let habits = HabitsAndKnowledge::read(reader)?;
		let reading_and_cheats = ReadingAndCheats::read(reader)?;
		Ok(Self {
			head,
			description,
			visual,
			inventory,
			asleep,
			forced_wake_up_time,
			statistics,
			body_damage,
			experience,
			held_items,
			habits,
			reading_and_cheats,
			player_only: Box::new(PlayerOnly::read(reader)?),
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		self.head.write(writer)?;
		writer.flag(self.description.is_some());
		if let Some(description) = &self.description {
			description.write(writer)?;
		}
		self.visual.write(writer)?;
		self.inventory.write(writer)?;
		writer.flag(self.asleep);
		writer.f32(self.forced_wake_up_time);
		self.statistics.write(writer);
		self.body_damage.write(writer)?;
		self.experience.write(writer)?;
		self.held_items.write(writer);
		self.habits.write(writer)?;
		self.reading_and_cheats.write(writer)?;
		self.player_only.write(writer)
	}
}

impl PlayerHead {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		if reader.u8()? != SERIALISED {
			return Err(reader.error(SaveErrorKind::Invalid(
				"saved player that does not serialise",
			)));
		}
		let class_offset = reader.offset();
		let class = reader.u8()?;
		if class != CLASS_PLAYER {
			return Err(crate::error::SaveError::at(
				class_offset,
				SaveErrorKind::UnknownObjectClass(class),
			));
		}
		Ok(Self {
			display_offsets: reader.f32_array()?,
			position: reader.f32_array()?,
			direction: reader.i32()?,
			mod_data: read_when(reader.flag()?, || LuaTable::read(reader))?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(SERIALISED);
		writer.u8(CLASS_PLAYER);
		writer.f32_array(&self.display_offsets);
		writer.f32_array(&self.position);
		writer.i32(self.direction);
		writer.flag(self.mod_data.is_some());
		if let Some(table) = &self.mod_data {
			table.write(writer)?;
		}
		Ok(())
	}
}

impl HabitsAndKnowledge {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			effects: Effects::read(reader)?,
			books: BookProgress::read_list(reader)?,
			reduce_infection_power: reader.f32()?,
			known_recipes: reader.list_i32("known recipe count", |r| r.text())?,
			last_hour_slept: reader.i32()?,
			time_since_last_smoke: reader.f32()?,
			beard_growth_timer: reader.f32()?,
			hair_growth_timer: reader.f32()?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		self.effects.write(writer);
		BookProgress::write_list(writer, &self.books)?;
		writer.f32(self.reduce_infection_power);
		writer.list_i32(&self.known_recipes, "known recipes", |w, name| w.text(name))?;
		writer.i32(self.last_hour_slept);
		writer.f32(self.time_since_last_smoke);
		writer.f32(self.beard_growth_timer);
		writer.f32(self.hair_growth_timer);
		Ok(())
	}
}
