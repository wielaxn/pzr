//! The skills of a character: experience, the profession's boosts, and levels set directly (spec body-skills X1, X2).

use std::collections::BTreeMap;

use crate::logic::experience::{
	BoostContext, Experience, ProfessionBoosts, SandboxExperienceMultipliers,
};
use crate::logic::perks::Perk;
use crate::logic::traits::TraitSet;

/// Experience, profession boosts and level overrides of one character.
#[derive(Debug, Clone, PartialEq)]
pub struct Skills {
	experience: Experience,
	profession: ProfessionBoosts,
	/// Levels set directly (a debug call); they win over the levels the experience gives.
	level_overrides: BTreeMap<Perk, u8>,
}

impl Skills {
	/// A new character's skills: no experience, the given profession boosts.
	pub fn new(profession: ProfessionBoosts) -> Skills {
		Skills {
			experience: Experience::new(),
			profession,
			level_overrides: BTreeMap::new(),
		}
	}

	/// The experience points of a skill.
	pub fn points(
		&self,
		perk: Perk,
	) -> f32 {
		self.experience.points(perk)
	}

	/// The level of a skill: the one set directly if any, else the one the experience gives.
	pub fn level(
		&self,
		perk: Perk,
	) -> u8 {
		match self.level_overrides.get(&perk) {
			Some(&level) => level,
			None => self.experience.level(perk),
		}
	}

	/// Sets a skill's level without touching its experience.
	pub fn set_level_debug(
		&mut self,
		perk: Perk,
		level: u8,
	) {
		self.level_overrides.insert(perk, level);
	}

	/// Puts the skill at the start of `level`: the experience is the total of that level.
	pub fn start_at_level(
		&mut self,
		perk: Perk,
		level: u8,
	) {
		self.experience.set_points(perk, perk.level_totals()[usize::from(level)]);
	}

	/// The profession boosts.
	pub fn profession(&self) -> &ProfessionBoosts {
		&self.profession
	}

	/// Replaces the profession boosts.
	pub fn set_profession(
		&mut self,
		profession: ProfessionBoosts,
	) {
		self.profession = profession;
	}

	/// X1: adds experience with no boosts.
	pub fn add_plain(
		&mut self,
		perk: Perk,
		amount: f32,
	) {
		self.experience.add_plain(perk, amount);
	}

	/// X2: adds experience scaled by the profession, the character's traits and the sandbox multipliers.
	pub fn add_boosted(
		&mut self,
		perk: Perk,
		amount: f32,
		traits: TraitSet,
		sandbox: &SandboxExperienceMultipliers,
	) {
		let context = BoostContext {
			profession: &self.profession,
			traits,
			sandbox,
		};
		self.experience.add_boosted(perk, amount, &context);
	}
}
