//! When route requests are answered on the scheduler: the delay of the Nav stage, the order of the answers, a world edited between the
//! request and the answer, characters that are gone, and determinism (spec `sim/navigation.md` N2, N12 and N15).
//!
//! An update is one tick. A request made while the app is at tick `T` is answered in the Nav stage of tick `T + 3` (a lone request).

use pz_entities::Runner;
use pz_entities::hecs::Entity;
use pz_nav::{Actor, PathAnswer, PathService, PathTicket};
use pz_world::edit::{ListPlace, WorldCommands, WorldEdit};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{ObjectKind, SquarePos, Terrain};

mod support;
use support::{ground_with_crates, nav_app};

const GROUND_SIDE_SQUARES: i32 = 40;
const BURST_SIZES_AND_LAST_UPDATE: [(i32, u64); 4] = [(1, 3), (5, 3), (10, 4), (20, 6)];
const REQUESTS_ANSWERED_AT_THE_FIRST_UPDATE: usize = 8;
const FIRST_ANSWER_UPDATE: u64 = 3;

fn ground_app() -> Runner {
	nav_app(ground_with_crates(GROUND_SIDE_SQUARES, |_, _| false))
}

fn at(
	x: i32,
	y: i32,
) -> SquarePos {
	SquarePos::new(x, y, 0)
}

fn ask(
	runner: &Runner,
	who: Entity,
	actor: Actor,
	from: SquarePos,
	to: SquarePos,
) -> PathTicket {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let mut service = runner.resources.write::<PathService>().expect("service");
	service.request(&*terrain.view(), runner.ticks(), who, actor, from, to)
}

/// Runs `ticks` ticks and returns, per ticket in ticket order, the tick of the app in which its answer first showed.
fn answer_ticks(
	runner: &mut Runner,
	tickets: &[PathTicket],
	ticks: u64,
) -> Vec<u64> {
	let mut seen: Vec<(u64, u64)> = Vec::new();
	for _ in 0..ticks {
		let tick = runner.ticks();
		runner.tick();
		let service = runner.resources.read::<PathService>().expect("service");
		for ticket in tickets {
			let known = seen.iter().any(|(number, _)| *number == ticket.number());
			if !known && service.answer(*ticket).is_some() {
				seen.push((ticket.number(), tick));
			}
		}
	}
	seen.sort_unstable();
	seen.into_iter().map(|(_, tick)| tick).collect()
}

fn found_length(
	runner: &Runner,
	ticket: PathTicket,
) -> f64 {
	let service = runner.resources.read::<PathService>().expect("service");
	match service.answer(ticket) {
		Some(PathAnswer::Found(route)) => route.length,
		other => panic!("expected a route, got {other:?}"),
	}
}

#[test]
fn a_lone_request_is_answered_in_the_nav_stage_of_the_third_update_after_it() {
	let mut runner = ground_app();
	let walker = runner.world.spawn(());
	let ticket = ask(&runner, walker, Actor::Zombie, at(2, 2), at(12, 2));
	for _ in 0..FIRST_ANSWER_UPDATE - 1 {
		runner.tick();
	}
	{
		let service = runner.resources.read::<PathService>().expect("service");
		assert!(service.answer(ticket).is_none(), "not yet after two updates");
		assert_eq!(service.in_flight(), 1);
	}
	assert_eq!(answer_ticks(&mut runner, &[ticket], 2), vec![FIRST_ANSWER_UPDATE]);
	assert_eq!(found_length(&runner, ticket), 10.0);
	assert_eq!(runner.resources.read::<PathService>().expect("service").in_flight(), 0);
}

#[test]
fn the_wait_counts_from_the_update_the_request_was_made_in() {
	let mut runner = ground_app();
	let walker = runner.world.spawn(());
	for _ in 0..5 {
		runner.tick();
	}
	let ticket = ask(&runner, walker, Actor::Zombie, at(2, 2), at(4, 2));
	assert_eq!(answer_ticks(&mut runner, &[ticket], 5), vec![5 + FIRST_ANSWER_UPDATE]);
}

#[test]
fn a_failed_request_is_answered_one_update_sooner_for_a_zombie_than_for_a_player() {
	// spec N15: a zombie's failure after 2 updates, a player's after 3; the start is not on a square of the world.
	let mut runner = ground_app();
	let (walker, survivor) = (runner.world.spawn(()), runner.world.spawn(()));
	let off_the_map = at(500, 500);
	let zombie_ticket = ask(&runner, walker, Actor::Zombie, off_the_map, at(2, 2));
	let player_ticket = ask(&runner, survivor, Actor::Player, off_the_map, at(2, 2));
	assert_eq!(answer_ticks(&mut runner, &[zombie_ticket, player_ticket], 5), vec![2, 3]);
	let service = runner.resources.read::<PathService>().expect("service");
	assert_eq!(service.answer(zombie_ticket), Some(&PathAnswer::Failed));
}

#[test]
fn a_burst_is_answered_eight_at_the_third_update_and_four_more_at_each_update_after() {
	// spec N15: 1 and 5 requests 3 updates, 10 requests 4, 20 requests 6.
	for (requests, last_update) in BURST_SIZES_AND_LAST_UPDATE {
		let mut runner = ground_app();
		let walker = runner.world.spawn(());
		let tickets: Vec<PathTicket> = (0..requests)
			.map(|n| ask(&runner, walker, Actor::Zombie, at(2, 2), at(5 + n % 20, 2)))
			.collect();
		let ticks = answer_ticks(&mut runner, &tickets, 10);
		assert_eq!(ticks.len(), requests as usize);
		assert_eq!(ticks.iter().max(), Some(&last_update), "{requests} requests");
		let at_first = ticks.iter().filter(|tick| **tick == FIRST_ANSWER_UPDATE).count();
		assert_eq!(at_first, (requests as usize).min(REQUESTS_ANSWERED_AT_THE_FIRST_UPDATE));
	}
}

#[test]
fn answers_are_handed_back_in_the_order_they_were_asked() {
	let mut runner = ground_app();
	let (first, second) = (runner.world.spawn(()), runner.world.spawn(()));
	let asked = [
		ask(&runner, first, Actor::Zombie, at(1, 1), at(30, 30)),
		ask(&runner, second, Actor::Player, at(1, 1), at(2, 1)),
		ask(&runner, first, Actor::Zombie, at(3, 3), at(3, 20)),
	];
	for _ in 0..5 {
		runner.tick();
	}
	let mut service = runner.resources.write::<PathService>().expect("service");
	let events = service.take_answered();
	let tickets: Vec<PathTicket> = events.iter().map(|event| event.ticket).collect();
	assert_eq!(tickets, asked);
	assert_eq!(events[1].character, second);
	assert!(service.take_answered().is_empty(), "events are handed over once");
}

#[test]
fn an_answer_is_kept_until_it_is_taken() {
	let mut runner = ground_app();
	let walker = runner.world.spawn(());
	let ticket = ask(&runner, walker, Actor::Zombie, at(2, 2), at(6, 2));
	for _ in 0..6 {
		runner.tick();
	}
	let mut service = runner.resources.write::<PathService>().expect("service");
	assert!(service.answer(ticket).is_some());
	assert!(matches!(service.take_answer(ticket), Some(PathAnswer::Found(_))));
	assert!(service.answer(ticket).is_none());
}

#[test]
fn a_goal_126000_squares_away_is_answered_like_any_other() {
	// spec N15: no distance limit; the part over ground that is not loaded is a straight run.
	let mut runner = ground_app();
	let walker = runner.world.spawn(());
	let near = ask(&runner, walker, Actor::Zombie, at(2, 2), at(12, 2));
	let far = ask(&runner, walker, Actor::Zombie, at(2, 2), at(126_002, 2));
	assert_eq!(answer_ticks(&mut runner, &[near, far], 5), vec![3, 3]);
	assert_eq!(found_length(&runner, far), 126_000.0);
}

#[test]
fn a_request_reads_the_world_as_it_is_when_it_is_asked_and_an_edit_after_it_changes_nothing() {
	// spec "Inputs": the finder reads the squares when the route is asked for. The edit lands before the answer is handed back.
	let mut runner = ground_app();
	let walker = runner.world.spawn(());
	let asked_before = ask(&runner, walker, Actor::Zombie, at(2, 10), at(20, 10));
	let crate_sprite = {
		let terrain = runner.resources.read::<Terrain>().expect("terrain");
		terrain.view().tiles().id("crate").expect("a tile")
	};
	runner.resources.write::<WorldCommands>().expect("edits").record(WorldEdit::PlaceObject {
		pos: at(10, 10),
		at: ListPlace::End,
		object: ObjectData {
			sprite: crate_sprite,
			kind: ObjectKind::Plain,
			flags: ObjectFlags::NONE,
			attached: Box::default(),
		},
	});
	runner.tick();
	runner.tick();
	let asked_after = ask(&runner, walker, Actor::Zombie, at(2, 10), at(20, 10));
	for _ in 0..5 {
		runner.tick();
	}
	assert_eq!(found_length(&runner, asked_before), 18.0);
	assert!(
		found_length(&runner, asked_after) > 18.0,
		"a request made after the edit goes round the crate"
	);
}

#[test]
fn the_answers_of_a_character_that_is_gone_are_dropped_and_the_others_kept() {
	let mut runner = ground_app();
	let (leaving, staying) = (runner.world.spawn(()), runner.world.spawn(()));
	let gone = ask(&runner, leaving, Actor::Zombie, at(2, 2), at(9, 2));
	let kept = ask(&runner, staying, Actor::Zombie, at(2, 3), at(9, 3));
	runner.world.despawn(leaving).expect("it was there");
	for _ in 0..5 {
		runner.tick();
	}
	let mut service = runner.resources.write::<PathService>().expect("service");
	assert!(service.answer(gone).is_none());
	assert!(service.answer(kept).is_some());
	assert_eq!(service.in_flight(), 0);
	let events = service.take_answered();
	assert_eq!(events.len(), 1);
	assert_eq!(events[0].character, staying);
}

fn answers_of_a_run() -> String {
	let mut runner =
		nav_app(ground_with_crates(GROUND_SIDE_SQUARES, |x, y| x == 10 && (9..=12).contains(&y)));
	let (walker, survivor) = (runner.world.spawn(()), runner.world.spawn(()));
	for n in 0..14 {
		let (who, actor) = if n % 3 == 0 {
			(survivor, Actor::Player)
		} else {
			(walker, Actor::Zombie)
		};
		ask(&runner, who, actor, at(2, 8 + n % 5), at(25, 9 + n));
	}
	for _ in 0..8 {
		runner.tick();
	}
	let mut service = runner.resources.write::<PathService>().expect("service");
	let mut text = String::new();
	for event in service.take_answered() {
		text += &format!("{:?} {:?}\n", event, service.answer(event.ticket));
	}
	text
}

#[test]
fn the_same_requests_in_the_same_world_give_the_same_answers() {
	let first = answers_of_a_run();
	assert!(first.lines().count() == 14, "{first}");
	assert_eq!(first, answers_of_a_run());
}
