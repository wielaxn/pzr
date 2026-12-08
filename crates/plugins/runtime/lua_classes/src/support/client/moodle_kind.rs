//! The moodles the panel can show: the 26 of the stock's list, with the picture, the translation key and the enum name of each
//! (spec/ui/body-and-moodles.md BM2, BM6).

use pz_actors::moodles::MoodleType;

/// One kind of moodle, in the order of the stock's list (BM2). Most have no rule in the simulation yet and read level 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoodleKind {
	Endurance,
	Tired,
	Hungry,
	Panic,
	Sick,
	Bored,
	Unhappy,
	Bleeding,
	Wet,
	HasACold,
	Angry,
	Stress,
	Thirst,
	Injured,
	Pain,
	HeavyLoad,
	Drunk,
	Dead,
	Zombie,
	NoxiousSmell,
	FoodEaten,
	Hyperthermia,
	Hypothermia,
	Windchill,
	CantSprint,
	Uncomfortable,
}

/// How many kinds there are.
pub const MOODLE_KIND_COUNT: usize = 26;

/// What is fixed about a kind: its enum name, the stem of its translation keys and the stem of its own picture's file (BM2, BM6).
struct KindFacts {
	kind: MoodleKind,
	enum_name: &'static str,
	key_stem: &'static str,
	picture_stem: &'static str,
}

const fn facts(
	kind: MoodleKind,
	enum_name: &'static str,
	key_stem: &'static str,
	picture_stem: &'static str,
) -> KindFacts {
	KindFacts {
		kind,
		enum_name,
		key_stem,
		picture_stem,
	}
}

const FACTS: [KindFacts; MOODLE_KIND_COUNT] = [
	facts(MoodleKind::Endurance, "ENDURANCE", "Endurance", "Status_DifficultyBreathing"),
	facts(MoodleKind::Tired, "TIRED", "Tired", "Mood_Sleepy"),
	facts(MoodleKind::Hungry, "HUNGRY", "Hungry", "Status_Hunger"),
	facts(MoodleKind::Panic, "PANIC", "Panic", "Mood_Panicked"),
	facts(MoodleKind::Sick, "SICK", "Sick", "Mood_Nauseous"),
	facts(MoodleKind::Bored, "BORED", "Bored", "Mood_Bored"),
	facts(MoodleKind::Unhappy, "UNHAPPY", "Unhappy", "Mood_Sad"),
	facts(MoodleKind::Bleeding, "BLEEDING", "Bleeding", "Status_Bleeding"),
	facts(MoodleKind::Wet, "WET", "Wet", "Status_Wet"),
	facts(MoodleKind::HasACold, "HAS_A_COLD", "HasACold", "Mood_Ill"),
	facts(MoodleKind::Angry, "ANGRY", "Angry", "Mood_Angry"),
	facts(MoodleKind::Stress, "STRESS", "Stress", "Mood_Stressed"),
	facts(MoodleKind::Thirst, "THIRST", "Thirst", "Status_Thirst"),
	facts(MoodleKind::Injured, "INJURED", "Injured", "Status_InjuredMinor"),
	facts(MoodleKind::Pain, "PAIN", "Pain", "Mood_Pained"),
	facts(MoodleKind::HeavyLoad, "HEAVY_LOAD", "HeavyLoad", "Status_HeavyLoad"),
	facts(MoodleKind::Drunk, "DRUNK", "Drunk", "Mood_Drunk"),
	facts(MoodleKind::Dead, "DEAD", "Dead", "Mood_Dead"),
	facts(MoodleKind::Zombie, "ZOMBIE", "Zombie", "Mood_Zombified"),
	facts(MoodleKind::NoxiousSmell, "NOXIOUS_SMELL", "NoxiousSmell", "Mood_NoxiousSmell"),
	facts(MoodleKind::FoodEaten, "FOOD_EATEN", "FoodEaten", "Status_Hunger"),
	facts(MoodleKind::Hyperthermia, "HYPERTHERMIA", "Hyperthermia", "Status_TemperatureHot"),
	facts(MoodleKind::Hypothermia, "HYPOTHERMIA", "Hypothermia", "Status_TemperatureLow"),
	facts(MoodleKind::Windchill, "WINDCHILL", "Windchill", "Status_Windchill"),
	facts(MoodleKind::CantSprint, "CANT_SPRINT", "CantSprint", "Status_MovementRestricted"),
	facts(MoodleKind::Uncomfortable, "UNCOMFORTABLE", "Uncomfortable", "Mood_Discomfort"),
];

impl MoodleKind {
	/// Every kind in the stock's list order.
	pub const ALL: [MoodleKind; MOODLE_KIND_COUNT] = [
		MoodleKind::Endurance,
		MoodleKind::Tired,
		MoodleKind::Hungry,
		MoodleKind::Panic,
		MoodleKind::Sick,
		MoodleKind::Bored,
		MoodleKind::Unhappy,
		MoodleKind::Bleeding,
		MoodleKind::Wet,
		MoodleKind::HasACold,
		MoodleKind::Angry,
		MoodleKind::Stress,
		MoodleKind::Thirst,
		MoodleKind::Injured,
		MoodleKind::Pain,
		MoodleKind::HeavyLoad,
		MoodleKind::Drunk,
		MoodleKind::Dead,
		MoodleKind::Zombie,
		MoodleKind::NoxiousSmell,
		MoodleKind::FoodEaten,
		MoodleKind::Hyperthermia,
		MoodleKind::Hypothermia,
		MoodleKind::Windchill,
		MoodleKind::CantSprint,
		MoodleKind::Uncomfortable,
	];

	/// The position of the kind in [`MoodleKind::ALL`].
	pub fn index(self) -> usize {
		self as usize
	}

	fn facts(self) -> &'static KindFacts {
		&FACTS[self.index()]
	}

	/// The kind the simulation's moodle stands for.
	pub fn of_actor(moodle: MoodleType) -> MoodleKind {
		match moodle {
			MoodleType::Hungry => MoodleKind::Hungry,
			MoodleType::Thirst => MoodleKind::Thirst,
			MoodleType::Tired => MoodleKind::Tired,
			MoodleType::Bored => MoodleKind::Bored,
			MoodleType::Unhappy => MoodleKind::Unhappy,
			MoodleType::Stress => MoodleKind::Stress,
			MoodleType::Panic => MoodleKind::Panic,
			MoodleType::Wet => MoodleKind::Wet,
			MoodleType::Drunk => MoodleKind::Drunk,
			MoodleType::Sick => MoodleKind::Sick,
			MoodleType::Angry => MoodleKind::Angry,
			MoodleType::Endurance => MoodleKind::Endurance,
			MoodleType::HeavyLoad => MoodleKind::HeavyLoad,
			MoodleType::Bleeding => MoodleKind::Bleeding,
			MoodleType::Injured => MoodleKind::Injured,
			MoodleType::Pain => MoodleKind::Pain,
			MoodleType::Dead => MoodleKind::Dead,
			MoodleType::Zombie => MoodleKind::Zombie,
			MoodleType::FoodEaten => MoodleKind::FoodEaten,
		}
	}

	/// The kind whose enum member has this name (`HAS_A_COLD`).
	pub fn from_enum_name(name: &str) -> Option<MoodleKind> {
		FACTS.iter().find(|facts| facts.enum_name == name).map(|facts| facts.kind)
	}

	/// The stem of the translation keys: `Moodles_<stem>_lvl<level>` and `Moodles_<stem>_desc_lvl<level>` (BM6).
	pub fn key_stem(self) -> &'static str {
		self.facts().key_stem
	}

	/// The file of the moodle's own picture inside the icon-size folder (BM2).
	pub fn picture_file(self) -> String {
		format!("{}.png", self.facts().picture_stem)
	}

	/// Whether the moodle's background tints toward the good colour (BM3: only Food Eaten).
	pub fn is_good(self) -> bool {
		self == MoodleKind::FoodEaten
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_facts_follow_the_order_of_the_kinds() {
		for (at, kind) in MoodleKind::ALL.iter().enumerate() {
			assert_eq!(kind.index(), at);
			assert_eq!(FACTS[at].kind, *kind);
		}
	}

	#[test]
	fn a_kind_is_found_by_its_enum_name() {
		assert_eq!(MoodleKind::from_enum_name("HAS_A_COLD"), Some(MoodleKind::HasACold));
		assert_eq!(MoodleKind::from_enum_name("NOT_A_MOODLE"), None);
	}

	#[test]
	fn every_modelled_moodle_has_a_kind() {
		for moodle in MoodleType::ALL {
			assert!(!MoodleKind::of_actor(moodle).key_stem().is_empty(), "{moodle:?} has no kind");
		}
	}
}
