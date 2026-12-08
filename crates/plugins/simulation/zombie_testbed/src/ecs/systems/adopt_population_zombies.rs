//! Zombies stage: a zombie of the population gets what a placed zombie is made with: a skin, a place in the separation of characters and, with the animation
//! data, an animation.

use pz_actors::ZombieKind;
use pz_actors::placement::Position;
use pz_animation::{AnimationLibrary, AnimationVariables, animation_bundle};
use pz_core::WorldRng;
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World as Entities};
use pz_player::Separation;
use pz_stages::{WorldAgeHours, WorldSeedNumber};
use pz_zombies::logic::population::ZombieLook;

use crate::ecs::components::previous_place::PreviousPlace;
use crate::ecs::components::zombie_skin::ZombieSkin;
use crate::ecs::systems::place_zombies::{ZOMBIE_ANIMATION_KIND, drawn_skin};

/// Keeps the draws of a population zombie's skin apart from the other streams of the world seed.
const ADOPT_STREAM_TAG: u64 = 0x41_444F_5054;

/// Gives every population zombie without a skin its skin (drawn from the world seed and the zombie, as a placed zombie's is), its separation body and its animation.
pub fn adopt_population_zombies(
	entities: &mut Entities,
	resources: &Resources,
) {
	let Some(seed) = resources.read::<WorldSeedNumber>() else {
		return;
	};
	let bare: Vec<(Entity, Position)> = entities
		.query::<(Entity, &Position)>()
		.with::<(&ZombieKind, &ZombieLook)>()
		.without::<&ZombieSkin>()
		.iter()
		.map(|(entity, position)| (entity, *position))
		.collect();
	if bare.is_empty() {
		return;
	}
	let world_age_days = resources.read::<WorldAgeHours>().map_or(0.0, |age| age.0 / HOURS_PER_DAY);
	for (zombie, position) in bare {
		let mut rng = WorldRng::for_stream(seed.0 ^ ADOPT_STREAM_TAG, zombie.to_bits().get());
		let skin = drawn_skin(None, None, world_age_days, &mut rng);
		let _ = entities.insert(zombie, (skin, Separation::ZOMBIE, PreviousPlace(position)));
		if let Some(library) = resources.read::<AnimationLibrary>()
			&& let Some(animation) =
				animation_bundle(&library, ZOMBIE_ANIMATION_KIND, AnimationVariables::default())
		{
			let _ = entities.insert(zombie, animation);
		}
	}
}

const HOURS_PER_DAY: f64 = 24.0;
