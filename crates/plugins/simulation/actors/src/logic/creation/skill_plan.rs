//! The skill levels a new character starts with and the steps that raise them (spec/sim/player-creation.md PS3).

use std::collections::BTreeMap;

use crate::logic::experience::ProfessionBoosts;
use crate::logic::perks::{MAX_LEVEL, Perk};

/// PS3: Fitness and Strength start at level 5 before any boost.
const PHYSICAL_BASE_LEVEL: i32 = 5;
/// PS3: the boost map the character keeps holds at most this level of each skill.
const BOOST_MAP_CAP: i32 = 3;

/// One step of raising a skill: the skill reaches `level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelStep {
	pub perk: Perk,
	pub level: u8,
}

/// The skills of a new character: the steps that raise them from level 0 and what the character keeps of the boosts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillPlan {
	/// Every level step, skill by skill in the order of the perk list, one level at a time from level 1 up to the final level.
	pub steps: Vec<LevelStep>,
	/// Each skill that ends above level 0 and its final level, in the order of the perk list.
	pub final_levels: Vec<(Perk, u8)>,
	/// PS3: the boost map the description holds from now on: at most level 3 of each skill that was in the sum.
	pub boost_map: ProfessionBoosts,
}

fn base_level(perk: Perk) -> i32 {
	match perk {
		Perk::Fitness | Perk::Strength => PHYSICAL_BASE_LEVEL,
		_ => 0,
	}
}

/// The level every skill in the sum ends at: the base plus all boosts, kept between 0 and 10.
fn summed_levels(boosts: &[(Perk, i32)]) -> BTreeMap<Perk, i32> {
	let mut sums: BTreeMap<Perk, i32> =
		[Perk::Fitness, Perk::Strength].into_iter().map(|perk| (perk, base_level(perk))).collect();
	for (perk, boost) in boosts {
		*sums.entry(*perk).or_insert_with(|| base_level(*perk)) += boost;
	}
	sums.values_mut().for_each(|level| *level = (*level).clamp(0, MAX_LEVEL as i32));
	sums
}

/// PS3: the plan for the boosts of the traits and of the description's boost map (all added together).
pub fn plan_skills(boosts: &[(Perk, i32)]) -> SkillPlan {
	let levels = summed_levels(boosts);
	let mut steps = Vec::new();
	let mut final_levels = Vec::new();
	for (perk, level) in &levels {
		for reached in 1..=*level {
			steps.push(LevelStep {
				perk: *perk,
				level: reached as u8,
			});
		}
		if *level > 0 {
			final_levels.push((*perk, *level as u8));
		}
	}
	let boost_map = ProfessionBoosts::from_perk_levels(
		levels.iter().map(|(perk, level)| (*perk, (*level).min(BOOST_MAP_CAP))),
	);
	SkillPlan {
		steps,
		final_levels,
		boost_map,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fitness_and_strength_start_at_level_five_with_no_boost() {
		let plan = plan_skills(&[]);
		assert_eq!(plan.final_levels, [(Perk::Fitness, 5), (Perk::Strength, 5)]);
		assert_eq!(plan.steps.len(), 10);
		assert_eq!(
			plan.steps[0],
			LevelStep {
				perk: Perk::Fitness,
				level: 1
			}
		);
	}

	#[test]
	fn boosts_of_a_skill_add_up_and_the_level_stays_between_0_and_10() {
		let plan = plan_skills(&[(Perk::Fitness, 4), (Perk::Fitness, 3), (Perk::Axe, -2)]);
		assert!(plan.final_levels.contains(&(Perk::Fitness, 10)));
		assert!(!plan.final_levels.iter().any(|(perk, _)| *perk == Perk::Axe));
	}

	#[test]
	fn the_steps_raise_one_skill_at_a_time_in_the_order_of_the_perk_list() {
		let plan = plan_skills(&[(Perk::Aiming, 2), (Perk::Cooking, 1)]);
		let order: Vec<(Perk, u8)> = plan.steps.iter().map(|s| (s.perk, s.level)).collect();
		assert_eq!(&order[..3], [(Perk::Aiming, 1), (Perk::Aiming, 2), (Perk::Cooking, 1)]);
	}

	#[test]
	fn the_boost_map_keeps_at_most_level_three_of_every_skill_in_the_sum() {
		let plan = plan_skills(&[(Perk::Aiming, 4)]);
		let map: Vec<(Perk, i32)> = plan.boost_map.iter().collect();
		assert_eq!(map, [(Perk::Aiming, 3), (Perk::Fitness, 3), (Perk::Strength, 3)]);
	}
}
