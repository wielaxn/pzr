//! A small headless host for characters: an app with the items and actors plugins, the clock and the pacing, and the few calls the
//! engine harnesses and the tests make (spawn a character, update it, read and change its parts, ask the questions the Lua API asks).
//! It is the headless world for the character scenes; it holds no rules.

mod eat;
mod wounds;

use std::fmt;
use std::sync::{Arc, RwLockReadGuard, RwLockWriteGuard};

use pz_climate::{ClimateManager, ClimatePlugin, WorldClock};
use pz_core::{CoreError, Tick, TickRate, WorldRng};
use pz_entities::hecs::{Component, ComponentError, Entity, NoSuchEntity, World};
use pz_entities::{App, Runner};
use pz_items::ItemsPlugin;
use pz_items::environment::{EmptySuffix, ItemEnvironment, StartedItem};
use pz_items::food::WorldAgeHours;
use pz_items::inventory::{CharacterTraits, ContainerId, ItemId, ItemStore};
use pz_items::quirks::Quirks;
use pz_items::{AcceptRule, FluidTankId, FluidTanks, ItemData};
use pz_stages::SimStage;
use pz_time::{SimMode, TimePlugin, UpdatePacing};

use crate::ecs::calls::combat::{
	AttackTarget, Fighter, check_jam, critical_chance, held_weapon_level,
};
use crate::ecs::calls::error::CharacterCallError;
use crate::ecs::calls::movement::current_base_speed;
use crate::ecs::components::character::{CharacterSpec, Inventory, capacity_traits, new_character};
use crate::ecs::components::character_state::CharacterState;
use crate::ecs::components::known_traits::KnownTraits;
use crate::ecs::components::nutrition::Nutrition;
use crate::ecs::components::skills::Skills;
use crate::ecs::plugin::ActorsPlugin;
use crate::ecs::resources::options::SimOptions;
use crate::ecs::resources::tunables::SimTunables;
use crate::logic::body_health::sick_moodle::refresh_sick_moodle;
use crate::logic::body_parts::Injuries;
use crate::logic::carrying::strength_weight_modifier;
use crate::logic::combat::CombatConfig;
use crate::logic::experience::ProfessionBoosts;
use crate::logic::experience_award::{
	ExperienceChange, fitness_gate_is_shut, fitness_statistic, level_changes, strength_protein_factor,
};
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::moodles::{MoodleType, Moodles};
use crate::logic::movement::{Movement, MovementQuirks, gear_factors};
use crate::logic::perks::Perk;
use crate::logic::stats::{BodyStats, Stat};
use crate::logic::traits::{Trait, TraitSet};

/// Why a call on the host could not be answered.
#[derive(Debug, Clone, PartialEq)]
pub enum HostError {
	/// The entity does not exist or lacks the part asked for.
	NoSuchPart(String),
	/// A weapon question with no weapon.
	Weapon(CharacterCallError),
	/// The item scripts are missing or do not know the item.
	Items(String),
}

impl fmt::Display for HostError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			HostError::NoSuchPart(why) | HostError::Items(why) => write!(f, "{why}"),
			HostError::Weapon(why) => write!(f, "{why}"),
		}
	}
}

impl std::error::Error for HostError {}

impl From<CharacterCallError> for HostError {
	fn from(why: CharacterCallError) -> HostError {
		HostError::Weapon(why)
	}
}

impl From<ComponentError> for HostError {
	fn from(why: ComponentError) -> HostError {
		HostError::NoSuchPart(why.to_string())
	}
}

impl From<NoSuchEntity> for HostError {
	fn from(why: NoSuchEntity) -> HostError {
		HostError::NoSuchPart(why.to_string())
	}
}

/// What a host starts from.
#[derive(Default)]
pub struct HostSetup {
	/// The sandbox and server options the rules read.
	pub options: SimOptions,
	/// The gameplay numbers copied from the Lua table at start-up.
	pub tunables: SimTunables,
	/// Which oddities of the item rules are kept.
	pub quirks: Quirks,
	/// Which oddities of the speed variables are kept.
	pub movement_quirks: MovementQuirks,
	/// The item scripts and fluids, needed to make items by name.
	pub item_data: Option<Arc<ItemEnvironment>>,
}

/// A world of characters and their items, run on the scheduler. [`new`](CharacterHost::new) has neither the time nor the climate plugin,
/// so the host moves the clock itself (the engine harnesses do); [`ticking`](CharacterHost::ticking) has both, so a tick is the
/// original's: the clock moves first and then the characters.
pub struct CharacterHost {
	/// The scheduler the plugins run on.
	pub runner: Runner,
	rng: WorldRng,
	rate: TickRate,
}

impl CharacterHost {
	/// A host for a server-mode world whose random draws come from `seed`, with the clock at world age zero and no clock system.
	pub fn new(
		seed: u64,
		setup: HostSetup,
	) -> CharacterHost {
		CharacterHost::build(seed, SimMode::Server, setup, false)
	}

	/// A host whose ticks move the clock (the time and climate plugins are in the app), in the tick rate of `mode`.
	pub fn ticking(
		seed: u64,
		mode: SimMode,
		setup: HostSetup,
	) -> CharacterHost {
		CharacterHost::build(seed, mode, setup, true)
	}

	fn build(
		seed: u64,
		mode: SimMode,
		setup: HostSetup,
		with_clock: bool,
	) -> CharacterHost {
		let clock = WorldClock::at_age(0.0, setup.options.day_length_minutes)
			.expect("the day length of the options is positive");
		let mut app = App::new(&SimStage::ALL);
		app.resources.insert(clock);
		app.resources.insert(ClimateManager::from_seed(seed));
		app.resources.insert(UpdatePacing::new(mode, mode.tick_rate()));
		app.resources.insert(setup.options);
		app.resources.insert(setup.tunables);
		app.resources.insert(setup.movement_quirks);
		if with_clock {
			app.add_plugin(TimePlugin::new(mode));
			app.add_plugin(ClimatePlugin);
		}
		let mut items = ItemsPlugin::new(setup.quirks, setup.tunables.items);
		if let Some(data) = setup.item_data {
			items = items.with_item_data(data);
		}
		app.add_plugin(items);
		app.add_plugin(ActorsPlugin);
		let runner = app.finish().expect("the items and actors plugins plan");
		runner.resources.write::<ItemStore>().expect("the item store").seed_creation_draws(seed);
		CharacterHost {
			runner,
			rng: WorldRng::from_seed(seed),
			rate: mode.tick_rate(),
		}
	}

	/// Runs one tick: in a host without the clock plugins, one update of every character; in a ticking host, the whole tick.
	pub fn step(&mut self) {
		self.runner.tick();
	}

	/// Runs the ticks of `seconds` wall-clock seconds at this host's tick rate, rounded to the nearest tick.
	pub fn run_seconds(
		&mut self,
		seconds: f64,
	) -> Result<(), CoreError> {
		let count = Tick::from_seconds(seconds, self.rate)?;
		for _ in 0..count.0 {
			self.step();
		}
		Ok(())
	}

	/// The clock, for reading.
	pub fn clock(&self) -> RwLockReadGuard<'_, WorldClock> {
		self.runner.resources.read::<WorldClock>().expect("the clock")
	}

	/// Spawns a character between ticks and returns its entity. Its inventory is a new container in the item store.
	pub fn spawn_character(
		&mut self,
		spec: CharacterSpec,
	) -> Entity {
		let bundle = new_character(&mut self.items_mut(), spec);
		self.runner.world.spawn(bundle)
	}

	/// One update of the characters with the current multiplier, as the character's own update call does it: the Characters and
	/// Movement stages run. It updates every character (the scenarios have one); how a single character's update is asked for is the
	/// Lua plugin's question.
	pub fn update_character(&mut self) {
		self.step();
	}

	/// Sets the night count and hour of day (a scenario's `set_clock`).
	pub fn set_clock_time(
		&mut self,
		nights: i32,
		hour: f64,
	) {
		self.runner.resources.write::<WorldClock>().expect("the clock").set_time(nights, hour);
	}

	/// Makes every update use this raw multiplier (a scenario's `setup.multiplier`), or the worked-out one with `None`.
	pub fn fix_raw_multiplier(
		&mut self,
		raw: Option<f64>,
	) {
		self.runner.resources.write::<UpdatePacing>().expect("the pacing").fix_raw(raw);
	}

	/// The world age as items read it.
	pub fn item_age(&self) -> WorldAgeHours {
		WorldAgeHours(
			self.runner.resources.read::<WorldClock>().expect("the clock").item_age_hours(),
		)
	}

	/// Every item and container, for reading.
	pub fn items(&self) -> RwLockReadGuard<'_, ItemStore> {
		self.runner.resources.read::<ItemStore>().expect("the item store")
	}

	/// Every item and container, for setup and tests between ticks.
	pub fn items_mut(&mut self) -> RwLockWriteGuard<'_, ItemStore> {
		self.runner.resources.write::<ItemStore>().expect("the item store")
	}

	/// Trades this host's entities and item store for the ones of another app: the entities keep their ids and the items keep theirs, so the Lua's
	/// handles stay valid across the trade. Doing it twice puts everything back. A game that runs in an app of its own lends its world to the
	/// Lua this way for the length of a call, and takes it back after.
	pub fn exchange_world(
		&mut self,
		world: &mut World,
		items: &mut ItemStore,
	) {
		std::mem::swap(&mut self.runner.world, world);
		std::mem::swap(&mut *self.items_mut(), items);
	}

	/// The item scripts and fluids this world makes items from.
	pub fn item_data(&self) -> Result<Arc<ItemEnvironment>, HostError> {
		let data = self.runner.resources.read::<ItemData>().expect("the item data");
		data.environment().map_err(HostError::Items)
	}

	/// Makes a new item by full type name (`Base.Axe`), outside every container.
	pub fn instance_item(
		&mut self,
		full_type: &str,
	) -> Result<ItemId, HostError> {
		let data = self.runner.resources.read::<ItemData>().expect("the item data").clone();
		data.make_item(&mut self.items_mut(), full_type).map_err(HostError::Items)
	}

	/// Starts making the item a type text names (`instanceItem`, `AddItem(text)`), outside every container: nothing for a text that
	/// names no item (CR1, CR2). The creation function runs next, then [`CharacterHost::finish_new_item`] (OC1).
	pub fn start_item_from_text(
		&mut self,
		text: &str,
		empty_suffix: EmptySuffix,
	) -> Result<Option<StartedItem>, HostError> {
		let data = self.runner.resources.read::<ItemData>().expect("the item data").clone();
		data.start_item_from_text(&mut self.items_mut(), text, empty_suffix)
			.map_err(HostError::Items)
	}

	/// Ends the making of an item started with [`CharacterHost::start_item_from_text`].
	pub fn finish_new_item(
		&mut self,
		started: StartedItem,
	) -> Result<(), HostError> {
		let data = self.runner.resources.read::<ItemData>().expect("the item data").clone();
		data.finish_new_item(&mut self.items_mut(), started).map_err(HostError::Items)
	}

	/// F3, F4: ages a food item to the clock's world age under the options' rot speed and fridge settings. Does nothing for an item
	/// that is not food.
	pub fn update_food_age(
		&mut self,
		item: ItemId,
	) {
		let now = self.item_age();
		let settings = self.runner.resources.read::<SimOptions>().expect("the options").aging;
		let mut items = self.items_mut();
		if items.item(item).food().is_some() {
			items.update_food_age(item, now, &settings);
		}
	}

	/// The rule that says whether a container's accept function lets an item in (R7).
	pub fn item_acceptor(&self) -> RwLockReadGuard<'_, AcceptRule> {
		self.runner.resources.read::<AcceptRule>().expect("the accept rule")
	}

	/// Replaces the accept-function rule.
	pub fn set_item_acceptor(
		&mut self,
		acceptor: Box<dyn pz_items::inventory::ItemAcceptor>,
	) {
		*self.runner.resources.write::<AcceptRule>().expect("the accept rule") =
			AcceptRule(acceptor);
	}

	/// Makes a free-standing fluid container.
	pub fn new_fluid_tank(&mut self) -> FluidTankId {
		self.fluid_tanks_mut().add()
	}

	/// The free-standing fluid containers, to change them.
	pub fn fluid_tanks_mut(&mut self) -> RwLockWriteGuard<'_, FluidTanks> {
		self.runner.resources.write::<FluidTanks>().expect("the fluid tanks")
	}

	/// The combat configuration, read live by the combat rules (movement-combat C1).
	pub fn combat_config(&self) -> RwLockReadGuard<'_, CombatConfig> {
		self.runner.resources.read::<CombatConfig>().expect("the combat configuration")
	}

	/// The combat configuration, to retune it (`getCombatConfig():set`).
	pub fn combat_config_mut(&mut self) -> RwLockWriteGuard<'_, CombatConfig> {
		self.runner.resources.write::<CombatConfig>().expect("the combat configuration")
	}

	/// A copy of one part of a character.
	pub fn part<T: Component + Clone>(
		&self,
		character: Entity,
	) -> Result<T, HostError> {
		let part = self.runner.world.get::<&T>(character)?;
		Ok((*part).clone())
	}

	/// Changes one part of a character.
	pub fn change_part<T: Component, R>(
		&mut self,
		character: Entity,
		change: impl FnOnce(&mut T) -> R,
	) -> Result<R, HostError> {
		let mut part = self.runner.world.get::<&mut T>(character)?;
		Ok(change(&mut part))
	}

	/// Gives the character a part it did not have, or replaces the one it has.
	pub fn insert_part<T: Component>(
		&mut self,
		character: Entity,
		part: T,
	) -> Result<(), HostError> {
		self.runner.world.insert_one(character, part)?;
		Ok(())
	}

	/// The character's inventory container.
	pub fn inventory_of(
		&self,
		character: Entity,
	) -> Result<ContainerId, HostError> {
		Ok(self.part::<Inventory>(character)?.container)
	}

	/// The value of a body statistic.
	pub fn stat(
		&self,
		character: Entity,
		stat: Stat,
	) -> Result<f32, HostError> {
		Ok(self.runner.world.get::<&BodyStats>(character)?.get(stat))
	}

	/// Sets a body statistic, limited to its range.
	pub fn set_stat(
		&mut self,
		character: Entity,
		stat: Stat,
		value: f64,
	) -> Result<(), HostError> {
		self.change_part(character, |stats: &mut BodyStats| stats.set(stat, value))
	}

	/// The level of a moodle as of the last update.
	pub fn moodle_level(
		&self,
		character: Entity,
		moodle: MoodleType,
	) -> Result<u8, HostError> {
		Ok(self.runner.world.get::<&Moodles>(character)?.level(moodle))
	}

	/// Works the character's statistic-driven moodle levels out again from its statistics as they stand now (`Moodles:Update`).
	pub fn update_moodles(
		&mut self,
		character: Entity,
	) -> Result<(), HostError> {
		let stats = self.part::<BodyStats>(character)?;
		let extra = self.part::<ExtraStats>(character)?;
		self.change_part(character, |moodles: &mut Moodles| {
			moodles.refresh(&stats);
			refresh_sick_moodle(&stats, &extra, moodles);
		})
	}

	/// Gives the character a trait.
	pub fn add_trait(
		&mut self,
		character: Entity,
		which: Trait,
	) -> Result<(), HostError> {
		self.change_known_traits(character, |known| {
			known.add(which.identifier());
		})
	}

	/// Changes the list of the character's traits; the traits the rules read follow the list.
	pub fn change_known_traits(
		&mut self,
		character: Entity,
		change: impl FnOnce(&mut KnownTraits),
	) -> Result<(), HostError> {
		let rule_traits = self.change_part(character, |known: &mut KnownTraits| {
			change(known);
			known.rule_traits()
		})?;
		self.change_part(character, |traits: &mut TraitSet| *traits = rule_traits)
	}

	/// The traits that change how much a bag holds, for the container rules.
	pub fn capacity_traits(
		&self,
		character: Entity,
	) -> Result<CharacterTraits, HostError> {
		Ok(capacity_traits(self.part::<TraitSet>(character)?))
	}

	/// The level of one of the character's skills.
	pub fn perk_level(
		&self,
		character: Entity,
		perk: Perk,
	) -> Result<u8, HostError> {
		Ok(self.runner.world.get::<&Skills>(character)?.level(perk))
	}

	/// The experience points of one of the character's skills.
	pub fn experience_points(
		&self,
		character: Entity,
		perk: Perk,
	) -> Result<f32, HostError> {
		Ok(self.runner.world.get::<&Skills>(character)?.points(perk))
	}

	/// Sets a skill's level without touching its experience (a debug call).
	pub fn set_perk_level_debug(
		&mut self,
		character: Entity,
		perk: Perk,
		level: u8,
	) -> Result<(), HostError> {
		self.change_part(character, |skills: &mut Skills| skills.set_level_debug(perk, level))
	}

	/// Replaces the character's profession boosts.
	pub fn choose_profession(
		&mut self,
		character: Entity,
		profession: ProfessionBoosts,
	) -> Result<(), HostError> {
		self.change_part(character, |skills: &mut Skills| skills.set_profession(profession))
	}

	/// Adds experience to one of the character's skills. With `boost` the amount is scaled by the profession, the character's traits
	/// and the sandbox multipliers (X2); without it the amount goes in as it is (X1). The rules of WM19 stand in front: a character asleep gains nothing,
	/// Fitness has its nutrition gate, Strength its protein factor and a skill at its top takes no more. `None` when the addition was blocked; else
	/// the amount that went in after the clamp and the levels it crossed, for the caller to tell the Lua.
	pub fn add_experience(
		&mut self,
		character: Entity,
		perk: Perk,
		amount: f32,
		boost: bool,
	) -> Result<Option<ExperienceChange>, HostError> {
		let traits = self.part::<TraitSet>(character)?;
		let known = self.part::<KnownTraits>(character).unwrap_or_default();
		let state = self.part::<CharacterState>(character).unwrap_or_default();
		let proteins = self.part::<Nutrition>(character).map_or(0.0, |held| held.proteins);
		let before = self.part::<Skills>(character)?;
		if state.asleep
			|| (perk == Perk::Fitness
				&& fitness_gate_is_shut(before.level(perk), |name| known.has(name)))
		{
			return Ok(None);
		}
		let amount = if perk == Perk::Strength {
			amount * strength_protein_factor(proteins)
		} else {
			amount
		};
		if !before.takes(perk, amount) {
			return Ok(None);
		}
		let multipliers =
			self.runner.resources.read::<SimOptions>().expect("the options").experience.clone();
		let (points_before, level_before) = (before.points(perk), before.level(perk));
		let (points_after, level_after) = self.change_part(character, |skills: &mut Skills| {
			if boost {
				skills.add_boosted(perk, amount, traits, &multipliers);
			} else {
				skills.add_plain(perk, amount);
			}
			(skills.points(perk), skills.level(perk))
		})?;
		if perk == Perk::Fitness {
			self.refresh_fitness_statistic(character, level_after);
		}
		Ok(Some(ExperienceChange {
			perk,
			added: points_after - points_before,
			levels: level_changes(level_before, level_after),
		}))
	}

	/// WM19 step 8: the Fitness statistic follows the Fitness level.
	fn refresh_fitness_statistic(
		&mut self,
		character: Entity,
		level: u8,
	) {
		let _ = self.change_part(character, |stats: &mut ExtraStats| {
			stats.set(ExtraStat::Fitness, f64::from(fitness_statistic(level)));
		});
	}

	/// S1: the most weight the character can carry, as of the last update.
	pub fn max_carry_weight(
		&self,
		character: Entity,
	) -> Result<f32, HostError> {
		Ok(self.items().max_weight(self.inventory_of(character)?))
	}

	/// S1: the weight modifier of the character's Strength level.
	pub fn weight_modifier(
		&self,
		character: Entity,
	) -> Result<f32, HostError> {
		Ok(strength_weight_modifier(self.perk_level(character, Perk::Strength)?))
	}

	/// The speed variables and gear factors the character's last update set.
	pub fn movement(
		&self,
		character: Entity,
	) -> Result<Movement, HostError> {
		self.part(character)
	}

	/// `calculateBaseSpeed`: the base speed now, from the moodle levels and the added pain as they stand (V1), with the gear factors
	/// of the last update.
	pub fn calculate_base_speed(
		&self,
		character: Entity,
	) -> Result<f32, HostError> {
		let gear = self.movement(character)?.gear;
		let moodles = self.runner.world.get::<&Moodles>(character)?;
		let traits = self.runner.world.get::<&TraitSet>(character)?;
		let injuries = self.runner.world.get::<&Injuries>(character)?;
		Ok(current_base_speed(&moodles, &traits, &injuries, gear.full))
	}

	/// `updateSpeedModifiers`: works out the shoe and bag factors from what is worn now.
	pub fn update_speed_modifiers(
		&mut self,
		character: Entity,
	) -> Result<(), HostError> {
		let container = self.inventory_of(character)?;
		let gear = gear_factors(&self.items(), container);
		self.change_part(character, |movement: &mut Movement| movement.gear = gear)
	}

	/// `setWornItem`: the character wears the item at a body location, replacing what was worn there.
	pub fn wear_item(
		&mut self,
		character: Entity,
		location: &str,
		item: ItemId,
	) -> Result<(), HostError> {
		let container = self.inventory_of(character)?;
		self.items_mut().wear_at(container, location, item);
		Ok(())
	}

	/// `getWeaponLevel`: the level the character reads for the weapon in the primary hand (C2 item 2).
	pub fn weapon_level(
		&self,
		character: Entity,
	) -> Result<u8, HostError> {
		let (skills, moodles) = (self.part::<Skills>(character)?, self.part::<Moodles>(character)?);
		let fighter = self.fighter(&skills, &moodles, character)?;
		Ok(held_weapon_level(&self.items(), &fighter)?)
	}

	/// `calculateCritChance`: the critical chance, in percent, of a fresh swing or shot with the weapon in the primary hand (C3, F3).
	pub fn critical_chance(
		&self,
		character: Entity,
		target: AttackTarget,
	) -> Result<i32, HostError> {
		let (skills, moodles) = (self.part::<Skills>(character)?, self.part::<Moodles>(character)?);
		let fighter = self.fighter(&skills, &moodles, character)?;
		let options = self.runner.resources.read::<SimOptions>().expect("the options");
		Ok(critical_chance(&self.items(), &self.combat_config(), &options, &fighter, target)?)
	}

	/// `checkJam`: one jam check of a firearm held by the character; the result is whether it jammed (F1).
	pub fn check_jam(
		&mut self,
		character: Entity,
		weapon: ItemId,
		racking: bool,
	) -> Result<bool, HostError> {
		let (skills, moodles) = (self.part::<Skills>(character)?, self.part::<Moodles>(character)?);
		let fighter = self.fighter(&skills, &moodles, character)?;
		let options = self.runner.resources.read::<SimOptions>().expect("the options");
		let mut items = self.runner.resources.write::<ItemStore>().expect("the item store");
		Ok(check_jam(&mut items, &options, &mut self.rng, &fighter, weapon, racking)?)
	}

	fn fighter<'a>(
		&self,
		skills: &'a Skills,
		moodles: &'a Moodles,
		character: Entity,
	) -> Result<Fighter<'a>, HostError> {
		Ok(Fighter {
			skills,
			moodles,
			inventory: self.part::<Inventory>(character)?,
		})
	}
}
