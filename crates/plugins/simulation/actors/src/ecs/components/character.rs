//! What a character is made of: the body statistics, the moodle levels, the traits, the skills, the carrying state, where the
//! character stands in the sense the rules read, and an inventory that is a container in the item store.

use pz_items::inventory::{CharacterTraits, ContainerId, ItemStore};

use crate::ecs::components::known_recipes::KnownRecipes;
use crate::ecs::components::known_traits::KnownTraits;
use crate::ecs::components::nutrition::Nutrition;
use crate::ecs::components::player_kind::PlayerKind;
use crate::ecs::components::skills::Skills;
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_parts::Injuries;
use crate::logic::experience::ProfessionBoosts;
use crate::logic::extra_stats::ExtraStats;
use crate::logic::moodles::Moodles;
use crate::logic::movement::Movement;
use crate::logic::stats::BodyStats;
use crate::logic::traits::{Trait, TraitSet};

/// S1: the character's own carry factor, 1 unless something sets it.
pub const DEFAULT_CARRY_FACTOR: f32 = 1.0;

/// How the body update sees the character's carrying state between updates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarryState {
	/// S1: the weight the hunger, thirst and sickness moodles took off at the last update. The next update's maximum weight uses it,
	/// not the current levels.
	pub last_moodle_reduction: i32,
	/// S1: multiplies the maximum weight at the end.
	pub carry_factor: f32,
}

/// Where the character stands, as far as the rules read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surroundings {
	/// B5: whether the character stands inside a room (boredom and idleness differ outdoors).
	pub in_room: bool,
	/// PL-V2: what the ground under the character (wet natural ground outdoors, sand) takes off the base speed. Zero until the plugin
	/// that knows the ground sets it.
	pub ground_speed_penalty: f32,
}

/// The character's own inventory: a container in the world's item store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory {
	pub container: ContainerId,
}

/// What a new character starts with.
#[derive(Debug, Clone)]
pub struct CharacterSpec {
	/// The traits the rules read.
	pub traits: TraitSet,
	/// Every trait the character has, by identifier; the rule traits above are added to it when they are not listed.
	pub known_traits: KnownTraits,
	pub profession: ProfessionBoosts,
	/// Whether the character starts inside a room. The oracle's scenario player starts indoors unless a case says not.
	pub in_room: bool,
}

impl Default for CharacterSpec {
	fn default() -> Self {
		CharacterSpec {
			traits: TraitSet::new(),
			known_traits: KnownTraits::new(),
			profession: ProfessionBoosts::none(),
			in_room: true,
		}
	}
}

/// The components every character is spawned with.
pub type CharacterBundle = (
	PlayerKind,
	BodyStats,
	Moodles,
	TraitSet,
	Skills,
	CarryState,
	Surroundings,
	Inventory,
	Injuries,
	BodyHealth,
	Movement,
	KnownTraits,
	KnownRecipes,
	Nutrition,
	ExtraStats,
);

/// Makes the components of a new character, including its inventory container in `items`.
pub fn new_character(
	items: &mut ItemStore,
	spec: CharacterSpec,
) -> CharacterBundle {
	let inventory = Inventory {
		container: items.add_character_inventory(),
	};
	let (traits, known_traits) = agreeing_traits(spec.traits, spec.known_traits);
	(
		PlayerKind,
		BodyStats::new(),
		Moodles::new(),
		traits,
		Skills::new(spec.profession),
		CarryState {
			last_moodle_reduction: 0,
			carry_factor: DEFAULT_CARRY_FACTOR,
		},
		Surroundings {
			in_room: spec.in_room,
			ground_speed_penalty: 0.0,
		},
		inventory,
		Injuries::new(),
		BodyHealth::default(),
		Movement::default(),
		known_traits,
		KnownRecipes::new(),
		Nutrition::default(),
		ExtraStats::new(),
	)
}

/// The rule traits and the full list of a new character, made to agree: a rule trait missing from either is added to it.
fn agreeing_traits(
	mut rule_traits: TraitSet,
	mut known: KnownTraits,
) -> (TraitSet, KnownTraits) {
	for held in Trait::all() {
		if rule_traits.has(held) {
			known.add(held.identifier());
		} else if known.has(held.identifier()) {
			rule_traits.add(held);
		}
	}
	(rule_traits, known)
}

/// C3: the traits that change how much a bag holds, read from the character's trait set.
pub fn capacity_traits(traits: TraitSet) -> CharacterTraits {
	CharacterTraits {
		organized: traits.has(Trait::Organized),
		disorganized: traits.has(Trait::Disorganized),
	}
}
