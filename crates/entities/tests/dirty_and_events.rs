//! Behaviour of dirty sets and event queues, on invented entities.

use std::thread;

use pz_entities::{
	DirtySet, DirtySets, Entities, EntityKind, EventQueue, Handle, VehicleKind, WorkerMarks,
	ZombieKind,
};

fn spawn_zombies(entities: &mut Entities, count: usize) -> Vec<Handle> {
	(0..count)
		.map(|n| entities.spawn::<ZombieKind, _>((n as u32,)))
		.collect()
}

#[test]
fn marking_twice_lists_the_entity_once() {
	let mut entities = Entities::new();
	let zombies = spawn_zombies(&mut entities, 3);
	let mut dirty = DirtySet::new();

	dirty.mark(zombies[1].id());
	dirty.mark(zombies[0].id());
	dirty.mark(zombies[1].id());

	assert_eq!(dirty.len(), 2);
	assert_eq!(
		dirty.take_live(&entities),
		vec![zombies[1].id(), zombies[0].id()]
	);
}

#[test]
fn draining_empties_the_set_and_allows_marking_again() {
	let mut entities = Entities::new();
	let zombies = spawn_zombies(&mut entities, 1);
	let mut dirty = DirtySet::new();

	dirty.mark(zombies[0].id());
	assert_eq!(dirty.take_live(&entities).len(), 1);
	assert!(dirty.is_empty());
	assert!(dirty.take_live(&entities).is_empty());

	dirty.mark(zombies[0].id());
	assert_eq!(dirty.take_live(&entities), vec![zombies[0].id()]);
}

#[test]
fn entities_despawned_before_the_drain_are_dropped() {
	let mut entities = Entities::new();
	let zombies = spawn_zombies(&mut entities, 3);
	let mut dirty = DirtySet::new();
	for zombie in &zombies {
		dirty.mark(zombie.id());
	}

	entities.despawn(zombies[1].id()).unwrap();

	assert_eq!(
		dirty.take_live(&entities),
		vec![zombies[0].id(), zombies[2].id()]
	);
}

#[test]
fn a_new_entity_in_a_reused_slot_is_not_confused_with_the_old_one() {
	let mut entities = Entities::new();
	let old = spawn_zombies(&mut entities, 1)[0];
	let mut dirty = DirtySet::new();
	dirty.mark(old.id());
	entities.despawn(old.id()).unwrap();
	let new = spawn_zombies(&mut entities, 1)[0];
	dirty.mark(new.id());

	// Late marks of the dead occupant, before and after the new one's mark, must not duplicate or resurrect it.
	dirty.mark(old.id());

	assert_eq!(dirty.take_live(&entities), vec![new.id()]);
}

#[test]
fn per_kind_sets_keep_kinds_apart() {
	let mut entities = Entities::new();
	let zombie = spawn_zombies(&mut entities, 1)[0];
	let vehicle = entities.spawn::<VehicleKind, _>((0u8,));
	let mut dirty = DirtySets::new();

	dirty.mark(zombie);
	dirty.mark(vehicle);
	dirty.mark(vehicle);

	assert_eq!(
		dirty.take_live(EntityKind::Vehicle, &entities),
		vec![vehicle.id()]
	);
	assert_eq!(
		dirty.take_live(EntityKind::Zombie, &entities),
		vec![zombie.id()]
	);
	assert!(dirty.take_live(EntityKind::Player, &entities).is_empty());
}

#[test]
fn parallel_marks_merge_into_one_deduplicated_result_in_worker_order() {
	let mut entities = Entities::new();
	let zombies = spawn_zombies(&mut entities, 400);
	let mut workers: Vec<WorkerMarks> = (0..4).map(|_| WorkerMarks::new()).collect();

	// Worker w handles zombies w, w + 4, ... and also marks zombie 0, so every worker overlaps with the others.
	thread::scope(|scope| {
		for (w, marks) in workers.iter_mut().enumerate() {
			let zombies = &zombies;
			scope.spawn(move || {
				for zombie in zombies.iter().skip(w).step_by(4) {
					marks.mark(*zombie);
				}
				marks.mark(zombies[0]);
			});
		}
	});
	assert_eq!(workers.iter().map(WorkerMarks::len).sum::<usize>(), 404);

	let mut dirty = DirtySets::new();
	dirty.merge_worker_marks(&mut workers);

	assert!(workers.iter().all(WorkerMarks::is_empty));
	let drained = dirty.take_live(EntityKind::Zombie, &entities);
	assert_eq!(drained.len(), 400);
	// Worker order, then each worker's own order: worker 0's zombies first.
	let expected: Vec<_> = (0..4)
		.flat_map(|w| zombies.iter().skip(w).step_by(4).map(|z| z.id()))
		.collect();
	assert_eq!(drained, expected);
}

#[test]
fn events_sent_in_one_phase_are_readable_only_after_the_boundary() {
	let mut events = EventQueue::new();

	events.send("first");
	assert_eq!(events.iter().count(), 0);

	events.advance();
	events.send("second");
	assert_eq!(events.iter().copied().collect::<Vec<_>>(), vec!["first"]);

	events.advance();
	assert_eq!(events.iter().copied().collect::<Vec<_>>(), vec!["second"]);

	events.advance();
	assert!(events.is_empty());
}
