//! One cell of the sight table (client-rates S1 to S8): many zombies at a distance from a standing player, each facing away from it by an
//! angle, and how many have a target after the first updates.

use std::f64::consts::TAU;

use pz_actors::placement::Facing;
use pz_core::WorldRng;
use pz_entities::hecs::Entity as Handle;
use serde_json::{Value, json};

use crate::scenes::{lore, open_world, player_at};
use pz_zombies::SpeedOption;

const PLAYER_SQUARE: f64 = 40.5;
/// Zombies in one run of the arena; the cell is filled with as many runs as it needs.
const ZOMBIES_PER_WORLD: usize = 400;
/// The updates the zombies get; a zombie notices on its first.
const UPDATES: u64 = 6;

pub fn run(scene: &Value) -> Result<Value, String> {
	let sight = scene["sight"].as_u64().ok_or("sight: no sight")? as u8;
	let offset = scene["offset"].as_f64().ok_or("sight: no offset")?.to_radians();
	let distance = scene["distance"].as_f64().ok_or("sight: no distance")?;
	let wanted = scene["n"].as_u64().ok_or("sight: no n")? as usize;
	let mut rng = WorldRng::from_seed(scene["seed"].as_u64().unwrap_or(1));
	let (mut hits, mut counted) = (0, 0);
	while counted < wanted {
		let count = ZOMBIES_PER_WORLD.min(wanted - counted);
		hits += noticed_in_one_world(&mut rng, sight, offset, distance, count);
		counted += count;
	}
	Ok(json!({
		"kind": "sight", "sight": sight, "stance": scene["stance"], "offset": scene["offset"],
		"distance": scene["distance"], "hit": hits, "n": counted,
	}))
}

fn noticed_in_one_world(
	rng: &mut WorldRng,
	sight: u8,
	offset: f64,
	distance: f64,
	count: usize,
) -> usize {
	let mut world = open_world(rng.next_u64());
	player_at(&mut world, PLAYER_SQUARE, PLAYER_SQUARE);
	let zombies: Vec<Handle> = (0..count)
		.map(|_| {
			let bearing = rng.unit_f64() * TAU;
			let side = if rng.chance(0.5) {
				1.0
			} else {
				-1.0
			};
			let (x, y) = (
				PLAYER_SQUARE + distance * bearing.cos(),
				PLAYER_SQUARE + distance * bearing.sin(),
			);
			let toward_player = (PLAYER_SQUARE - y).atan2(PLAYER_SQUARE - x);
			let facing = Facing(toward_player + side * offset);
			world.spawn_zombie(
				&lore(SpeedOption::Shamblers, sight, 2),
				false,
				crate::scenes::at(x, y),
				facing,
			)
		})
		.collect();
	world.run_ticks(UPDATES);
	zombies
		.iter()
		.filter(|z| world.zombie_mind(**z).is_ok_and(|mind| mind.target().is_some()))
		.count()
}
