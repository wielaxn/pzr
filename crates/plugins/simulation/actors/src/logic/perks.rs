//! The 42 skills (perks), their groups and the experience totals of each level (spec body-skills "Experience").

/// A skill or skill group. The order is the game's perk list order (`spec/data/perks.tsv`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Perk {
	Combat,
	Axe,
	Blunt,
	SmallBlunt,
	LongBlade,
	SmallBlade,
	Spear,
	Maintenance,
	Firearm,
	Aiming,
	Reloading,
	Crafting,
	Woodwork,
	Carving,
	Cooking,
	Electricity,
	Doctor,
	Glassmaking,
	FlintKnapping,
	Masonry,
	Blacksmith,
	Mechanics,
	Pottery,
	Tailoring,
	MetalWelding,
	Survivalist,
	Fishing,
	PlantScavenging,
	Tracking,
	Trapping,
	PhysicalCategory,
	Fitness,
	Strength,
	Agility,
	Lightfoot,
	Nimble,
	Sprinting,
	Sneak,
	FarmingCategory,
	Farming,
	Husbandry,
	Butchering,
}

/// How many perks there are.
pub const PERK_COUNT: usize = 42;

/// The highest skill level.
pub const MAX_LEVEL: usize = 10;

/// Experience totals at which a level is reached, for level 0 to 10 (probe x3, all 42 skills).
type LevelTotals = [f32; MAX_LEVEL + 1];

/// The totals of 40 of the 42 skills.
const STANDARD_TOTALS: LevelTotals =
	[0.0, 75.0, 225.0, 525.0, 1275.0, 2775.0, 5775.0, 10275.0, 16275.0, 23775.0, 32775.0];
/// The totals of Strength and Fitness.
const PHYSICAL_TOTALS: LevelTotals = [
	0.0, 1500.0, 4500.0, 10500.0, 19500.0, 37500.0, 67500.0, 127500.0, 217500.0, 337500.0, 487500.0,
];

/// One row of the perk list: the id Lua and the scripts use, and the group the perk sits under (probe x3).
struct PerkRow {
	perk: Perk,
	id: &'static str,
	group: Option<Perk>,
}

const fn row(
	perk: Perk,
	id: &'static str,
	group: Option<Perk>,
) -> PerkRow {
	PerkRow {
		perk,
		id,
		group,
	}
}

/// The perk list in `Perk` order.
const PERK_LIST: [PerkRow; PERK_COUNT] = [
	row(Perk::Combat, "Combat", None),
	row(Perk::Axe, "Axe", Some(Perk::Combat)),
	row(Perk::Blunt, "Blunt", Some(Perk::Combat)),
	row(Perk::SmallBlunt, "SmallBlunt", Some(Perk::Combat)),
	row(Perk::LongBlade, "LongBlade", Some(Perk::Combat)),
	row(Perk::SmallBlade, "SmallBlade", Some(Perk::Combat)),
	row(Perk::Spear, "Spear", Some(Perk::Combat)),
	row(Perk::Maintenance, "Maintenance", Some(Perk::Combat)),
	row(Perk::Firearm, "Firearm", None),
	row(Perk::Aiming, "Aiming", Some(Perk::Firearm)),
	row(Perk::Reloading, "Reloading", Some(Perk::Firearm)),
	row(Perk::Crafting, "Crafting", None),
	row(Perk::Woodwork, "Woodwork", Some(Perk::Crafting)),
	row(Perk::Carving, "Carving", Some(Perk::Crafting)),
	row(Perk::Cooking, "Cooking", Some(Perk::Crafting)),
	row(Perk::Electricity, "Electricity", Some(Perk::Crafting)),
	row(Perk::Doctor, "Doctor", Some(Perk::Survivalist)),
	row(Perk::Glassmaking, "Glassmaking", Some(Perk::Crafting)),
	row(Perk::FlintKnapping, "FlintKnapping", Some(Perk::Crafting)),
	row(Perk::Masonry, "Masonry", Some(Perk::Crafting)),
	row(Perk::Blacksmith, "Blacksmith", Some(Perk::Crafting)),
	row(Perk::Mechanics, "Mechanics", Some(Perk::Crafting)),
	row(Perk::Pottery, "Pottery", Some(Perk::Crafting)),
	row(Perk::Tailoring, "Tailoring", Some(Perk::Crafting)),
	row(Perk::MetalWelding, "MetalWelding", Some(Perk::Crafting)),
	row(Perk::Survivalist, "Survivalist", None),
	row(Perk::Fishing, "Fishing", Some(Perk::Survivalist)),
	row(Perk::PlantScavenging, "PlantScavenging", Some(Perk::Survivalist)),
	row(Perk::Tracking, "Tracking", Some(Perk::Survivalist)),
	row(Perk::Trapping, "Trapping", Some(Perk::Survivalist)),
	row(Perk::PhysicalCategory, "PhysicalCategory", None),
	row(Perk::Fitness, "Fitness", Some(Perk::PhysicalCategory)),
	row(Perk::Strength, "Strength", Some(Perk::PhysicalCategory)),
	row(Perk::Agility, "Agility", None),
	row(Perk::Lightfoot, "Lightfoot", Some(Perk::PhysicalCategory)),
	row(Perk::Nimble, "Nimble", Some(Perk::PhysicalCategory)),
	row(Perk::Sprinting, "Sprinting", Some(Perk::PhysicalCategory)),
	row(Perk::Sneak, "Sneak", Some(Perk::PhysicalCategory)),
	row(Perk::FarmingCategory, "FarmingCategory", None),
	row(Perk::Farming, "Farming", Some(Perk::FarmingCategory)),
	row(Perk::Husbandry, "Husbandry", Some(Perk::FarmingCategory)),
	row(Perk::Butchering, "Butchering", Some(Perk::FarmingCategory)),
];

impl Perk {
	/// Every perk, in the order of the perk list.
	pub fn all() -> impl Iterator<Item = Perk> {
		PERK_LIST.iter().map(|row| row.perk)
	}

	/// The id that scripts and Lua use (`Cooking`, `PlantScavenging`, ...).
	pub fn id(self) -> &'static str {
		self.row().id
	}

	/// The perk with this id.
	pub fn from_id(id: &str) -> Option<Perk> {
		PERK_LIST.iter().find(|row| row.id == id).map(|row| row.perk)
	}

	/// The group the perk sits under; none for the groups themselves and for Agility.
	pub fn group(self) -> Option<Perk> {
		self.row().group
	}

	/// The position in the perk list, 0 to 41.
	pub fn index(self) -> usize {
		self as usize
	}

	/// The experience totals at which the perk reaches level 0 to 10.
	pub fn level_totals(self) -> &'static LevelTotals {
		match self {
			Perk::Strength | Perk::Fitness => &PHYSICAL_TOTALS,
			_ => &STANDARD_TOTALS,
		}
	}

	/// Whether the skill is a passive one, raised by the body's own use and not by practice (Fitness and Strength).
	pub fn is_passive(self) -> bool {
		matches!(self, Perk::Fitness | Perk::Strength)
	}

	/// The most experience the perk can hold: the total of level 10.
	pub fn max_experience(self) -> f32 {
		self.level_totals()[MAX_LEVEL]
	}

	/// The level reached with this much experience: the number of totals from level 1 at or below it.
	pub fn level_for_experience(
		self,
		experience: f32,
	) -> u8 {
		let reached = self.level_totals()[1..].iter().filter(|&&total| experience >= total).count();
		reached as u8
	}

	fn row(self) -> &'static PerkRow {
		&PERK_LIST[self.index()]
	}
}
