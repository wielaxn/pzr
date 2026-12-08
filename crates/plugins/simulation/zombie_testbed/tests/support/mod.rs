//! A small app for the testbed's tests: a flat arena, the zombies and the testbed plugins, and (when the install is there) the animation data.

#![allow(dead_code)] // each test file uses some of the helpers

use std::path::PathBuf;

use pz_actors::{HitReport, PlayerKind};
use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::{Facing, Position};
use pz_animation::install::{lazy_clip_store, load_animation_library};
use pz_animation::{ActionMachine, AnimationVariables, Animator};
use pz_core::local_config::oracle_install;
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner, Stepping};
use pz_nav::NavPlugin;
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::{Terrain, WorldPlugin};
use pz_zombie_testbed::{PlacementRequest, ZombiePlacements, ZombieTestbedPlugin};
use pz_zombies::{
	Fight, FightEvent, FightEvents, FightReports, FightState, ZombieBody,
	ZombieFightPlugin, ZombiesPlugin,
};

pub const TICKS_PER_SECOND: u64 = 60;
const SIDE: i32 = 40;

/// The `media` folder of the install, or `None` with a message.
pub fn media() -> Option<PathBuf> {
	match oracle_install() {
		Ok(install)
			if install.join("media/actiongroups/zombie").is_dir()
				&& install.join("media/anims_X/Zombie").is_dir() =>
		{
			Some(install.join("media"))
		}
		other => {
			eprintln!("skipped: no install configured ({other:?})");
			None
		}
	}
}

fn arena() -> FlatWorld {
	let mut flat =
		FlatWorld::new(flat_catalog_with_types(&[("floor", None, &["solidfloor"], &[])]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			flat = flat.with_square((x, y, 0), &[FlatObject::plain("floor")]);
		}
	}
	flat
}

/// An app with the zombies, their fight, the testbed and, with a `media` folder, the zombie animation data.
pub struct Bed {
	pub runner: Runner,
}

impl Bed {
	pub fn new(
		seed: u64,
		media: Option<&std::path::Path>,
	) -> Bed {
		Bed::with_plugin(seed, media, |_| {})
	}

	/// A bed like [`new`](Bed::new) with `extra` run on the app after the testbed's plugins are added (a test's own listener, say).
	pub fn with_plugin(
		seed: u64,
		media: Option<&std::path::Path>,
		extra: impl FnOnce(&mut App),
	) -> Bed {
		let mut app = App::new(&SimStage::ALL);
		app.add_plugin(WorldPlugin::with_terrain(Terrain::new(arena())));
		app.resources.insert(WorldSeedNumber(seed));
		if let Some(media) = media {
			let library = load_animation_library(media, &["zombie"]).expect("the animation data");
			let clips = lazy_clip_store(media, &["Zombie"]).expect("the clip files");
			app.resources.insert(library);
			app.resources.insert(clips);
		}
		app.add_plugin(pz_animation::ActorAnimationPlugin);
		app.add_plugin(NavPlugin);
		app.add_plugin(ZombiesPlugin);
		app.add_plugin(ZombieFightPlugin);
		app.add_plugin(ZombieTestbedPlugin);
		extra(&mut app);
		let mut runner = app.finish().expect("the plugins plan");
		runner.set_stepping(Stepping::Fixed {
			tick_rate: TICKS_PER_SECOND as f64,
			max_catch_up: 5,
		});
		Bed {
			runner,
		}
	}

	pub fn step(&mut self) {
		self.runner.tick();
	}

	pub fn run_ticks(
		&mut self,
		count: u64,
	) {
		for _ in 0..count {
			self.step();
		}
	}

	/// Places a zombie and runs the tick that makes it (and, with no health asked for, the tick that gives it its health).
	pub fn place(
		&mut self,
		request: PlacementRequest,
	) -> Entity {
		self.runner.resources.write::<ZombiePlacements>().expect("the queue").request(request);
		self.run_ticks(2);
		*self
			.runner
			.resources
			.read::<ZombiePlacements>()
			.expect("the queue")
			.placed()
			.last()
			.expect("the zombie was placed")
	}

	pub fn player_at(
		&mut self,
		x: f64,
		y: f64,
	) -> Entity {
		self.runner.world.spawn((PlayerKind, at(x, y)))
	}

	pub fn post_hit(
		&self,
		report: HitReport,
	) {
		self.runner.resources.write::<FightReports>().expect("the reports").post_hit(report);
	}

	pub fn take_events(&self) -> Vec<FightEvent> {
		self.runner.resources.write::<FightEvents>().expect("the events").take_all()
	}

	pub fn body(
		&self,
		zombie: Entity,
	) -> ZombieBody {
		*self.runner.world.get::<&ZombieBody>(zombie).expect("the zombie has a body")
	}

	pub fn fight(
		&self,
		zombie: Entity,
	) -> FightState {
		self.runner.world.get::<&Fight>(zombie).expect("a fight state").0
	}

	pub fn position(
		&self,
		zombie: Entity,
	) -> Position {
		*self.runner.world.get::<&Position>(zombie).expect("a place")
	}

	/// The name of the action state the zombie's machine is in.
	pub fn action_state(
		&self,
		zombie: Entity,
	) -> String {
		self.runner.world.get::<&ActionMachine>(zombie).expect("a machine").0.current.clone()
	}

	pub fn variables(
		&self,
		zombie: Entity,
	) -> AnimationVariables {
		(*self.runner.world.get::<&AnimationVariables>(zombie).expect("variables")).clone()
	}

	/// The clips the zombie's animator plays now, with their weights.
	pub fn clips_playing(
		&self,
		zombie: Entity,
	) -> Vec<String> {
		let animator = self.runner.world.get::<&Animator>(zombie).expect("an animator");
		let mut names = Vec::new();
		for layer in &animator.layers {
			for live in layer.nodes.iter().filter(|live| !live.held) {
				for track in &live.tracks {
					names.push(track.clip.clone());
				}
			}
		}
		names
	}
}

pub fn at(
	x: f64,
	y: f64,
) -> Position {
	Position {
		x,
		y,
		level: 0,
	}
}

pub fn west() -> Facing {
	Facing::along(-1.0, 0.0)
}

/// A baseball bat in both hands.
pub fn bat() -> HitWeapon {
	HitWeapon {
		kind: HitKind::Melee,
		two_handed: true,
		push_back: 0.5,
		small_blade: false,
		axe: false,
	}
}

/// The hit the spec's first example uses: a bat, weapon level 0, Strength 0, damage number 1, scale 1, both hands.
pub fn bat_hit(
	zombie: Entity,
	attacker: Entity,
) -> HitReport {
	HitReport {
		zombie,
		attacker,
		weapon: bat(),
		weapon_level: 0,
		strength_level: 0,
		damage_number: 1.0,
		delta: 1.0,
		held_in_both_hands: true,
		remote: false,
		ignore_damage: false,
		damage_multiplier: 1.0,
		knocks_down: false,
	}
}
