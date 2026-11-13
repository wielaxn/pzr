//! The searches of the finder family (spec `sim/inventory-engine.md` CO7, CO8) on invented item scripts. The same rules are checked against the
//! stock by the rows `find.*` of `tests/oracle/items/s1_container_ops.lua`.

use pz_data_items::items::ItemLoad;

use super::{BrokenItems, ContainerId, ItemId, ItemSearch, ItemStore, SearchScope, Wanted};
use crate::logic::quirks::Quirks;
use crate::logic::test_support::one;

fn scripts() -> ItemLoad {
	one("module T {
		item Hammer { ItemType = base:weapon, Weight = 1.0, }
		item Axe { ItemType = base:weapon, Weight = 2.0, }
		item Apple { ItemType = base:food, Weight = 0.2, Tags = base:hasmetal, }
		item Sack { ItemType = base:container, Weight = 1.0, Capacity = 15, }
	}")
}

struct Fixture {
	load: ItemLoad,
	store: ItemStore,
	container: ContainerId,
}

impl Fixture {
	fn new() -> Fixture {
		let mut store = ItemStore::new(Quirks::default());
		let container = store.add_free_container();
		Fixture {
			load: scripts(),
			store,
			container,
		}
	}

	fn put(
		&mut self,
		container: ContainerId,
		full_type: &str,
	) -> ItemId {
		let script = self.load.catalog.get(full_type).expect("test item exists");
		let item = self.store.create_item(script, &self.load.catalog);
		self.store.add_item(container, item);
		item
	}

	fn sack_in(
		&mut self,
		container: ContainerId,
	) -> ContainerId {
		let sack = self.put(container, "T.Sack");
		self.store.item(sack).inner_container().expect("a sack has a container")
	}

	fn find(
		&self,
		wanted: Wanted,
		scope: SearchScope,
	) -> Vec<ItemId> {
		self.store.find_items(self.container, &ItemSearch::new(wanted, scope))
	}
}

/// The measured container of CO8: an apple, a sack holding a hammer, an apple and an axe and a second sack with an apple, a hammer, an apple.
fn measured_container() -> (Fixture, Vec<ItemId>) {
	let mut f = Fixture::new();
	let first_apple = f.put(f.container, "T.Apple");
	let outer = f.sack_in(f.container);
	let hammer = f.put(f.container, "T.Hammer");
	let second_apple = f.put(f.container, "T.Apple");
	let bag_hammer = f.put(outer, "T.Hammer");
	let bag_apple = f.put(outer, "T.Apple");
	let bag_axe = f.put(outer, "T.Axe");
	let inner = f.sack_in(outer);
	let deep_apple = f.put(inner, "T.Apple");
	(f, vec![first_apple, hammer, second_apple, bag_hammer, bag_apple, bag_axe, deep_apple])
}

#[test]
fn a_type_text_finds_short_and_full_types_here_or_in_every_bag() {
	let (f, items) = measured_container();
	let [first_apple, _, second_apple, _, bag_apple, _, deep_apple] = items[..] else {
		panic!("seven items")
	};
	assert_eq!(
		f.find(Wanted::type_text("Apple"), SearchScope::ThisContainer),
		vec![first_apple, second_apple]
	);
	assert_eq!(
		f.find(Wanted::type_text("T.Apple"), SearchScope::WithBags),
		vec![first_apple, second_apple, bag_apple, deep_apple]
	);
}

#[test]
fn one_level_of_bags_stops_before_the_bags_inside_bags() {
	let (f, _) = measured_container();
	assert_eq!(f.find(Wanted::type_text("T.Apple"), SearchScope::OneLevelOfBags).len(), 3);
}

#[test]
fn alternatives_are_tried_in_the_order_written_over_the_whole_reach() {
	let (f, items) = measured_container();
	let axe_first = f.find(Wanted::type_text("Axe/Apple"), SearchScope::WithBags);
	assert_eq!(axe_first.first(), Some(&items[5]));
	let apple_first = f.find(Wanted::type_text("Apple/Axe"), SearchScope::WithBags);
	assert_eq!(apple_first.first(), Some(&items[0]));
	assert_eq!(axe_first.len(), 5);
}

#[test]
fn a_script_type_text_matches_the_kind_of_the_item() {
	let (f, items) = measured_container();
	assert_eq!(
		f.find(Wanted::type_text("Type:Food"), SearchScope::ThisContainer),
		vec![items[0], items[2]]
	);
	assert_eq!(
		f.find(Wanted::type_text("Type:Weapon"), SearchScope::ThisContainer),
		vec![items[1]]
	);
}

#[test]
fn a_category_finds_the_items_of_that_kind_in_search_order() {
	let (f, items) = measured_container();
	assert_eq!(
		f.find(Wanted::Category("Weapon".to_owned()), SearchScope::WithBags),
		vec![items[1], items[3], items[5]]
	);
	assert_eq!(
		f.find(Wanted::Category("Weapon".to_owned()), SearchScope::ThisContainer),
		vec![items[1]]
	);
}

#[test]
fn a_tag_finds_the_items_whose_script_gives_it() {
	let (f, _) = measured_container();
	assert_eq!(f.find(Wanted::Tag("base:hasmetal".to_owned()), SearchScope::WithBags).len(), 4);
	assert!(f.find(Wanted::Tag("base:keyring".to_owned()), SearchScope::WithBags).is_empty());
}

#[test]
fn a_search_that_skips_broken_items_passes_over_condition_zero() {
	let mut f = Fixture::new();
	let sound = f.put(f.container, "T.Hammer");
	let broken = f.put(f.container, "T.Hammer");
	f.store.item_mut(broken).condition_mut().set_current(0);
	let counted = ItemSearch::new(Wanted::type_text("Hammer"), SearchScope::ThisContainer);
	assert_eq!(f.store.find_items(f.container, &counted), vec![sound, broken]);
	let skipped = counted.skipping_broken(true);
	assert_eq!(skipped.broken, BrokenItems::Skipped);
	assert_eq!(f.store.find_items(f.container, &skipped), vec![sound]);
}
