//! The fields only a player has: nutrition, chat tag, admin flags, vehicle seat, fitness and craft
//! history (spec save.player.tail.001, D14 to D16).

use crate::error::SaveResult;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, flag_word};

/// What the player has eaten, as body composition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerNutrition {
	/// Calories.
	pub calories: f32,
	/// Proteins.
	pub proteins: f32,
	/// Lipids.
	pub lipids: f32,
	/// Carbohydrates.
	pub carbohydrates: f32,
	/// Body weight.
	pub weight: f32,
}

/// The chat tag shown next to a player's name.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatTag {
	/// All chat is muted.
	pub all_chat_muted: bool,
	/// The tag text.
	pub prefix: SaveString,
	/// The tag colour (red, green, blue).
	pub colour: [f32; 3],
	/// The name shown.
	pub display_name: SaveString,
	/// Show the tag.
	pub show_tag: bool,
	/// Faction player-versus-player is on.
	pub faction_pvp: bool,
	/// Drinks automatically.
	pub auto_drink: bool,
}

const GOD_MODE: u64 = 1;
const GHOST: u64 = 1 << 1;
const INVISIBLE: u64 = 1 << 2;
const NO_CLIP: u64 = 1 << 3;
const SHOW_ADMIN_TAG: u64 = 1 << 4;
const HEARS_ALL: u64 = 1 << 5;
const ADMIN_FLAG_BITS: u64 = 0x3F;

/// The admin powers a player has switched on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AdminFlags {
	/// Cannot be hurt.
	pub god_mode: bool,
	/// Ghost.
	pub ghost: bool,
	/// Invisible.
	pub invisible: bool,
	/// Walks through walls.
	pub no_clip: bool,
	/// Shows the admin tag.
	pub show_admin_tag: bool,
	/// Hears all chat.
	pub hears_all: bool,
}

impl AdminFlags {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		let flags = reader.u8()? as u64;
		reader.check_flags("player admin flags", flags, ADMIN_FLAG_BITS)?;
		Ok(Self {
			god_mode: flags & GOD_MODE != 0,
			ghost: flags & GHOST != 0,
			invisible: flags & INVISIBLE != 0,
			no_clip: flags & NO_CLIP != 0,
			show_admin_tag: flags & SHOW_ADMIN_TAG != 0,
			hears_all: flags & HEARS_ALL != 0,
		})
	}

	fn write(&self, writer: &mut Writer) {
		writer.u8(flag_word(&[
			(GOD_MODE, self.god_mode),
			(GHOST, self.ghost),
			(INVISIBLE, self.invisible),
			(NO_CLIP, self.no_clip),
			(SHOW_ADMIN_TAG, self.show_admin_tag),
			(HEARS_ALL, self.hears_all),
		]) as u8);
	}
}

/// Where the player sits when saved inside a vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VehicleSeat {
	/// Vehicle x.
	pub x: f32,
	/// Vehicle y.
	pub y: f32,
	/// Seat index.
	pub seat: u8,
	/// The engine is running.
	pub engine_running: bool,
}

/// A vehicle item the player worked on and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MechanicsItem {
	/// The item's id.
	pub item_id: i64,
	/// The time.
	pub time: i64,
}

/// A named exercise statistic of one kind of value.
#[derive(Debug, Clone, PartialEq)]
pub struct Named<T> {
	/// The exercise or body part.
	pub name: SaveString,
	/// The value.
	pub value: T,
}

/// The five fitness lists (spec D15). All were empty in every golden row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FitnessLists {
	/// Stiffness increase per exercise.
	pub stiffness_increase: Vec<Named<f32>>,
	/// Stiffness timer per exercise.
	pub stiffness_timer: Vec<Named<i32>>,
	/// Regularity per exercise.
	pub regularity: Vec<Named<f32>>,
	/// Body parts to stiffen.
	pub body_parts_to_stiffen: Vec<SaveString>,
	/// Execution timer per exercise.
	pub execution_timer: Vec<Named<i64>>,
}

/// How often a recipe was crafted. The key is stored as UTF-16 code units.
#[derive(Debug, Clone, PartialEq)]
pub struct CraftHistoryEntry {
	/// The recipe key as UTF-16 code units.
	pub key: Vec<u16>,
	/// How many times it was crafted.
	pub count: i32,
	/// The time of the last craft.
	pub last_craft_time: f64,
}

/// Everything after the shared fields of a player, in file order (D14 to D16).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerOnly {
	/// Hours survived.
	pub hours_survived: f64,
	/// Zombies killed.
	pub zombie_kills: i32,
	/// The clothes worn, by position in the inventory.
	pub worn: Vec<crate::character::WornItem>,
	/// Primary hand item, by position in the saved item order.
	pub primary_hand_index: i16,
	/// Secondary hand item, by position in the saved item order.
	pub secondary_hand_index: i16,
	/// Survivors killed.
	pub survivor_kills: i32,
	/// Nutrition.
	pub nutrition: PlayerNutrition,
	/// Chat tag settings.
	pub chat_tag: ChatTag,
	/// Admin powers.
	pub admin_flags: AdminFlags,
	/// The vehicle seat, if inside a vehicle.
	pub vehicle_seat: Option<VehicleSeat>,
	/// Mechanics items.
	pub mechanics_items: Vec<MechanicsItem>,
	/// Fitness lists.
	pub fitness: FitnessLists,
	/// Registry ids of books already read.
	pub already_read_books: Vec<i16>,
	/// Guids of the known media lines.
	pub known_media_lines: Vec<SaveString>,
	/// Voice type.
	pub voice_type: u8,
	/// Craft history.
	pub craft_history: Vec<CraftHistoryEntry>,
}

impl PlayerOnly {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let hours_survived = reader.f64()?;
		let zombie_kills = reader.i32()?;
		let worn = crate::character::WornItem::read_list(reader)?;
		let primary_hand_index = reader.i16()?;
		let secondary_hand_index = reader.i16()?;
		let survivor_kills = reader.i32()?;
		let [calories, proteins, lipids, carbohydrates, weight] = reader.f32_array()?;
		let nutrition = PlayerNutrition {
			calories,
			proteins,
			lipids,
			carbohydrates,
			weight,
		};
		let chat_tag = ChatTag::read(reader)?;
		let admin_flags = AdminFlags::read(reader)?;
		let vehicle_seat = read_when(reader.flag()?, || {
			Ok(VehicleSeat {
				x: reader.f32()?,
				y: reader.f32()?,
				seat: reader.u8()?,
				engine_running: reader.flag()?,
			})
		})?;
		let mechanics_items = reader.list_i32("mechanics item count", |r| {
			Ok(MechanicsItem {
				item_id: r.i64()?,
				time: r.i64()?,
			})
		})?;
		Ok(Self {
			hours_survived,
			zombie_kills,
			worn,
			primary_hand_index,
			secondary_hand_index,
			survivor_kills,
			nutrition,
			chat_tag,
			admin_flags,
			vehicle_seat,
			mechanics_items,
			fitness: FitnessLists::read(reader)?,
			already_read_books: reader.list_i16(|r| r.i16())?,
			known_media_lines: reader.list_i16(|r| r.text())?,
			voice_type: reader.u8()?,
			craft_history: reader.list_i32("craft history count", CraftHistoryEntry::read)?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.f64(self.hours_survived);
		writer.i32(self.zombie_kills);
		crate::character::WornItem::write_list(writer, &self.worn, "worn items")?;
		writer.i16(self.primary_hand_index);
		writer.i16(self.secondary_hand_index);
		writer.i32(self.survivor_kills);
		let n = &self.nutrition;
		writer.f32_array(&[n.calories, n.proteins, n.lipids, n.carbohydrates, n.weight]);
		self.chat_tag.write(writer)?;
		self.admin_flags.write(writer);
		writer.optional(self.vehicle_seat, |w, seat| {
			w.f32(seat.x);
			w.f32(seat.y);
			w.u8(seat.seat);
			w.flag(seat.engine_running);
		});
		writer.list_i32(&self.mechanics_items, "mechanics items", |w, item| {
			w.i64(item.item_id);
			w.i64(item.time);
			Ok(())
		})?;
		self.fitness.write(writer)?;
		writer.values_i16(&self.already_read_books, "books already read", Writer::i16)?;
		writer.list_i16(&self.known_media_lines, "known media lines", |w, line| {
			w.text(line)
		})?;
		writer.u8(self.voice_type);
		writer.list_i32(&self.craft_history, "craft history", |w, entry| {
			entry.write(w)
		})
	}
}

impl ChatTag {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			all_chat_muted: reader.flag()?,
			prefix: reader.text()?,
			colour: reader.f32_array()?,
			display_name: reader.text()?,
			show_tag: reader.flag()?,
			faction_pvp: reader.flag()?,
			auto_drink: reader.flag()?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.flag(self.all_chat_muted);
		writer.text(&self.prefix)?;
		writer.f32_array(&self.colour);
		writer.text(&self.display_name)?;
		writer.flag(self.show_tag);
		writer.flag(self.faction_pvp);
		writer.flag(self.auto_drink);
		Ok(())
	}
}

fn read_named<'a, T>(
	reader: &mut Reader<'a>,
	what: &'static str,
	read_value: fn(&mut Reader<'a>) -> SaveResult<T>,
) -> SaveResult<Vec<Named<T>>> {
	reader.list_i32(what, |r| {
		Ok(Named {
			name: r.text()?,
			value: read_value(r)?,
		})
	})
}

fn write_named<T: Copy>(
	writer: &mut Writer,
	entries: &[Named<T>],
	what: &'static str,
	write_value: fn(&mut Writer, T),
) -> SaveResult<()> {
	writer.list_i32(entries, what, |w, entry| {
		w.text(&entry.name)?;
		write_value(w, entry.value);
		Ok(())
	})
}

impl FitnessLists {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			stiffness_increase: read_named(reader, "stiffness increase count", Reader::f32)?,
			stiffness_timer: read_named(reader, "stiffness timer count", Reader::i32)?,
			regularity: read_named(reader, "regularity count", Reader::f32)?,
			body_parts_to_stiffen: reader.list_i32("body parts to stiffen count", |r| r.text())?,
			execution_timer: read_named(reader, "execution timer count", Reader::i64)?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		write_named(
			writer,
			&self.stiffness_increase,
			"stiffness increase",
			Writer::f32,
		)?;
		write_named(
			writer,
			&self.stiffness_timer,
			"stiffness timer",
			Writer::i32,
		)?;
		write_named(writer, &self.regularity, "regularity", Writer::f32)?;
		writer.list_i32(
			&self.body_parts_to_stiffen,
			"body parts to stiffen",
			|w, p| w.text(p),
		)?;
		write_named(
			writer,
			&self.execution_timer,
			"execution timer",
			Writer::i64,
		)
	}
}

impl CraftHistoryEntry {
	fn read(reader: &mut Reader) -> SaveResult<Self> {
		let key_length = reader.length_i32("craft history key length")?;
		Ok(Self {
			key: reader.list(key_length, |r| r.u16())?,
			count: reader.i32()?,
			last_craft_time: reader.f64()?,
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.values_i32(&self.key, "craft history key", Writer::u16)?;
		writer.i32(self.count);
		writer.f64(self.last_craft_time);
		Ok(())
	}
}
