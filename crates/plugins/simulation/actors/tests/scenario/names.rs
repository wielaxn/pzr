//! Names in scenario steps (`CharacterStat.HUNGER`, `Perks.Cooking`, ...) mapped to the simulation's types.

use pz_actors::body_parts::BodyPart;
use pz_actors::combat::CombatKey;
use pz_actors::extra_stats::ExtraStat;
use pz_actors::moodles::MoodleType;
use pz_actors::perks::Perk;
use pz_actors::stats::Stat;
use pz_actors::traits::Trait;

pub fn stat(name: &str) -> Result<Stat, String> {
	let stat = match name {
		"CharacterStat.HUNGER" => Stat::Hunger,
		"CharacterStat.THIRST" => Stat::Thirst,
		"CharacterStat.FATIGUE" => Stat::Fatigue,
		"CharacterStat.STRESS" => Stat::Stress,
		"CharacterStat.BOREDOM" => Stat::Boredom,
		"CharacterStat.IDLENESS" => Stat::Idleness,
		"CharacterStat.ENDURANCE" => Stat::Endurance,
		"CharacterStat.UNHAPPINESS" => Stat::Unhappiness,
		"CharacterStat.PANIC" => Stat::Panic,
		"CharacterStat.WETNESS" => Stat::Wetness,
		"CharacterStat.INTOXICATION" => Stat::Intoxication,
		"CharacterStat.SICKNESS" => Stat::Sickness,
		"CharacterStat.ANGER" => Stat::Anger,
		other => return Err(format!("unknown statistic {other}")),
	};
	Ok(stat)
}

pub fn moodle(name: &str) -> Result<MoodleType, String> {
	let moodle = match name {
		"MoodleType.HUNGRY" => MoodleType::Hungry,
		"MoodleType.THIRST" => MoodleType::Thirst,
		"MoodleType.TIRED" => MoodleType::Tired,
		"MoodleType.BORED" => MoodleType::Bored,
		"MoodleType.UNHAPPY" => MoodleType::Unhappy,
		"MoodleType.STRESS" => MoodleType::Stress,
		"MoodleType.PANIC" => MoodleType::Panic,
		"MoodleType.WET" => MoodleType::Wet,
		"MoodleType.DRUNK" => MoodleType::Drunk,
		"MoodleType.SICK" => MoodleType::Sick,
		"MoodleType.ANGRY" => MoodleType::Angry,
		"MoodleType.ENDURANCE" => MoodleType::Endurance,
		"MoodleType.HEAVY_LOAD" => MoodleType::HeavyLoad,
		other => return Err(format!("unknown moodle {other}")),
	};
	Ok(moodle)
}

pub fn perk(name: &str) -> Result<Perk, String> {
	name.strip_prefix("Perks.")
		.and_then(Perk::from_id)
		.ok_or_else(|| format!("unknown perk {name}"))
}

/// `CharacterTrait.FAST_LEARNER` is the registered identifier `base:fastlearner`.
pub fn trait_identifier(name: &str) -> Result<String, String> {
	let word = name
		.strip_prefix("CharacterTrait.")
		.ok_or_else(|| format!("unknown trait {name}"))?;
	Ok(format!(
		"base:{}",
		word.replace('_', "").to_ascii_lowercase()
	))
}

/// The trait the rules read for a `CharacterTrait` name.
pub fn character_trait(name: &str) -> Result<Trait, String> {
	let identifier = trait_identifier(name)?;
	Trait::from_identifier(&identifier)
		.ok_or_else(|| format!("trait {name} is not read by the rules"))
}

/// `CombatConfigKey.BASE_WEAPON_DAMAGE_MULTIPLIER`.
pub fn combat_key(name: &str) -> Result<CombatKey, String> {
	name.strip_prefix("CombatConfigKey.")
		.and_then(CombatKey::from_name)
		.ok_or_else(|| format!("unknown combat configuration key {name}"))
}

/// `BodyPartType.Torso_Upper`.
pub fn body_part(name: &str) -> Result<BodyPart, String> {
	name.strip_prefix("BodyPartType.")
		.and_then(BodyPart::from_name)
		.ok_or_else(|| format!("unknown body part {name}"))
}

/// A statistic by its `CharacterStat` name: one the body rules move, or one that only holds a value.
pub enum AnyStat {
	Body(Stat),
	Extra(ExtraStat),
}

pub fn any_stat(name: &str) -> Result<AnyStat, String> {
	let extra = match name {
		"CharacterStat.FOOD_SICKNESS" => ExtraStat::FoodSickness,
		"CharacterStat.PAIN" => ExtraStat::Pain,
		"CharacterStat.POISON" => ExtraStat::Poison,
		"CharacterStat.MORALE" => ExtraStat::Morale,
		_ => return stat(name).map(AnyStat::Body),
	};
	Ok(AnyStat::Extra(extra))
}
