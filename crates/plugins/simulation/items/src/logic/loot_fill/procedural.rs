//! Choosing one named list for a container (spec: sim/loot-decay.md L6 to L8): forced lists, due lists, the room's counters and the weighted pick
//! in the scan order of a hash map (quirk Q120).

use pz_core::WorldRng;

use super::counters::RoomCounters;
use super::java_order::scan_order;
use super::place::{FillPlace, RoomRef};
use super::tables::NamedChoice;

/// A list with this minimum is due while its room has not used it.
const DUE_MINIMUM: i32 = 1;

/// The list the container is given, or `None` when every list is used up (the container gets nothing).
pub fn choose_named<'a>(
	choices: &'a [NamedChoice],
	place: &dyn FillPlace,
	counters: &RoomCounters,
	rng: &mut WorldRng,
) -> Option<&'a NamedChoice> {
	let room = place.room();
	if let Some(forced) = forced_choice(choices, place, room, counters) {
		return Some(forced);
	}
	let candidates = candidates_of(choices, room, counters);
	pick_weighted(&candidates, rng)
}

/// L6.2: the last list in the table's order whose condition holds.
fn forced_choice<'a>(
	choices: &'a [NamedChoice],
	place: &dyn FillPlace,
	room: Option<RoomRef<'_>>,
	counters: &RoomCounters,
) -> Option<&'a NamedChoice> {
	choices.iter().filter(|choice| condition_holds(choice, place, room, counters)).last()
}

/// Whether the list's own condition holds: a tile condition first, then an item condition, then a zone condition, then a room condition.
fn condition_holds(
	choice: &NamedChoice,
	place: &dyn FillPlace,
	room: Option<RoomRef<'_>>,
	counters: &RoomCounters,
) -> bool {
	if !choice.tiles.is_empty() {
		return place.square_holds_any_tile(&choice.tiles);
	}
	if !choice.items.is_empty() {
		return room.is_some() && place.room_holds_any_tile(&choice.items);
	}
	if !choice.zones.is_empty() {
		return place.in_any_zone(&choice.zones) && zone_may_force(choice, room, counters);
	}
	!choice.rooms.is_empty() && room.is_some() && place.building_has_any_room(&choice.rooms)
}

/// L6.2: a zone condition forces a list in a room only while the room has used it fewer times than its maximum, and always for a container in no room.
fn zone_may_force(
	choice: &NamedChoice,
	room: Option<RoomRef<'_>>,
	counters: &RoomCounters,
) -> bool {
	match room {
		Some(room) => (counters.used(room.key, &choice.name) as i64) < i64::from(choice.max),
		None => true,
	}
}

/// L6.1: the lists with no condition that the room may still use, or only the due ones when any is due.
fn candidates_of<'a>(
	choices: &'a [NamedChoice],
	room: Option<RoomRef<'_>>,
	counters: &RoomCounters,
) -> Vec<&'a NamedChoice> {
	let open: Vec<&NamedChoice> = choices
		.iter()
		.filter(|choice| !choice.has_condition())
		.filter(|choice| match room {
			Some(room) => (counters.used(room.key, &choice.name) as i64) < i64::from(choice.max),
			None => true,
		})
		.collect();
	let Some(room) = room else {
		return open;
	};
	let due: Vec<&NamedChoice> = open
		.iter()
		.copied()
		.filter(|choice| choice.min == DUE_MINIMUM && counters.used(room.key, &choice.name) == 0)
		.collect();
	if due.is_empty() {
		open
	} else {
		due
	}
}

/// The candidates as a map keyed by name sees them: a name listed twice is one entry, at the place of its first listing, with the later listing's
/// weight (the table of a clothing rack lists one list twice).
fn distinct_by_name<'a>(candidates: &[&'a NamedChoice]) -> Vec<&'a NamedChoice> {
	let mut distinct: Vec<&NamedChoice> = Vec::with_capacity(candidates.len());
	for &choice in candidates {
		match distinct.iter().position(|earlier| earlier.name == choice.name) {
			Some(at) => distinct[at] = choice,
			None => distinct.push(choice),
		}
	}
	distinct
}

/// L7: a whole number from 0 to the total weight less one; the first list in scan order whose running sum of weights reaches it is taken.
fn pick_weighted<'a>(
	candidates: &[&'a NamedChoice],
	rng: &mut WorldRng,
) -> Option<&'a NamedChoice> {
	let candidates = distinct_by_name(candidates);
	if candidates.is_empty() {
		return None;
	}
	let total: u64 = candidates.iter().map(|choice| choice.pick_weight() as u64).sum();
	let drawn = rng.below(total);
	let names: Vec<&str> = candidates.iter().map(|choice| choice.name.as_str()).collect();
	let mut running = 0u64;
	for at in scan_order(&names) {
		running += candidates[at].pick_weight() as u64;
		if drawn <= running {
			return Some(candidates[at]);
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::loot_fill::counters::RoomKey;

	struct Spot {
		room: Option<(&'static str, i64)>,
		tiles: Vec<&'static str>,
		zones: Vec<&'static str>,
		building_rooms: Vec<&'static str>,
	}

	impl Spot {
		fn in_room() -> Spot {
			Spot {
				room: Some(("kitchen", 1)),
				tiles: Vec::new(),
				zones: Vec::new(),
				building_rooms: Vec::new(),
			}
		}
	}

	impl FillPlace for Spot {
		fn room(&self) -> Option<RoomRef<'_>> {
			self.room.map(|(name, id)| RoomRef {
				name,
				key: RoomKey(id),
			})
		}

		fn square_holds_any_tile(
			&self,
			tiles: &[String],
		) -> bool {
			tiles.iter().any(|tile| self.tiles.contains(&tile.as_str()))
		}

		fn building_has_any_room(
			&self,
			names: &[String],
		) -> bool {
			names.iter().any(|name| self.building_rooms.contains(&name.as_str()))
		}

		fn in_any_zone(
			&self,
			names: &[String],
		) -> bool {
			names.iter().any(|name| self.zones.contains(&name.as_str()))
		}

		fn room_holds_any_tile(
			&self,
			_: &[String],
		) -> bool {
			false
		}

		fn zombie_density(&self) -> f32 {
			0.0
		}
	}

	fn many(names: &[(&str, i32, i32, i32)]) -> Vec<NamedChoice> {
		names
			.iter()
			.map(|&(name, min, max, weight)| NamedChoice::plain(name, min, max, weight))
			.collect()
	}

	fn chosen(
		choices: &[NamedChoice],
		spot: &Spot,
		counters: &RoomCounters,
		draws: usize,
	) -> Vec<String> {
		let mut rng = WorldRng::from_seed(7);
		(0..draws)
			.filter_map(|_| choose_named(choices, spot, counters, &mut rng).map(|c| c.name.clone()))
			.collect()
	}

	#[test]
	fn a_tile_condition_forces_its_list_and_the_last_match_wins() {
		let mut first = NamedChoice::plain("A", 0, 99, 100);
		first.tiles = vec!["t1".to_owned()];
		let mut second = NamedChoice::plain("B", 0, 99, 100);
		second.tiles = vec!["t1".to_owned()];
		let other = NamedChoice::plain("C", 0, 99, 100);
		let choices = vec![first, second, other];
		let mut spot = Spot::in_room();
		spot.tiles = vec!["t1"];
		let counters = RoomCounters::default();
		assert!(chosen(&choices, &spot, &counters, 50).iter().all(|name| name == "B"));
		spot.tiles.clear();
		assert!(chosen(&choices, &spot, &counters, 50).iter().all(|name| name == "C"));
	}

	#[test]
	fn a_list_used_as_often_as_its_maximum_is_no_longer_a_candidate() {
		let choices = many(&[("A", 0, 1, 100), ("B", 0, 99, 1)]);
		let spot = Spot::in_room();
		let mut counters = RoomCounters::default();
		counters.count_use(RoomKey(1), "A");
		assert!(chosen(&choices, &spot, &counters, 50).iter().all(|name| name == "B"));
	}

	#[test]
	fn a_room_with_every_list_used_up_gives_nothing() {
		let choices = many(&[("A", 0, 1, 100)]);
		let spot = Spot::in_room();
		let mut counters = RoomCounters::default();
		counters.count_use(RoomKey(1), "A");
		assert!(chosen(&choices, &spot, &counters, 10).is_empty());
	}

	#[test]
	fn a_list_with_minimum_one_is_due_until_the_room_used_it() {
		let choices = many(&[("A", 1, 99, 1), ("B", 0, 99, 100)]);
		let spot = Spot::in_room();
		let counters = RoomCounters::default();
		assert!(chosen(&choices, &spot, &counters, 50).iter().all(|name| name == "A"));
		let mut used = RoomCounters::default();
		used.count_use(RoomKey(1), "A");
		assert!(chosen(&choices, &spot, &used, 200).iter().any(|name| name == "B"));
	}

	#[test]
	fn a_container_in_no_room_has_no_counters_and_every_list_is_a_candidate() {
		let choices = many(&[("A", 1, 0, 5), ("B", 0, 0, 5)]);
		let mut spot = Spot::in_room();
		spot.room = None;
		let counters = RoomCounters::default();
		let names = chosen(&choices, &spot, &counters, 400);
		assert!(names.iter().any(|name| name == "A") && names.iter().any(|name| name == "B"));
	}

	#[test]
	fn a_zone_condition_in_a_room_forces_only_until_the_maximum() {
		let mut zoned = NamedChoice::plain("Z", 0, 2, 100);
		zoned.zones = vec!["Town".to_owned()];
		let choices = vec![zoned, NamedChoice::plain("N", 0, 99, 100)];
		let mut spot = Spot::in_room();
		spot.zones = vec!["Town"];
		let mut counters = RoomCounters::default();
		assert!(chosen(&choices, &spot, &counters, 20).iter().all(|name| name == "Z"));
		counters.count_use(RoomKey(1), "Z");
		counters.count_use(RoomKey(1), "Z");
		assert!(chosen(&choices, &spot, &counters, 20).iter().all(|name| name == "N"));
	}

	#[test]
	fn the_first_in_scan_order_wins_with_one_more_point_and_equal_weights_of_one_always_pick_it() {
		let choices = many(&[("zz", 0, 99, 1), ("a", 0, 99, 1)]);
		let spot = Spot::in_room();
		let counters = RoomCounters::default();
		let picked = chosen(&choices, &spot, &counters, 200);
		let first_in_map = {
			let names = ["zz", "a"];
			names[scan_order(&names)[0]]
		};
		assert!(picked.iter().all(|name| name == first_in_map));
	}

	#[test]
	fn a_name_listed_twice_is_one_candidate_with_the_later_weight() {
		let choices = many(&[("A", 0, 99, 1), ("B", 0, 99, 1), ("A", 0, 99, 1)]);
		let spot = Spot::in_room();
		let counters = RoomCounters::default();
		let mut rng = WorldRng::from_seed(3);
		let mut a = 0;
		let mut b = 0;
		for _ in 0..4000 {
			match choose_named(&choices, &spot, &counters, &mut rng).map(|c| c.name.as_str()) {
				Some("A") => a += 1,
				Some("B") => b += 1,
				_ => {}
			}
		}
		// two distinct names of weight 1: one gets 2 of 2 draws values, the other 0 of 2 (the first in scan order wins every draw)
		assert!(a == 4000 || b == 4000);
	}

	#[test]
	fn a_room_condition_looks_at_the_rooms_of_the_building() {
		let mut roomed = NamedChoice::plain("R", 0, 99, 100);
		roomed.rooms = vec!["bedroom".to_owned()];
		let choices = vec![roomed, NamedChoice::plain("N", 0, 99, 100)];
		let mut spot = Spot::in_room();
		let counters = RoomCounters::default();
		assert!(chosen(&choices, &spot, &counters, 20).iter().all(|name| name == "N"));
		spot.building_rooms = vec!["bedroom"];
		assert!(chosen(&choices, &spot, &counters, 20).iter().all(|name| name == "R"));
	}
}
