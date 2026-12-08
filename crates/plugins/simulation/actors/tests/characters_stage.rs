//! The characters on the scheduler: the order of the stage rules, and the same state on every executor.

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::moodles::Moodles;
use pz_actors::logic::movement::Movement;
use pz_actors::logic::perks::Perk;
use pz_actors::logic::stats::{BodyStats, Stat};
use pz_actors::{CharacterSpec, Skills};
use pz_entities::hecs::Entity;
use pz_entities::{Executor, Runner};
use pz_stages::SimStage;

const CHARACTERS: usize = 64;
const TICKS: usize = 40;
const THREADS: usize = 4;

fn crowd() -> (CharacterHost, Vec<Entity>) {
	let mut host = CharacterHost::new(1, HostSetup::default());
	let mut characters = Vec::new();
	for n in 0..CHARACTERS {
		let character = host.spawn_character(CharacterSpec::default());
		host.set_stat(character, Stat::Hunger, (n as f64) / (CHARACTERS as f64) * 0.8).unwrap();
		host.set_stat(character, Stat::Fatigue, 0.9 - (n as f64) / (CHARACTERS as f64) * 0.6)
			.unwrap();
		host.change_part(character, |injuries: &mut Injuries| {
			injuries.part_mut(BodyPart::LowerLegLeft).additional_pain = (n % 7) as f32 * 10.0;
		})
		.unwrap();
		host.change_part(character, |skills: &mut Skills| {
			skills.add_plain(Perk::Sprinting, n as f32 * 25.0)
		})
		.unwrap();
		characters.push(character);
	}
	(host, characters)
}

/// Everything the stages write, as text, in the order of the characters.
fn state_of(
	host: &CharacterHost,
	characters: &[Entity],
) -> Vec<String> {
	characters
		.iter()
		.map(|&character| {
			let stats = host.part::<BodyStats>(character).unwrap();
			let moodles = host.part::<Moodles>(character).unwrap();
			let movement = host.part::<Movement>(character).unwrap();
			let injuries = host.part::<Injuries>(character).unwrap();
			let carried = host.max_carry_weight(character).unwrap();
			format!("{stats:?} {moodles:?} {movement:?} {injuries:?} {carried}")
		})
		.collect()
}

fn run(choose: impl FnOnce(&mut Runner)) -> Vec<String> {
	let (mut host, characters) = crowd();
	choose(&mut host.runner);
	for _ in 0..TICKS {
		host.update_character();
	}
	state_of(&host, &characters)
}

#[test]
fn the_body_update_runs_its_rules_in_the_order_of_the_original() {
	let (host, _) = crowd();
	let order = host.runner.order(SimStage::Characters);
	let position = |name: &str| order.iter().position(|n| *n == name).unwrap();
	assert!(position("actors::set_carry_limit") < position("actors::refresh_moodles"));
	assert!(position("actors::refresh_moodles") < position("actors::set_heavy_load_level"));
	assert!(
		position("actors::set_heavy_load_level")
			< position("actors::remember_moodle_weight_reduction")
	);
	assert!(
		position("actors::remember_moodle_weight_reduction")
			< position("actors::update_body_health")
	);
	assert!(position("actors::update_body_health") < position("actors::update_body_stats"));
}

#[test]
fn the_movement_update_raises_wounds_then_sets_the_speeds_then_lets_the_pain_fall_then_moves_the_statistic() {
	let (host, _) = crowd();
	assert_eq!(
		host.runner.order(SimStage::Movement),
		[
			"actors::raise_short_deep_wounds",
			"actors::set_speed_variables",
			"actors::decay_added_pain",
			"actors::update_pain_statistic"
		]
	);
}

#[test]
fn the_pool_gives_the_serial_state_with_and_without_fusion() {
	let serial = run(|_| {});
	let fused = run(|runner| {
		runner.set_executor(Executor::Pool);
		runner.set_threads(THREADS);
	});
	let unfused = run(|runner| {
		runner.set_executor(Executor::Pool);
		runner.set_threads(THREADS);
		runner.set_fusion(false);
	});
	assert_eq!(serial, fused);
	assert_eq!(serial, unfused);
}

#[test]
fn the_crowd_changes_over_the_run() {
	let (host, characters) = crowd();
	let before = state_of(&host, &characters);
	let after = run(|_| {});
	assert_ne!(before, after);
}
