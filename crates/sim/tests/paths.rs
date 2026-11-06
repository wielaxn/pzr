//! The path service of the world: route requests, the answer delay of the Nav phase, the order of answers, a world edited between the
//! request and the answer, characters that are gone, and determinism (spec `sim/navigation.md` N2, N12, N15; design `nav.md`).
//!
//! An update is one tick. A request made while the world is at tick `T` is answered in the Nav phase of tick `T + 3` (a lone request).

use std::cell::RefCell;
use std::rc::Rc;

use pz_core::GameTime;
use pz_entities::{AnimalKind, Handle, PlayerKind, ZombieKind};
use pz_nav::PathAnswer;
use pz_sim::{HookPoint, PathTicket, Phase, SimError, SimMode, World, WorldConfig, WorldSetup};
use pz_world::edit::{ListPlace, WorldEdit};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{ObjectKind, SquarePos};

const FLOOR_SIDE: i32 = 40;
const TILES: [(&str, &[&str], &[&str]); 2] =
	[("floor", &["solidfloor"], &[]), ("crate", &["solid"], &[])];

fn flat_world(blocked: &[(i32, i32)]) -> FlatWorld {
	let mut flat = FlatWorld::new(flat_catalog(&TILES));
	for y in 0..FLOOR_SIDE {
		for x in 0..FLOOR_SIDE {
			let mut objects = vec![FlatObject::plain("floor")];
			if blocked.contains(&(x, y)) {
				objects.push(FlatObject::plain("crate"));
			}
			flat = flat.with_square((x, y, 0), &objects);
		}
	}
	flat
}

fn world_over(flat: FlatWorld, seed: u64) -> World {
	World::with_setup(
		WorldConfig {
			mode: SimMode::Server,
			seed,
			start_time: GameTime::default(),
		},
		WorldSetup {
			terrain: Some(Box::new(flat)),
			..WorldSetup::default()
		},
	)
}

fn open_world() -> World {
	world_over(flat_world(&[]), 1)
}

fn zombie(world: &mut World) -> Handle {
	world.entities_mut().spawn::<ZombieKind, _>(())
}

fn player(world: &mut World) -> Handle {
	world.entities_mut().spawn::<PlayerKind, _>(())
}

fn at(x: i32, y: i32) -> SquarePos {
	SquarePos::new(x, y, 0)
}

/// The tick (as the world's own counter shows it when the hook runs) at which each ticket was first seen answered.
fn watch_answers(world: &mut World, tickets: &[PathTicket]) -> Rc<RefCell<Vec<(u64, u64)>>> {
	let seen = Rc::new(RefCell::new(Vec::new()));
	let tickets = tickets.to_vec();
	let record = Rc::clone(&seen);
	world.on(
		HookPoint::AfterPhase(Phase::Nav),
		Box::new(move |ctx| {
			for ticket in &tickets {
				let already = record.borrow().iter().any(|(t, _)| *t == ticket.number());
				if !already && ctx.paths.answer(*ticket).is_some() {
					record.borrow_mut().push((ticket.number(), ctx.tick.0));
				}
			}
		}),
	);
	seen
}

fn answer_ticks(seen: &Rc<RefCell<Vec<(u64, u64)>>>) -> Vec<u64> {
	let mut by_ticket = seen.borrow().clone();
	by_ticket.sort_unstable();
	by_ticket.into_iter().map(|(_, tick)| tick).collect()
}

fn found_length(answer: &PathAnswer) -> f64 {
	match answer {
		PathAnswer::Found(route) => route.length,
		other => panic!("expected a route, got {other:?}"),
	}
}

#[test]
fn a_lone_request_is_answered_in_the_nav_phase_of_the_third_update_after_it() {
	let mut world = open_world();
	let walker = zombie(&mut world);
	let ticket = world.request_path(walker, at(2, 2), at(12, 2)).unwrap();
	let seen = watch_answers(&mut world, &[ticket]);
	world.run_ticks(2);
	assert!(
		world.path_answer(ticket).is_none(),
		"not yet after two updates"
	);
	assert_eq!(world.paths_in_flight(), 1);
	world.run_ticks(2);
	assert_eq!(answer_ticks(&seen), vec![3]);
	assert_eq!(found_length(world.path_answer(ticket).unwrap()), 10.0);
	assert_eq!(world.paths_in_flight(), 0);
}

#[test]
fn the_wait_counts_from_the_update_the_request_was_made_in() {
	let mut world = open_world();
	let walker = zombie(&mut world);
	world.run_ticks(5);
	let ticket = world.request_path(walker, at(2, 2), at(4, 2)).unwrap();
	let seen = watch_answers(&mut world, &[ticket]);
	world.run_ticks(5);
	assert_eq!(answer_ticks(&seen), vec![8]);
}

#[test]
fn a_failed_request_is_answered_one_update_sooner_for_a_zombie_than_for_a_player() {
	// spec N15: a zombie's failure after 2 updates, a player's after 3; the start is not on a square of the world.
	let mut world = open_world();
	let (walker, survivor) = (zombie(&mut world), player(&mut world));
	let off_the_map = at(500, 500);
	let zombie_ticket = world.request_path(walker, off_the_map, at(2, 2)).unwrap();
	let player_ticket = world.request_path(survivor, off_the_map, at(2, 2)).unwrap();
	let seen = watch_answers(&mut world, &[zombie_ticket, player_ticket]);
	world.run_ticks(5);
	assert_eq!(answer_ticks(&seen), vec![2, 3]);
	assert_eq!(world.path_answer(zombie_ticket), Some(&PathAnswer::Failed));
}

#[test]
fn a_burst_is_answered_eight_at_the_third_update_and_four_more_at_each_update_after() {
	// spec N15: 1 and 5 requests 3 updates, 10 requests 4, 20 requests 6.
	for (requests, last_update) in [(1, 3), (5, 3), (10, 4), (20, 6)] {
		let mut world = open_world();
		let walker = zombie(&mut world);
		let tickets: Vec<_> = (0..requests)
			.map(|n| {
				world
					.request_path(walker, at(2, 2), at(5 + n % 20, 2))
					.unwrap()
			})
			.collect();
		let seen = watch_answers(&mut world, &tickets);
		world.run_ticks(10);
		let ticks = answer_ticks(&seen);
		assert_eq!(ticks.len(), requests as usize);
		assert_eq!(
			ticks.iter().max(),
			Some(&last_update),
			"{requests} requests"
		);
		assert_eq!(
			ticks.iter().filter(|tick| **tick == 3).count(),
			requests.min(8) as usize
		);
	}
}

#[test]
fn answers_are_handed_back_in_the_order_they_were_asked() {
	let mut world = open_world();
	let first = zombie(&mut world);
	let second = player(&mut world);
	let asked = [
		world.request_path(first, at(1, 1), at(30, 30)).unwrap(),
		world.request_path(second, at(1, 1), at(2, 1)).unwrap(),
		world.request_path(first, at(3, 3), at(3, 20)).unwrap(),
	];
	world.run_ticks(5);
	let events = world.take_path_events();
	let tickets: Vec<_> = events.iter().map(|event| event.ticket).collect();
	assert_eq!(tickets, asked);
	assert_eq!(events[1].character, second);
	assert!(
		world.take_path_events().is_empty(),
		"events are handed over once"
	);
}

#[test]
fn an_answer_is_kept_until_it_is_taken() {
	let mut world = open_world();
	let walker = zombie(&mut world);
	let ticket = world.request_path(walker, at(2, 2), at(6, 2)).unwrap();
	world.run_ticks(6);
	assert!(world.path_answer(ticket).is_some());
	assert!(matches!(
		world.take_path_answer(ticket),
		Some(PathAnswer::Found(_))
	));
	assert!(world.path_answer(ticket).is_none());
}

#[test]
fn a_goal_126000_squares_away_is_answered_like_any_other() {
	// spec N15: no distance limit; the part over ground that is not loaded is a straight run.
	let mut world = open_world();
	let walker = zombie(&mut world);
	let near = world.request_path(walker, at(2, 2), at(12, 2)).unwrap();
	let far = world
		.request_path(walker, at(2, 2), at(126_002, 2))
		.unwrap();
	let seen = watch_answers(&mut world, &[near, far]);
	world.run_ticks(5);
	assert_eq!(answer_ticks(&seen), vec![3, 3]);
	assert_eq!(found_length(world.path_answer(far).unwrap()), 126_000.0);
}

#[test]
fn a_request_reads_the_world_as_it_is_when_it_is_asked_and_an_edit_after_it_changes_nothing() {
	// spec "Inputs": the finder reads the squares when the route is asked for. The edit lands before the answer is handed back.
	let mut world = open_world();
	let walker = zombie(&mut world);
	let asked_before = world.request_path(walker, at(2, 10), at(20, 10)).unwrap();
	let crate_sprite = world.terrain().tiles().id("crate").expect("a tile");
	world.on(
		HookPoint::TickStart,
		Box::new(move |ctx| {
			if ctx.tick.0 == 1 {
				ctx.world_commands.record(WorldEdit::PlaceObject {
					pos: at(10, 10),
					at: ListPlace::End,
					object: ObjectData {
						sprite: crate_sprite,
						kind: ObjectKind::Plain,
						flags: ObjectFlags::NONE,
						attached: Box::default(),
					},
				});
			}
		}),
	);
	world.run_ticks(2);
	let asked_after = world.request_path(walker, at(2, 10), at(20, 10)).unwrap();
	world.run_ticks(5);
	assert_eq!(found_length(world.path_answer(asked_before).unwrap()), 18.0);
	assert!(
		found_length(world.path_answer(asked_after).unwrap()) > 18.0,
		"a request made after the edit goes round the crate"
	);
}

#[test]
fn the_answer_of_a_character_that_is_gone_is_dropped() {
	let mut world = open_world();
	let leaving = zombie(&mut world);
	let staying = zombie(&mut world);
	let gone = world.request_path(leaving, at(2, 2), at(9, 2)).unwrap();
	let kept = world.request_path(staying, at(2, 3), at(9, 3)).unwrap();
	world.entities_mut().despawn_handle(leaving).unwrap();
	world.run_ticks(5);
	assert!(world.path_answer(gone).is_none());
	assert!(world.path_answer(kept).is_some());
	assert_eq!(world.paths_in_flight(), 0);
	let events = world.take_path_events();
	assert_eq!(events.len(), 1);
	assert_eq!(events[0].character, staying);
}

#[test]
fn only_zombies_and_players_are_routed_and_the_asker_must_be_alive() {
	let mut world = open_world();
	let animal = world.entities_mut().spawn::<AnimalKind, _>(());
	assert!(matches!(
		world.request_path(animal, at(1, 1), at(2, 2)),
		Err(SimError::NoRouteRules(_))
	));
	let walker = zombie(&mut world);
	world.entities_mut().despawn_handle(walker).unwrap();
	assert!(matches!(
		world.request_path(walker, at(1, 1), at(2, 2)),
		Err(SimError::Entity(_))
	));
}

fn answers_of_a_run(seed: u64) -> String {
	let mut world = world_over(flat_world(&[(10, 9), (10, 10), (10, 11), (10, 12)]), seed);
	let (walker, survivor) = (zombie(&mut world), player(&mut world));
	let mut tickets = Vec::new();
	for n in 0..14 {
		let who = if n % 3 == 0 { survivor } else { walker };
		tickets.push(
			world
				.request_path(who, at(2, 8 + n % 5), at(25, 9 + n))
				.unwrap(),
		);
	}
	world.run_ticks(8);
	let mut text = String::new();
	for event in world.take_path_events() {
		text += &format!("{:?} {:?}\n", event, world.path_answer(event.ticket));
	}
	text
}

#[test]
fn the_same_requests_in_the_same_world_give_the_same_answers() {
	let first = answers_of_a_run(5);
	assert!(first.lines().count() == 14, "{first}");
	assert_eq!(first, answers_of_a_run(5));
	assert_eq!(first, answers_of_a_run(99), "no randomness is involved");
}
