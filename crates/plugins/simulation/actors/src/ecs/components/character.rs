//! What a character is made of: the body statistics, the moodle levels, the traits, the skills, the carrying state, where the
//! character stands in the sense the rules read, and an inventory that is a container in the item store.

use pz_items::inventory::{CharacterTraits, ContainerId, ItemStore};

use crate::ecs::components::player_kind::PlayerKind;
use crate::ecs::components::skills::Skills;
use crate::logic::body_parts::Injuries;
use crate::logic::experience::ProfessionBoosts;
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
	pub traits: TraitSet,
	pub profession: ProfessionBoosts,
	/// Whether the character starts inside a room. The oracle's scenario player starts indoors unless a case says not.
	pub in_room: bool,
}

impl Default for CharacterSpec {
	fn default() -> Self {
		CharacterSpec {
			traits: TraitSet::new(),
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
	Movement,
);

/// Makes the components of a new character, including its inventory container in `items`.
pub fn new_character(
	items: &mut ItemStore,
	spec: CharacterSpec,
) -> CharacterBundle {
	let inventory = Inventory {
		container: items.add_character_inventory(),
	};
	(
		PlayerKind,
		BodyStats::new(),
		Moodles::new(),
		spec.traits,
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
		Movement::default(),
	)
}

/// C3: the traits that change how much a bag holds, read from the character's trait set.
pub fn capacity_traits(traits: TraitSet) -> CharacterTraits {
	CharacterTraits {
		organized: traits.has(Trait::Organized),
		disorganized: traits.has(Trait::Disorganized),
	}
}
