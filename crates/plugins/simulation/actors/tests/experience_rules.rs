//! The rules in front of and behind an experience addition on the host (spec `sim/weapon-melee.md` WM19): asleep, the Fitness gate, the protein factors of
//! Strength, the amount that went in, the levels crossed and the Fitness statistic.

use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::ecs::components::nutrition::Nutrition;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::logic::experience_award::LevelChange;
use pz_actors::logic::extra_stats::{ExtraStat, ExtraStats};
use pz_actors::logic::perks::Perk;
use pz_actors::{CharacterSpec, CharacterState};
use pz_entities::hecs::Entity;

fn host_with_character() -> (CharacterHost, Entity) {
	let mut host = CharacterHost::new(1, HostSetup::default());
	let character = host.spawn_character(CharacterSpec::default());
	(host, character)
}

// ledger: weapon.melee.xp.001
#[test]
fn a_character_that_is_asleep_gains_no_experience() {
	let (mut host, character) = host_with_character();
	host.insert_part(
		character,
		CharacterState {
			asleep: true,
			..CharacterState::default()
		},
	)
	.unwrap();
	let change = host.add_experience(character, Perk::Blunt, 10.0, false).unwrap();
	assert!(change.is_none());
	assert_eq!(host.experience_points(character, Perk::Blunt).unwrap(), 0.0);
}

// ledger: weapon.melee.xp.001
#[test]
fn the_reported_amount_is_the_one_that_went_in_after_the_clamp_and_each_level_crossed_is_listed() {
	let (mut host, character) = host_with_character();
	host.add_experience(character, Perk::Blunt, 74.9, false).unwrap();
	let change =
		host.add_experience(character, Perk::Blunt, 1000.0, false).unwrap().expect("taken");
	// 100 + 200 + 300 + ... : a plain amount of 1000 takes the skill past several levels, never past the level-10 total
	assert_eq!(
		change.levels.first(),
		Some(&LevelChange {
			level: 1,
			gained: true
		})
	);
	assert!(change.levels.len() > 1, "{change:?}");
	let top = Perk::Blunt.max_experience();
	assert_eq!(
		host.experience_points(character, Perk::Blunt).unwrap().min(top),
		host.experience_points(character, Perk::Blunt).unwrap()
	);
	assert!(
		(change.added - (host.experience_points(character, Perk::Blunt).unwrap() - 74.9)).abs()
			< 1e-3,
		"{change:?}"
	);
}

// ledger: weapon.melee.xp.001
#[test]
fn a_skill_at_its_top_takes_no_more_and_reports_nothing() {
	let (mut host, character) = host_with_character();
	let top = Perk::Axe.max_experience();
	host.add_experience(character, Perk::Axe, top + 500.0, false).unwrap();
	assert_eq!(host.experience_points(character, Perk::Axe).unwrap(), top);
	assert!(host.add_experience(character, Perk::Axe, 5.0, false).unwrap().is_none());
}

// ledger: weapon.melee.xp.001
#[test]
fn strength_is_scaled_by_the_proteins() {
	let (mut host, character) = host_with_character();
	host.change_part(character, |held: &mut Nutrition| held.proteins = 100.0).unwrap();
	let well_fed =
		host.add_experience(character, Perk::Strength, 2.0, false).unwrap().expect("taken");
	assert_eq!(well_fed.added, 3.0);
	host.change_part(character, |held: &mut Nutrition| held.proteins = -400.0).unwrap();
	let starved =
		host.add_experience(character, Perk::Strength, 10.0, false).unwrap().expect("taken");
	assert!((starved.added - 7.0).abs() < 1e-5, "{starved:?}");
}

// ledger: weapon.melee.xp.001
#[test]
fn the_fitness_gate_shuts_for_a_heavy_character_at_a_high_level_and_the_statistic_follows_the_level()
 {
	let (mut host, character) = host_with_character();
	host.add_experience(character, Perk::Fitness, 100.0, false).unwrap();
	let level = host.perk_level(character, Perk::Fitness).unwrap();
	let statistic = host.part::<ExtraStats>(character).unwrap().get(ExtraStat::Fitness);
	assert!(
		(statistic - (f32::from(level) / 5.0 - 1.0)).abs() < 1e-6,
		"level {level}, statistic {statistic}"
	);
	host.set_perk_level_debug(character, Perk::Fitness, 6).unwrap();
	host.change_part(character, |traits: &mut KnownTraits| {
		traits.add("base:obese");
	})
	.unwrap();
	assert!(host.add_experience(character, Perk::Fitness, 5.0, false).unwrap().is_none());
	assert!(
		host.add_experience(character, Perk::Strength, 5.0, false).unwrap().is_some(),
		"other skills are not gated"
	);
}
