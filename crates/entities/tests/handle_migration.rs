//! Handles that survive an entity moving between shards, on invented components: a handle is valid after a
//! migration, stale after a despawn, checked for kind, and never names a different entity.

use pz_entities::{
	Commands, DirtySets, Entities, EntityError, EntityKind, Handle, ShardId, VehicleKind,
	ZombieKind,
};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Health(i32);

#[derive(Debug, PartialEq, Clone, Copy)]
struct Position {
	x: f32,
	y: f32,
}

#[derive(Default)]
struct Crawling;

const FIRST: ShardId = ShardId(0);
const SECOND: ShardId = ShardId(1);
const THIRD: ShardId = ShardId(2);

fn store_with_three_shards() -> Entities {
	Entities::with_shards(3)
}

fn spawn_zombie(entities: &mut Entities, shard: ShardId, health: i32) -> Handle {
	entities
		.spawn_in::<ZombieKind, _>(shard, (Health(health), Position { x: 1.0, y: 2.0 }))
		.expect("the shard exists")
}

fn health_of(entities: &Entities, handle: Handle) -> Result<i32, EntityError> {
	Ok(entities.get_by_handle::<Health>(handle)?.0)
}

#[test]
fn handle_is_valid_after_the_entity_moves_to_another_shard() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 77);
	let raw_before = zombie.to_raw();

	entities.migrate(zombie, SECOND).unwrap();

	assert_eq!(entities.shard_of(zombie), Ok(SECOND));
	assert_eq!(health_of(&entities, zombie), Ok(77));
	assert_eq!(entities.shard_len(FIRST), Ok(0));
	assert_eq!(entities.shard_len(SECOND), Ok(1));
	assert_eq!(entities.len(), 1);
	assert!(entities.is_alive(zombie));
	assert_eq!(zombie.to_raw(), raw_before);
	assert_eq!(Handle::from_raw(raw_before.0, raw_before.1), Some(zombie));
}

#[test]
fn every_component_and_tag_comes_along() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 5);
	let before = entities.resolve(zombie).unwrap();
	entities.add_tag::<Crawling>(before).unwrap();

	entities.migrate(zombie, THIRD).unwrap();

	let location = entities.locate(zombie).unwrap();
	assert_eq!(location.shard, THIRD);
	assert_eq!(
		*entities.get_by_handle::<Position>(zombie).unwrap(),
		Position { x: 1.0, y: 2.0 }
	);
	*entities.get_mut_by_handle::<Health>(zombie).unwrap() = Health(6);
	assert_eq!(health_of(&entities, zombie), Ok(6));
	assert!(entities.get_by_handle::<Crawling>(zombie).is_ok());
	assert_eq!(zombie.kind(), EntityKind::Zombie);
}

#[test]
fn the_old_shard_no_longer_holds_the_entity() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 1);
	let before = entities.resolve(zombie).unwrap();

	entities.migrate(zombie, SECOND).unwrap();

	assert!(!entities.contains(before));
	assert!(matches!(
		entities.get::<Health>(before),
		Err(EntityError::Stale)
	));
}

#[test]
fn moving_back_and_forth_many_times_keeps_the_handle_and_its_data() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 42);
	let other = spawn_zombie(&mut entities, SECOND, 43);

	for round in 0..60u16 {
		entities.migrate(zombie, ShardId(round % 3)).unwrap();
		assert_eq!(health_of(&entities, zombie), Ok(42));
		assert_eq!(health_of(&entities, other), Ok(43));
	}
	assert_eq!(entities.len(), 2);
}

#[test]
fn moving_to_the_shard_it_is_in_changes_nothing() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, SECOND, 9);
	let before = entities.locate(zombie).unwrap();

	entities.migrate(zombie, SECOND).unwrap();

	assert_eq!(entities.locate(zombie), Ok(before));
}

#[test]
fn migration_to_a_shard_that_does_not_exist_is_refused_and_the_entity_stays() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 3);

	assert_eq!(
		entities.migrate(zombie, ShardId(9)),
		Err(EntityError::UnknownShard)
	);
	assert_eq!(entities.shard_of(zombie), Ok(FIRST));
	assert_eq!(health_of(&entities, zombie), Ok(3));
	assert_eq!(
		entities.spawn_in::<ZombieKind, _>(ShardId(9), (Health(1),)),
		Err(EntityError::UnknownShard)
	);
}

#[test]
fn handle_is_stale_after_despawn_whether_or_not_the_entity_moved() {
	let mut entities = store_with_three_shards();
	let stayed = spawn_zombie(&mut entities, FIRST, 1);
	let moved = spawn_zombie(&mut entities, FIRST, 2);
	entities.migrate(moved, SECOND).unwrap();

	entities.despawn_handle(stayed).unwrap();
	entities.despawn_handle(moved).unwrap();

	for handle in [stayed, moved] {
		assert_eq!(entities.resolve(handle), Err(EntityError::Stale));
		assert_eq!(health_of(&entities, handle), Err(EntityError::Stale));
		assert_eq!(entities.migrate(handle, THIRD), Err(EntityError::Stale));
		assert_eq!(entities.despawn_handle(handle), Err(EntityError::Stale));
		assert!(!entities.is_alive(handle));
	}
	assert!(entities.is_empty());
}

#[test]
fn a_reused_slot_never_gives_a_stale_handle_the_new_entity() {
	let mut entities = store_with_three_shards();
	let old = spawn_zombie(&mut entities, FIRST, 1);
	entities.migrate(old, SECOND).unwrap();
	entities.despawn_handle(old).unwrap();

	// Fill the freed handle slot and the freed shard-local ids with new entities in every shard.
	let successors: Vec<Handle> = (0..6u16)
		.map(|n| spawn_zombie(&mut entities, ShardId(n % 3), 100 + i32::from(n)))
		.collect();

	assert_eq!(entities.resolve(old), Err(EntityError::Stale));
	assert_eq!(health_of(&entities, old), Err(EntityError::Stale));
	for (n, successor) in successors.iter().enumerate() {
		assert_ne!(*successor, old);
		assert_eq!(health_of(&entities, *successor), Ok(100 + n as i32));
	}
}

#[test]
fn a_handle_of_the_wrong_kind_is_refused_before_and_after_a_migration() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 1);
	let forged = Handle::from_raw(zombie.to_raw().0, EntityKind::Vehicle.code()).unwrap();

	assert_eq!(entities.resolve(forged), Err(EntityError::WrongKind));
	entities.migrate(zombie, SECOND).unwrap();
	assert_eq!(entities.resolve(forged), Err(EntityError::WrongKind));
	assert_eq!(health_of(&entities, forged), Err(EntityError::WrongKind));
	assert_eq!(entities.migrate(forged, THIRD), Err(EntityError::WrongKind));
	assert_eq!(entities.shard_of(zombie), Ok(SECOND));
	assert_eq!(zombie.kind(), EntityKind::Zombie);
}

#[test]
fn a_handle_that_was_never_issued_is_stale() {
	let entities = store_with_three_shards();
	let far = Handle::from_raw((1u64 << 32) | 4_000_000, EntityKind::Zombie.code()).unwrap();

	assert_eq!(entities.resolve(far), Err(EntityError::Stale));
}

#[test]
fn a_dirty_mark_made_before_a_migration_is_found_after_it() {
	let mut entities = store_with_three_shards();
	let zombie = spawn_zombie(&mut entities, FIRST, 1);
	let vanished = spawn_zombie(&mut entities, FIRST, 2);
	let mut dirty = DirtySets::new();
	dirty.mark(zombie);
	dirty.mark(vanished);

	entities.migrate(zombie, THIRD).unwrap();
	entities.despawn_handle(vanished).unwrap();

	assert_eq!(dirty.take_live(EntityKind::Zombie, &entities), vec![zombie]);
}

#[test]
fn entities_spawned_by_commands_get_handles_that_follow_them() {
	let mut entities = Entities::new();
	let mut commands = Commands::new();
	commands.spawn::<ZombieKind, _>((Health(11),));
	commands.spawn::<VehicleKind, _>((Health(12),));
	entities.apply(&mut commands);

	let ids = entities.ids_of_kind::<ZombieKind>();
	assert_eq!(ids.len(), 1);
	let handle = entities.handle_of(ids[0]).unwrap();
	assert_eq!(handle.kind(), EntityKind::Zombie);
	assert_eq!(entities.resolve(handle), Ok(ids[0]));
	assert_eq!(health_of(&entities, handle), Ok(11));
	let vehicle = entities
		.handle_of(entities.ids_of_kind::<VehicleKind>()[0])
		.unwrap();
	assert_ne!(vehicle, handle);
}

#[test]
fn deferred_despawn_makes_the_handle_stale_and_frees_its_slot_for_a_new_generation() {
	let mut entities = Entities::new();
	let old = entities.spawn::<ZombieKind, _>((Health(1),));
	let mut commands = Commands::new();
	commands.despawn(entities.resolve(old).unwrap());
	entities.apply(&mut commands);

	assert_eq!(entities.resolve(old), Err(EntityError::Stale));
	let new = entities.spawn::<ZombieKind, _>((Health(2),));
	assert_eq!(
		old.to_raw().0 as u32,
		new.to_raw().0 as u32,
		"the slot is reused"
	);
	assert_ne!(old, new);
	assert_eq!(entities.resolve(old), Err(EntityError::Stale));
	assert_eq!(health_of(&entities, new), Ok(2));
}

#[test]
fn a_reserved_handle_becomes_valid_when_its_spawn_is_applied() {
	let mut entities = Entities::new();
	let mut commands = Commands::new();
	let reserved = entities.reserve::<ZombieKind>();
	assert_eq!(entities.resolve(reserved), Err(EntityError::Stale));

	commands
		.spawn_reserved::<ZombieKind, _>(reserved, (Health(8),))
		.unwrap();
	assert_eq!(entities.resolve(reserved), Err(EntityError::Stale));
	entities.apply(&mut commands);

	assert_eq!(health_of(&entities, reserved), Ok(8));
	let other = entities.spawn::<ZombieKind, _>((Health(9),));
	assert_ne!(other, reserved);
	assert_eq!(health_of(&entities, reserved), Ok(8));
}

#[test]
fn handles_are_small() {
	assert!(std::mem::size_of::<Handle>() <= 12);
}

/// A long random mix of spawns, despawns and migrations against a plain model of what should be alive.
#[test]
fn random_churn_never_confuses_two_entities() {
	let mut entities = store_with_three_shards();
	let mut random = 0x2545_F491_4F6C_DD1Du64;
	let mut next = move || {
		random ^= random << 13;
		random ^= random >> 7;
		random ^= random << 17;
		random
	};
	let mut alive: Vec<(Handle, i32)> = Vec::new();
	let mut dead: Vec<Handle> = Vec::new();

	for step in 0..4000i32 {
		match next() % 4 {
			0 | 1 => {
				let shard = ShardId((next() % 3) as u16);
				alive.push((spawn_zombie(&mut entities, shard, step), step));
			}
			2 if !alive.is_empty() => {
				let (handle, _) = alive.swap_remove((next() as usize) % alive.len());
				entities.despawn_handle(handle).unwrap();
				dead.push(handle);
			}
			_ if !alive.is_empty() => {
				let (handle, _) = alive[(next() as usize) % alive.len()];
				entities
					.migrate(handle, ShardId((next() % 3) as u16))
					.unwrap();
			}
			_ => {}
		}
		if step % 97 == 0 {
			check_model(&entities, &alive, &dead);
		}
	}
	check_model(&entities, &alive, &dead);
	assert_eq!(entities.len() as usize, alive.len());
}

fn check_model(entities: &Entities, alive: &[(Handle, i32)], dead: &[Handle]) {
	for (handle, health) in alive {
		assert_eq!(health_of(entities, *handle), Ok(*health));
	}
	for handle in dead {
		assert_eq!(entities.resolve(*handle), Err(EntityError::Stale));
	}
}
