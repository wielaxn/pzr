//! Experience of a character's skills and how boosts scale what is added (spec body-skills X1 to X3).

use std::collections::BTreeMap;

use pz_data_characters::character_definitions::CharacterDefinition;

use crate::logic::perks::{PERK_COUNT, Perk};
use crate::logic::traits::{Trait, TraitSet};

/// X2: the boost factor of a profession level 0 (and of a skill the profession does not list).
const UNLISTED_BOOST: f32 = 0.25;
/// X2: the factor of profession level 1.
const LEVEL_ONE_BOOST: f32 = 1.0;
/// X2: the factor of profession level 1 for Sprinting.
const LEVEL_ONE_SPRINTING_BOOST: f32 = 1.25;
/// X2: the factor of profession level 2.
const LEVEL_TWO_BOOST: f32 = 1.33;
/// X2: the factor of profession level 3 and above.
const LEVEL_THREE_BOOST: f32 = 1.66;
/// X2: Fast Learner.
const FAST_LEARNER_FACTOR: f32 = 1.3;
/// X2: Slow Learner.
const SLOW_LEARNER_FACTOR: f32 = 0.7;
/// X2: Pacifist, for the weapon skills and Aiming.
const PACIFIST_FACTOR: f32 = 0.75;
/// X2: Crafty, for the skills in the Crafting group.
const CRAFTY_FACTOR: f32 = 1.3;

/// X2: the skills Pacifist slows.
const PACIFIST_SKILLS: [Perk; 7] = [
	Perk::SmallBlade,
	Perk::LongBlade,
	Perk::SmallBlunt,
	Perk::Spear,
	Perk::Blunt,
	Perk::Axe,
	Perk::Aiming,
];

/// The skill levels a profession (or a trait) boosts, by perk: 0 for none up to 3 and above for the most.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfessionBoosts {
	levels: BTreeMap<Perk, i32>,
}

impl ProfessionBoosts {
	/// A profession that boosts nothing.
	pub fn none() -> Self {
		Self::default()
	}

	/// Boosts from `(perk id, level)` pairs; a perk id the game does not have is dropped.
	pub fn from_levels<'a>(pairs: impl IntoIterator<Item = (&'a str, i32)>) -> Self {
		let levels = pairs
			.into_iter()
			.filter_map(|(id, level)| Perk::from_id(id).map(|perk| (perk, level)))
			.collect();
		ProfessionBoosts {
			levels,
		}
	}

	/// Boosts from `(perk, level)` pairs.
	pub fn from_perk_levels(pairs: impl IntoIterator<Item = (Perk, i32)>) -> Self {
		ProfessionBoosts {
			levels: pairs.into_iter().collect(),
		}
	}

	/// The skills boosted and their levels, in the order of the perk list.
	pub fn iter(&self) -> impl Iterator<Item = (Perk, i32)> + '_ {
		self.levels.iter().map(|(perk, level)| (*perk, *level))
	}

	/// The boosts a profession definition lists.
	pub fn from_definition(definition: &CharacterDefinition) -> Self {
		Self::from_levels(definition.xp_boosts.iter().map(|(perk, level)| (perk.as_str(), *level)))
	}

	fn level_of(
		&self,
		perk: Perk,
	) -> Option<i32> {
		self.levels.get(&perk).copied()
	}

	/// The boost level of a skill: zero when the profession and traits do not boost it.
	pub fn boost_level(
		&self,
		perk: Perk,
	) -> i32 {
		self.level_of(perk).unwrap_or(0)
	}

	/// Gives the skill this boost level (`setPerkBoost`).
	pub fn set_level(
		&mut self,
		perk: Perk,
		level: i32,
	) {
		self.levels.insert(perk, level);
	}
}

/// The sandbox multipliers on experience gained (spec X2).
#[derive(Debug, Clone, PartialEq)]
pub struct SandboxExperienceMultipliers {
	/// `MultiplierConfig.GlobalToggle`: one multiplier for every skill instead of one per skill.
	pub use_global: bool,
	/// `MultiplierConfig.Global`.
	pub global: f32,
	/// `MultiplierConfig.<Skill>` for the skills that set one.
	pub per_perk: BTreeMap<Perk, f32>,
}

impl Default for SandboxExperienceMultipliers {
	/// The stock settings: the global toggle on, at 1.
	fn default() -> Self {
		SandboxExperienceMultipliers {
			use_global: true,
			global: 1.0,
			per_perk: BTreeMap::new(),
		}
	}
}

impl SandboxExperienceMultipliers {
	fn for_perk(
		&self,
		perk: Perk,
	) -> f32 {
		if self.use_global {
			self.global
		} else {
			self.per_perk.get(&perk).copied().unwrap_or(1.0)
		}
	}
}

/// What scales an experience gain when boosts are on.
#[derive(Debug, Clone, Copy)]
pub struct BoostContext<'a> {
	pub profession: &'a ProfessionBoosts,
	pub traits: TraitSet,
	pub sandbox: &'a SandboxExperienceMultipliers,
}

/// X7: a multiplier entry of one skill (set when a skill book is read).
#[derive(Debug, Clone, Copy, PartialEq)]
struct MultiplierEntry {
	value: f32,
	/// The entry is deleted when an addition crosses the experience total of this level.
	last_level: i32,
}

/// X7: the value of a skill that has no entry.
const NO_MULTIPLIER: f32 = 0.0;
/// X7: an entry acts on boosted additions only when its value is above this.
const NEUTRAL_MULTIPLIER: f32 = 1.0;

/// The experience of every skill of one character.
#[derive(Debug, Clone, PartialEq)]
pub struct Experience {
	points: [f32; PERK_COUNT],
	/// X7: at most one entry per skill.
	multipliers: BTreeMap<Perk, MultiplierEntry>,
}

impl Default for Experience {
	fn default() -> Self {
		Experience {
			points: [0.0; PERK_COUNT],
			multipliers: BTreeMap::new(),
		}
	}
}

impl Experience {
	/// A new character has no experience.
	pub fn new() -> Self {
		Self::default()
	}

	/// The experience points of a skill.
	pub fn points(
		&self,
		perk: Perk,
	) -> f32 {
		self.points[perk.index()]
	}

	/// The level of a skill.
	pub fn level(
		&self,
		perk: Perk,
	) -> u8 {
		perk.level_for_experience(self.points(perk))
	}

	/// Sets the points of a skill, limited to the skill's range (a new character's start).
	pub fn set_points(
		&mut self,
		perk: Perk,
		points: f32,
	) {
		self.points[perk.index()] = points.clamp(0.0, perk.max_experience());
	}

	/// X7 `addXpMultiplier`: the skill's entry becomes `value` until an addition crosses the total of `last_level`. A second entry replaces the
	/// first. The first level of the call is never used (an entry acts at every level).
	pub fn set_multiplier(
		&mut self,
		perk: Perk,
		value: f32,
		last_level: i32,
	) {
		self.multipliers.insert(
			perk,
			MultiplierEntry {
				value,
				last_level,
			},
		);
	}

	/// X7 `getMultiplier`: the value of the skill's entry, 0 when it has none.
	pub fn multiplier(
		&self,
		perk: Perk,
	) -> f32 {
		self.multipliers.get(&perk).map_or(NO_MULTIPLIER, |entry| entry.value)
	}

	/// The value of the skill's entry when it acts on a boosted addition (X7), else 1.
	fn acting_multiplier(
		&self,
		perk: Perk,
	) -> f32 {
		let value = self.multiplier(perk);
		if value > NEUTRAL_MULTIPLIER {
			value
		} else {
			NEUTRAL_MULTIPLIER
		}
	}

	/// X1: adds `amount` (negative lowers) with no boosts.
	pub fn add_plain(
		&mut self,
		perk: Perk,
		amount: f32,
	) {
		self.add_limited(perk, amount);
	}

	/// X2: adds `amount` scaled by the profession, the traits and the sandbox multipliers.
	pub fn add_boosted(
		&mut self,
		perk: Perk,
		amount: f32,
		context: &BoostContext<'_>,
	) {
		let factor = boost_factor(perk, context, self.acting_multiplier(perk));
		let scaled = amount * factor * context.sandbox.for_perk(perk);
		self.add_limited(perk, scaled);
	}

	/// X1: a skill at its level-10 total takes no further gain.
	fn is_full_and_gaining(
		&self,
		perk: Perk,
		amount: f32,
	) -> bool {
		amount >= 0.0 && self.points(perk) >= perk.max_experience()
	}

	/// X1: adds to the points and keeps them between 0 and the level-10 total.
	fn add_limited(
		&mut self,
		perk: Perk,
		amount: f32,
	) {
		if self.is_full_and_gaining(perk, amount) {
			return;
		}
		let before = self.points(perk);
		let total = before + amount;
		self.points[perk.index()] = total.clamp(0.0, perk.max_experience());
		self.drop_multiplier_crossed(perk, before, total);
	}

	/// X7: an addition that crosses the total of the entry's last level deletes the entry, whether or not it raises the level.
	fn drop_multiplier_crossed(
		&mut self,
		perk: Perk,
		before: f32,
		after: f32,
	) {
		let Some(entry) = self.multipliers.get(&perk) else {
			return;
		};
		let Ok(level) = usize::try_from(entry.last_level) else {
			return;
		};
		let Some(&total) = perk.level_totals().get(level) else {
			return;
		};
		if before < total && total <= after {
			self.multipliers.remove(&perk);
		}
	}
}

/// X2: the profession factor, then each trait factor in turn.
fn boost_factor(
	perk: Perk,
	context: &BoostContext<'_>,
	multiplier: f32,
) -> f32 {
	let from_profession = profession_factor(perk, context.profession);
	apply_trait_factors(perk, context.traits, from_profession) * multiplier
}

/// Strength and Fitness ignore the reduction of a low or missing boost; Sprinting ignores it as well.
fn ignores_reduction(perk: Perk) -> bool {
	matches!(perk, Perk::Sprinting | Perk::Fitness | Perk::Strength)
}

/// Strength and Fitness ignore the increases (profession level 2 and above, Fast Learner).
fn ignores_increase(perk: Perk) -> bool {
	matches!(perk, Perk::Fitness | Perk::Strength)
}

/// X2: the factor from the profession's boost level for the skill. A skill the profession does not list gets 0.25.
fn profession_factor(
	perk: Perk,
	profession: &ProfessionBoosts,
) -> f32 {
	let Some(level) = profession.level_of(perk) else {
		return if ignores_reduction(perk) {
			1.0
		} else {
			UNLISTED_BOOST
		};
	};
	match level {
		0 if !ignores_reduction(perk) => UNLISTED_BOOST,
		1 if perk == Perk::Sprinting => LEVEL_ONE_SPRINTING_BOOST,
		1 => LEVEL_ONE_BOOST,
		2 if !ignores_increase(perk) => LEVEL_TWO_BOOST,
		3.. if !ignores_increase(perk) => LEVEL_THREE_BOOST,
		_ => 1.0,
	}
}

/// X2: Fast Learner, Slow Learner, Pacifist and Crafty, applied one after the other to the running factor.
fn apply_trait_factors(
	perk: Perk,
	traits: TraitSet,
	mut factor: f32,
) -> f32 {
	if traits.has(Trait::FastLearner) && !ignores_increase(perk) {
		factor *= FAST_LEARNER_FACTOR;
	}
	if traits.has(Trait::SlowLearner) && !ignores_reduction(perk) {
		factor *= SLOW_LEARNER_FACTOR;
	}
	if traits.has(Trait::Pacifist) && PACIFIST_SKILLS.contains(&perk) {
		factor *= PACIFIST_FACTOR;
	}
	if traits.has(Trait::Crafty) && perk.group() == Some(Perk::Crafting) {
		factor *= CRAFTY_FACTOR;
	}
	factor
}
