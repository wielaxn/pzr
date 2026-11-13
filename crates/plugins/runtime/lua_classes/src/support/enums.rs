//! The enum-like classes of the sim API (`CharacterStat.HUNGER`, `Perks.Aiming`, ...): which members each has and what
//! simulation value each stands for.
//!
//! The Lua names are the interface (spec oracle-capabilities O12); the values are `pz-actors` types.

use pz_actors::body_parts::BodyPart;
use pz_actors::combat::CombatKey;
use pz_actors::extra_stats::ExtraStat;
use pz_actors::moodles::MoodleType;
use pz_actors::perks::Perk;
use pz_actors::stats::Stat;
use pz_actors::traits::Trait;

/// An enum-like class of the Lua API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnumClass {
	CharacterStat,
	MoodleType,
	Perk,
	CharacterTrait,
	CombatConfigKey,
	BodyPartType,
}

impl EnumClass {
	/// Every enum-like class, in install order.
	pub const ALL: [EnumClass; 6] = [
		EnumClass::CharacterStat,
		EnumClass::MoodleType,
		EnumClass::Perk,
		EnumClass::CharacterTrait,
		EnumClass::CombatConfigKey,
		EnumClass::BodyPartType,
	];

	/// The class of the member objects, as the bridge names it (a parameter of this class takes these objects).
	pub fn class_name(self) -> &'static str {
		match self {
			EnumClass::CharacterStat => "CharacterStat",
			EnumClass::MoodleType => "MoodleType",
			EnumClass::Perk => "Perk",
			EnumClass::CharacterTrait => "CharacterTrait",
			EnumClass::CombatConfigKey => "CombatConfigKey",
			EnumClass::BodyPartType => "BodyPartType",
		}
	}

	/// The global table that holds the members (`Perks.Aiming`; the members' class is `Perk`).
	pub fn table_name(self) -> &'static str {
		match self {
			EnumClass::Perk => "Perks",
			other => other.class_name(),
		}
	}

	/// The member names in ordinal order.
	pub fn member_names(self) -> Vec<String> {
		match self {
			EnumClass::CharacterStat => STATS
				.iter()
				.map(|(name, _)| *name)
				.chain(EXTRA_STATS.iter().map(|(name, _)| *name))
				.map(str::to_owned)
				.collect(),
			EnumClass::MoodleType => MOODLES.iter().map(|(name, _)| (*name).to_owned()).collect(),
			EnumClass::Perk => Perk::all().map(|perk| perk.id().to_owned()).collect(),
			EnumClass::CharacterTrait => {
				TRAITS.iter().map(|(name, _)| (*name).to_owned()).collect()
			}
			EnumClass::CombatConfigKey => {
				CombatKey::ALL.iter().map(|key| key.name().to_owned()).collect()
			}
			EnumClass::BodyPartType => {
				BodyPart::ALL.iter().map(|part| part.name().to_owned()).collect()
			}
		}
	}
}

/// One member of an enum-like class: the class and the position in [`EnumClass::member_names`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EnumValue {
	pub class: EnumClass,
	pub ordinal: u16,
}

const STATS: [(&str, Stat); 13] = [
	("HUNGER", Stat::Hunger),
	("THIRST", Stat::Thirst),
	("FATIGUE", Stat::Fatigue),
	("STRESS", Stat::Stress),
	("BOREDOM", Stat::Boredom),
	("IDLENESS", Stat::Idleness),
	("ENDURANCE", Stat::Endurance),
	("UNHAPPINESS", Stat::Unhappiness),
	("PANIC", Stat::Panic),
	("WETNESS", Stat::Wetness),
	("INTOXICATION", Stat::Intoxication),
	("SICKNESS", Stat::Sickness),
	("ANGER", Stat::Anger),
];

/// The statistics no rule of ours moves yet: they follow the thirteen above in the class table (spec/sim/player-creation.md PX1).
const EXTRA_STATS: [(&str, ExtraStat); 11] = [
	("DISCOMFORT", ExtraStat::Discomfort),
	("FOOD_SICKNESS", ExtraStat::FoodSickness),
	("FITNESS", ExtraStat::Fitness),
	("MORALE", ExtraStat::Morale),
	("NICOTINE_WITHDRAWAL", ExtraStat::NicotineWithdrawal),
	("PAIN", ExtraStat::Pain),
	("POISON", ExtraStat::Poison),
	("SANITY", ExtraStat::Sanity),
	("TEMPERATURE", ExtraStat::Temperature),
	("ZOMBIE_FEVER", ExtraStat::ZombieFever),
	("ZOMBIE_INFECTION", ExtraStat::ZombieInfection),
];

const MOODLES: [(&str, MoodleType); 13] = [
	("HUNGRY", MoodleType::Hungry),
	("THIRST", MoodleType::Thirst),
	("TIRED", MoodleType::Tired),
	("BORED", MoodleType::Bored),
	("UNHAPPY", MoodleType::Unhappy),
	("STRESS", MoodleType::Stress),
	("PANIC", MoodleType::Panic),
	("WET", MoodleType::Wet),
	("DRUNK", MoodleType::Drunk),
	("SICK", MoodleType::Sick),
	("ANGRY", MoodleType::Angry),
	("ENDURANCE", MoodleType::Endurance),
	("HEAVY_LOAD", MoodleType::HeavyLoad),
];

const TRAITS: [(&str, Trait); 13] = [
	("HEARTY_APPETITE", Trait::HeartyAppetite),
	("LIGHT_EATER", Trait::LightEater),
	("HIGH_THIRST", Trait::HighThirst),
	("LOW_THIRST", Trait::LowThirst),
	("NEEDS_LESS_SLEEP", Trait::NeedsLessSleep),
	("NEEDS_MORE_SLEEP", Trait::NeedsMoreSleep),
	("FAST_LEARNER", Trait::FastLearner),
	("SLOW_LEARNER", Trait::SlowLearner),
	("PACIFIST", Trait::Pacifist),
	("CRAFTY", Trait::Crafty),
	("ORGANIZED", Trait::Organized),
	("DISORGANIZED", Trait::Disorganized),
	("ADRENALINE_JUNKIE", Trait::AdrenalineJunkie),
];

impl EnumValue {
	/// The value with this member name, if the class has it.
	pub fn named(
		class: EnumClass,
		member: &str,
	) -> Option<EnumValue> {
		let ordinal = class.member_names().iter().position(|name| name == member)?;
		Some(EnumValue {
			class,
			ordinal: ordinal as u16,
		})
	}

	/// The member name.
	pub fn name(self) -> String {
		self.class.member_names()[usize::from(self.ordinal)].clone()
	}

	/// The statistic, if this is a `CharacterStat`.
	pub fn stat(self) -> Option<Stat> {
		if self.class != EnumClass::CharacterStat {
			return None;
		}
		STATS.get(usize::from(self.ordinal)).map(|(_, stat)| *stat)
	}

	/// The statistic no rule moves yet, if this is one of those `CharacterStat` members.
	pub fn extra_stat(self) -> Option<ExtraStat> {
		if self.class != EnumClass::CharacterStat {
			return None;
		}
		EXTRA_STATS.get(usize::from(self.ordinal).checked_sub(STATS.len())?).map(|(_, stat)| *stat)
	}

	/// The moodle, if this is a `MoodleType`.
	pub fn moodle(self) -> Option<MoodleType> {
		(self.class == EnumClass::MoodleType).then(|| MOODLES[usize::from(self.ordinal)].1)
	}

	/// The trait, if this is a `CharacterTrait`.
	pub fn character_trait(self) -> Option<Trait> {
		(self.class == EnumClass::CharacterTrait).then(|| TRAITS[usize::from(self.ordinal)].1)
	}

	/// The skill, if this is a `Perk`.
	pub fn perk(self) -> Option<Perk> {
		(self.class == EnumClass::Perk)
			.then(|| Perk::all().nth(usize::from(self.ordinal)))
			.flatten()
	}

	/// The combat configuration key, if this is a `CombatConfigKey`.
	pub fn combat_key(self) -> Option<CombatKey> {
		(self.class == EnumClass::CombatConfigKey)
			.then(|| CombatKey::ALL[usize::from(self.ordinal)])
	}

	/// The body part, if this is a `BodyPartType`.
	pub fn body_part(self) -> Option<BodyPart> {
		(self.class == EnumClass::BodyPartType).then(|| BodyPart::ALL[usize::from(self.ordinal)])
	}
}
