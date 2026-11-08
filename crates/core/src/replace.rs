//! Partial Rust port of the author's own engine (C++).
//!
//! Replacement of systems (ecs.md section 28): when the app is finished, the systems that a registration said it
//! `replaces` are removed from their stage, and what pointed at them is moved onto the replacement. Ordering by
//! function (`after`, `before`) is ordering by an implicit set that every system joins, so moving the evicted
//! system's set memberships onto the replacement is also what reroutes those edges.

use std::any::TypeId;
use std::collections::{HashMap, HashSet};

use crate::graph::PlanError;
use crate::plugin::{Entry, both_conditions};

/// Where an entry is: stage, plugin in build order, position in the plugin's list.
type Place = (usize, usize, usize);

// pzr:ext D023 a system can be replaced in place by a plugin built later, which takes its ordering and conditions; the original has no such thing for Rust code
/// Removes every replaced system and hands its memberships and run condition to its replacement.
pub(crate) fn resolve_replacements(entries: &mut [Vec<Vec<Entry>>]) -> Result<(), PlanError> {
	let replacers = replacers_by_function(entries)?;
	if replacers.is_empty() {
		return Ok(());
	}
	check_all_exist(entries)?;
	let evictions = find_evictions(entries, &replacers)?;
	for &(evicted, survivor) in &evictions {
		hand_over(entries, evicted, survivor);
	}
	let evictions = move_survivors_into_place(entries, evictions);
	remove_evicted(entries, evictions);
	Ok(())
}

fn places(entries: &[Vec<Vec<Entry>>]) -> impl Iterator<Item = Place> {
	entries.iter().enumerate().flat_map(|(s, stage)| {
		stage
			.iter()
			.enumerate()
			.flat_map(move |(p, plugin)| (0..plugin.len()).map(move |i| (s, p, i)))
	})
}

fn entry_at(
	entries: &[Vec<Vec<Entry>>],
	(s, p, i): Place,
) -> &Entry {
	&entries[s][p][i]
}

/// The system that replaces each function; a function with two replacers is a plan error.
fn replacers_by_function(entries: &[Vec<Vec<Entry>>]) -> Result<HashMap<TypeId, Place>, PlanError> {
	let mut replacers: HashMap<TypeId, Place> = HashMap::new();
	for place in places(entries) {
		for replaced in &entry_at(entries, place).replaces {
			if let Some(&first) = replacers.get(&replaced.function) {
				return Err(PlanError::TwoReplacements {
					replaced: replaced.name,
					first: entry_at(entries, first).name.clone(),
					second: entry_at(entries, place).name.clone(),
				});
			}
			replacers.insert(replaced.function, place);
		}
	}
	Ok(replacers)
}

/// Every replaced function has at least one system registered from it, so a mistyped target is caught.
fn check_all_exist(entries: &[Vec<Vec<Entry>>]) -> Result<(), PlanError> {
	let registered: HashSet<TypeId> =
		places(entries).filter_map(|place| entry_at(entries, place).function).collect();
	for place in places(entries) {
		let entry = entry_at(entries, place);
		if let Some(missing) = entry.replaces.iter().find(|r| !registered.contains(&r.function)) {
			return Err(PlanError::ReplacesNothing {
				system: entry.name.clone(),
				replaced: missing.name,
			});
		}
	}
	Ok(())
}

/// Each evicted system with the system that finally takes its place: a replacement that is itself replaced passes
/// the place on (`A` replaces `B` and `B` replaces `C` leaves `A` for both).
fn find_evictions(
	entries: &[Vec<Vec<Entry>>],
	replacers: &HashMap<TypeId, Place>,
) -> Result<Vec<(Place, Place)>, PlanError> {
	let mut evictions = Vec::new();
	for place in places(entries) {
		let Some(function) = entry_at(entries, place).function else {
			continue;
		};
		if !replacers.contains_key(&function) {
			continue;
		}
		let survivor = final_replacement(entries, replacers, place)?;
		let (evicted, taker) = (entry_at(entries, place), entry_at(entries, survivor));
		if place.0 != survivor.0 {
			return Err(PlanError::ReplacementInOtherStage {
				system: taker.name.clone(),
				replaced: evicted.name.clone(),
			});
		}
		evictions.push((place, survivor));
	}
	Ok(evictions)
}

/// Follows the replacers from an evicted system to the one that is not replaced itself.
fn final_replacement(
	entries: &[Vec<Vec<Entry>>],
	replacers: &HashMap<TypeId, Place>,
	evicted: Place,
) -> Result<Place, PlanError> {
	let mut chain = vec![evicted];
	let mut current = evicted;
	while let Some(function) = entry_at(entries, current).function {
		let Some(&next) = replacers.get(&function) else {
			break;
		};
		if chain.contains(&next) {
			return Err(PlanError::ReplacementCycle {
				systems: chain.iter().map(|&p| entry_at(entries, p).name.clone()).collect(),
			});
		}
		chain.push(next);
		current = next;
	}
	Ok(current)
}

/// The replacement joins the evicted system's sets (which is also what moves the ordering that named it), must pass the evicted
/// system's run condition as well as its own, and takes its place among the vanilla systems (the earliest, for several).
fn hand_over(
	entries: &mut [Vec<Vec<Entry>>],
	evicted: Place,
	survivor: Place,
) {
	let (sets, condition, slot) = {
		let gone = &mut entries[evicted.0][evicted.1][evicted.2];
		(std::mem::take(&mut gone.sets), gone.condition.take(), gone.vanilla_slot)
	};
	let taker = &mut entries[survivor.0][survivor.1][survivor.2];
	taker.vanilla_slot = [taker.vanilla_slot, slot].into_iter().flatten().min();
	for set in sets {
		if !taker.sets.contains(&set) {
			taker.sets.push(set);
		}
	}
	taker.condition = both_conditions(taker.condition.take(), condition);
}

/// The replacement stands where the replaced system stood, so that the reference order, which the conflicts of every other system are
/// oriented by, is the order it was before. A replacement of several systems stands where the first of them stood. Returns the places
/// the evicted systems are at after the move: the one the replacement took is now held by the system that stood in the replacement's
/// old place.
fn move_survivors_into_place(
	entries: &mut [Vec<Vec<Entry>>],
	evictions: Vec<(Place, Place)>,
) -> Vec<(Place, Place)> {
	let mut first_evicted: HashMap<Place, Place> = HashMap::new();
	for &(evicted, survivor) in &evictions {
		let earliest = first_evicted.entry(survivor).or_insert(evicted);
		*earliest = (*earliest).min(evicted);
	}
	for (&survivor, &target) in &first_evicted {
		swap_entries(entries, survivor, target);
	}
	evictions
		.into_iter()
		.map(|(evicted, survivor)| {
			let moved = first_evicted.get(&survivor).copied() == Some(evicted);
			(
				if moved {
					survivor
				} else {
					evicted
				},
				survivor,
			)
		})
		.collect()
}

/// Exchanges the entries at two places of one stage.
fn swap_entries(
	entries: &mut [Vec<Vec<Entry>>],
	(stage, first_plugin, first_index): Place,
	(_, second_plugin, second_index): Place,
) {
	let plugins = &mut entries[stage];
	if first_plugin == second_plugin {
		plugins[first_plugin].swap(first_index, second_index);
		return;
	}
	let (low, high) = (first_plugin.min(second_plugin), first_plugin.max(second_plugin));
	let (before, after) = plugins.split_at_mut(high);
	let (low_index, high_index) = if first_plugin < second_plugin {
		(first_index, second_index)
	} else {
		(second_index, first_index)
	};
	std::mem::swap(&mut before[low][low_index], &mut after[0][high_index]);
}

fn remove_evicted(
	entries: &mut [Vec<Vec<Entry>>],
	evictions: Vec<(Place, Place)>,
) {
	let mut evicted: Vec<Place> = evictions.into_iter().map(|(gone, _)| gone).collect();
	evicted.sort_unstable();
	for (s, p, i) in evicted.into_iter().rev() {
		entries[s][p].remove(i);
	}
}
