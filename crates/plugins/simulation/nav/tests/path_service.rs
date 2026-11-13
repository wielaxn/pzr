//! The path service on the new scheduler: requests are answered after the measured delay, in the Nav stage, and the answers of
//! characters that are gone are dropped (spec `spec/sim/navigation.md` N2 and N15).

use pz_entities::Runner;
use pz_entities::hecs::Entity;
use pz_nav::{Actor, PathAnswer, PathService, PathTicket};
use pz_world::SquarePos;
use pz_world::Terrain;

mod support;
use support::{ground_with_crates, nav_app};

const LONE_REQUEST_DELAY_TICKS: u64 = 3;
const GROUND_SIDE_SQUARES: i32 = 12;

fn ground_app() -> Runner {
	nav_app(ground_with_crates(GROUND_SIDE_SQUARES, |_, _| false))
}

fn ask(
	runner: &mut Runner,
	character: Entity,
) -> PathTicket {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let mut service = runner.resources.write::<PathService>().expect("service");
	service.request(
		&*terrain.view(),
		runner.ticks(),
		character,
		Actor::Zombie,
		SquarePos::new(1, 1, 0),
		SquarePos::new(8, 1, 0),
	)
}

fn has_answer(
	runner: &Runner,
	ticket: PathTicket,
) -> bool {
	let service = runner.resources.read::<PathService>().expect("service");
	service.answer(ticket).is_some()
}

#[test]
fn a_lone_request_is_answered_three_ticks_later() {
	let mut runner = ground_app();
	let asker = runner.world.spawn(());
	let ticket = ask(&mut runner, asker);
	for tick in 0..LONE_REQUEST_DELAY_TICKS {
		assert!(!has_answer(&runner, ticket), "tick {tick}");
		runner.tick();
	}
	runner.tick();
	assert!(has_answer(&runner, ticket));
	let mut service = runner.resources.write::<PathService>().expect("service");
	assert!(matches!(service.take_answer(ticket), Some(PathAnswer::Found(_))));
	assert_eq!(service.in_flight(), 0);
}

#[test]
fn the_answer_of_a_character_that_is_gone_is_dropped() {
	let mut runner = ground_app();
	let asker = runner.world.spawn(());
	let ticket = ask(&mut runner, asker);
	runner.world.despawn(asker).expect("it was there");
	for _ in 0..=LONE_REQUEST_DELAY_TICKS {
		runner.tick();
	}
	assert!(!has_answer(&runner, ticket));
	let service = runner.resources.read::<PathService>().expect("service");
	assert_eq!(service.in_flight(), 0);
}

#[test]
fn tickets_are_numbered_in_the_order_they_were_asked() {
	let mut runner = ground_app();
	let asker = runner.world.spawn(());
	let first = ask(&mut runner, asker);
	let second = ask(&mut runner, asker);
	assert_eq!(first.number() + 1, second.number());
}
