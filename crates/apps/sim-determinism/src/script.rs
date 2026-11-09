//! What happens to the scene from outside, tick by tick: the players walk, make noise and open doors, zombies are made and removed,
//! a horde is called. It is a pure function of the tick number and its own random stream, so every run of the scene gets the same.

use pz_actors::placement::{Facing, Position};
use pz_audio::{Placement, Pose, SoundRequest, SoundRequests};
use pz_core::{LocalPlayerId, WorldRng};
use pz_entities::Runner;
use pz_entities::hecs::Entity;
use pz_player::PlayerKeys;
use pz_player::logic::keys::MoveKeys;
use pz_stages::WorldAgeHours;
use pz_vision::ecs::components::player_square::PlayerSquare;
use pz_vision::ecs::components::viewer::Viewer;
use pz_vision::logic::viewer::{LookDirection, ViewerState};
use pz_world::ecs::resources::chunk_demand::ChunkDemand;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::{SquareArea, SquarePos, StateChange};
use pz_zombies::{
	NoiseQueue, Population, Sound, SoundSource, ZombieLore, ZombieTunables, new_zombie,
};

use crate::scene::{Cast, DoorSpot, LOADED_MARGIN, PLAYER_STARTS, SCENE_SEED};

/// Ticks a player takes to cross one square.
const TICKS_PER_SQUARE: u64 = 6;
/// Ticks a player walks in one direction before turning.
const LEG_TICKS: u64 = 150;
/// The four directions a player turns through: east, south, west, north.
const DIRECTIONS: [(f64, f64); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
/// The ticks the walker's player presses the sneak key.
const SNEAK_TICKS: (u64, u64) = (60, 200);
/// A sound is made near a player every this many ticks.
const NOISE_EVERY: u64 = 40;
/// The reach of those sounds, in squares, and their volume.
const NOISE_RADIUS: u32 = 30;
const NOISE_VOLUME: u32 = 60;
/// A sound effect is asked of the audio stage every this many ticks.
const SOUND_EFFECT_EVERY: u64 = 25;
/// The tick a crowd is made next to the first player.
const CROWD_TICK: u64 = 80;
/// How many zombies that crowd has.
const CROWD_SIZE: usize = 20;
/// The tick the first zombies placed at the start are removed, and how many.
const CULL_TICK: u64 = 150;
const CULL_SIZE: usize = 10;
/// The tick a horde is called, how many zombies, and the line of the border it comes along.
const HORDE_TICK: u64 = 120;
const HORDE_SIZE: u32 = 30;

/// The doors' changes by tick: (tick, door number, change).
fn door_script() -> Vec<(u64, usize, StateChange)> {
	vec![
		(
			20,
			0,
			StateChange::Open {
				keys: vec![],
			},
		),
		(
			30,
			1,
			StateChange::Open {
				keys: vec![],
			},
		),
		(70, 0, StateChange::Close),
		(90, 2, StateChange::Lock),
		(110, 2, StateChange::Unlock),
		(130, 1, StateChange::Close),
		(
			170,
			3,
			StateChange::Open {
				keys: vec![],
			},
		),
	]
}

/// The script, with the random stream of the zombies it makes.
pub struct Script {
	rng: WorldRng,
	doors: Vec<(u64, usize, StateChange)>,
}

impl Script {
	pub fn new() -> Script {
		Script {
			rng: WorldRng::from_seed(SCENE_SEED ^ 0x00C0_FFEE),
			doors: door_script(),
		}
	}

	/// What happens between the tick before and tick `tick`.
	pub fn before_tick(
		&mut self,
		runner: &mut Runner,
		cast: &Cast,
		tick: u64,
	) {
		move_players(runner, cast, tick);
		hold_walker_keys(runner, tick);
		demand_chunks(runner, tick);
		self.change_doors(runner, cast, tick);
		make_noise(runner, tick);
		if tick == CROWD_TICK {
			self.make_crowd(runner, cast);
		}
		if tick == CULL_TICK {
			remove_zombies(runner, cast);
		}
		if tick == HORDE_TICK {
			call_horde(runner);
		}
	}

	fn change_doors(
		&self,
		runner: &Runner,
		cast: &Cast,
		tick: u64,
	) {
		let mut requests = runner.resources.write::<StateRequests>().expect("state requests");
		for (_, number, change) in self.doors.iter().filter(|(at, ..)| *at == tick) {
			if let Some(DoorSpot {
				square,
				index,
			}) = cast.doors.get(*number)
			{
				requests.0.push(StateRequest {
					pos: *square,
					index: *index,
					change: change.clone(),
				});
			}
		}
	}

	fn make_crowd(
		&mut self,
		runner: &mut Runner,
		cast: &Cast,
	) {
		let around = player_place(0, CROWD_TICK);
		let lore = ZombieLore::STOCK;
		for number in 0..CROWD_SIZE {
			let place = Position {
				x: around.x + 6.0 + (number % 5) as f64,
				y: around.y - 4.0 + (number / 5) as f64,
				level: 0,
			};
			let bundle = {
				let tunables = runner.resources.read::<ZombieTunables>().expect("zombie constants");
				new_zombie(&tunables, &lore, false, place, Facing(0.0), &mut self.rng)
			};
			let zombie = runner.world.spawn(bundle);
			crate::scene::make_notice(runner, zombie, cast.players[0]);
		}
	}
}

impl Default for Script {
	fn default() -> Script {
		Script::new()
	}
}

/// Where a player is at a tick: the start, then legs of walking that turn clockwise, each player starting in another direction.
pub fn player_place(
	index: usize,
	tick: u64,
) -> Position {
	let (start_x, start_y) = PLAYER_STARTS[index];
	let (mut x, mut y) = (f64::from(start_x) + 0.5, f64::from(start_y) + 0.5);
	for leg in 0..=tick / LEG_TICKS {
		let ticks = if leg < tick / LEG_TICKS {
			LEG_TICKS
		} else {
			tick % LEG_TICKS
		};
		let (dx, dy) = DIRECTIONS[(leg as usize + index) % DIRECTIONS.len()];
		let squares = (ticks / TICKS_PER_SQUARE) as f64;
		x += dx * squares;
		y += dy * squares;
	}
	Position {
		x,
		y,
		level: 0,
	}
}

fn heading(
	index: usize,
	tick: u64,
) -> (f64, f64) {
	DIRECTIONS[((tick / LEG_TICKS) as usize + index) % DIRECTIONS.len()]
}

/// The keys the walker's player holds: a direction for a leg, run on every second leg, the sprint key on every third, and the sneak key
/// pressed at two ticks.
fn hold_walker_keys(
	runner: &Runner,
	tick: u64,
) {
	let leg = (tick / LEG_TICKS) as usize;
	let (forward, backward, left, right) = [
		(true, false, false, true),
		(false, true, false, true),
		(false, true, true, false),
		(true, false, true, false),
	][leg % DIRECTIONS.len()];
	let mut keys = runner.resources.write::<PlayerKeys>().expect("the player keys");
	keys.moves = MoveKeys {
		forward,
		backward,
		left,
		right,
	};
	keys.run = leg % 2 == 1;
	keys.sprint = leg % 3 == 2;
	if tick == SNEAK_TICKS.0 || tick == SNEAK_TICKS.1 {
		keys.sneak_presses += 1;
	}
}

fn move_players(
	runner: &mut Runner,
	cast: &Cast,
	tick: u64,
) {
	for index in 0..cast.players.len() {
		let place = player_place(index, tick);
		let (dx, dy) = heading(index, tick);
		set_character(runner, cast.players[index], (place, Facing::along(dx, dy)));
		let square = SquarePos::new(place.x.floor() as i32, place.y.floor() as i32, 0);
		let mut state = ViewerState::on_foot(LocalPlayerId(index as u8), square);
		state.look = LookDirection {
			x: dx,
			y: dy,
		};
		runner.world.get::<&mut Viewer>(cast.viewers[index]).expect("a viewer").0 = state;
		runner.world.get::<&mut PlayerSquare>(cast.blocks[index]).expect("a block").0 = square;
	}
}

fn set_character(
	runner: &mut Runner,
	player: Entity,
	(place, facing): (Position, Facing),
) {
	*runner.world.get::<&mut Position>(player).expect("a character's place") = place;
	*runner.world.get::<&mut Facing>(player).expect("a character's facing") = facing;
}

fn demand_chunks(
	runner: &Runner,
	tick: u64,
) {
	let areas = (0..PLAYER_STARTS.len())
		.map(|index| {
			let place = player_place(index, tick);
			SquareArea::around(place.x.floor() as i32, place.y.floor() as i32, LOADED_MARGIN)
		})
		.collect();
	runner.resources.write::<ChunkDemand>().expect("chunk demand").areas = areas;
}

fn make_noise(
	runner: &Runner,
	tick: u64,
) {
	let maker = (tick / NOISE_EVERY) as usize % PLAYER_STARTS.len();
	let place = player_place(maker, tick);
	if tick.is_multiple_of(NOISE_EVERY) {
		let (x, y, level) = place.square();
		let sound = Sound {
			x,
			y,
			level,
			radius: NOISE_RADIUS,
			volume: NOISE_VOLUME,
			source: SoundSource::Player,
		};
		runner.resources.write::<NoiseQueue>().expect("noise queue").post(sound);
	}
	if tick.is_multiple_of(SOUND_EFFECT_EVERY) {
		let pose = Pose::at(place.x as f32, place.y as f32, 0.0);
		runner.resources.write::<SoundRequests>().expect("sound requests").post(
			SoundRequest::Play {
				event: "event:/Player/Footstep".into(),
				placement: Placement::World(pose),
				parameters: vec![("Speed".into(), (tick % 7) as f32)],
			},
		);
	}
}

fn remove_zombies(
	runner: &mut Runner,
	cast: &Cast,
) {
	for &zombie in cast.horde.iter().take(CULL_SIZE) {
		let _ = runner.world.despawn(zombie);
	}
}

fn call_horde(runner: &Runner) {
	let age = runner.resources.read::<WorldAgeHours>().expect("world age").0;
	let place = player_place(0, HORDE_TICK);
	let line = ((place.x - 60.0, place.y - 60.0), (place.x - 60.0, place.y + 60.0));
	runner
		.resources
		.write::<Population>()
		.expect("population")
		.system
		.call_horde(HORDE_SIZE, line, age);
}
