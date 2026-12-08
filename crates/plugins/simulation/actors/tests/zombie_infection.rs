//! The zombie infection on a character of the scheduler (spec player-danger DG12; stock probe DANGER-PROBE-5, P5.1 to P5.7): the duration by the
//! `Mortality` option, the health curve, the death at the end, the instant death of option 1, the fake infection of option 7 and the Sick moodle on
//! the way.

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_health::script_wounds::ScriptWound;
use pz_actors::body_parts::{BodyPart, Injuries};
use pz_actors::extra_stats::{ExtraStat, ExtraStats};
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::moodles::{MoodleType, Moodles};
use pz_actors::{CharacterSpec, SimOptions};
use pz_entities::hecs::Entity;

/// The most updates a run of these tests takes.
const MOST_UPDATES: u32 = 400_000;
/// P5.3: the health the curve gives against what the body reads, within this many points between p 0.35 and 0.99.
const CURVE_TOLERANCE: f32 = 0.05;
/// Where the first and last of the measured curve's points lie.
const CURVE_FROM_PROGRESS: f64 = 0.35;
const CURVE_TO_PROGRESS: f64 = 0.99;

fn host_with_mortality(mortality: u8, seed: u64) -> CharacterHost {
	let mut options = SimOptions::default();
	options.danger.mortality = mortality;
	CharacterHost::new(
		seed,
		HostSetup {
			options,
			..HostSetup::default()
		},
	)
}

/// A character whose hand carries the infected flag, as the probe set it, with no wound.
fn infected_character(host: &mut CharacterHost) -> Entity {
	let character = host.spawn_character(CharacterSpec::default());
	host.change_part(character, |injuries: &mut Injuries| {
		injuries.part_mut(BodyPart::HandLeft).zombie_infected = true;
	})
	.expect("the character exists");
	character
}

fn body(host: &CharacterHost, character: Entity) -> BodyHealth {
	host.part::<BodyHealth>(character).expect("a body")
}

// ledger: sim.danger.infection.curve.001
// spec DG12, P5.1: Mortality 1 is instant death: 30 of 30 bodies with an infected part are dead with health 0 after their first update.
#[test]
fn mortality_one_kills_at_the_first_update() {
	for seed in 0..30 {
		let mut host = host_with_mortality(1, seed);
		let character = infected_character(&mut host);
		host.step();
		host.step();
		let body = body(&host, character);
		assert!(
			body.death.dead && body.overall == 0.0,
			"seed {seed}: {body:?}"
		);
	}
}

// ledger: sim.danger.infection.curve.001
// spec DG12, P5.3: health follows `100 (1 - p^4)` within 0.05 points from p 0.35 to 0.99 and the body dies when p reaches 1; the Zombie Infection
// statistic is 100 p; Mortality 4 lasts 3 to 12 game hours.
#[test]
fn the_health_follows_the_curve_and_the_end_kills() {
	let mut host = host_with_mortality(4, 5);
	let character = infected_character(&mut host);
	let mut checked = 0;
	for _ in 0..MOST_UPDATES {
		host.step();
		let body = body(&host, character);
		if body.death.dead {
			break;
		}
		let progress = body.infection.progress(body.hours_survived);
		if (CURVE_FROM_PROGRESS..CURVE_TO_PROGRESS).contains(&progress) {
			let expected = 100.0 * (1.0 - progress.powi(4)) as f32;
			assert!(
				(body.overall - expected).abs() < CURVE_TOLERANCE,
				"p {progress}: {} against {expected}",
				body.overall
			);
			let statistic = host
				.part::<ExtraStats>(character)
				.unwrap()
				.get(ExtraStat::ZombieInfection);
			assert!((f64::from(statistic) - 100.0 * progress).abs() < 0.01);
			checked += 1;
		}
	}
	let end = body(&host, character);
	assert!(end.death.dead && end.overall == 0.0, "{end:?}");
	assert!(
		(3.0..=12.0).contains(&end.infection.duration_hours),
		"{}",
		end.infection.duration_hours
	);
	assert!(checked > 100, "{checked} readings on the curve");
}

// ledger: sim.danger.infection.curve.001
// spec DG12 (P5.3): the Sick moodle reads 1 from p 0.25 on, 2 from 0.50, 3 from 0.75 and 4 from 0.90 (the stock's 1, 2 and 4 at 38, 67 and 95
// percent).
#[test]
fn the_sick_moodle_follows_the_progress() {
	let mut host = host_with_mortality(4, 6);
	let character = infected_character(&mut host);
	let mut levels = [None; 3];
	for _ in 0..MOST_UPDATES {
		host.step();
		let body = body(&host, character);
		if body.death.dead {
			break;
		}
		let progress = body.infection.progress(body.hours_survived);
		let level = host
			.part::<Moodles>(character)
			.unwrap()
			.level(MoodleType::Sick);
		for (slot, at) in [0.38, 0.67, 0.95].into_iter().enumerate() {
			if levels[slot].is_none() && progress >= at {
				levels[slot] = Some(level);
			}
		}
	}
	assert_eq!(levels, [Some(1), Some(2), Some(4)]);
}

// ledger: sim.danger.infection.fake.001
// spec DG12, PQ3, P5.6: Mortality 7 marks a bitten part fake-infected and not infected; the fever rises, the character neither dies nor reanimates.
#[test]
fn a_bite_under_mortality_seven_makes_a_fever_and_no_infection() {
	let mut host = host_with_mortality(7, 7);
	let character = host.spawn_character(CharacterSpec::default());
	host.make_wound(character, BodyPart::ForearmLeft, ScriptWound::Bite)
		.unwrap();
	let part = host
		.part::<Injuries>(character)
		.unwrap()
		.part(BodyPart::ForearmLeft)
		.clone();
	assert!(part.fake_infected && !part.zombie_infected);
	for _ in 0..200 {
		host.step();
	}
	let fever = host
		.part::<ExtraStats>(character)
		.unwrap()
		.get(ExtraStat::ZombieFever);
	assert!(fever > 0.0, "{fever}");
	let body = body(&host, character);
	assert!(!body.infection.infected && !body.death.dead);
}

// ledger: sim.danger.infection.curve.001
// spec P5.6: a body that was never wounded is never infected (20 of 20 stayed clean).
#[test]
fn a_body_never_wounded_is_not_infected() {
	for seed in 0..20 {
		let mut host = host_with_mortality(3, seed);
		let character = host.spawn_character(CharacterSpec::default());
		for _ in 0..30 {
			host.step();
		}
		assert!(!body(&host, character).infection.infected);
	}
}
