//! A character whose overall health reaches 0 is killed once, shows the Dead moodle only and is frozen (spec player-death PE3; player-danger DG14, DG15).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::moodles::MoodleType;
use pz_actors::{CharacterSpec, DeathReport, DeathReports};

const EXAMPLE_RAW_MULTIPLIER: f64 = 4.5;

fn host() -> CharacterHost {
	let mut host = CharacterHost::new(1, HostSetup::default());
	host.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	host
}

// ledger: sim.player.death.trigger.001
// spec P3: the four vital parts at 0 take overall health to 0: dead after the update; the head alone (overall 40) does not.
#[test]
fn the_four_vital_parts_at_zero_kill_the_character_and_the_head_alone_does_not() {
	let mut host = host();
	let alive = host.spawn_character(CharacterSpec::default());
	let dying = host.spawn_character(CharacterSpec::default());
	host.change_part(alive, |injuries: &mut Injuries| {
		injuries.part_mut(BodyPart::Head).health = 0.0
	})
	.unwrap();
	host.change_part(dying, |injuries: &mut Injuries| {
		for part in [BodyPart::TorsoUpper, BodyPart::TorsoLower, BodyPart::Head, BodyPart::Neck] {
			injuries.part_mut(part).health = 0.0;
		}
	})
	.unwrap();
	host.update_character();
	assert!(!host.part::<BodyHealth>(alive).unwrap().death.dead);
	let body = host.part::<BodyHealth>(dying).unwrap();
	assert!(body.death.dead && body.death.kill_done && body.overall == 0.0);
}

// ledger: sim.danger.moodle.dead.001
// spec DG15, PE3: the kill call runs once and reports the kill; the Dead moodle reads 4 and the Injured moodle 0; the dead body is frozen.
#[test]
fn the_kill_is_reported_once_and_the_dead_moodle_shows() {
	let mut host = host();
	let player = host.spawn_character(CharacterSpec::default());
	host.change_part(player, |injuries: &mut Injuries| injuries.reduce_general_health(150.0))
		.unwrap();
	for _ in 0..5 {
		host.update_character();
	}
	let reports = host.runner.resources.write::<DeathReports>().unwrap().take_all();
	assert_eq!(
		reports,
		vec![DeathReport::Killed {
			character: player,
			killer: None
		}]
	);
	assert_eq!(host.moodle_level(player, MoodleType::Dead).unwrap(), 4);
	assert_eq!(host.moodle_level(player, MoodleType::Injured).unwrap(), 0);
	let before = host.part::<Injuries>(player).unwrap();
	for _ in 0..20 {
		host.update_character();
	}
	assert_eq!(host.part::<Injuries>(player).unwrap(), before, "the body is frozen");
	assert_eq!(host.part::<BodyHealth>(player).unwrap().overall, 0.0);
}

// spec PE5: a character that no animation plays lies at once, so its body is due.
#[test]
fn a_character_with_no_animation_has_its_body_due_at_once() {
	let mut host = host();
	let player = host.spawn_character(CharacterSpec::default());
	host.change_part(player, |injuries: &mut Injuries| injuries.reduce_general_health(150.0))
		.unwrap();
	host.update_character();
	assert!(host.part::<BodyHealth>(player).unwrap().death.body_is_due());
}
