//! The recipes a character learns by reaching a skill level (spec/data/craft-recipes.md P3: the `AutoLearnAny` and `AutoLearnAll` lists).

use pz_data_items::recipes::{CraftRecipe, RecipeCatalog, SkillLevel, perks as recipe_perks};

use crate::logic::perks::Perk;

/// A skill and the level a recipe asks of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillRequirement {
	pub perk: Perk,
	pub level: i32,
}

/// One recipe that is learned by skill: learned when some skill of `any` is reached (when the list is not empty) and every skill of `all` is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoLearnRule {
	pub recipe: String,
	pub any: Vec<SkillRequirement>,
	pub all: Vec<SkillRequirement>,
}

/// What a character's levels look like to the rule: the level of each skill, and how much the Inventive trait adds to a skill the character
/// has trained.
pub trait SkillLevels {
	/// The level of the skill.
	fn level(
		&self,
		perk: Perk,
	) -> i32;

	/// Whether the character is Inventive.
	fn is_inventive(&self) -> bool;
}

/// What Inventive adds to the level of a skill that is at level 1 or more (live-start QUESTIONS `sim.start.autolearn.inventive.001`: fitted to the
/// 131 creation rows; "one level more for every skill" gives two recipes too many for the Repairman).
// pzr:dev D302 the recipes learned by skill follow a rule fitted to the 131 creation rows, not a specified one: any/all lists, and one level more for an Inventive character in a skill it has trained
const INVENTIVE_BONUS: i32 = 1;

impl AutoLearnRule {
	/// Whether the character's levels satisfy the rule.
	pub fn is_met_by(
		&self,
		levels: &impl SkillLevels,
	) -> bool {
		let reached = |need: &SkillRequirement| effective_level(levels, need.perk) >= need.level;
		let any_met = self.any.is_empty() || self.any.iter().any(reached);
		any_met && self.all.iter().all(reached)
	}
}

/// The level a skill counts at for the rule.
fn effective_level(
	levels: &impl SkillLevels,
	perk: Perk,
) -> i32 {
	let level = levels.level(perk);
	if levels.is_inventive() && level >= 1 {
		level + INVENTIVE_BONUS
	} else {
		level
	}
}

/// Every recipe that is learned by skill, in the order of the recipe lists.
#[derive(Debug, Clone, Default)]
pub struct AutoLearnTable {
	rules: Vec<AutoLearnRule>,
}

impl AutoLearnTable {
	/// The rules of the recipes that must be learned and name a skill list to learn them by.
	pub fn from_recipes(catalog: &RecipeCatalog) -> AutoLearnTable {
		let rules = catalog
			.craft_recipes
			.iter()
			.chain(&catalog.entity_recipes)
			.filter_map(rule_of)
			.collect();
		AutoLearnTable {
			rules,
		}
	}

	/// The names of the recipes the character's levels learn, in the order of the table.
	pub fn learnable<'a>(
		&'a self,
		levels: &'a impl SkillLevels,
	) -> impl Iterator<Item = &'a str> {
		self.rules.iter().filter(|rule| rule.is_met_by(levels)).map(|rule| rule.recipe.as_str())
	}

	/// How many recipes are learned by skill.
	pub fn len(&self) -> usize {
		self.rules.len()
	}

	/// Whether no recipe is learned by skill.
	pub fn is_empty(&self) -> bool {
		self.rules.is_empty()
	}
}

fn rule_of(recipe: &CraftRecipe) -> Option<AutoLearnRule> {
	if recipe.auto_learn_any.is_none() && recipe.auto_learn_all.is_none() {
		return None;
	}
	Some(AutoLearnRule {
		recipe: recipe.identity.name.clone(),
		any: requirements(recipe.auto_learn_any.as_deref()),
		all: requirements(recipe.auto_learn_all.as_deref()),
	})
}

fn requirements(list: Option<&[SkillLevel]>) -> Vec<SkillRequirement> {
	let perks = recipe_perks();
	list.unwrap_or_default()
		.iter()
		.filter_map(|entry| {
			let id = &perks.get(entry.perk)?.id;
			Some(SkillRequirement {
				perk: Perk::from_id(id)?,
				level: entry.level,
			})
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	struct Levels {
		perks: Vec<(Perk, i32)>,
		inventive: bool,
	}

	impl SkillLevels for Levels {
		fn level(
			&self,
			perk: Perk,
		) -> i32 {
			self.perks.iter().find(|(held, _)| *held == perk).map_or(0, |(_, level)| *level)
		}

		fn is_inventive(&self) -> bool {
			self.inventive
		}
	}

	fn need(
		perk: Perk,
		level: i32,
	) -> SkillRequirement {
		SkillRequirement {
			perk,
			level,
		}
	}

	fn rule(
		any: Vec<SkillRequirement>,
		all: Vec<SkillRequirement>,
	) -> AutoLearnRule {
		AutoLearnRule {
			recipe: "Recipe".to_owned(),
			any,
			all,
		}
	}

	#[test]
	fn a_rule_with_a_list_of_any_is_met_by_one_skill_of_it() {
		let rule = rule(vec![need(Perk::Maintenance, 3), need(Perk::SmallBlade, 3)], vec![]);
		let levels = Levels {
			perks: vec![(Perk::SmallBlade, 3)],
			inventive: false,
		};
		assert!(rule.is_met_by(&levels));
	}

	#[test]
	fn a_rule_needs_every_skill_of_its_all_list_and_one_of_its_any_list() {
		let rule =
			rule(vec![need(Perk::Aiming, 2)], vec![need(Perk::Spear, 1), need(Perk::Axe, 1)]);
		let both = Levels {
			perks: vec![(Perk::Aiming, 2), (Perk::Spear, 1), (Perk::Axe, 1)],
			inventive: false,
		};
		let one_short = Levels {
			perks: vec![(Perk::Aiming, 2), (Perk::Spear, 1)],
			inventive: false,
		};
		assert!(rule.is_met_by(&both));
		assert!(!rule.is_met_by(&one_short));
	}

	#[test]
	fn an_inventive_character_counts_one_level_more_in_a_skill_it_has_trained() {
		let rule = rule(vec![], vec![need(Perk::Maintenance, 3), need(Perk::Spear, 1)]);
		let levels = Levels {
			perks: vec![(Perk::Maintenance, 2)],
			inventive: true,
		};
		assert!(!rule.is_met_by(&levels), "Spear is untrained: no bonus there");
		let trained = Levels {
			perks: vec![(Perk::Maintenance, 2), (Perk::Spear, 1)],
			inventive: true,
		};
		assert!(rule.is_met_by(&trained));
	}
}
