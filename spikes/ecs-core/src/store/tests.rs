//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! The behaviour of the store, ported from the storage-facing cases of the engine's core suite
//! (entity and component, direct and deferred, queries, change filters) and from the archetype tests
//! (moves keep values, swap-and-pop, graph transitions, pages), plus drop accounting, a random-operation
//! check against a plain model, and the concurrency rules.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
struct A(i32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct B(u32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct C(bool);
#[derive(Clone, Debug, PartialEq)]
struct Name(String);
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tag;

/// Counts its own drops.
struct Counted(Arc<AtomicUsize>, u32);
impl Drop for Counted {
	fn drop(&mut self) {
		self.0.fetch_add(1, Ordering::SeqCst);
	}
}

const SCALE: usize = if cfg!(miri) { 1 } else { 10 };

fn names(store: &Store, e: Entity) -> usize {
	store.component_names(e).map_or(0, |v| v.len())
}

fn collect_a(store: &Store) -> Vec<(Entity, i32)> {
	let mut v: Vec<_> = store
		.query::<(Entity, &A)>()
		.iter()
		.map(|(e, a)| (e, a.0))
		.collect();
	v.sort();
	v
}

// --- entity: direct ---------------------------------------------------------------------------------

#[test]
fn spawn_confirms_alive_and_delete_confirms_dead() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	assert!(s.contains(e));
	assert_eq!(s.len(), 1);
	assert!(s.despawn(e));
	assert!(!s.contains(e));
	assert_eq!(s.len(), 0);
	assert!(!s.despawn(e), "second despawn reports a stale handle");
}

#[test]
fn deleted_index_is_reused_with_a_new_generation() {
	let mut s = Store::new();
	let old = s.spawn((A(1),));
	s.despawn(old);
	let new = s.spawn((A(2),));
	assert_eq!(old.index(), new.index());
	assert_ne!(old.generation(), new.generation());
	assert!(!s.contains(old));
	assert!(s.contains(new));
	assert!(s.get::<A>(old).is_none());
	assert_eq!(s.get::<A>(new).unwrap().0, 2);
}

#[test]
fn delete_multiple_entities() {
	let mut s = Store::new();
	let es: Vec<_> = (0..10).map(|i| s.spawn((A(i),))).collect();
	for e in &es[..5] {
		assert!(s.despawn(*e));
	}
	for (i, e) in es.iter().enumerate() {
		assert_eq!(s.contains(*e), i >= 5);
	}
	assert_eq!(s.len(), 5);
	let left: Vec<_> = collect_a(&s).into_iter().map(|(_, v)| v).collect();
	assert_eq!(left.len(), 5);
}

#[test]
fn many_entities_exceed_the_initial_capacity_and_keep_their_values() {
	let mut s = Store::new();
	let n = 2000 * SCALE / 10 * 10;
	let es: Vec<_> = (0..n as u32).map(|i| s.spawn((B(i),))).collect();
	assert_eq!(s.query::<&B>().count(), n);
	assert!(
		es.iter()
			.enumerate()
			.all(|(i, e)| s.get::<B>(*e).unwrap().0 == i as u32)
	);
	s.despawn(es[1500 * n / 2000]);
	assert!(!s.contains(es[1500 * n / 2000]));
	assert!(s.contains(es[n - 1]));
	assert_eq!(
		s.get::<B>(es[n - 1]).unwrap().0,
		n as u32 - 1,
		"swap-and-pop kept the moved row's value"
	);
}

// --- entity: spawn ----------------------------------------------------------------------------------

#[test]
fn spawn_with_components_and_read_them_back() {
	let mut s = Store::new();
	let e = s.spawn((A(7), B(9), Name("x".into())));
	assert_eq!(s.get::<A>(e).unwrap().0, 7);
	assert_eq!(s.get::<B>(e).unwrap().0, 9);
	assert_eq!(s.get::<Name>(e).unwrap().0, "x");
	assert!(s.get::<C>(e).is_none());
	assert_eq!(names(&s, e), 3);
}

#[test]
fn bundles_with_the_same_types_in_another_order_share_an_archetype() {
	let mut s = Store::new();
	s.spawn((A(1), B(1)));
	s.spawn((B(2), A(2)));
	assert_eq!(s.layouts(), 1);
	let mut q = s.query::<(&A, &B)>();
	let mut pairs: Vec<_> = q.iter().map(|(a, b)| (a.0, b.0)).collect();
	pairs.sort();
	assert_eq!(pairs, vec![(1, 1), (2, 2)]);
}

#[test]
fn reserved_handle_becomes_the_entity_when_spawned() {
	let mut s = Store::new();
	let r = s.reserve_entity();
	assert!(!s.contains(r), "not real until placed");
	assert!(s.spawn_at(r, (A(5),)));
	assert!(s.contains(r));
	assert_eq!(s.get::<A>(r).unwrap().0, 5);
	assert!(!s.spawn_at(r, (A(6),)), "a handle can be placed once");
	assert_eq!(s.get::<A>(r).unwrap().0, 5);
}

#[test]
fn reserved_handles_reuse_freed_slots_and_stay_distinct() {
	let mut s = Store::new();
	let es: Vec<_> = (0..4).map(|i| s.spawn((A(i),))).collect();
	s.despawn(es[1]);
	s.despawn(es[2]);
	let r: Vec<_> = (0..4).map(|_| s.reserve_entity()).collect();
	for (i, a) in r.iter().enumerate() {
		for b in &r[i + 1..] {
			assert_ne!(a, b);
		}
	}
	for e in &r {
		assert!(s.spawn_at(*e, (A(100),)));
	}
	assert_eq!(s.len(), 2 + 4);
	assert!(!s.contains(es[1]) && !s.contains(es[2]));
}

// --- component: direct ------------------------------------------------------------------------------

#[test]
fn add_one_and_several_components() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	assert!(s.insert(e, B(2)));
	assert!(s.insert(e, Tag));
	assert_eq!(s.get::<A>(e).unwrap().0, 1, "the move kept the old value");
	assert_eq!(s.get::<B>(e).unwrap().0, 2);
	assert!(s.has::<Tag>(e));
	assert_eq!(names(&s, e), 3);
}

#[test]
fn adding_an_existing_component_overwrites_it() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	assert!(s.insert(e, A(9)));
	assert_eq!(s.get::<A>(e).unwrap().0, 9);
	assert_eq!(s.layouts(), 1);
}

#[test]
fn remove_a_component_returns_it() {
	let mut s = Store::new();
	let e = s.spawn((A(1), B(2)));
	assert_eq!(s.remove::<B>(e), Some(B(2)));
	assert!(!s.has::<B>(e));
	assert_eq!(s.get::<A>(e).unwrap().0, 1);
}

#[test]
fn removing_a_missing_component_does_nothing() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	assert_eq!(s.remove::<B>(e), None);
	assert!(s.remove_dyn(e, std::any::TypeId::of::<C>()) == false);
	assert_eq!(s.get::<A>(e).unwrap().0, 1);
}

#[test]
fn removing_the_last_component_leaves_a_live_empty_entity() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	s.remove::<A>(e);
	assert!(s.contains(e));
	assert_eq!(names(&s, e), 0);
}

#[test]
fn has_is_false_for_missing_stale_and_unknown() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	assert!(s.has::<A>(e));
	assert!(!s.has::<B>(e));
	let d = s.spawn((A(1),));
	s.despawn(d);
	assert!(!s.has::<A>(d));
	assert!(!s.insert(d, B(1)), "insert on a stale handle reports it");
}

#[test]
fn moves_keep_values_of_other_entities_through_swap_and_pop() {
	let mut s = Store::new();
	let es: Vec<_> = (0..5).map(|i| s.spawn((A(i), B(i as u32 * 10)))).collect();
	s.insert(es[1], Tag);
	s.remove::<B>(es[0]);
	s.despawn(es[2]);
	for (i, e) in es.iter().enumerate() {
		if i == 2 {
			assert!(!s.contains(*e));
			continue;
		}
		assert_eq!(s.get::<A>(*e).unwrap().0, i as i32);
		match i {
			0 => assert!(s.get::<B>(*e).is_none()),
			_ => assert_eq!(s.get::<B>(*e).unwrap().0, i as u32 * 10),
		}
	}
}

#[test]
fn archetype_graph_reuses_edges() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	s.insert(e, B(1));
	let layouts = s.archetypes().len();
	let f = s.spawn((A(2),));
	s.insert(f, B(2));
	assert_eq!(
		s.archetypes().len(),
		layouts,
		"no new archetype for the same transition"
	);
	s.remove::<B>(f);
	s.remove::<B>(e);
	assert_eq!(s.archetypes().len(), layouts);
}

// --- component and entity: deferred -----------------------------------------------------------------

#[test]
fn deferred_spawn_exists_after_apply() {
	let mut s = Store::new();
	let mut cb = CommandBuffer::new();
	cb.spawn((A(1), B(2)));
	assert_eq!(s.len(), 0);
	s.apply(&mut cb);
	assert_eq!(s.len(), 1);
	assert!(cb.is_empty());
}

#[test]
fn deferred_spawn_under_a_reserved_handle() {
	let mut s = Store::new();
	let r = s.reserve_entity();
	let mut cb = CommandBuffer::new();
	cb.spawn_reserved(r, (A(3),));
	cb.insert(r, B(4));
	s.apply(&mut cb);
	assert_eq!(s.get::<A>(r).unwrap().0, 3);
	assert_eq!(s.get::<B>(r).unwrap().0, 4);
}

#[test]
fn deferred_add_and_remove_apply_in_order() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	let mut cb = CommandBuffer::new();
	cb.insert(e, B(2));
	assert!(!s.has::<B>(e));
	s.apply(&mut cb);
	assert!(s.has::<B>(e));
	cb.remove::<B>(e);
	s.apply(&mut cb);
	assert!(!s.has::<B>(e));
}

#[test]
fn a_deferred_remove_cancels_a_deferred_add_and_the_reverse() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	let mut cb = CommandBuffer::new();
	cb.insert(e, B(2));
	cb.remove::<B>(e);
	s.apply(&mut cb);
	assert!(!s.has::<B>(e));
	cb.remove::<A>(e);
	cb.insert(e, A(5));
	s.apply(&mut cb);
	assert_eq!(s.get::<A>(e).unwrap().0, 5);
}

#[test]
fn deferred_delete_removes_after_apply_and_drops_pending_adds() {
	let drops = Arc::new(AtomicUsize::new(0));
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	let mut cb = CommandBuffer::new();
	cb.insert(e, Counted(drops.clone(), 1));
	cb.despawn(e);
	cb.insert(e, Counted(drops.clone(), 2));
	s.apply(&mut cb);
	assert!(!s.contains(e));
	assert_eq!(
		drops.load(Ordering::SeqCst),
		2,
		"the first add died with the entity; the add after the delete is dropped, not stored"
	);
}

#[test]
fn deferred_bulk_add_and_remove() {
	let mut s = Store::new();
	let es: Vec<_> = (0..50).map(|i| s.spawn((A(i),))).collect();
	let mut cb = CommandBuffer::new();
	for e in &es {
		cb.insert(*e, B(1));
		cb.insert(*e, Tag);
	}
	s.apply(&mut cb);
	assert_eq!(s.query::<(&A, &B, &Tag)>().count(), 50);
	for e in &es {
		cb.remove::<B>(*e);
		cb.remove::<Tag>(*e);
	}
	s.apply(&mut cb);
	assert_eq!(s.query::<(&A, &B)>().count(), 0);
	assert_eq!(s.query::<&A>().count(), 50);
}

#[test]
fn an_unapplied_buffer_drops_its_payloads_once() {
	let drops = Arc::new(AtomicUsize::new(0));
	{
		let mut cb = CommandBuffer::new();
		let e = Store::new().reserve_entity();
		cb.spawn((Counted(drops.clone(), 0),));
		cb.insert(e, Counted(drops.clone(), 1));
		cb.spawn_reserved(e, (Counted(drops.clone(), 2), A(1)));
	}
	assert_eq!(drops.load(Ordering::SeqCst), 3);
}

#[test]
fn applied_payloads_are_not_dropped_twice() {
	let drops = Arc::new(AtomicUsize::new(0));
	{
		let mut s = Store::new();
		let mut cb = CommandBuffer::new();
		cb.spawn((Counted(drops.clone(), 0), A(1)));
		cb.spawn((Counted(drops.clone(), 1),));
		s.apply(&mut cb);
		assert_eq!(drops.load(Ordering::SeqCst), 0);
	}
	assert_eq!(
		drops.load(Ordering::SeqCst),
		2,
		"the store dropped each once"
	);
}

// --- drop accounting --------------------------------------------------------------------------------

#[test]
fn every_value_is_dropped_exactly_once_through_moves_and_overwrites() {
	let drops = Arc::new(AtomicUsize::new(0));
	{
		let mut s = Store::new();
		let a = s.spawn((Counted(drops.clone(), 0), A(0)));
		let b = s.spawn((Counted(drops.clone(), 1), A(1)));
		let c = s.spawn((Counted(drops.clone(), 2), A(2)));
		s.insert(a, B(1)); // move
		s.insert(b, Counted(drops.clone(), 11)); // overwrite: old dropped
		assert_eq!(drops.load(Ordering::SeqCst), 1);
		let taken = s.remove::<Counted>(c).unwrap(); // moved out, not dropped
		assert_eq!(drops.load(Ordering::SeqCst), 1);
		drop(taken);
		assert_eq!(drops.load(Ordering::SeqCst), 2);
		s.despawn(a);
		assert_eq!(drops.load(Ordering::SeqCst), 3);
		let d = s.spawn((Counted(drops.clone(), 3),));
		s.remove_dyn(d, std::any::TypeId::of::<Counted>());
		assert_eq!(drops.load(Ordering::SeqCst), 4);
	}
	assert_eq!(
		drops.load(Ordering::SeqCst),
		5,
		"b's replacement dropped with the store"
	);
}

// --- queries ----------------------------------------------------------------------------------------

#[test]
fn query_visits_exactly_the_matching_entities() {
	let mut s = Store::new();
	let ab = s.spawn((A(1), B(1)));
	let a = s.spawn((A(2),));
	let _b = s.spawn((B(3),));
	let mut q = s.query::<(Entity, &A)>();
	let mut got: Vec<_> = q.iter().map(|(e, _)| e).collect();
	got.sort();
	let mut want = vec![ab, a];
	want.sort();
	assert_eq!(got, want);
}

#[test]
fn with_and_without_filter_by_presence() {
	let mut s = Store::new();
	let ab = s.spawn((A(1), B(1)));
	let a = s.spawn((A(2),));
	let mut with = s.query_filtered::<Entity, With<B>>();
	assert_eq!(with.iter().collect::<Vec<_>>(), vec![ab]);
	drop(with);
	let mut without = s.query_filtered::<Entity, Without<B>>();
	assert_eq!(without.iter().collect::<Vec<_>>(), vec![a]);
}

#[test]
fn a_type_nobody_has_matches_nothing_and_without_it_matches_everything() {
	let mut s = Store::new();
	s.spawn((A(1),));
	assert_eq!(s.query::<&Name>().count(), 0);
	assert_eq!(s.query_filtered::<&A, With<Name>>().count(), 0);
	assert_eq!(s.query_filtered::<&A, Without<Name>>().count(), 1);
}

#[test]
fn optional_components_yield_none_and_keep_iterating() {
	let mut s = Store::new();
	s.spawn((A(1), B(10)));
	s.spawn((A(2),));
	let mut q = s.query::<(&A, Option<&B>)>();
	let mut got: Vec<_> = q.iter().map(|(a, b)| (a.0, b.map(|b| b.0))).collect();
	got.sort();
	assert_eq!(got, vec![(1, Some(10)), (2, None)]);
}

#[test]
fn has_reports_presence_without_borrowing_the_component() {
	let mut s = Store::new();
	s.spawn((A(1), Tag));
	s.spawn((A(2),));
	let mut writer = s.query::<&mut Tag>(); // holds Tag mutably
	let mut q2 = s.query::<(&A, Has<Tag>)>();
	let mut got: Vec<_> = q2.iter().map(|(a, h)| (a.0, h)).collect();
	got.sort();
	assert_eq!(got, vec![(1, true), (2, false)]);
	let _ = writer.count();
}

#[test]
fn or_filter_matches_either() {
	let mut s = Store::new();
	let a = s.spawn((A(1),));
	let b = s.spawn((B(1),));
	let _c = s.spawn((C(true),));
	let mut q = s.query_filtered::<Entity, Or<(With<A>, With<B>)>>();
	let mut got: Vec<_> = q.iter().collect();
	got.sort();
	let mut want = vec![a, b];
	want.sort();
	assert_eq!(got, want);
}

#[test]
fn two_or_groups_must_both_hold() {
	let mut s = Store::new();
	let ac = s.spawn((A(1), C(true)));
	let _a = s.spawn((A(1),));
	let _bc = s.spawn((B(1), C(true)));
	let mut q = s.query_filtered::<Entity, (Or<(With<A>, With<B>)>, With<C>)>();
	let got: Vec<_> = q.iter().collect();
	assert_eq!(got.len(), 2);
	assert!(got.contains(&ac));
}

#[test]
fn mutable_iteration_writes_through() {
	let mut s = Store::new();
	let es: Vec<_> = (0..300).map(|i| s.spawn((A(i), B(0)))).collect();
	for (a, b) in s.query_mut::<(&A, &mut B)>().iter() {
		b.0 = a.0 as u32 * 2;
	}
	for (i, e) in es.iter().enumerate() {
		assert_eq!(s.get::<B>(*e).unwrap().0, i as u32 * 2);
	}
}

#[test]
fn chunks_and_batches_cover_every_row_once() {
	let mut s = Store::new();
	let n = 3000;
	for i in 0..n {
		s.spawn((A(i), B(0)));
	}
	for rows in [64usize, 100, 256, 1000, usize::MAX] {
		let mut q = s.query::<(&A, &mut B)>();
		let batches = q.batches(rows);
		let mut total = 0;
		for b in batches {
			total += b.len();
			b.for_each(|(a, b)| b.0 += a.0 as u32 + 1);
		}
		assert_eq!(total, n as usize);
		drop(q);
		let sum: u64 = s.query::<&B>().iter().map(|b| u64::from(b.0)).sum();
		s.query_mut::<&mut B>().iter().for_each(|b| b.0 = 0);
		assert_eq!(sum, (1..=n as u64).sum::<u64>());
	}
}

#[test]
fn chunk_iterator_equals_for_each() {
	let mut s = Store::new();
	for i in 0..500 {
		s.spawn((A(i),));
	}
	let mut q = s.query::<&A>();
	let a: Vec<i32> = q
		.chunks()
		.into_iter()
		.flat_map(|c| c.into_iter().map(|a| a.0))
		.collect();
	let mut b = Vec::new();
	for c in q.chunks() {
		c.for_each(|x| b.push(x.0));
	}
	assert_eq!(a, b);
	assert_eq!(a.len(), 500);
}

#[test]
fn zero_sized_components_work_in_queries() {
	let mut s = Store::new();
	let e = s.spawn((A(1), Tag));
	s.spawn((A(2),));
	assert_eq!(s.query::<(&A, &Tag)>().count(), 1);
	s.remove::<Tag>(e);
	assert_eq!(s.query::<(&A, &Tag)>().count(), 0);
}

#[test]
fn query_state_follows_new_archetypes() {
	let mut s = Store::new();
	s.spawn((A(1),));
	let mut state = QueryState::<&A, ()>::new(s.registry());
	assert_eq!(state.borrow(&s).count(), 1);
	s.spawn((A(2), B(1)));
	s.spawn((A(3), Tag));
	assert_eq!(state.borrow(&s).count(), 3);
}

// --- change filters ---------------------------------------------------------------------------------

#[test]
fn added_matches_this_tick_only() {
	let mut s = Store::new();
	let _e1 = s.spawn((A(10),));
	s.cycle_changes(0);
	let e2 = s.spawn((A(20),));
	let got: Vec<_> = s.query_filtered::<Entity, Added<A>>().iter().collect();
	assert_eq!(got, vec![e2]);
	s.cycle_changes(0);
	assert_eq!(s.query_filtered::<Entity, Added<A>>().count(), 0);
}

#[test]
fn a_second_reader_keeps_its_own_changes() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	s.cycle_changes(0);
	assert_eq!(s.query_for::<Entity, Added<A>>(0).count(), 0);
	assert_eq!(
		s.query_for::<Entity, Added<A>>(1)
			.iter()
			.collect::<Vec<_>>(),
		vec![e]
	);
	s.cycle_changes(1);
	assert_eq!(s.query_for::<Entity, Added<A>>(1).count(), 0);
}

#[test]
fn mutation_is_explicit_and_overwrites_and_adds_count() {
	let mut s = Store::new();
	let e1 = s.spawn((A(10),));
	let e2 = s.spawn((A(20),));
	s.cycle_changes(0);
	for a in s.query_mut::<&mut A>().iter() {
		a.0 += 1;
	}
	assert_eq!(
		s.query_filtered::<Entity, Mutated<A>>().count(),
		0,
		"writing through a query marks nothing"
	);
	s.mark_mutated::<A>(e1);
	assert_eq!(
		s.query_filtered::<Entity, Mutated<A>>()
			.iter()
			.collect::<Vec<_>>(),
		vec![e1]
	);
	s.cycle_changes(0);
	s.insert(e2, A(25));
	let got: Vec<_> = s
		.query_filtered::<(Entity, &A), Mutated<A>>()
		.iter()
		.map(|(e, a)| (e, a.0))
		.collect();
	assert_eq!(got, vec![(e2, 25)]);
	s.cycle_changes(0);
	let e3 = s.spawn((A(1),));
	assert_eq!(
		s.query_filtered::<Entity, Mutated<A>>()
			.iter()
			.collect::<Vec<_>>(),
		vec![e3],
		"a new component is also mutated"
	);
}

#[test]
fn deferred_mutation_marking_waits_for_apply() {
	let mut s = Store::new();
	let e = s.spawn((A(1),));
	s.cycle_changes(0);
	let mut cb = CommandBuffer::new();
	cb.mark_mutated::<A>(e);
	assert_eq!(s.query_filtered::<Entity, Mutated<A>>().count(), 0);
	s.apply(&mut cb);
	assert_eq!(s.query_filtered::<Entity, Mutated<A>>().count(), 1);
}

#[test]
fn removed_matches_living_entities_that_lost_the_component() {
	let mut s = Store::new();
	let e1 = s.spawn((A(10), B(100)));
	let e2 = s.spawn((A(20), B(200)));
	s.cycle_changes(0);
	s.remove::<B>(e1);
	let got: Vec<_> = s
		.query_filtered::<Entity, (With<A>, Removed<B>)>()
		.iter()
		.collect();
	assert_eq!(got, vec![e1]);
	let _ = e2;
	s.despawn(e1);
	assert_eq!(
		s.query_filtered::<Entity, Removed<B>>().count(),
		0,
		"a dead entity is not reported"
	);
	s.cycle_changes(0);
	assert_eq!(s.query_filtered::<Entity, Removed<B>>().count(), 0);
}

#[test]
fn a_reused_slot_does_not_inherit_a_removal() {
	let mut s = Store::new();
	let e = s.spawn((A(1), B(1)));
	s.cycle_changes(0);
	s.remove::<B>(e);
	s.despawn(e);
	let f = s.spawn((A(2),));
	assert_eq!(e.index(), f.index());
	assert_eq!(s.query_filtered::<Entity, Removed<B>>().count(), 0);
}

#[test]
fn or_of_change_filters() {
	let mut s = Store::new();
	let e = s.spawn((A(1), B(1)));
	s.cycle_changes(0);
	let f = s.spawn((A(2),));
	assert_eq!(
		s.query_filtered::<Entity, Or<(Added<A>, Added<B>)>>()
			.count(),
		1
	);
	s.insert(e, B(9));
	let mut got: Vec<_> = s
		.query_filtered::<Entity, Or<(Added<A>, Mutated<B>)>>()
		.iter()
		.collect();
	got.sort();
	let mut want = vec![e, f];
	want.sort();
	assert_eq!(got, want);
}

#[test]
fn changes_follow_rows_through_moves_and_swaps() {
	let mut s = Store::new();
	let es: Vec<_> = (0..130).map(|i| s.spawn((A(i),))).collect();
	s.cycle_changes(0);
	s.mark_mutated::<A>(es[5]);
	s.mark_mutated::<A>(es[129]);
	s.insert(es[5], Tag); // moves
	s.despawn(es[0]); // swap-and-pop moves the last row to the front
	let mut got: Vec<_> = s.query_filtered::<Entity, Mutated<A>>().iter().collect();
	got.sort();
	let mut want = vec![es[5], es[129]];
	want.sort();
	assert_eq!(got, want);
}

#[test]
fn change_filter_batches_respect_row_ranges() {
	let mut s = Store::new();
	let es: Vec<_> = (0..1000).map(|i| s.spawn((A(i),))).collect();
	s.cycle_changes(0);
	for i in (0..1000).step_by(7) {
		s.mark_mutated::<A>(es[i]);
	}
	let want = (0..1000).step_by(7).count();
	let mut q = s.query_filtered::<&A, Mutated<A>>();
	let total: usize = q
		.batches(128)
		.into_iter()
		.map(|c| c.into_iter().count())
		.sum();
	assert_eq!(total, want);
}

// --- pages ------------------------------------------------------------------------------------------

#[test]
fn pages_fill_split_and_free() {
	let mut s = Store::new();
	let es: Vec<_> = (0..20_000u32).map(|i| s.spawn((B(i),))).collect();
	let pages = |s: &Store| s.archetypes().iter().map(|a| a.pages.len()).sum::<usize>();
	assert!(pages(&s) > 1);
	for e in es.iter().skip(3).step_by(2) {
		s.despawn(*e);
	}
	for (i, e) in es.iter().enumerate() {
		let alive = i < 3 || (i - 3) % 2 != 0;
		assert_eq!(s.contains(*e), alive);
		if alive {
			assert_eq!(s.get::<B>(*e).unwrap().0, i as u32);
		}
	}
	for e in &es {
		s.despawn(*e);
	}
	assert_eq!(pages(&s), 0, "empty pages are returned");
	assert_eq!(s.len(), 0);
}

// --- concurrency rules ------------------------------------------------------------------------------

#[test]
fn shared_readers_run_together() {
	let mut s = Store::new();
	for i in 0..100 {
		s.spawn((A(i),));
	}
	let mut q1 = s.query::<&A>();
	let mut q2 = s.query::<&A>();
	assert_eq!(q1.count() + q2.count(), 200);
	let r = s
		.get::<A>(s.query::<Entity>().iter().next().unwrap())
		.unwrap();
	assert_eq!(r.0, 0);
}

#[test]
#[should_panic(expected = "access conflict")]
fn a_writer_conflicts_with_a_live_reader() {
	let mut s = Store::new();
	s.spawn((A(1),));
	let _r = s.query::<&A>();
	let _w = s.query::<&mut A>();
}

#[test]
fn a_failed_borrow_releases_what_it_took() {
	let mut s = Store::new();
	s.spawn((A(1), B(1)));
	let r = s.query::<&A>();
	let mut state = QueryState::<(&mut B, &mut A), ()>::new(s.registry());
	assert!(state.try_borrow(&s, 0).is_err());
	drop(r);
	assert_eq!(
		state.borrow(&s).count(),
		1,
		"B was not left locked by the failed attempt"
	);
}

#[test]
fn disjoint_writers_run_on_threads() {
	let mut s = Store::new();
	for i in 0..(300 * SCALE) as i32 {
		s.spawn((A(i), B(0)));
	}
	for i in 0..100 {
		s.spawn((C(i % 2 == 0),));
	}
	let store = &s;
	std::thread::scope(|scope| {
		scope.spawn(|| {
			let mut q = store.query::<&mut A>();
			q.iter().for_each(|a| a.0 += 1);
		});
		scope.spawn(|| {
			let mut q = store.query::<&mut B>();
			q.iter().for_each(|b| b.0 += 2);
		});
		scope.spawn(|| {
			let mut q = store.query::<&C>();
			assert_eq!(q.iter().filter(|c| c.0).count(), 50);
		});
	});
	let sum: i64 = s.query::<&A>().iter().map(|a| i64::from(a.0)).sum();
	let n = (300 * SCALE) as i64;
	assert_eq!(sum, n * (n - 1) / 2 + n);
}

#[test]
fn parallel_batches_of_one_query() {
	let mut s = Store::new();
	let n = 2000 * SCALE / 10 * 10;
	for i in 0..n as i32 {
		s.spawn((A(i), B(0)));
	}
	let mut q = s.query::<(&A, &mut B)>();
	let batches = q.batches(256);
	std::thread::scope(|scope| {
		for b in batches {
			scope.spawn(move || b.for_each(|(a, b)| b.0 = a.0 as u32 + 1));
		}
	});
	drop(q);
	assert_eq!(
		s.query::<&B>().iter().map(|b| u64::from(b.0)).sum::<u64>(),
		(1..=n as u64).sum()
	);
}

#[test]
fn the_store_and_its_buffers_can_cross_threads() {
	fn assert_send_sync<T: Send + Sync>() {}
	fn assert_send<T: Send>() {}
	assert_send_sync::<Store>();
	assert_send::<CommandBuffer>();
	assert_send::<Chunk<'static, (&A, &mut B)>>();
}

// --- random operations against a plain model --------------------------------------------------------

struct Rng(u64);
impl Rng {
	fn next(&mut self) -> u64 {
		self.0 ^= self.0 >> 12;
		self.0 ^= self.0 << 25;
		self.0 ^= self.0 >> 27;
		self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
	}
	fn below(&mut self, n: usize) -> usize {
		(self.next() % n as u64) as usize
	}
}

#[derive(Clone, Default, Debug, PartialEq)]
struct Model {
	a: Option<i32>,
	b: Option<u32>,
	name: Option<String>,
	tag: bool,
}

#[test]
fn random_operations_agree_with_a_plain_model() {
	let drops = Arc::new(AtomicUsize::new(0));
	let created = Arc::new(AtomicUsize::new(0));
	let mut rng = Rng(0x1234_5678_9ABC_DEF1);
	let mut s = Store::new();
	let mut live: Vec<(Entity, Model)> = Vec::new();
	let mut stale: Vec<Entity> = Vec::new();
	let steps = if cfg!(miri) { 400 } else { 20_000 };
	for step in 0..steps {
		let op = rng.below(10);
		match op {
			0 | 1 => {
				let v = step as i32;
				let e = match rng.below(3) {
					0 => s.spawn((A(v),)),
					1 => s.spawn((A(v), B(v as u32))),
					_ => s.spawn((B(v as u32), Name(format!("n{v}")))),
				};
				let m = Model {
					a: s.has::<A>(e).then_some(v),
					b: s.has::<B>(e).then_some(v as u32),
					name: s.has::<Name>(e).then(|| format!("n{v}")),
					tag: false,
				};
				live.push((e, m));
			}
			2 if !live.is_empty() => {
				let i = rng.below(live.len());
				let (e, _) = live.swap_remove(i);
				assert!(s.despawn(e));
				stale.push(e);
			}
			3 if !live.is_empty() => {
				let i = rng.below(live.len());
				let v = step as i32;
				s.insert(live[i].0, A(v));
				live[i].1.a = Some(v);
			}
			4 if !live.is_empty() => {
				let i = rng.below(live.len());
				s.insert(live[i].0, Name(format!("m{step}")));
				live[i].1.name = Some(format!("m{step}"));
			}
			5 if !live.is_empty() => {
				let i = rng.below(live.len());
				let got = s.remove::<A>(live[i].0).map(|a| a.0);
				assert_eq!(got, live[i].1.a.take());
			}
			6 if !live.is_empty() => {
				let i = rng.below(live.len());
				let got = s.remove::<Name>(live[i].0).map(|n| n.0);
				assert_eq!(got, live[i].1.name.take());
			}
			7 if !live.is_empty() => {
				let i = rng.below(live.len());
				if live[i].1.tag {
					s.remove::<Tag>(live[i].0);
				} else {
					s.insert(live[i].0, Tag);
				}
				live[i].1.tag = !live[i].1.tag;
			}
			8 if !live.is_empty() => {
				let i = rng.below(live.len());
				created.fetch_add(1, Ordering::SeqCst);
				s.insert(live[i].0, Counted(drops.clone(), step as u32));
			}
			_ => {
				if let Some(e) = stale.last() {
					assert!(!s.contains(*e));
					assert!(s.get::<A>(*e).is_none());
				}
			}
		}
		if step % 97 == 0 {
			check_against_model(&s, &live);
		}
	}
	check_against_model(&s, &live);
	let counted_now = s.query::<&Counted>().count();
	drop(s);
	assert!(
		drops.load(Ordering::SeqCst) >= counted_now,
		"drops accounted"
	);
	let _ = created;
}

fn check_against_model(s: &Store, live: &[(Entity, Model)]) {
	assert_eq!(s.len() as usize, live.len());
	for (e, m) in live {
		assert_eq!(s.get::<A>(*e).map(|a| a.0), m.a, "A of {e:?}");
		assert_eq!(s.get::<B>(*e).map(|b| b.0), m.b, "B of {e:?}");
		assert_eq!(
			s.get::<Name>(*e).map(|n| n.0.clone()),
			m.name,
			"Name of {e:?}"
		);
		assert_eq!(s.has::<Tag>(*e), m.tag);
	}
	assert_eq!(
		s.query::<Entity>().count(),
		live.len(),
		"iteration sees every live entity once"
	);
}
