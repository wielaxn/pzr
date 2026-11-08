//! Inventory rules on invented item scripts. Expected values are the spec's own examples
//! (spec/sim/items-containers.md W4, W6, R1, R4, R5, R6); the oracle cases run in `tests/sim_cases`.

use super::{AcceptAnything, CharacterTraits, ContainerId, ItemId, ItemStore};
use crate::logic::food::WorldAgeHours;
use crate::logic::test_support::one;
use crate::logic::tunables::Tunables;
use pz_data_items::items::ItemLoad;

const NOW: WorldAgeHours = WorldAgeHours(0.0);

fn scripts() -> ItemLoad {
	one("module T {
		item Stuff { ItemType = base:normal, Weight = 0.5, }
		item Sack { ItemType = base:container, Weight = 1.0, Capacity = 15, WeightReduction = 70, }
		item Tote { ItemType = base:container, Weight = 0.5, Capacity = 6, WeightReduction = 50, MaxItemSize = 2.0, }
	}")
}

struct Fixture {
	load: ItemLoad,
	store: ItemStore,
	inventory: ContainerId,
}

impl Fixture {
	fn new() -> Fixture {
		let mut store = ItemStore::default();
		let inventory = store.add_character_inventory();
		Fixture {
			load: scripts(),
			store,
			inventory,
		}
	}

	fn make(
		&mut self,
		full_type: &str,
		weight: Option<f32>,
	) -> ItemId {
		let script = self.load.catalog.get(full_type).expect("test item exists");
		let item = self.store.create_item(script, &self.load.catalog, NOW);
		if let Some(weight) = weight {
			self.store.item_mut(item).set_actual_weight(weight);
		}
		item
	}

	fn room_for(
		&self,
		container: ContainerId,
		item: ItemId,
	) -> bool {
		let traits = CharacterTraits::default();
		self.store.has_room_for_item(container, &traits, item, &AcceptAnything)
	}
}

#[test]
fn a_worn_bag_counts_its_load_reduced_and_its_own_weight_by_0_3() {
	let mut f = Fixture::new();
	let bag = f.make("T.Sack", Some(1.0));
	let inner = f.store.item(bag).inner_container().expect("a sack has a container");
	for _ in 0..3 {
		let item = f.make("T.Stuff", Some(2.5));
		f.store.add_item(inner, item);
	}
	f.store.add_item(f.inventory, bag);
	assert_eq!(f.store.carried_weight(f.inventory), 8.5);
	f.store.wear_on_back(f.inventory, Some(bag));
	assert_eq!(f.store.carried_weight(f.inventory), 2.55_f32);
}

#[test]
fn a_store_with_a_doubled_multiplier_counts_a_worn_bag_at_twice_the_own_weight_share() {
	let mut f = Fixture::new();
	f.store = ItemStore::with_tunables(
		Default::default(),
		Tunables {
			equipped_or_worn_multiplier: 0.6,
		},
	);
	f.inventory = f.store.add_character_inventory();
	let bag = f.make("T.Sack", Some(1.0));
	f.store.add_item(f.inventory, bag);
	f.store.wear_on_back(f.inventory, Some(bag));
	assert_eq!(f.store.carried_weight(f.inventory), 0.6_f32);
}

#[test]
fn a_held_bag_also_needs_room_in_the_carriers_inventory_but_a_worn_bag_does_not() {
	let mut f = Fixture::new();
	let loose = f.make("T.Stuff", Some(49.0));
	let bag = f.make("T.Sack", Some(1.0));
	f.store.set_container_capacity(f.store.item(bag).inner_container().unwrap(), 50);
	f.store.add_item(f.inventory, loose);
	f.store.add_item(f.inventory, bag);
	let inner = f.store.item(bag).inner_container().unwrap();
	let half = f.make("T.Stuff", Some(0.5));
	let one_unit = f.make("T.Stuff", Some(1.0));
	f.store.set_primary_hand(f.inventory, Some(bag));
	assert!(f.room_for(inner, half));
	assert!(!f.room_for(inner, one_unit));
	f.store.set_primary_hand(f.inventory, None);
	f.store.wear_on_back(f.inventory, Some(bag));
	assert!(f.room_for(inner, one_unit));
}

#[test]
fn a_size_limited_bag_takes_a_weight_of_two_and_refuses_2_01() {
	let mut f = Fixture::new();
	let tote = f.make("T.Tote", None);
	let inner = f.store.item(tote).inner_container().unwrap();
	let traits = CharacterTraits::default();
	assert!(f.store.has_room_for_weight(inner, &traits, 2.0));
	assert!(!f.store.has_room_for_weight(inner, &traits, 2.01));
}

#[test]
fn adding_does_not_check_room() {
	let mut f = Fixture::new();
	let crate_box = f.store.add_free_container();
	f.store.set_container_capacity(crate_box, 5);
	for _ in 0..3 {
		let item = f.make("T.Stuff", Some(4.0));
		f.store.add_item(crate_box, item);
	}
	let traits = CharacterTraits::default();
	assert_eq!(f.store.capacity_weight(crate_box), 12.0);
	assert_eq!(f.store.free_capacity(crate_box, &traits), 0.0);
	assert!(f.store.is_full(crate_box, &traits));
	assert!(!f.store.has_room_for_weight(crate_box, &traits, 0.01));
}

#[test]
fn an_item_moved_to_another_container_leaves_the_first() {
	let mut f = Fixture::new();
	let (first, second) = (f.store.add_free_container(), f.store.add_free_container());
	let item = f.make("T.Stuff", None);
	f.store.add_item(first, item);
	f.store.add_item(second, item);
	assert!(f.store.container(first).items().is_empty());
	assert_eq!(f.store.container(second).items(), [item]);
}

#[test]
fn a_bag_item_reads_its_capacity_limited_by_its_own_weight() {
	let mut f = Fixture::new();
	let bag = f.make("T.Sack", Some(1.0));
	let inner = f.store.item(bag).inner_container().unwrap();
	f.store.set_container_capacity(inner, 50);
	assert_eq!(f.store.item_capacity(bag), Some(49));
	assert_eq!(f.store.container_capacity(inner), 50);
}

#[test]
fn organized_characters_get_more_room_from_a_crate_but_not_from_their_own_inventory() {
	let mut f = Fixture::new();
	let crate_box = f.store.add_free_container();
	f.store.set_container_capacity(crate_box, 15);
	let organized = CharacterTraits {
		organized: true,
		..CharacterTraits::default()
	};
	assert_eq!(f.store.container_effective_capacity(crate_box, &organized), 19);
	assert_eq!(f.store.container_effective_capacity(f.inventory, &organized), 50);
}
