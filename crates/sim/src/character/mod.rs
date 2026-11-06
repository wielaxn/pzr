//! A character: what a person in the world is made of, composed from the `pz-actors` rules and the `pz-items`
//! inventory.
//!
//! A character is an entity of kind player with these components: the body statistics, the moodle levels, the traits,
//! the skills, the carrying state, where the character stands, and the inventory (a container in the world's item
//! store). The Characters phase ([`update`]) runs the body update over all of them in entity order; the world's
//! character methods (`World::spawn_character` and the others) are the ways to change one from outside a tick.
//!
//! Spec: `spec/sim/body-skills.md` for the body update (an idle, awake character that is not moving, sitting or in a
//! vehicle, with no infection or sounds around it) and `spec/sim/movement-combat.md` for the injuries and the speed
//! variables ([`movement_update`], the Movement phase).

pub(crate) mod movement_update;
mod skills;
pub(crate) mod update;

pub use skills::Skills;

use pz_actors::body_parts::Injuries;
use pz_actors::experience::ProfessionBoosts;
use pz_actors::moodles::Moodles;
use pz_actors::movement::Movement;
use pz_actors::stats::BodyStats;
use pz_actors::traits::{Trait, TraitSet};
use pz_entities::{Handle, PlayerKind};
use pz_items::inventory::{CharacterTraits, ContainerId, ItemStore};

use crate::context::PhaseContext;
use crate::error::SimError;

/// S1: the character's own carry factor, 1 unless something sets it.
pub const DEFAULT_CARRY_FACTOR: f32 = 1.0;

/// How the body update sees the character's carrying state between updates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarryState {
	/// S1: the weight the hunger, thirst and sickness moodles took off at the last update. The next update's
	/// maximum weight uses it, not the current levels.
	pub last_moodle_reduction: i32,
	/// S1: multiplies the maximum weight at the end.
	pub carry_factor: f32,
}

/// Where the character stands, as far as the rules read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Surroundings {
	/// B5: whether the character stands inside a room (boredom and idleness differ outdoors).
	pub in_room: bool,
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
pub(crate) fn new_character(items: &mut ItemStore, spec: CharacterSpec) -> CharacterBundle {
	let inventory = Inventory {
		container: items.add_character_inventory(),
	};
	(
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

/// Records the spawn of a character from inside a phase or a hook; it appears at the next boundary. The handle is
/// good from now on, but names nothing (it is stale) until the boundary.
pub fn spawn_character(ctx: &mut PhaseContext<'_>, spec: CharacterSpec) -> Handle {
	let handle = ctx.entities.reserve::<PlayerKind>();
	let bundle = new_character(ctx.items, spec);
	ctx.commands
		.spawn_reserved::<PlayerKind, _>(handle, bundle)
		.expect("a handle reserved for the player kind is spawned as a player");
	handle
}

/// Records the removal of a character from inside a phase or a hook; it goes at the next boundary. The inventory
/// container stays in the item store.
pub fn despawn_character(ctx: &mut PhaseContext<'_>, handle: Handle) -> Result<(), SimError> {
	let id = ctx.entities.resolve(handle)?;
	ctx.commands.despawn(id);
	Ok(())
}
