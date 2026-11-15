//! Which lists are rolled for a container (spec: sim/loot-decay.md L1 to L3): the room's list for the container, its list for any other container, its
//! list for all containers, or the generic table; and the generic table's list for all containers first.

use super::tables::{ALL_CONTAINERS, ContainerList, LootTables, OTHER_CONTAINERS, RoomTable};

/// L2: the container kinds that never fall back to a room's list for other containers.
const NEVER_GENERIC: [&str; 41] = [
	"barbecue",
	"barbecuepropane",
	"bin",
	"brazier",
	"campfire",
	"cashregister",
	"clothingdryer",
	"clothingdryerbasic",
	"clothingrack",
	"clothingwasher",
	"coffeemaker",
	"coffin",
	"composter",
	"dishwasher",
	"doghouse",
	"dumpster",
	"fireplace",
	"freezer",
	"fridge",
	"icecream",
	"logs",
	"Mannequin",
	"medicine",
	"microwave",
	"newspaper_dispatch",
	"newspaper_herald",
	"newspaper_knews",
	"newspaper_times",
	"plankstash",
	"postbox",
	"shelter",
	"stonefurnace",
	"stove",
	"SurvivorCrate",
	"tent",
	"toaster",
	"trough",
	"vending_gt",
	"vending_pop",
	"vending_snack",
	"woodstove",
];

fn never_generic(container: &str) -> bool {
	NEVER_GENERIC.contains(&container)
}

/// The room's list for the container: its own, else the list for other containers (unless the kind is never generic), else the list for all.
fn room_list_for<'a>(
	room: &'a RoomTable,
	container: &str,
) -> Option<&'a ContainerList> {
	room.containers
		.get(container)
		.or_else(|| {
			(!never_generic(container)).then(|| room.containers.get(OTHER_CONTAINERS)).flatten()
		})
		.or_else(|| room.containers.get(ALL_CONTAINERS))
}

/// The container's own list of a table or its list for other containers (L3).
fn own_list_of<'a>(
	table: &'a RoomTable,
	container: &str,
) -> Option<&'a ContainerList> {
	table.containers.get(container).or_else(|| {
		(!never_generic(container)).then(|| table.containers.get(OTHER_CONTAINERS)).flatten()
	})
}

/// L1, L3: the lists rolled for a container of the kind in the room of the kind (none for a square in no room), in the order they are rolled.
pub fn lists_for<'a>(
	tables: &'a LootTables,
	room_kind: Option<&str>,
	container: &str,
) -> Vec<&'a ContainerList> {
	let Some(generic) = tables.generic() else {
		return Vec::new();
	};
	let own_room = room_kind.and_then(|kind| tables.rooms.get(kind));
	let table = match own_room {
		Some(room) if room_list_for(room, container).is_some() => room,
		_ => generic,
	};
	let mut lists = Vec::new();
	lists.extend(table.containers.get(ALL_CONTAINERS));
	lists.extend(own_list_of(table, container));
	lists
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::loot_fill::tables::{ItemEntry, PlainList};

	fn marked(rolls: i32) -> ContainerList {
		ContainerList::Plain(PlainList::new(
			rolls,
			vec![ItemEntry {
				name: "X".to_owned(),
				chance: 1.0,
			}],
		))
	}

	fn rolls_of(lists: &[&ContainerList]) -> Vec<i32> {
		lists
			.iter()
			.map(|list| match list {
				ContainerList::Plain(plain) => plain.rolls,
				ContainerList::Procedural(_) => -1,
			})
			.collect()
	}

	fn tables() -> LootTables {
		let mut tables = LootTables::default();
		let mut generic = RoomTable::default();
		generic.containers.insert("fridge".to_owned(), marked(1));
		generic.containers.insert("crate".to_owned(), marked(2));
		tables.rooms.insert("all".to_owned(), generic);
		let mut kitchen = RoomTable::default();
		kitchen.containers.insert("counter".to_owned(), marked(10));
		kitchen.containers.insert("other".to_owned(), marked(20));
		tables.rooms.insert("kitchen".to_owned(), kitchen);
		let mut garage = RoomTable::default();
		garage.containers.insert("all".to_owned(), marked(30));
		tables.rooms.insert("garage".to_owned(), garage);
		tables
	}

	#[test]
	fn a_room_gives_its_own_list_then_other_then_all() {
		let tables = tables();
		assert_eq!(rolls_of(&lists_for(&tables, Some("kitchen"), "counter")), vec![10]);
		assert_eq!(rolls_of(&lists_for(&tables, Some("kitchen"), "shelves")), vec![20]);
		assert_eq!(rolls_of(&lists_for(&tables, Some("garage"), "shelves")), vec![30]);
	}

	#[test]
	fn a_never_generic_kind_skips_the_rooms_other_list_and_takes_the_generic_table() {
		let tables = tables();
		assert_eq!(rolls_of(&lists_for(&tables, Some("kitchen"), "fridge")), vec![1]);
	}

	#[test]
	fn no_room_and_an_unlisted_room_use_the_generic_table() {
		let tables = tables();
		assert_eq!(rolls_of(&lists_for(&tables, None, "crate")), vec![2]);
		assert_eq!(rolls_of(&lists_for(&tables, Some("nothing"), "crate")), vec![2]);
	}
}
