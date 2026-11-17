//! What a Lua object of the sim API stands for, and the table that gives each one a stable name.
//!
//! A character is an entity and Lua names it with the entity store's own handle (generation checked by
//! `Entities::resolve`). Everything else (an item, a container, the statistics of one character, an enum member, the
//! clock, an option) is a [`Target`] in the host's [`ObjectTable`]: the table gives each distinct target one slot, so
//! the same target is always the same Lua object (`==` works, spec V4), and a slot carries a generation so a retired
//! target is a stale handle, never another object.

use std::collections::HashMap;

use pz_actors::ActionId;
use pz_actors::body_parts::BodyPart;
use pz_core::CalendarDate;
use pz_entities::hecs::Entity;
use pz_items::FluidTankId;
use pz_items::fluids::FluidId;
use pz_items::inventory::{BodyId, ContainerId, ItemId};
use pz_lua::HandleBits;

use super::climate_objects::ClimateObject;
use super::enums::EnumValue;
use crate::support::handles::character_bits;

/// The kind code of every handle that names a table slot. The entity kinds use the small codes (0 to 5).
pub const API_OBJECT_KIND: u8 = 200;
/// The slot is in the low half of the raw name and the generation in the high half, as in an entity handle.
const GENERATION_SHIFT: u32 = 32;
/// The generation every slot starts with (zero is never a generation).
const FIRST_GENERATION: u32 = 1;

/// A thing a Lua object stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
	/// A character that is an entity of the world.
	Player(Entity),
	/// A zombie object made in a script and not placed in the world, by the order it was made.
	Zombie(u32),
	Item(ItemId),
	Container(ContainerId),
	Tank(FluidTankId),
	/// The fluid container an item has of its own (a bottle, a bucket).
	ItemFluids(ItemId),
	/// The look (textures and tint) of a piece of clothing.
	ItemVisual(ItemId),
	/// The clothing file a piece of clothing is made from.
	ClothingFile(ItemId),
	Fluid(FluidId),
	/// The views of one character.
	Stats(Entity),
	Moodles(Entity),
	Experience(Entity),
	Traits(Entity),
	Descriptor(Entity),
	BodyDamage(Entity),
	/// The body weight and calories of a character (`getNutrition()`).
	Nutrition(Entity),
	/// The exercise tracking of a character (`getFitness()`).
	Fitness(Entity),
	/// The path-find behaviour of a character (`getPathFindBehavior2()`).
	PathFinding(Entity),
	BodyPart(Entity, BodyPart),
	Enum(EnumValue),
	GameTime,
	/// A part of the climate: the manager, a channel, a colour, the weather period, the moon, a season or a day.
	Climate(ClimateObject),
	/// The clock's calendar object, as the date it was built from.
	Calendar(CalendarDate),
	/// The calendar of the wall clock (`Calendar.getInstance()`), as the milliseconds since 1970-01-01 UTC when it was made.
	WallCalendar(i64),
	SandboxOptions,
	/// A separate sandbox options object made by `SandboxOptions.new()`, by its number in the host's list of copies.
	SandboxCopy(u32),
	/// An option of such a copy: the copy and the position in the option book.
	SandboxCopyOption(u32, u32),
	ServerOptions,
	/// An option of the sandbox or server set, by its position in the host's option book.
	SandboxOption(u32),
	ServerOption(u32),
	CombatConfig,
	Cell,
	World,
	Square(Square),
	/// An object a script made by name (`IsoObject.getNew`), by the order it was made.
	Object(u32),
	SurvivorDescription,
	/// A profession definition, by its position in the client state's definition book.
	Profession(u32),
	/// A trait definition, by its position in the definition book.
	TraitDefinition(u32),
	/// The identifier object of a profession (when the class table has no constant for it), by its position in the book.
	ProfessionType(u32),
	/// A body location of the item registry (`Shoes`), by its position in the host's list of names.
	Location(u32),
	/// The worn list of a character (`getWornItems()`).
	WornList(Entity),
	/// One entry of a character's worn list: the worn item (its location is looked up when asked).
	WornEntry(Entity, ItemId),
	/// The attached list of a character (`getAttachedItems()`).
	AttachedList(Entity),
	/// One entry of a character's attached list: the attached item.
	AttachedEntry(Entity, ItemId),
	/// A dead body lying on a square.
	DeadBody(BodyId),
	/// The world object an item on the floor of a square is (`getWorldItem()`, an entry of `getWorldObjects()`).
	WorldItem(ItemId),
	/// `getSoundManager()`.
	SoundManager,
	/// `getFMODSoundBank()`: the table of voices and footsteps.
	SoundBank,
	/// `getBaseSoundBank()`: the bank that ignores what it is given.
	DummySoundBank,
	/// `getAmbientStreamManager()`.
	AmbientStreamManager,
	/// A sound emitter, by its slot in the sound host.
	SoundEmitter(u32),
	/// A sound a call started, by its sound id.
	Audio(u64),
	/// A sound script, by its position in the sound host's list of names.
	GameSound(u32),
	/// The engine action of a timed action (`LuaTimedActionNew`).
	TimedAction(ActionId),
}

/// A square of the cell, by its coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Square {
	pub x: i32,
	pub y: i32,
	pub z: i32,
}

/// One slot of the table.
struct Slot {
	target: Target,
	generation: u32,
}

/// The targets of the Lua objects of one host.
#[derive(Default)]
pub struct ObjectTable {
	slots: Vec<Slot>,
	by_target: HashMap<Target, u32>,
}

impl ObjectTable {
	/// The handle bits of `target`: the slot it already has, or a new one.
	pub fn bits_of(
		&mut self,
		target: Target,
	) -> HandleBits {
		if let Target::Player(character) = target {
			return character_bits(character);
		}
		let slot = match self.by_target.get(&target) {
			Some(&slot) => slot,
			None => self.add(target),
		};
		let generation = self.slots[slot as usize].generation;
		HandleBits {
			raw: (u64::from(generation) << GENERATION_SHIFT) | u64::from(slot),
			kind: API_OBJECT_KIND,
		}
	}

	fn add(
		&mut self,
		target: Target,
	) -> u32 {
		let slot = self.slots.len() as u32;
		self.slots.push(Slot {
			target,
			generation: FIRST_GENERATION,
		});
		self.by_target.insert(target, slot);
		slot
	}

	/// The target a slot handle names, when its generation is the slot's current one.
	pub fn target_of(
		&self,
		bits: HandleBits,
	) -> Option<Target> {
		if bits.kind != API_OBJECT_KIND {
			return None;
		}
		let slot = self.slots.get((bits.raw & u64::from(u32::MAX)) as usize)?;
		let generation = (bits.raw >> GENERATION_SHIFT) as u32;
		(slot.generation == generation).then_some(slot.target)
	}

	/// Makes every handle given out for `target` stale; asking for the target again gives a new handle.
	pub fn retire(
		&mut self,
		target: Target,
	) {
		if let Some(slot) = self.by_target.remove(&target) {
			self.slots[slot as usize].generation += 1;
		}
	}
}

impl Target {
	/// The character this target is a view of or is, if any: the entity whose life it depends on.
	pub fn character(self) -> Option<Entity> {
		match self {
			Target::Player(h)
			| Target::Stats(h)
			| Target::Moodles(h)
			| Target::Experience(h)
			| Target::Traits(h)
			| Target::Descriptor(h)
			| Target::BodyDamage(h)
			| Target::Nutrition(h)
			| Target::Fitness(h)
			| Target::PathFinding(h)
			| Target::WornList(h)
			| Target::AttachedList(h)
			| Target::WornEntry(h, _)
			| Target::AttachedEntry(h, _)
			| Target::BodyPart(h, _) => Some(h),
			_ => None,
		}
	}
}
