//! One sound trial of the oracle (noise-hearing N5 to N8): zombies at the places the golden run logged, a sound (or none), and the
//! state of every zombie sampled every 0.05 s for 21 s. The row has the shape of the golden summary of the trial.

use pz_actors::placement::Facing;
use pz_entities::hecs::Entity as Handle;
use pz_zombies::{Sound, SoundSource, SpeedOption, ZombieLore, ZombieState};
use serde_json::{Value, json};

use crate::scenes::{TICKS_PER_SECOND, at, lore, open_world, position, state};

/// The square the sound is made on, in the arena.
const SOUND_SQUARE: i32 = 40;
/// The oracle logged a state every this many updates (0.05 s).
const SAMPLE_TICKS: u64 = 3;
const TRIAL_SECONDS: u64 = 21;

pub fn run(scene: &Value) -> Result<Value, String> {
	let option = scene["opt"].as_u64().ok_or("react: no hearing option")? as u8;
	let mut world = open_world(seed_of(scene));
	let zombies: Vec<Handle> = scene["zombies"]
		.as_array()
		.ok_or("react: no zombies")?
		.iter()
		.map(|z| spawn(&mut world, z, option))
		.collect::<Result<_, _>>()?;
	if let Some(sound) = sound_of(&scene["sound"])? {
		world.post_sound(sound);
	}
	let mut logs = vec![Log::default(); zombies.len()];
	for tick in 0..(TRIAL_SECONDS * TICKS_PER_SECOND) {
		if tick % SAMPLE_TICKS == 0 {
			let now = tick as f64 / TICKS_PER_SECOND as f64;
			for (log, zombie) in logs.iter_mut().zip(&zombies) {
				log.sample(now, state(&world, *zombie));
			}
		}
		world.step();
	}
	let rows: Vec<Value> = zombies
		.iter()
		.zip(&logs)
		.zip(scene["zombies"].as_array().into_iter().flatten())
		.map(|((zombie, log), given)| {
			let end = position(&world, *zombie);
			json!({
				"x0": given["x0"], "y0": given["y0"],
				"left": log.left, "walk": log.walk,
				"turn": log.turn.map(|(first, last)| vec![first, last]),
				"d1": ((end.x - SOUND_SQUARE as f64).powi(2) + (end.y - SOUND_SQUARE as f64).powi(2)).sqrt(),
			})
		})
		.collect();
	Ok(
		json!({ "kind": "react", "run": scene["run"], "tag": scene["tag"], "event": scene["event"], "zombies": rows }),
	)
}

fn seed_of(scene: &Value) -> u64 {
	scene["seed"].as_u64().unwrap_or(1)
}

fn spawn(
	world: &mut pz_zombies::headless::ZombieWorld,
	given: &Value,
	option: u8,
) -> Result<Handle, String> {
	let x = given["x0"].as_f64().ok_or("react: no x0")?;
	let y = given["y0"].as_f64().ok_or("react: no y0")?;
	let lore = ZombieLore {
		..lore(SpeedOption::Random, 2, option)
	};
	Ok(world.spawn_zombie(
		&lore,
		false,
		at(f64::from(SOUND_SQUARE) + x, f64::from(SOUND_SQUARE) + y),
		Facing::along(1.0, 0.0),
	))
}

fn sound_of(sound: &Value) -> Result<Option<Sound>, String> {
	if sound.is_null() {
		return Ok(None);
	}
	Ok(Some(Sound {
		x: SOUND_SQUARE,
		y: SOUND_SQUARE,
		level: 0,
		radius: sound["radius"].as_u64().ok_or("react: no radius")? as u32,
		volume: sound["volume"].as_u64().ok_or("react: no volume")? as u32,
		source: SoundSource::Player,
	}))
}

/// What the samples of one zombie show: when it left the idle state, the first and last samples of the turn, and when it first walked.
#[derive(Clone, Default)]
struct Log {
	left: Option<f64>,
	turn: Option<(f64, f64)>,
	walk: Option<f64>,
}

impl Log {
	fn sample(
		&mut self,
		now: f64,
		state: ZombieState,
	) {
		if state != ZombieState::Idle && self.left.is_none() {
			self.left = Some(now);
		}
		if state == ZombieState::TurnAlerted {
			let first = self.turn.map_or(now, |(first, _)| first);
			self.turn = Some((first, now));
		}
		let walking = matches!(state, ZombieState::WalkToward | ZombieState::PathFind);
		if walking && self.walk.is_none() {
			self.walk = Some(now);
		}
	}
}
