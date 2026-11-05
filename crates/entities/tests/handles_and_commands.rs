//! Behaviour of handles, kinds and deferred commands, on invented components.

use pz_entities::{
	Commands, Entities, EntityError, EntityId, EntityKind, Handle, VehicleKind, With, ZombieKind,
	id_from_raw, id_to_raw,
};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Position {
	x: f32,
	y: f32,
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Health(i32);

#[derive(Default)]
struct Crawling;

fn spawn_zombie(entities: &mut Entities, x: f32) -> Handle {
	entities.spawn::<ZombieKind, _>((Position { x, y: 0.0 }, Health(100)))
}

#[test]
fn spawned_entity_can_be_read_and_changed_through_its_id() {
	let mut entities = Entities::new();
	let zombie = spawn_zombie(&mut entities, 3.0);

	entities.get_mut::<Health>(zombie.id()).unwrap().0 -= 40;

	assert_eq!(entities.get::<Health>(zombie.id()).unwrap().0, 60);
	assert_eq!(entities.len(), 1);
}

#[test]
fn handle_reports_the_kind_it_was_spawned_with() {
	let mut entities = Entities::new();
	let zombie = spawn_zombie(&mut entities, 0.0);
	let vehicle = entities.spawn::<VehicleKind, _>((Position { x: 1.0, y: 1.0 },));

	assert_eq!(zombie.kind(), EntityKind::Zombie);
	assert_eq!(vehicle.kind(), EntityKind::Vehicle);
	assert_eq!(entities.kind_of(vehicle.id()), Ok(EntityKind::Vehicle));
	assert_eq!(entities.handle_of(zombie.id()), Ok(zombie));
}

#[test]
fn handle_to_despawned_entity_is_stale_not_a_different_entity() {
	let mut entities = Entities::new();
	let first = spawn_zombie(&mut entities, 1.0);
	entities.despawn(first.id()).unwrap();

	assert_eq!(entities.resolve(first), Err(EntityError::Stale));
	assert!(matches!(
		entities.get::<Health>(first.id()),
		Err(EntityError::Stale)
	));
	assert_eq!(
		entities.get_mut::<Health>(first.id()).err(),
		Some(EntityError::Stale)
	);
	assert_eq!(entities.despawn(first.id()), Err(EntityError::Stale));
}

#[test]
fn handle_stays_stale_after_its_slot_is_reused() {
	let mut entities = Entities::new();
	let old = spawn_zombie(&mut entities, 1.0);
	entities.despawn(old.id()).unwrap();
	let new = spawn_zombie(&mut entities, 2.0);

	// The store reuses the freed slot, which is what makes this a real check.
	assert_ne!(old.id(), new.id());
	assert_eq!(entities.resolve(old), Err(EntityError::Stale));
	assert_eq!(entities.resolve(new), Ok(new.id()));
	assert_eq!(entities.get::<Position>(new.id()).unwrap().x, 2.0);
	assert!(!entities.contains(old.id()));
}

#[test]
fn handle_with_the_wrong_kind_is_refused() {
	let mut entities = Entities::new();
	let zombie = spawn_zombie(&mut entities, 0.0);
	let forged = Handle::from_raw(id_to_raw(zombie.id()), EntityKind::Vehicle.code()).unwrap();

	assert_eq!(entities.resolve(forged), Err(EntityError::WrongKind));
	assert_eq!(entities.resolve(zombie), Ok(zombie.id()));
}

#[test]
fn raw_forms_round_trip_and_reject_impossible_values() {
	let mut entities = Entities::new();
	let zombie = spawn_zombie(&mut entities, 0.0);

	let (raw_id, code) = zombie.to_raw();
	assert_eq!(Handle::from_raw(raw_id, code), Some(zombie));
	assert_eq!(id_from_raw(raw_id), Some(zombie.id()));
	assert_eq!(id_from_raw(0), None);
	assert_eq!(Handle::from_raw(raw_id, 200), None);
}

#[test]
fn missing_component_is_reported_for_a_live_entity() {
	let mut entities = Entities::new();
	let vehicle = entities.spawn::<VehicleKind, _>((Position { x: 0.0, y: 0.0 },));

	assert!(matches!(
		entities.get::<Health>(vehicle.id()),
		Err(EntityError::Missing)
	));
}

#[test]
fn deferred_spawn_is_invisible_until_the_boundary() {
	let mut entities = Entities::new();
	let mut commands = Commands::new();

	commands.spawn::<ZombieKind, _>((Position { x: 5.0, y: 5.0 }, Health(10)));
	assert_eq!(entities.len(), 0);
	assert!(entities.ids_of_kind::<ZombieKind>().is_empty());

	entities.apply(&mut commands);
	assert_eq!(entities.len(), 1);
	assert_eq!(entities.ids_of_kind::<ZombieKind>().len(), 1);

	// The buffer is empty after applying: a second boundary changes nothing.
	entities.apply(&mut commands);
	assert_eq!(entities.len(), 1);
}

#[test]
fn deferred_changes_wait_for_the_boundary_while_a_query_runs() {
	let mut entities = Entities::new();
	for x in 0..5 {
		spawn_zombie(&mut entities, x as f32);
	}
	let mut commands = Commands::new();

	let mut visited = 0;
	for (id, _) in entities.query::<(pz_entities::Entity, &Health)>().iter() {
		commands.add_tag::<Crawling>(id);
		commands.spawn::<ZombieKind, _>((Health(1),));
		visited += 1;
	}

	assert_eq!(visited, 5);
	assert_eq!(entities.len(), 5);
	entities.apply(&mut commands);
	assert_eq!(entities.len(), 10);
	let crawling = entities
		.query::<With<pz_entities::Entity, &Crawling>>()
		.iter()
		.count();
	assert_eq!(crawling, 5);
}

#[test]
fn reserved_entity_has_an_id_before_it_exists_for_queries() {
	let mut entities = Entities::new();
	let mut commands = Commands::new();
	let reserved = entities.reserve::<ZombieKind>();

	commands
		.spawn_reserved::<ZombieKind, _>(reserved, (Health(7),))
		.unwrap();
	assert!(entities.ids_of_kind::<ZombieKind>().is_empty());

	entities.apply(&mut commands);
	assert_eq!(entities.ids_of_kind::<ZombieKind>(), vec![reserved.id()]);
	assert_eq!(entities.get::<Health>(reserved.id()).unwrap().0, 7);
	assert_eq!(entities.resolve(reserved), Ok(reserved.id()));
}

#[test]
fn spawning_into_a_reservation_of_another_kind_is_refused() {
	let entities = Entities::new();
	let mut commands = Commands::new();
	let reserved = entities.reserve::<VehicleKind>();

	assert_eq!(
		commands.spawn_reserved::<ZombieKind, _>(reserved, (Health(1),)),
		Err(EntityError::WrongKind)
	);
}

#[test]
fn commands_for_a_despawned_entity_do_not_touch_its_slot_successor() {
	let mut entities = Entities::new();
	let old = spawn_zombie(&mut entities, 1.0);
	let mut commands = Commands::new();
	commands.insert(old.id(), Health(999));
	commands.despawn(old.id());

	entities.despawn(old.id()).unwrap();
	let successor = spawn_zombie(&mut entities, 2.0);
	entities.apply(&mut commands);

	assert!(entities.contains(successor.id()));
	assert_eq!(entities.get::<Health>(successor.id()).unwrap().0, 100);
}

#[test]
fn deferred_despawn_and_tags_apply_in_recorded_order() {
	let mut entities = Entities::new();
	let zombie = spawn_zombie(&mut entities, 0.0);
	let mut commands = Commands::new();

	commands.add_tag::<Crawling>(zombie.id());
	assert!(!entities.has_tag::<Crawling>(zombie.id()));
	entities.apply(&mut commands);
	assert!(entities.has_tag::<Crawling>(zombie.id()));

	commands.remove_tag::<Crawling>(zombie.id());
	commands.despawn(zombie.id());
	entities.apply(&mut commands);
	assert!(!entities.contains(zombie.id()));
}

#[test]
fn immediate_tag_changes_report_what_happened() {
	let mut entities = Entities::new();
	let zombie = spawn_zombie(&mut entities, 0.0);

	assert_eq!(entities.remove_tag::<Crawling>(zombie.id()), Ok(false));
	entities.add_tag::<Crawling>(zombie.id()).unwrap();
	assert_eq!(entities.remove_tag::<Crawling>(zombie.id()), Ok(true));
	entities.despawn(zombie.id()).unwrap();
	assert_eq!(
		entities.remove_tag::<Crawling>(zombie.id()),
		Err(EntityError::Stale)
	);
}

#[test]
fn query_mut_changes_every_matching_entity_and_kind_filters_work() {
	let mut entities = Entities::new();
	for x in 0..4 {
		spawn_zombie(&mut entities, x as f32);
	}
	entities.spawn::<VehicleKind, _>((Position { x: 100.0, y: 0.0 },));

	for (position, _) in entities.query_mut::<(&mut Position, &Health)>() {
		position.x += 10.0;
	}

	let mut xs: Vec<f32> = entities
		.query::<With<&Position, &ZombieKind>>()
		.iter()
		.map(|p| p.x)
		.collect();
	xs.sort_by(f32::total_cmp);
	assert_eq!(xs, vec![10.0, 11.0, 12.0, 13.0]);
}

#[test]
fn bundles_of_different_sizes_spawn() {
	let mut entities = Entities::new();
	let empty = entities.spawn::<ZombieKind, _>(());
	let big = entities.spawn::<ZombieKind, _>((
		1u8, 2u16, 3u32, 4u64, 5i8, 6i16, 7i32, 8i64, 9.0f32, 10.0f64, 'a', true, "x",
	));

	assert!(entities.contains(empty.id()));
	assert_eq!(*entities.get::<u64>(big.id()).unwrap(), 4);
}

#[allow(dead_code)]
fn ids_are_plain_values(id: EntityId) -> EntityId {
	id
}
