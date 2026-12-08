//! The character eats, drinks and reads: the engine calls behind `Eat`, `DrinkFluid` and `ReadLiterature` (spec: sim/eating.md, sim/fluids-water.md,
//! sim/timed-actions.md TA53).

use pz_entities::hecs::Entity;
use pz_items::food::{Bite, RottenDose};
use pz_items::inventory::{HandChange, ItemId};
use pz_items::reading::ReadingEffects;

use super::{CharacterHost, HostError};
use crate::ecs::components::known_traits::KnownTraits;
use crate::ecs::components::nutrition::Nutrition;
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::food_eaten_timer::food_eaten_timer;
use crate::logic::drinking::{Drinker, StomachTraits};
use crate::logic::eating::Eater;
use crate::logic::extra_stats::ExtraStats;
use crate::logic::stats::{BodyStats, Stat};

/// The identifier of the trait that changes what tobacco gives (E9).
const SMOKER_TRAIT: &str = "base:smoker";

impl CharacterHost {
	/// The character eats `fraction` of the food's base amount (E1). The statistics and nutrition move by the bite, a food that is eaten
	/// up leaves its container, and the hands that held it let go. The result is the hand changes, for the events (empty when the bite
	/// took nothing or the food stayed).
	pub fn eat(
		&mut self,
		character: Entity,
		food: ItemId,
		fraction: f32,
	) -> Result<Vec<HandChange>, HostError> {
		let quirks = *self.items().quirks();
		let bite = {
			let mut items = self.items_mut();
			let food = items
				.item_mut(food)
				.food_mut()
				.ok_or_else(|| HostError::Items("the item is not food".to_owned()))?;
			food.take_bite(fraction, &quirks)
		};
		let Some(bite) = bite else {
			return Ok(Vec::new());
		};
		let dose = match bite.rotten {
			Some(poison) if self.rng.chance(f64::from(poison.heavy_chance)) => RottenDose::Heavy,
			_ => RottenDose::Light,
		};
		let is_smoker = self.part::<KnownTraits>(character)?.has(SMOKER_TRAIT);
		let food_type = self.items().item(food).full_type().to_owned();
		let mut stats = self.runner.world.get::<&mut BodyStats>(character)?;
		let hunger_before_eating = f64::from(stats.get(Stat::Hunger));
		let mut extra = self.runner.world.get::<&mut ExtraStats>(character)?;
		let mut nutrition = self.runner.world.get::<&mut Nutrition>(character)?;
		Eater {
			stats: &mut stats,
			extra: &mut extra,
			nutrition: &mut nutrition,
			is_smoker,
		}
		.eat(&bite, dose);
		drop((stats, extra, nutrition));
		self.set_food_eaten_timer(character, &food_type, &bite, hunger_before_eating)?;
		Ok(self.finish_if_eaten_up(food, bite.share))
	}

	/// DG11 (6): a meal eaten at Hunger 0 starts the Food Eaten timer of the body.
	fn set_food_eaten_timer(
		&mut self,
		character: Entity,
		food_type: &str,
		bite: &Bite,
		hunger_before_eating: f64,
	) -> Result<(), HostError> {
		let Some(timer) = food_eaten_timer(food_type, bite, hunger_before_eating) else {
			return Ok(());
		};
		self.runner.world.get::<&mut BodyHealth>(character)?.food_eaten_timer = timer;
		Ok(())
	}

	// pzr:dev D419 a food eaten up leaves nothing behind: the empty container some foods leave is not made
	fn finish_if_eaten_up(
		&mut self,
		food: ItemId,
		share: f32,
	) -> Vec<HandChange> {
		if share < 1.0 {
			return Vec::new();
		}
		let mut items = self.items_mut();
		match items.item(food).container() {
			Some(container) => items.remove_and_release_hands(container, food),
			None => Vec::new(),
		}
	}
}

/// The identifiers of the traits that change what a drink poisons (F5).
const IRON_GUT_TRAIT: &str = "base:irongut";
const WEAK_STOMACH_TRAIT: &str = "base:weakstomach";

impl CharacterHost {
	/// The character drinks `share` of the fluid container of the item (fluids-water F1): the container gives up the litres, and the
	/// statistics, intoxication, poison and nutrition move by what the mixture holds.
	pub fn drink_fluid(
		&mut self,
		character: Entity,
		item: ItemId,
		share: f32,
	) -> Result<(), HostError> {
		let book = self.item_data()?;
		let drink = {
			let mut items = self.items_mut();
			let container = items
				.item_mut(item)
				.fluid_container_mut()
				.ok_or_else(|| HostError::Items("the item holds no fluid".to_owned()))?;
			container.drink(share, &book.fluids)
		};
		let Some(drink) = drink else {
			return Ok(());
		};
		let known = self.part::<KnownTraits>(character)?;
		let stomach = StomachTraits {
			iron_gut: known.has(IRON_GUT_TRAIT),
			weak_stomach: known.has(WEAK_STOMACH_TRAIT),
		};
		let mut stats = self.runner.world.get::<&mut BodyStats>(character)?;
		let mut extra = self.runner.world.get::<&mut ExtraStats>(character)?;
		let mut nutrition = self.runner.world.get::<&mut Nutrition>(character)?;
		Drinker {
			stats: &mut stats,
			extra: &mut extra,
			nutrition: &mut nutrition,
			stomach,
		}
		.drink(&drink);
		Ok(())
	}
}

impl CharacterHost {
	/// The character reads a piece of literature: boredom, unhappiness and stress move by the changes its script lists (TA53), each held in its
	/// range.
	pub fn read_literature(
		&mut self,
		character: Entity,
		effects: &ReadingEffects,
	) -> Result<(), HostError> {
		self.change_part(character, |stats: &mut BodyStats| {
			stats.add(Stat::Boredom, f64::from(effects.boredom));
			stats.add(Stat::Unhappiness, f64::from(effects.unhappiness));
			stats.add(Stat::Stress, f64::from(effects.stress));
		})
	}
}
