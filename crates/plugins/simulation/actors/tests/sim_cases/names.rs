//! Names in scenario steps (`CharacterStat.HUNGER`, `Perks.Cooking`, ...) mapped to the crate's types.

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

/// A statistic of either kind.
pub enum AnyStat {
	Body(Stat),
	Extra(ExtraStat),
}

/// A statistic by name, whichever list it is in.
pub fn any_stat(name: &str) -> Result<AnyStat, String> {
	if let Ok(stat) = stat(name) {
		return Ok(AnyStat::Body(stat));
	}
	let extra = match name {
		"CharacterStat.PAIN" => ExtraStat::Pain,
		"CharacterStat.POISON" => ExtraStat::Poison,
		"CharacterStat.FOOD_SICKNESS" => ExtraStat::FoodSickness,
		"CharacterStat.ZOMBIE_INFECTION" => ExtraStat::ZombieInfection,
		"CharacterStat.ZOMBIE_FEVER" => ExtraStat::ZombieFever,
		other => return Err(format!("unknown statistic {other}")),
	};
	Ok(AnyStat::Extra(extra))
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
		"MoodleType.BLEEDING" => MoodleType::Bleeding,
		"MoodleType.INJURED" => MoodleType::Injured,
		"MoodleType.PAIN" => MoodleType::Pain,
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
pub fn character_trait(name: &str) -> Result<Trait, String> {
	let word =
		name.strip_prefix("CharacterTrait.").ok_or_else(|| format!("unknown trait {name}"))?;
	let identifier = format!("base:{}", word.replace('_', "").to_ascii_lowercase());
	Trait::from_identifier(&identifier)
		.ok_or_else(|| format!("trait {name} is not read by the rules"))
}
