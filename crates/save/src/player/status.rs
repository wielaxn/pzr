//! Medicine effects, cheat flags and reading records of a player
//! (spec save.player.tail.001, D11 to D13).

use crate::error::SaveResult;
use crate::reader::Reader;
use crate::save_string::SaveString;
use crate::writer::Writer;

/// Positions of the items in the hands, in the inventory's item order (-1 for none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldItems {
	/// The primary hand.
	pub primary: i32,
	/// The secondary hand.
	pub secondary: i32,
}

/// Medicine and burning state.
#[derive(Debug, Clone, PartialEq)]
pub struct Effects {
	/// On fire.
	pub on_fire: bool,
	/// Depression effect.
	pub depression_effect: f32,
	/// Depression first take time.
	pub depression_first_take_time: f32,
	/// Beta blocker effect.
	pub beta_blocker_effect: f32,
	/// Beta blocker delta.
	pub beta_blocker_delta: f32,
	/// Painkiller effect.
	pub pain_killer_effect: f32,
	/// Painkiller delta.
	pub pain_killer_delta: f32,
	/// Sleeping tablet effect.
	pub sleeping_tablet_effect: f32,
	/// Sleeping tablet delta.
	pub sleeping_tablet_delta: f32,
}

/// A book and how many pages of it were read.
#[derive(Debug, Clone, PartialEq)]
pub struct BookProgress {
	/// The book's full item type.
	pub full_type: SaveString,
	/// Pages read.
	pub pages: i32,
}

/// One of the 15 cheat flags, in file order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheatFlag {
	/// Unlimited carry weight.
	UnlimitedCarry,
	/// Build anything.
	Build,
	/// Health cheat.
	Health,
	/// Mechanics cheat.
	Mechanics,
	/// Move any furniture.
	Movables,
	/// Farming cheat.
	Farming,
	/// Fishing cheat.
	Fishing,
	/// Brush tool.
	BrushTool,
	/// Fast movement.
	FastMove,
	/// Timed actions finish at once.
	TimedActionsInstant,
	/// Endurance never drops.
	UnlimitedEndurance,
	/// Ammunition never runs out.
	UnlimitedAmmo,
	/// Knows every recipe.
	KnowAllRecipes,
	/// Sneaking cheat.
	Sneaking,
	/// Death drags a victim down.
	DeathDragsDown,
}

/// How many cheat flags are saved.
pub const CHEAT_FLAG_COUNT: usize = 15;

/// The cheat flags of a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CheatFlags {
	flags: [bool; CHEAT_FLAG_COUNT],
}

impl CheatFlags {
	/// Whether a flag is on.
	pub fn get(&self, flag: CheatFlag) -> bool {
		self.flags[flag as usize]
	}

	/// Turns a flag on or off.
	pub fn set(&mut self, flag: CheatFlag, on: bool) {
		self.flags[flag as usize] = on;
	}

	fn read(reader: &mut Reader) -> SaveResult<Self> {
		let mut flags = [false; CHEAT_FLAG_COUNT];
		for flag in &mut flags {
			*flag = reader.flag()?;
		}
		Ok(Self { flags })
	}

	fn write(&self, writer: &mut Writer) {
		self.flags.iter().for_each(|&flag| writer.flag(flag));
	}
}

/// A piece of literature read on a day.
#[derive(Debug, Clone, PartialEq)]
pub struct LiteratureRead {
	/// The literature's name.
	pub name: SaveString,
	/// The day it was read.
	pub day: i32,
}

/// Cheat flags and what a player has read.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadingAndCheats {
	/// The 15 cheat flags.
	pub cheat_flags: CheatFlags,
	/// Literature read, with the day.
	pub literature: Vec<LiteratureRead>,
	/// Print media read.
	pub print_media: Vec<SaveString>,
	/// Wall-clock time of the last animal petting.
	pub last_animal_pet: i64,
	/// The cheat ids.
	pub cheats: Vec<u8>,
}

impl HeldItems {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			primary: reader.i32()?,
			secondary: reader.i32()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.i32(self.primary);
		writer.i32(self.secondary);
	}
}

impl Effects {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let on_fire = reader.flag()?;
		let [
			depression_effect,
			depression_first_take_time,
			beta_blocker_effect,
			beta_blocker_delta,
			pain_killer_effect,
			pain_killer_delta,
			sleeping_tablet_effect,
			sleeping_tablet_delta,
		] = reader.f32_array()?;
		Ok(Self {
			on_fire,
			depression_effect,
			depression_first_take_time,
			beta_blocker_effect,
			beta_blocker_delta,
			pain_killer_effect,
			pain_killer_delta,
			sleeping_tablet_effect,
			sleeping_tablet_delta,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) {
		writer.flag(self.on_fire);
		writer.f32_array(&[
			self.depression_effect,
			self.depression_first_take_time,
			self.beta_blocker_effect,
			self.beta_blocker_delta,
			self.pain_killer_effect,
			self.pain_killer_delta,
			self.sleeping_tablet_effect,
			self.sleeping_tablet_delta,
		]);
	}
}

impl BookProgress {
	pub(super) fn read_list(reader: &mut Reader) -> SaveResult<Vec<Self>> {
		reader.list_i32("book count", |r| {
			Ok(Self {
				full_type: r.text()?,
				pages: r.i32()?,
			})
		})
	}

	pub(super) fn write_list(writer: &mut Writer, books: &[Self]) -> SaveResult<()> {
		writer.list_i32(books, "books read", |w, book| {
			w.text(&book.full_type)?;
			w.i32(book.pages);
			Ok(())
		})
	}
}

impl ReadingAndCheats {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let cheat_flags = CheatFlags::read(reader)?;
		let literature = reader.list_i32("read literature count", |r| {
			Ok(LiteratureRead {
				name: r.text()?,
				day: r.i32()?,
			})
		})?;
		let print_media = reader.list_i32("read print media count", |r| r.text())?;
		let last_animal_pet = reader.i64()?;
		let cheats = reader.list_i32("cheat count", |r| r.u8())?;
		Ok(Self {
			cheat_flags,
			literature,
			print_media,
			last_animal_pet,
			cheats,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		self.cheat_flags.write(writer);
		writer.list_i32(&self.literature, "read literature", |w, read| {
			w.text(&read.name)?;
			w.i32(read.day);
			Ok(())
		})?;
		writer.list_i32(&self.print_media, "read print media", |w, name| {
			w.text(name)
		})?;
		writer.i64(self.last_animal_pet);
		writer.values_i32(&self.cheats, "cheats", Writer::u8)
	}
}
