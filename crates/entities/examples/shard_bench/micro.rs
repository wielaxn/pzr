//! Two small measurements for the handle shape: what a handle that goes through a directory costs on a lookup, and
//! what moving one entity from one store to another costs.

use std::hint::black_box;
use std::time::Instant;

use pz_entities::{Entities, EntityId, EntityKind, Handle, ShardId, ZombieKind};

use crate::model::*;
use crate::stats::{Stats, repeat_ns};

const LOOKUPS: usize = 100_000;

/// A handle that names a directory slot instead of a place in a store.
#[derive(Clone, Copy)]
struct SlotHandle {
	slot: u32,
	generation: u32,
	kind: EntityKind,
}

#[derive(Clone, Copy)]
struct Slot {
	generation: u32,
	kind: EntityKind,
	shard: u16,
	local: EntityId,
}

/// `stores` independent stores holding `count` entities between them, and the handles to all of them.
struct Population {
	stores: Vec<Entities>,
	directory: Vec<Slot>,
	handles: Vec<SlotHandle>,
	facade_handles: Vec<Handle>,
}

fn populate(count: usize, stores: usize) -> Population {
	let geometry = Geometry::new(160, 16);
	let mut population = Population {
		stores: (0..stores).map(|_| Entities::new()).collect(),
		directory: Vec::with_capacity(count),
		handles: Vec::with_capacity(count),
		facade_handles: Vec::with_capacity(count),
	};
	for uid in 0..count as u32 {
		let shard = (mix(1, 2, u64::from(uid)) % stores as u64) as usize;
		let handle = population.stores[shard].spawn::<ZombieKind, _>({
			let body = starting_body(&geometry, 7, uid);
			(body.uid, body.pos, body.vel, body.brain)
		});
		population.directory.push(Slot {
			generation: 1,
			kind: EntityKind::Zombie,
			shard: shard as u16,
			local: population.stores[shard]
				.resolve(handle)
				.expect("just spawned"),
		});
		population.handles.push(SlotHandle {
			slot: uid,
			generation: 1,
			kind: EntityKind::Zombie,
		});
		population.facade_handles.push(handle);
	}
	population
}

/// A fixed shuffled order of `LOOKUPS` indexes below `count`.
fn random_order(count: usize) -> Vec<usize> {
	(0..LOOKUPS)
		.map(|n| (mix(9, 9, n as u64) % count as u64) as usize)
		.collect()
}

fn ns_per_lookup(seconds: f64) -> f64 {
	seconds * 1e9 / LOOKUPS as f64
}

fn timed(work: impl FnOnce()) -> f64 {
	let start = Instant::now();
	work();
	start.elapsed().as_secs_f64()
}

/// Resolve a handle through the directory, check generation and kind, then change one component in its store.
fn directory_get_mut(population: &mut Population, handle: SlotHandle) -> Option<f32> {
	let slot = population.directory.get(handle.slot as usize)?;
	if slot.generation != handle.generation || slot.kind != handle.kind {
		return None;
	}
	let store = &mut population.stores[usize::from(slot.shard)];
	let pos = store.get_mut::<Pos>(slot.local).ok()?;
	pos.x += 1.0;
	Some(pos.x)
}

/// Rows of (label, stats in ns per lookup) for one population size.
pub fn lookup_costs(count: usize, repeats: usize) -> Vec<(String, Stats)> {
	let order = random_order(count);
	let mut rows = Vec::new();

	let mut one_store = populate(count, 1);
	let picked_handles: Vec<Handle> = order.iter().map(|&n| one_store.facade_handles[n]).collect();
	let picked_ids: Vec<EntityId> = order
		.iter()
		.map(|&n| one_store.directory[n].local)
		.collect();
	rows.push((
		"real facade, 1 store: resolve then get_mut (the Lua path)".to_string(),
		repeat_ns(repeats, || {
			let store = &mut one_store.stores[0];
			let seconds = timed(|| {
				for &handle in &picked_handles {
					if let Ok(id) = store.resolve(handle)
						&& let Ok(pos) = store.get_mut::<Pos>(id)
					{
						pos.x += 1.0;
					}
				}
			});
			ns_per_lookup(seconds)
		}),
	));
	rows.push((
		"no indirection at all: get_mut by shard-local id".to_string(),
		repeat_ns(repeats, || {
			let store = &mut one_store.stores[0];
			let seconds = timed(|| {
				for &id in &picked_ids {
					if let Ok(pos) = store.get_mut::<Pos>(id) {
						pos.x += 1.0;
					}
				}
			});
			ns_per_lookup(seconds)
		}),
	));
	for stores in [1usize, 16, 64] {
		let mut population = populate(count, stores);
		let handles: Vec<SlotHandle> = order.iter().map(|&n| population.handles[n]).collect();
		rows.push((
			format!("directory, {stores} store(s): check then get_mut"),
			repeat_ns(repeats, || {
				let seconds = timed(|| {
					for &handle in &handles {
						black_box(directory_get_mut(&mut population, handle));
					}
				});
				ns_per_lookup(seconds)
			}),
		));
	}
	rows
}

/// Cost of moving entities from one store to another, in ns per entity, as a copy out, a despawn, a spawn and a
/// directory write.
pub fn migration_cost(count: usize, moved: usize, repeats: usize) -> Stats {
	let mut population = populate(count, 2);
	let mut ids_in_first: Vec<u32> = (0..count as u32)
		.filter(|&uid| population.directory[uid as usize].shard == 0)
		.collect();
	ids_in_first.truncate(moved);
	let mut from = 0u16;
	repeat_ns(repeats, || {
		let to = 1 - from;
		let seconds = timed(|| {
			for &uid in &ids_in_first {
				migrate(&mut population, uid, from, to);
			}
		});
		from = to;
		seconds * 1e9 / ids_in_first.len() as f64
	})
}

fn migrate(population: &mut Population, uid: u32, from: u16, to: u16) {
	let slot = &mut population.directory[uid as usize];
	debug_assert_eq!(slot.shard, from);
	let local = slot.local;
	let source = &mut population.stores[usize::from(from)];
	let body = Body {
		uid: *source.get::<Uid>(local).expect("alive"),
		pos: *source.get::<Pos>(local).expect("alive"),
		vel: *source.get::<Vel>(local).expect("alive"),
		brain: *source.get::<Brain>(local).expect("alive"),
	};
	source.despawn(local).expect("alive");
	let new_local = spawn_body(&mut population.stores[usize::from(to)], body);
	let slot = &mut population.directory[uid as usize];
	slot.shard = to;
	slot.local = new_local;
}

// ---------------------------------------------------------------------------------------------------------------
// The real facade

/// A store of the real `Entities` with the entities spread over `shards` shards, and every handle.
fn facade_population(count: usize, shards: u16) -> (Entities, Vec<Handle>) {
	let geometry = Geometry::new(160, 16);
	let mut entities = Entities::with_shards(shards);
	let handles = (0..count as u32)
		.map(|uid| {
			let body = starting_body(&geometry, 7, uid);
			let shard = ShardId((uid % u32::from(shards)) as u16);
			entities
				.spawn_in::<ZombieKind, _>(shard, (body.uid, body.pos, body.vel, body.brain))
				.expect("the shard exists")
		})
		.collect();
	(entities, handles)
}

/// Rows of (label, stats in ns per lookup) for lookups through the real directory.
pub fn facade_lookup_costs(count: usize, shards: u16, repeats: usize) -> Vec<(String, Stats)> {
	let order = random_order(count);
	let (mut entities, handles) = facade_population(count, shards);
	let picks: Vec<Handle> = order.iter().map(|&n| handles[n]).collect();
	let mut rows = Vec::new();
	rows.push((
		format!("real facade, {shards} shard(s): get_mut_by_handle"),
		repeat_ns(repeats, || {
			ns_per_lookup(timed(|| {
				for &handle in &picks {
					if let Ok(pos) = entities.get_mut_by_handle::<Pos>(handle) {
						pos.x += 1.0;
					}
				}
			}))
		}),
	));
	rows
}

/// Cost of the real `Entities::migrate`, in ns per entity, moving `moved` entities of a store with two shards.
pub fn facade_migration_cost(count: usize, moved: usize, repeats: usize) -> Stats {
	let (mut entities, handles) = facade_population(count, 2);
	let to_move: Vec<Handle> = handles
		.iter()
		.copied()
		.filter(|&handle| entities.shard_of(handle) == Ok(ShardId(0)))
		.take(moved)
		.collect();
	let mut target = ShardId(1);
	repeat_ns(repeats, || {
		let seconds = timed(|| {
			for &handle in &to_move {
				entities.migrate(handle, target).expect("alive");
			}
		});
		target = ShardId(1 - target.0);
		seconds * 1e9 / to_move.len() as f64
	})
}
