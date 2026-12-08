//! Zombies stage: the zombies that were asked to go are taken out of the world, and the ones that were asked for are made.

use pz_actors::{ZombieClothes, ZombieDressing, ZombieKind};
use pz_animation::{AnimationLibrary, AnimationVariables, animation_bundle};
use pz_core::WorldRng;
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World as Entities};
use pz_player::Separation;
use pz_stages::{WorldAgeHours, WorldSeedNumber};
use pz_zombies::logic::population::{Outfit, ZombieLook};
use pz_zombies::{
	AttackOutcome, Fight, Inert, NoAttack, Wanderer, ZombieBody, ZombieLore, ZombieTunables,
	new_zombie,
};

use crate::ecs::components::previous_place::PreviousPlace;
use crate::ecs::components::zombie_skin::ZombieSkin;
use crate::ecs::resources::zombie_placements::ZombiePlacements;
use crate::logic::skin::{ZOMBIE_SKINS, rot_stage_at_age};
use crate::types::placement_request::PlacementRequest;

/// The animation set and action group of a zombie.
pub const ZOMBIE_ANIMATION_KIND: &str = "zombie";
const HOURS_PER_DAY: f64 = 24.0;
/// Keeps the placement's streams apart from the other streams of the world seed.
const PLACEMENT_STREAM_TAG: u64 = 0x2D07_BED5;
/// The roll of the rot stage is one uniform draw of 0 to 99 (render/models-materials MM2).
const ROT_ROLL_SIDES: u64 = 100;

/// Makes each zombie in the queue and notes it as placed. The look and the skin come from the request or from the zombie's own stream,
/// which is keyed by how many zombies were made before it, so a run places the same zombies every time.
pub fn place_zombies(
	entities: &mut Entities,
	resources: &Resources,
) {
	let Some(mut placements) = resources.write::<ZombiePlacements>() else {
		return;
	};
	if placements.take_removal_ask() {
		for zombie in placements.take_placed() {
			let _ = entities.despawn(zombie);
		}
	}
	let requests = placements.take_waiting();
	if requests.is_empty() {
		return;
	}
	let (Some(tunables), Some(seed)) =
		(resources.read::<ZombieTunables>(), resources.read::<WorldSeedNumber>())
	else {
		return;
	};
	let world_age_days = resources.read::<WorldAgeHours>().map_or(0.0, |age| age.0 / HOURS_PER_DAY);
	for request in requests {
		let serial = placements.made();
		let mut rng = WorldRng::for_stream(seed.0 ^ PLACEMENT_STREAM_TAG, serial);
		let dressing = resources.read::<ZombieDressing>().map(|dressing| dressing.clone());
		let zombie =
			spawn_zombie(entities, &tunables, &request, world_age_days, dressing.as_ref(), &mut rng);
		if let Some(library) = resources.read::<AnimationLibrary>()
			&& let Some(animation) =
				animation_bundle(&library, ZOMBIE_ANIMATION_KIND, AnimationVariables::default())
		{
			let _ = entities.insert(zombie, animation);
		}
		placements.note_placed(zombie);
	}
}

/// The clothes a placed zombie is made in: the garments the tester pinned, else the outfit's draws. A pinned list the install cannot dress is told on the error
/// output and leaves the zombie bare.
// pzr:ext D1560 a zombie can be dressed from a tester's list of item types instead of the outfit's draws
fn clothes_of(
	dressing: &ZombieDressing,
	request: &PlacementRequest,
	rng: &mut WorldRng,
) -> ZombieClothes {
	let Some(garments) = &request.worn else {
		return dressing.dress_outfit(&request.outfit, request.female, rng);
	};
	dressing.dress_pinned(garments, rng).unwrap_or_else(|why| {
		eprintln!("WARNING: zombie worn list: {why}");
		dressing.dress_outfit("", request.female, rng)
	})
}

/// A zombie's skin: the one asked for, else one of the four at random, and the rot stage asked for or the one the world's age and a draw give.
pub(crate) fn drawn_skin(
	skin_index: Option<u8>,
	rot_stage: Option<u8>,
	world_age_days: f64,
	rng: &mut WorldRng,
) -> ZombieSkin {
	ZombieSkin {
		index: skin_index.unwrap_or_else(|| rng.below(u64::from(ZOMBIE_SKINS)) as u8),
		rot_stage: rot_stage
			.unwrap_or_else(|| rot_stage_at_age(world_age_days, rng.below(ROT_ROLL_SIDES) as u8)),
	}
}

fn spawn_zombie(
	entities: &mut Entities,
	tunables: &ZombieTunables,
	request: &PlacementRequest,
	world_age_days: f64,
	dressing: Option<&ZombieDressing>,
	rng: &mut WorldRng,
) -> Entity {
	let lore = ZombieLore {
		speed: request.speed.unwrap_or(ZombieLore::STOCK.speed),
		..ZombieLore::STOCK
	};
	let body = new_zombie(tunables, &lore, request.crawler, request.position, request.facing, rng);
	let zombie = entities.spawn(body);
	let skin = drawn_skin(request.skin_index, request.rot_stage, world_age_days, rng);
	let look = ZombieLook {
		outfit: Outfit(request.outfit.clone()),
		female: request.female,
	};
	let _ = entities.insert(
		zombie,
		(ZombieKind, look, skin, Separation::ZOMBIE, PreviousPlace(request.position)),
	);
	if let Some(dressing) = dressing {
		let _ = entities.insert_one(zombie, clothes_of(dressing, request, rng));
	}
	if request.active {
		let _ = entities.insert_one(zombie, Wanderer::default());
		if !request.attacks {
			let _ = entities.insert_one(zombie, NoAttack);
		}
	} else {
		let _ = entities.insert_one(zombie, Inert);
	}
	if let Some(health) = request.health {
		let _ = entities.insert(
			zombie,
			(
				ZombieBody {
					health,
					recent_hits: 0,
					last_hit: None,
					crawler_flag: false,
					slide: None,
				},
				Fight::free(),
				AttackOutcome::Pending,
			),
		);
	}
	zombie
}
