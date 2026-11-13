//! The character traits that the body, skill and container rules read (spec body-skills B1 to B3, X2; items-containers C3).

/// A trait that changes how statistics move, how fast skills grow or how much a bag holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trait {
	HeartyAppetite,
	LightEater,
	HighThirst,
	LowThirst,
	NeedsLessSleep,
	NeedsMoreSleep,
	FastLearner,
	SlowLearner,
	Pacifist,
	Crafty,
	Organized,
	Disorganized,
	AdrenalineJunkie,
}

impl Trait {
	/// The traits above with their registered identifiers (spec character-definitions V8).
	const IDENTIFIERS: [(Trait, &'static str); 13] = [
		(Trait::HeartyAppetite, "base:heartyappetite"),
		(Trait::LightEater, "base:lighteater"),
		(Trait::HighThirst, "base:highthirst"),
		(Trait::LowThirst, "base:lowthirst"),
		(Trait::NeedsLessSleep, "base:needslesssleep"),
		(Trait::NeedsMoreSleep, "base:needsmoresleep"),
		(Trait::FastLearner, "base:fastlearner"),
		(Trait::SlowLearner, "base:slowlearner"),
		(Trait::Pacifist, "base:pacifist"),
		(Trait::Crafty, "base:crafty"),
		(Trait::Organized, "base:organized"),
		(Trait::Disorganized, "base:disorganized"),
		(Trait::AdrenalineJunkie, "base:adrenalinejunkie"),
	];

	/// The trait with this registered identifier, if the rules here read it.
	pub fn from_identifier(identifier: &str) -> Option<Trait> {
		Self::IDENTIFIERS.iter().find(|(_, known)| *known == identifier).map(|(found, _)| *found)
	}

	/// The registered identifier of the trait (`base:organized`).
	pub fn identifier(self) -> &'static str {
		Self::IDENTIFIERS.iter().find(|(known, _)| *known == self).map_or("", |(_, id)| id)
	}

	/// Every trait the rules read.
	pub fn all() -> impl Iterator<Item = Trait> {
		Self::IDENTIFIERS.iter().map(|(known, _)| *known)
	}

	fn bit(self) -> u16 {
		1 << (self as u16)
	}
}

/// The traits a character has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TraitSet {
	bits: u16,
}

impl TraitSet {
	/// A character with no traits.
	pub fn new() -> Self {
		Self::default()
	}

	/// Gives the character a trait.
	pub fn add(
		&mut self,
		which: Trait,
	) {
		self.bits |= which.bit();
	}

	/// Whether the character has the trait.
	pub fn has(
		&self,
		which: Trait,
	) -> bool {
		self.bits & which.bit() != 0
	}
}
