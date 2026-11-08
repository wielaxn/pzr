//! A zombie with a target ignores a loud sound on the far side (noise-hearing N9, oracle): shamblers 8 squares from a standing player
//! notice it, then a sound of radius 40 and volume 40 is made 25 squares on the other side, and each zombie is asked after 5 s whether it
//! still has the player as its target.

use pz_actors::placement::Facing;
use pz_entities::hecs::Entity as Handle;
use pz_zombies::SpeedOption;
use serde_json::{Value, json};

use crate::scenes::{at, lore, open_world, player_at, run_seconds, shout};

const TRIALS: u64 = 10;
const ZOMBIES_PER_TRIAL: usize = 3;
const PLAYER_SQUARE: f64 = 40.5;
const ZOMBIE_DISTANCE: f64 = 8.0;
const SOUND_DISTANCE: i32 = 25;
const NOTICE_SECONDS: f64 = 1.0;
const AFTER_SOUND_SECONDS: f64 = 5.0;

pub fn run(_scene: &Value) -> Result<Value, String> {
	let mut ends = Vec::new();
	for trial in 0..TRIALS {
		let mut world = open_world(trial + 1);
		player_at(&mut world, PLAYER_SQUARE, PLAYER_SQUARE);
		let zombies: Vec<Handle> = (0..ZOMBIES_PER_TRIAL)
			.map(|i| {
				let y = PLAYER_SQUARE + (i as f64 - 1.0) * 1.5;
				world.spawn_zombie(
					&lore(SpeedOption::Shamblers, 2, 2),
					false,
					at(PLAYER_SQUARE - ZOMBIE_DISTANCE, y),
					Facing::along(1.0, 0.0),
				)
			})
			.collect();
		run_seconds(&mut world, NOTICE_SECONDS);
		world.post_sound(shout(
			PLAYER_SQUARE as i32 + SOUND_DISTANCE,
			PLAYER_SQUARE as i32,
			40,
			40,
		));
		run_seconds(&mut world, AFTER_SOUND_SECONDS);
		for zombie in zombies {
			let mind = world.zombie_mind(zombie).map_err(|e| e.to_string())?;
			ends.push(json!({ "tgt": mind.target().is_some() }));
		}
	}
	Ok(json!({ "kind": "busy", "busy_end": ends }))
}
