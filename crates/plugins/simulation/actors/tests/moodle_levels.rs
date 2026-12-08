//! The moodle levels a played body reads after its updates, by body state (spec body-and-moodles BM7, injury-medicine M1 to M3, player-danger DG15).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::extra_stats::{ExtraStat, ExtraStats};
use pz_actors::logic::moodles::MoodleType;
use pz_actors::logic::stats::Stat;
use pz_actors::{CharacterSpec, DeathReports};
use pz_entities::hecs::Entity;

const EXAMPLE_RAW_MULTIPLIER: f64 = 4.5;
/// Updates enough for a level to follow the body: the body's own moodles read the state as it stood at the start of the update.
const UPDATES: usize = 3;

fn host_with_player() -> (CharacterHost, Entity) {
	let mut host = CharacterHost::new(1, HostSetup::default());
	host.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	let player = host.spawn_character(CharacterSpec::default());
	(host, player)
}

fn settle(host: &mut CharacterHost) {
	for _ in 0..UPDATES {
		host.update_character();
	}
}

fn level(
	host: &CharacterHost,
	player: Entity,
	moodle: MoodleType,
) -> u8 {
	host.moodle_level(player, moodle).unwrap()
}

// ledger: ui.body.moodle.levels.001
// spec BM7, M3: Bleeding is the number of bleeding parts, at most 4.
#[test]
fn bleeding_is_the_number_of_bleeding_parts_at_most_four() {
	for (count, wanted) in [(0, 0), (1, 1), (3, 3), (4, 4), (6, 4)] {
		let (mut host, player) = host_with_player();
		host.change_part(player, |injuries: &mut Injuries| {
			for part in BodyPart::ALL.iter().filter(|part| **part != BodyPart::Neck).take(count) {
				let wound = injuries.part_mut(*part);
				wound.bleeding = true;
				wound.bleeding_time = 40.0;
			}
		})
		.unwrap();
		settle(&mut host);
		assert_eq!(level(&host, player, MoodleType::Bleeding), wanted, "{count} bleeding parts");
	}
}

// ledger: ui.body.moodle.levels.001
// spec BM7, M2: Injured counts the thresholds overall health is strictly below (80, 60, 40, 25); every part at h reads 100 - 5.05 (100 - h) overall (probe d6c): 74.76 at 95 is level 1, 49.5 at 90 level 2, 24.3 at 85 level 4.
#[test]
fn injured_follows_overall_health() {
	let (mut host, player) = host_with_player();
	host.change_part(player, |injuries: &mut Injuries| {
		for part in BodyPart::ALL {
			injuries.part_mut(part).health = 95.0;
		}
	})
	.unwrap();
	settle(&mut host);
	assert_eq!(level(&host, player, MoodleType::Injured), 1);
	host.change_part(player, |injuries: &mut Injuries| {
		for part in BodyPart::ALL {
			injuries.part_mut(part).health = 90.0;
		}
	})
	.unwrap();
	settle(&mut host);
	assert_eq!(level(&host, player, MoodleType::Injured), 2, "overall 49.5");
	host.change_part(player, |injuries: &mut Injuries| {
		for part in BodyPart::ALL {
			injuries.part_mut(part).health = 85.0;
		}
	})
	.unwrap();
	settle(&mut host);
	assert_eq!(level(&host, player, MoodleType::Injured), 4, "overall 24.3");
}

// ledger: ui.body.moodle.levels.001
// spec BM7: Sick counts the thresholds 0.25, 0.5, 0.75, 0.9 of apparent infection / 100 + Sickness; the food sickness at 60 reads 2 (probe d6b).
#[test]
fn sick_follows_the_sickness_and_the_apparent_infection() {
	let (mut host, player) = host_with_player();
	host.change_part(player, |extra: &mut ExtraStats| extra.set(ExtraStat::FoodSickness, 60.0))
		.unwrap();
	settle(&mut host);
	assert_eq!(level(&host, player, MoodleType::Sick), 2);
	host.change_part(player, |extra: &mut ExtraStats| extra.set(ExtraStat::ZombieInfection, 95.0))
		.unwrap();
	settle(&mut host);
	assert_eq!(level(&host, player, MoodleType::Sick), 4);
	host.set_stat(player, Stat::Sickness, 0.3).unwrap();
	host.change_part(player, |extra: &mut ExtraStats| {
		extra.set(ExtraStat::ZombieInfection, 0.0);
		extra.set(ExtraStat::FoodSickness, 0.0);
	})
	.unwrap();
	settle(&mut host);
	assert_eq!(level(&host, player, MoodleType::Sick), 1);
}

// ledger: ui.body.moodle.levels.001
// spec BM7 and body-skills M1: Panic counts the thresholds 6, 30, 65, 80 of the Panic statistic.
#[test]
fn panic_follows_the_panic_statistic() {
	for (value, wanted) in [(5.0, 0), (6.5, 1), (31.0, 2), (66.0, 3), (81.0, 4)] {
		let (mut host, player) = host_with_player();
		host.set_stat(player, Stat::Panic, value).unwrap();
		settle(&mut host);
		assert_eq!(level(&host, player, MoodleType::Panic), wanted, "panic {value}");
	}
}

// ledger: ui.body.moodle.levels.001
// spec BM7: Food Eaten counts 0, 1,600, 3,200 and 4,800 the timer is strictly above.
#[test]
fn food_eaten_follows_its_timer() {
	for (timer, wanted) in [(0.0, 0), (500.0, 1), (1700.0, 2), (3300.0, 3), (6000.0, 4)] {
		let (mut host, player) = host_with_player();
		host.change_part(player, |body: &mut BodyHealth| body.food_eaten_timer = timer).unwrap();
		host.update_character();
		assert_eq!(level(&host, player, MoodleType::FoodEaten), wanted, "timer {timer}");
	}
}

// ledger: sim.danger.moodle.dead.001, ui.body.moodle.levels.001
// spec BM7, DG15: a dead character that is not infected reads Dead 4; an infected one (the infection statistic at 0.001 or more) reads Zombie 4; no other moodle reads.
#[test]
fn a_dead_character_reads_dead_or_zombie_alone() {
	for (infection, dead, zombie) in [(0.0, 4, 0), (50.0, 0, 4)] {
		let (mut host, player) = host_with_player();
		host.set_stat(player, Stat::Panic, 50.0).unwrap();
		host.change_part(player, |extra: &mut ExtraStats| {
			extra.set(ExtraStat::ZombieInfection, infection)
		})
		.unwrap();
		host.change_part(player, |injuries: &mut Injuries| injuries.reduce_general_health(150.0))
			.unwrap();
		settle(&mut host);
		host.runner.resources.write::<DeathReports>().unwrap().take_all();
		assert_eq!(level(&host, player, MoodleType::Dead), dead);
		assert_eq!(level(&host, player, MoodleType::Zombie), zombie);
		assert_eq!(level(&host, player, MoodleType::Panic), 0);
	}
}
