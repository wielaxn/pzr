//! Zombies stage: a zombie made in an outfit that has no clothes yet is dressed: its garments are drawn once, and the renderer and the melee hits both read them
//! (spec `data/clothing-outfits.md` O3 to O9; `sim/weapon-melee.md` WM8a).

use pz_actors::{ZombieClothes, ZombieDressing};
use pz_core::rng::WorldRng;
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};
use pz_stages::WorldSeedNumber;

use crate::logic::population::ZombieLook;

/// Keeps the draws of a zombie's clothes apart from the other streams of the world seed.
const DRESS_STREAM_TAG: u64 = 0x4452_4553;

/// Dresses each zombie that has an outfit and no clothes, from its own stream (the world seed and the zombie), when the game has the files to dress by.
/// A game without them leaves the zombies bare.
// pzr:dev D1591 a zombie of a game with no `ZombieDressing` is made bare: no garments, no armour, nothing drawn on it; the original dresses every zombie it makes
pub fn dress_zombies(
	world: &mut World,
	resources: &Resources,
) {
	let (Some(dressing), Some(seed)) = (
		resources.read::<ZombieDressing>().map(|dressing| dressing.clone()),
		resources.read::<WorldSeedNumber>(),
	) else {
		return;
	};
	let undressed: Vec<(Entity, ZombieLook)> = world
		.query::<(Entity, &ZombieLook)>()
		.without::<&ZombieClothes>()
		.iter()
		.map(|(entity, look)| (entity, look.clone()))
		.collect();
	for (zombie, look) in undressed {
		let mut rng = WorldRng::for_stream(seed.0 ^ DRESS_STREAM_TAG, zombie.to_bits().get());
		let clothes = dressing.dress_outfit(&look.outfit.0, look.female, &mut rng);
		let _ = world.insert_one(zombie, clothes);
	}
}

/// The system runs only in a game that has the files to dress zombies by.
pub fn dressing_is_present(resources: &Resources) -> bool {
	resources.contains::<ZombieDressing>()
}
