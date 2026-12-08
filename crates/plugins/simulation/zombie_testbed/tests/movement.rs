//! An active zombie of the testbed moves: it wanders when alone, notices the player by sight and chases at its gait speed without attacking, hears the
//! player's footsteps and other sounds, and plays its gait (spec `sim/zombie-catalogue.md` ZC21, `sim/client-rates.md` S1 to S8 and Z1,
//! `sim/noise-hearing.md` N1 to N6, `render/animation-state.md` AS-Z). Animation parts are skipped, with a note, with no install.

mod support;

use pz_entities::hecs::Entity;
use pz_entities::{Plugin, PluginCtx, ResMut};
use pz_stages::SimStage;
use pz_zombie_testbed::PlacementRequest;
use pz_zombies::{FightState, Goal, Inert, Mind, NoiseQueue, Sound, SoundSource, SpeedOption};
use support::*;

const SEED: u64 = 52;
const CONTACT: f64 = 0.68;

fn active_at(
	x: f64,
	y: f64,
	speed: SpeedOption,
) -> PlacementRequest {
	let mut request = PlacementRequest::new(at(x, y), east(), "Generic01");
	request.health = Some(3.0);
	request.speed = Some(speed);
	request.active = true;
	request.attacks = false;
	request
}

fn east() -> pz_actors::placement::Facing {
	pz_actors::placement::Facing::along(1.0, 0.0)
}

fn distance_between(
	bed: &Bed,
	zombie: Entity,
	other: Entity,
) -> f64 {
	let a = bed.position(zombie);
	let b = *bed.runner.world.get::<&pz_actors::placement::Position>(other).expect("a place");
	a.flat_distance_to(b)
}

// ZC21: an active zombie alone moves on its own; an inert one never does.
#[test]
fn an_active_zombie_alone_wanders_and_an_inert_one_does_not() {
	let mut bed = Bed::new(SEED, None);
	let wanderer = bed.place(active_at(20.5, 20.5, SpeedOption::FastShamblers));
	let mut inert = active_at(10.5, 10.5, SpeedOption::FastShamblers);
	inert.active = false;
	let still = bed.place(inert);
	bed.run_ticks(120 * TICKS_PER_SECOND);
	let moved = bed.position(wanderer);
	assert!(moved != at(20.5, 20.5), "it wandered: {moved:?}");
	assert!(
		(12.0..=29.0).contains(&moved.x) && (12.0..=29.0).contains(&moved.y),
		"near home: {moved:?}"
	);
	assert_eq!(bed.position(still), at(10.5, 10.5));
	assert!(bed.runner.world.get::<&Inert>(still).is_ok());
}

// S1: a zombie notices a standing player in front of it within 10 squares at once and walks to it at its gait speed; it stops in contact (F1) and
// never attacks or bites.
#[test]
fn an_active_zombie_sees_the_player_chases_and_stops_in_contact_without_attacking() {
	let mut bed = Bed::new(SEED, None);
	let player = bed.player_at(27.5, 20.5);
	let zombie = bed.place(active_at(20.5, 20.5, SpeedOption::FastShamblers));
	let before = distance_between(&bed, zombie, player);
	bed.run_ticks(2 * TICKS_PER_SECOND);
	assert!(matches!(bed.runner.world.get::<&Mind>(zombie).expect("a mind").goal, Goal::Target(_)));
	assert!(distance_between(&bed, zombie, player) < before, "it closes in");
	let mut states = std::collections::BTreeSet::new();
	for _ in 0..(30 * TICKS_PER_SECOND) {
		bed.step();
		states.insert(format!("{:?}", bed.fight(zombie).reported_name()));
	}
	let apart = distance_between(&bed, zombie, player);
	assert!((apart - CONTACT).abs() < 0.02, "in contact: {apart}");
	assert!(matches!(bed.fight(zombie), FightState::Lunging { .. }));
	assert!(
		!states.contains("Some(\"attack\")") && !states.contains("Some(\"eat body\")"),
		"{states:?}"
	);
}

// Z1: it walks at its own speed: a fast shambler of walk type 1 covers 1.217 squares a second (the placement draws the type, so the speeds of the four).
#[test]
fn the_chase_goes_at_the_walk_speed_of_the_zombie() {
	let mut bed = Bed::new(SEED, None);
	bed.player_at(36.5, 20.5);
	let zombie = bed.place(active_at(20.5, 20.5, SpeedOption::FastShamblers));
	bed.run_ticks(TICKS_PER_SECOND / 2);
	let start = bed.position(zombie);
	bed.run_ticks(4 * TICKS_PER_SECOND);
	let covered = bed.position(zombie).flat_distance_to(start);
	let speed = covered / 4.0;
	assert!((1.2..=1.47).contains(&speed), "{speed} squares a second");
}

// N5: an active zombie that does not see the player (it faces away at 8 squares, far enough that sight is rare) responds to a sound in its reach: it leaves
// idle, turns and walks toward the spot; an inert zombie does not.
#[test]
fn an_active_zombie_hears_a_sound_and_goes_toward_it() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(active_at(20.5, 20.5, SpeedOption::FastShamblers));
	let mut inert = active_at(20.5, 30.5, SpeedOption::FastShamblers);
	inert.active = false;
	let deaf = bed.place(inert);
	for y in [20, 30] {
		bed.runner.resources.write::<NoiseQueue>().expect("the queue").post(Sound {
			x: 14,
			y,
			level: 0,
			radius: 30,
			volume: 30,
			source: SoundSource::Player,
		});
	}
	bed.run_ticks(5 * TICKS_PER_SECOND);
	let responded = !bed.runner.world.get::<&Mind>(zombie).expect("a mind").is_free();
	assert!(responded, "it responded");
	bed.run_ticks(15 * TICKS_PER_SECOND);
	assert!(bed.position(zombie).x < 20.0, "it walked west: {:?}", bed.position(zombie));
	assert_eq!(bed.position(deaf), at(20.5, 30.5));
}

/// Keeps the sounds the testbed posted for footsteps (the zombies would take them otherwise).
#[derive(Default)]
struct HeardSounds(Vec<Sound>);

fn keep_the_sounds(
	mut noise: ResMut<NoiseQueue>,
	mut heard: ResMut<HeardSounds>,
) {
	heard.0.extend(noise.take_all());
}

struct SoundKeeper;

impl Plugin for SoundKeeper {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(HeardSounds::default());
		ctx.add_system(SimStage::Vision, keep_the_sounds);
	}
}

// N1: the footsteps the animation announces for a player become sounds at the player's square with the radius = volume of the step's gait (7 for
// a walk), source the player, and about half of the steps are announced. The test's player walks with the zombie walk nodes, whose footsteps are
// named `walk`; a zombie's own footsteps make no sound (ZC39).
#[test]
fn a_players_announced_footsteps_become_sounds_and_a_zombies_do_not() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::with_plugin(SEED, Some(&media), |app| {
		app.add_plugin(SoundKeeper);
	});
	let walker = bed.player_at(12.5, 14.5);
	let mut walking = pz_animation::AnimationVariables::default();
	walking.set_flag("bClient", true);
	walking.set_flag("bMovingNetwork", true);
	walking.set_text("zombieWalkType", "1");
	let library =
		bed.runner.resources.read::<pz_animation::AnimationLibrary>().expect("the library");
	let bundle =
		pz_animation::animation_bundle(&library, "zombie", walking).expect("the zombie kind");
	drop(library);
	bed.runner.world.insert(walker, bundle).expect("it exists");
	let mut chaser = active_at(17.5, 14.5, SpeedOption::FastShamblers);
	chaser.facing = pz_actors::placement::Facing::along(-1.0, 0.0);
	let chaser = bed.place(chaser);
	bed.run_ticks(60 * TICKS_PER_SECOND);
	let heard = bed.runner.resources.read::<HeardSounds>().expect("the sounds");
	let steps = &heard.0;
	assert!(steps.len() >= 20, "{} footsteps announced in a minute", steps.len());
	assert!(steps.iter().all(|s| (s.x, s.y, s.level, s.radius, s.volume) == (12, 14, 0, 7, 7)));
	assert!(steps.iter().all(|s| s.source == SoundSource::Player), "the zombie made none");
	assert!(
		bed.position(chaser).x < 14.0,
		"the zombie walked toward the player and its steps made no sound"
	);
}

// AS-Z: a zombie that walks plays the walk nodes of its walk type in the network walk state; standing it is in the idle state.
#[test]
fn a_zombie_that_chases_plays_its_gait_and_one_that_stands_idles() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let zombie = bed.place(active_at(20.5, 20.5, SpeedOption::FastShamblers));
	bed.run_ticks(2 * TICKS_PER_SECOND);
	assert_eq!(bed.action_state(zombie), "idle");
	let player = bed.player_at(27.5, 20.5);
	bed.run_ticks(2 * TICKS_PER_SECOND);
	assert_eq!(bed.action_state(zombie), "walktoward-network");
	let clips = bed.clips_playing(zombie);
	assert!(clips.iter().all(|clip| clip.starts_with("Zombie_Walk")), "{clips:?}");
	bed.run_ticks(25 * TICKS_PER_SECOND);
	assert!(distance_between(&bed, zombie, player) < 1.0);
	assert_eq!(bed.action_state(zombie), "idle");
}

// N6: a zombie that heard a sound turns toward it (the alerted turn) and then walks.
#[test]
fn a_zombie_that_hears_a_sound_turns_then_walks() {
	let Some(media) = media() else {
		return;
	};
	let mut bed = Bed::new(SEED, Some(&media));
	let zombie = bed.place(active_at(20.5, 20.5, SpeedOption::FastShamblers));
	bed.runner.resources.write::<NoiseQueue>().expect("the queue").post(Sound {
		x: 14,
		y: 20,
		level: 0,
		radius: 30,
		volume: 30,
		source: SoundSource::Player,
	});
	let mut states: Vec<String> = Vec::new();
	for _ in 0..(12 * TICKS_PER_SECOND) {
		bed.step();
		let now = bed.action_state(zombie);
		if states.last() != Some(&now) {
			states.push(now);
		}
	}
	assert!(states.iter().any(|state| state == "turnalerted"), "{states:?}");
	assert!(states.iter().any(|state| state == "walktoward-network"), "{states:?}");
}
