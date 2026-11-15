//! The plan of one fill (spec: sim/loot-decay.md L1 to L8; loot-spawning LT1): which lists a container is rolled for, in order, and the items they give.
//! The caller then makes the items; the plan holds no world.

use super::book::LootBook;
use super::items::LootItems;
use super::options::LootOptions;
use super::place::FillPlace;
use super::procedural::choose_named;
use super::resolve::lists_for;
use super::roll::{PlannedItem, Rolling};
use super::tables::{ContainerList, ListFlags, LootTables, PlainList};

/// What is being filled.
#[derive(Debug, Clone, Copy)]
pub struct FillRequest<'a> {
	/// The container's kind (`counter`, `fridge`, `inventorymale`).
	pub container_type: &'a str,
	/// The container's capacity: a whole number.
	pub capacity: i32,
	/// The weight the container already holds.
	pub held_weight: f32,
	/// The age of the world in hours (L13).
	pub world_age_hours: f32,
}

/// The items a fill of the container gives. The room's counters in `book` count the lists used.
pub fn plan_fill(
	request: FillRequest<'_>,
	tables: &LootTables,
	items: &dyn LootItems,
	options: &LootOptions,
	place: &dyn FillPlace,
	book: &mut LootBook,
) -> Vec<PlannedItem> {
	let room_kind = place.room().map(|room| room.name);
	let lists = lists_for(tables, room_kind, request.container_type);
	let LootBook {
		rng,
		counters,
	} = book;
	let mut rolling = Rolling {
		items,
		options,
		rng,
		capacity: request.capacity,
		density: place.zombie_density(),
		age_factor: options.age_factor(request.world_age_hours),
		held_weight: request.held_weight,
		planned: Vec::new(),
	};
	for list in lists {
		match list {
			ContainerList::Plain(plain) => roll_with_junk(&mut rolling, plain),
			ContainerList::Procedural(choices) => {
				let Some(chosen) = choose_named(choices, place, counters, rolling.rng) else {
					continue;
				};
				if let Some(room) = place.room() {
					counters.count_use(room.key, &chosen.name);
				}
				if let Some(named) = tables.named.get(&chosen.name) {
					roll_with_junk(&mut rolling, named);
				}
			}
		}
	}
	rolling.planned
}

/// What a bag is: its own contents list's capacity and the age of the world.
#[derive(Debug, Clone, Copy)]
pub struct BagRequest {
	/// The capacity of the bag's own container.
	pub capacity: i32,
	/// The age of the world in hours (L13).
	pub world_age_hours: f32,
}

/// L18: the contents of a bag a fill spawned: its list is rolled twice, as two calls with the junk list first in each, and the room test is the bag's.
pub fn plan_bag_fill(
	request: BagRequest,
	list: &PlainList,
	items: &dyn LootItems,
	options: &LootOptions,
	book: &mut LootBook,
) -> Vec<PlannedItem> {
	let mut rolling = Rolling {
		items,
		options,
		rng: &mut book.rng,
		capacity: request.capacity,
		density: 0.0,
		age_factor: options.age_factor(request.world_age_hours),
		held_weight: 0.0,
		planned: Vec::new(),
	};
	roll_with_junk(&mut rolling, list);
	roll_with_junk(&mut rolling, list);
	rolling.planned
}

/// L3, L4: the list's junk list as one call, then the list as another; a misfit ends only its own call.
fn roll_with_junk(
	rolling: &mut Rolling<'_>,
	list: &PlainList,
) {
	let flags: ListFlags = list.flags;
	if let Some(junk) = list.junk.as_deref().filter(|junk| !junk.items.is_empty()) {
		rolling.roll_call(junk, true, flags);
	}
	rolling.roll_call(list, false, flags);
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::loot_fill::items::LootItem;
	use crate::logic::loot_fill::place::RoomRef;
	use crate::logic::loot_fill::tables::{ItemEntry, NamedChoice, RoomTable};

	struct Plain(f32);

	impl LootItems for Plain {
		fn resolve(
			&self,
			name: &str,
			_: &LootOptions,
		) -> Option<LootItem> {
			(name != "Nothing").then(|| LootItem {
				create_text: format!("Base.{name}"),
				type_name: name.to_owned(),
				weight: self.0,
				multiplier: 1.0,
				more_when_no_zombies: false,
				ignores_density: false,
				companion: None,
				gun: None,
			})
		}
	}

	struct Outdoors;

	impl FillPlace for Outdoors {
		fn room(&self) -> Option<RoomRef<'_>> {
			None
		}

		fn square_holds_any_tile(
			&self,
			_: &[String],
		) -> bool {
			false
		}

		fn building_has_any_room(
			&self,
			_: &[String],
		) -> bool {
			false
		}

		fn in_any_zone(
			&self,
			_: &[String],
		) -> bool {
			false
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

	fn certain(names: &[&str]) -> Vec<ItemEntry> {
		names
			.iter()
			.map(|name| ItemEntry {
				name: (*name).to_owned(),
				chance: 100_000.0,
			})
			.collect()
	}

	fn tables_with(list: PlainList) -> LootTables {
		let mut tables = LootTables::default();
		let mut generic = RoomTable::default();
		generic.containers.insert("crate".to_owned(), ContainerList::Plain(list));
		tables.rooms.insert("all".to_owned(), generic);
		tables
	}

	fn fill(
		tables: &LootTables,
		weight: f32,
		capacity: i32,
		options: &LootOptions,
	) -> Vec<String> {
		let request = FillRequest {
			container_type: "crate",
			capacity,
			held_weight: 0.0,
			world_age_hours: 0.0,
		};
		let mut book = LootBook::seeded(1);
		plan_fill(request, tables, &Plain(weight), options, &Outdoors, &mut book)
			.into_iter()
			.map(|item| item.create_text)
			.collect()
	}

	#[test]
	fn certain_entries_each_spawn_once_per_roll() {
		let tables = tables_with(PlainList::new(2, certain(&["A", "B"])));
		assert_eq!(
			fill(&tables, 0.1, 50, &LootOptions::default()),
			vec!["Base.A", "Base.B", "Base.A", "Base.B"]
		);
	}

	#[test]
	fn the_rolls_multiplier_cuts_to_a_whole_number_of_at_least_one() {
		let tables = tables_with(PlainList::new(3, certain(&["A"])));
		let half = LootOptions {
			rolls_multiplier: 0.5,
			..LootOptions::default()
		};
		assert_eq!(fill(&tables, 0.1, 50, &half).len(), 1);
		let tiny = LootOptions {
			rolls_multiplier: 0.1,
			..LootOptions::default()
		};
		assert_eq!(fill(&tables, 0.1, 50, &tiny).len(), 1);
		let doubled = LootOptions {
			rolls_multiplier: 2.0,
			..LootOptions::default()
		};
		assert_eq!(fill(&tables, 0.1, 50, &doubled).len(), 6);
	}

	#[test]
	fn an_item_that_does_not_fit_ends_the_call_and_an_exact_fit_is_accepted() {
		let tables = tables_with(PlainList::new(5, certain(&["A", "B"])));
		assert_eq!(fill(&tables, 1.0, 3, &LootOptions::default()).len(), 3);
		assert_eq!(fill(&tables, 4.0, 3, &LootOptions::default()).len(), 0);
	}

	#[test]
	fn the_junk_list_is_a_call_of_its_own_and_goes_first() {
		let mut list = PlainList::new(1, certain(&["Main"]));
		list.junk = Some(Box::new(PlainList::new(1, certain(&["Junk"]))));
		let tables = tables_with(list);
		assert_eq!(fill(&tables, 0.1, 50, &LootOptions::default()), vec!["Base.Junk", "Base.Main"]);
	}

	#[test]
	fn a_misfit_in_the_junk_call_leaves_the_next_call_to_run() {
		let mut list = PlainList::new(1, certain(&["Main"]));
		list.junk = Some(Box::new(PlainList::new(1, certain(&["Junk"]))));
		let tables = tables_with(list);
		// the junk item (weight 1) fits capacity 1, the main one then does not
		assert_eq!(fill(&tables, 1.0, 1, &LootOptions::default()), vec!["Base.Junk"]);
	}

	#[test]
	fn an_only_one_list_ends_at_its_first_spawn() {
		let mut list = PlainList::new(5, certain(&["A", "B"]));
		list.flags.only_one = true;
		let tables = tables_with(list);
		assert_eq!(fill(&tables, 0.1, 50, &LootOptions::default()), vec!["Base.A"]);
	}

	#[test]
	fn an_item_whose_script_names_a_companion_brings_it() {
		struct WithCompanion;
		impl LootItems for WithCompanion {
			fn resolve(
				&self,
				name: &str,
				_: &LootOptions,
			) -> Option<LootItem> {
				Some(LootItem {
					create_text: format!("Base.{name}"),
					type_name: name.to_owned(),
					weight: 0.1,
					multiplier: 1.0,
					more_when_no_zombies: false,
					ignores_density: false,
					companion: Some("Base.Right".to_owned()),
					gun: None,
				})
			}
		}
		let tables = tables_with(PlainList::new(1, certain(&["Left"])));
		let request = FillRequest {
			container_type: "crate",
			capacity: 50,
			held_weight: 0.0,
			world_age_hours: 0.0,
		};
		let mut book = LootBook::seeded(1);
		let planned = plan_fill(
			request,
			&tables,
			&WithCompanion,
			&LootOptions::default(),
			&Outdoors,
			&mut book,
		);
		let texts: Vec<(&str, bool)> =
			planned.iter().map(|item| (item.create_text.as_str(), item.companion)).collect();
		assert_eq!(texts, vec![("Base.Left", false), ("Base.Right", true)]);
	}

	#[test]
	fn the_contents_of_a_bag_are_its_list_rolled_twice() {
		let list = PlainList::new(1, certain(&["A"]));
		let mut book = LootBook::seeded(1);
		let request = BagRequest {
			capacity: 50,
			world_age_hours: 0.0,
		};
		let planned =
			plan_bag_fill(request, &list, &Plain(0.1), &LootOptions::default(), &mut book);
		assert_eq!(planned.len(), 2);
	}

	#[test]
	fn an_entry_naming_no_item_is_skipped() {
		let tables = tables_with(PlainList::new(1, certain(&["Nothing", "A"])));
		assert_eq!(fill(&tables, 0.1, 50, &LootOptions::default()), vec!["Base.A"]);
	}

	#[test]
	fn a_procedural_container_rolls_the_named_list_it_chooses() {
		let mut tables = LootTables::default();
		let mut generic = RoomTable::default();
		generic.containers.insert(
			"crate".to_owned(),
			ContainerList::Procedural(vec![NamedChoice::plain("Chosen", 0, 99, 100)]),
		);
		tables.rooms.insert("all".to_owned(), generic);
		tables.named.insert("Chosen".to_owned(), PlainList::new(1, certain(&["Z"])));
		assert_eq!(fill(&tables, 0.1, 50, &LootOptions::default()), vec!["Base.Z"]);
	}
}
