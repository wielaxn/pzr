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

use super::perk_facts::OTHER_MEMBERS;

/// An enum-like class of the Lua API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnumClass {
	CharacterStat,
	MoodleType,
	Perk,
	CharacterTrait,
	CombatConfigKey,
	BodyPartType,
	BloodBodyPartType,
	CharacterActionAnims,
	Metabolics,
	BehaviorResult,
}

impl EnumClass {
	/// Every enum-like class, in install order.
	pub const ALL: [EnumClass; 10] = [
		EnumClass::CharacterStat,
		EnumClass::MoodleType,
		EnumClass::Perk,
		EnumClass::CharacterTrait,
		EnumClass::CombatConfigKey,
		EnumClass::BodyPartType,
		EnumClass::BloodBodyPartType,
		EnumClass::CharacterActionAnims,
		EnumClass::Metabolics,
		EnumClass::BehaviorResult,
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
			EnumClass::BloodBodyPartType => "BloodBodyPartType",
			EnumClass::CharacterActionAnims => "CharacterActionAnims",
			EnumClass::Metabolics => "Metabolics",
			EnumClass::BehaviorResult => "BehaviorResult",
		}
	}

	/// The package the class lives in.
	pub fn package(self) -> &'static str {
		match self {
			EnumClass::BloodBodyPartType => "zombie.characterTextures",
			_ => "zombie.enums",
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
			EnumClass::Perk => Perk::all()
				.map(|perk| perk.id().to_owned())
				.chain(OTHER_MEMBERS.iter().map(|(name, _)| (*name).to_owned()))
				.collect(),
			EnumClass::CharacterTrait => {
				TRAITS.iter().map(|(name, _)| (*name).to_owned()).collect()
			}
			EnumClass::CombatConfigKey => {
				CombatKey::ALL.iter().map(|key| key.name().to_owned()).collect()
			}
			EnumClass::BodyPartType => BodyPart::ALL
				.iter()
				.map(|part| part.name().to_owned())
				.chain([BODY_PART_END.to_owned()])
				.collect(),
			EnumClass::BloodBodyPartType => BodyPart::ALL
				.iter()
				.map(|part| part.name().to_owned())
				.chain([BLOOD_BACK.to_owned(), BODY_PART_END.to_owned()])
				.collect(),
			EnumClass::CharacterActionAnims => names_of(&ACTION_ANIMS),
			EnumClass::Metabolics => names_of(&METABOLICS),
			EnumClass::BehaviorResult => names_of(&BEHAVIOR_RESULTS),
		}
	}
}

/// The member of `BodyPartType` after the 17 parts: it stands for "no part" and its position is the count of parts.
const BODY_PART_END: &str = "MAX";

/// The member of `BloodBodyPartType` after the 17 parts of the body: the back, which only clothes and blood lie on.
const BLOOD_BACK: &str = "Back";

fn names_of(names: &[&str]) -> Vec<String> {
	names.iter().map(|name| (*name).to_owned()).collect()
}

/// The animations an action can name (`CharacterActionAnims`), as the Lua API lists them.
const ACTION_ANIMS: [&str; 23] = [
	"Bandage",
	"Build",
	"BuildLow",
	"Chop_tree",
	"Craft",
	"Destroy",
	"Dig",
	"DigHoe",
	"DigPickAxe",
	"DigShovel",
	"DigTrowel",
	"Disassemble",
	"Drink",
	"Eat",
	"InsertBullets",
	"None",
	"Paint",
	"Pour",
	"Read",
	"Reload",
	"RemoveBullets",
	"Shave",
	"TakePills",
];

/// The named activities the energy code takes a target from (`Metabolics`), as the Lua API lists them.
const METABOLICS: [&str; 24] = [
	"ClimbRope",
	"Default",
	"DefaultExercise",
	"DiggingSpade",
	"DrivingCar",
	"Fitness",
	"FitnessHeavy",
	"ForestryAxe",
	"HeavyDomestic",
	"HeavyWork",
	"JumpFence",
	"LightDomestic",
	"LightWork",
	"MAX",
	"MediumWork",
	"Running10kmh",
	"Running15kmh",
	"SeatedResting",
	"SedentaryActivity",
	"Sleeping",
	"StandingAtRest",
	"UsingTools",
	"Walking2kmh",
	"Walking5kmh",
];

/// What the path finder's update answers (`BehaviorResult`).
const BEHAVIOR_RESULTS: [&str; 3] = ["Failed", "Succeeded", "Working"];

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

const MOODLES: [(&str, MoodleType); 19] = [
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
	("BLEEDING", MoodleType::Bleeding),
	("INJURED", MoodleType::Injured),
	("PAIN", MoodleType::Pain),
	("DEAD", MoodleType::Dead),
	("ZOMBIE", MoodleType::Zombie),
	("FOOD_EATEN", MoodleType::FoodEaten),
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
		if self.class != EnumClass::BodyPartType {
			return None;
		}
		BodyPart::ALL.get(usize::from(self.ordinal)).copied()
	}

	/// The position of this member in the game's order of the parts when it is a `BloodBodyPartType` (the 17 body parts, the back, then `MAX`).
	pub fn blood_part_index(self) -> Option<usize> {
		(self.class == EnumClass::BloodBodyPartType).then_some(usize::from(self.ordinal))
	}

	/// Whether this is the `BodyPartType` member that stands after the last part (`MAX`).
	pub fn is_body_part_end(self) -> bool {
		self.class == EnumClass::BodyPartType && usize::from(self.ordinal) == BodyPart::ALL.len()
	}
}
