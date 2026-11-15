//! R7: what a container takes, on invented item scripts. The same rules are checked against the stock by the probe `tests/oracle/items/s1_accept.lua`.

use pz_data_items::items::ItemLoad;

use super::{AcceptAnything, ContainerId, ItemAcceptor, ItemId, ItemStore};
use crate::logic::quirks::Quirks;
use crate::logic::test_support::one;

fn scripts() -> ItemLoad {
	one("module T {
		item Battery { ItemType = base:normal, Weight = 0.1, }
		item Door { ItemType = base:key, Weight = 0.1, }
		item Ring { ItemType = base:container, Weight = 0.1, Capacity = 1, AcceptItemFunction = AcceptItemFunction.Ring, }
		item Animal { ItemType = base:animal, Weight = 1.0, }
	}")
}

/// An acceptor that takes keys: the category rule written in Rust for the test.
struct KeysOnly;

impl ItemAcceptor for KeysOnly {
	fn accepts(
		&self,
		accept_function: &str,
		_container_item: &super::Item,
		candidate: &super::Item,
	) -> bool {
		accept_function == "AcceptItemFunction.Ring" && candidate.category_name() == "Key"
	}
}

struct Fixture {
	load: ItemLoad,
	store: ItemStore,
	ring: ContainerId,
}

impl Fixture {
	fn new() -> Fixture {
		let load = scripts();
		let mut store = ItemStore::new(Quirks::default());
		let script = load.catalog.get("T.Ring").expect("the ring script");
		let ring_item = store.create_item(script, &load.catalog);
		let ring = store.item(ring_item).inner_container().expect("a ring has a container");
		Fixture {
			load,
			store,
			ring,
		}
	}

	fn make(
		&mut self,
		full_type: &str,
	) -> ItemId {
		let script = self.load.catalog.get(full_type).expect("test item exists");
		self.store.create_item(script, &self.load.catalog)
	}
}

#[test]
fn a_container_in_a_bag_that_names_a_function_gives_that_name() {
	let fixture = Fixture::new();
	assert_eq!(fixture.store.accept_function_of(fixture.ring), Some("AcceptItemFunction.Ring"));
}

#[test]
fn the_function_set_on_a_container_replaces_the_one_of_its_script() {
	let mut fixture = Fixture::new();
	fixture.store.set_accept_function(fixture.ring, Some("AcceptItemFunction.Other".to_owned()));
	assert_eq!(fixture.store.accept_function_of(fixture.ring), Some("AcceptItemFunction.Other"));
}

#[test]
fn the_rust_answer_to_the_function_decides_for_a_container_in_a_bag() {
	let mut fixture = Fixture::new();
	let key = fixture.make("T.Door");
	let battery = fixture.make("T.Battery");
	assert!(fixture.store.is_item_allowed(fixture.ring, key, &KeysOnly));
	assert!(!fixture.store.is_item_allowed(fixture.ring, battery, &KeysOnly));
	assert!(fixture.store.is_item_allowed(fixture.ring, battery, &AcceptAnything));
}

#[test]
fn a_category_set_on_a_container_lets_in_that_category_alone() {
	let mut fixture = Fixture::new();
	let free = fixture.store.add_free_container();
	let key = fixture.make("T.Door");
	let battery = fixture.make("T.Battery");
	fixture.store.set_only_accept_category(free, Some("Key".to_owned()));
	assert!(fixture.store.engine_allows(free, key));
	assert!(!fixture.store.engine_allows(free, battery));
	fixture.store.set_only_accept_category(free, None);
	assert!(fixture.store.engine_allows(free, battery));
}

#[test]
fn no_container_takes_an_animal_item() {
	let mut fixture = Fixture::new();
	let free = fixture.store.add_free_container();
	let animal = fixture.make("T.Animal");
	assert!(!fixture.store.engine_allows(free, animal));
	assert!(!fixture.store.engine_allows(fixture.ring, animal));
}
