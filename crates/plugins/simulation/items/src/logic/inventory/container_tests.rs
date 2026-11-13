//! The container operations of spec `sim/inventory-engine.md` CO1 to CO6 and CO9 to CO12 on invented item scripts. The same rules are checked
//! against the stock by the probe `tests/oracle/items/s1_container_ops.lua`.

use pz_data_items::items::ItemLoad;

use super::{AddCheck, ContainerId, ItemId, ItemStore, SearchScope, TextRemoval};
use crate::logic::quirks::Quirks;
use crate::logic::test_support::one;

fn scripts() -> ItemLoad {
	one("module T {
		item Hammer { ItemType = base:normal, Weight = 1.0, }
		item Nails { ItemType = base:normal, Weight = 0.1, }
		item Candle { ItemType = base:drainable, Weight = 0.3, UseDelta = 0.1, }
		item Sack { ItemType = base:container, Weight = 1.0, Capacity = 15, }
	}")
}

struct Fixture {
	load: ItemLoad,
	store: ItemStore,
}

impl Fixture {
	fn new() -> Fixture {
		Fixture::with_quirks(Quirks::default())
	}

	fn with_quirks(quirks: Quirks) -> Fixture {
		Fixture {
			load: scripts(),
			store: ItemStore::new(quirks),
		}
	}

	fn make(
		&mut self,
		full_type: &str,
	) -> ItemId {
		let script = self.load.catalog.get(full_type).expect("test item exists");
		self.store.create_item(script, &self.load.catalog)
	}

	fn put(
		&mut self,
		container: ContainerId,
		full_type: &str,
	) -> ItemId {
		let item = self.make(full_type);
		self.store.add_item(container, item);
		item
	}

	fn bag_in(
		&mut self,
		container: ContainerId,
	) -> (ItemId, ContainerId) {
		let bag = self.put(container, "T.Sack");
		(bag, self.store.item(bag).inner_container().expect("a sack has a container"))
	}
}

#[test]
fn a_new_free_container_is_empty_untyped_and_dirty() {
	let mut store = ItemStore::default();
	let container = store.add_free_container();
	let made = store.container(container);
	assert_eq!(made.container_type(), "none");
	assert!(
		made.items().is_empty() && made.is_draw_dirty() && made.is_dirty() && !made.is_explored()
	);
	assert_eq!(store.container_capacity(container), 50);
	let kitchen = store.add_named_container("kitchen");
	assert_eq!(store.container(kitchen).container_type(), "kitchen");
}

#[test]
fn adding_and_removing_set_both_flags() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	f.store.set_draw_dirty(container, false);
	f.store.set_dirty(container, false);
	let item = f.put(container, "T.Hammer");
	assert!(
		f.store.container(container).is_draw_dirty() && f.store.container(container).is_dirty()
	);
	f.store.set_draw_dirty(container, false);
	f.store.set_dirty(container, false);
	f.store.remove_listed(container, item);
	assert!(
		f.store.container(container).is_draw_dirty() && f.store.container(container).is_dirty()
	);
}

#[test]
fn an_item_moved_to_another_container_goes_to_the_end_of_its_list() {
	let mut f = Fixture::new();
	let (a, b) = (f.store.add_free_container(), f.store.add_free_container());
	let first = f.put(a, "T.Hammer");
	let second = f.put(b, "T.Nails");
	f.store.add_item(b, first);
	assert_eq!(f.store.container(a).items(), &[]);
	assert_eq!(f.store.container(b).items(), &[second, first]);
	assert_eq!(f.store.item(first).container(), Some(b));
}

#[test]
fn a_bag_cannot_go_into_itself_or_into_a_bag_it_holds() {
	let mut f = Fixture::new();
	let outside = f.store.add_free_container();
	let (outer, outer_inside) = f.bag_in(outside);
	let (inner, inner_inside) = f.bag_in(outer_inside);
	assert_eq!(f.store.check_add(outer_inside, outer), AddCheck::HoldsTheContainer);
	assert_eq!(f.store.check_add(inner_inside, outer), AddCheck::HoldsTheContainer);
	assert_eq!(f.store.check_add(inner_inside, inner), AddCheck::HoldsTheContainer);
	let hammer = f.make("T.Hammer");
	assert_eq!(f.store.check_add(inner_inside, hammer), AddCheck::Allowed);
}

#[test]
fn removing_an_item_from_a_character_inventory_empties_the_hands_that_hold_it() {
	let mut f = Fixture::new();
	let inventory = f.store.add_character_inventory();
	let held = f.put(inventory, "T.Hammer");
	let other = f.put(inventory, "T.Hammer");
	f.store.set_primary_hand(inventory, Some(held));
	f.store.set_secondary_hand(inventory, Some(other));
	f.store.remove_and_release_hands(inventory, held);
	assert_eq!(
		(f.store.primary_hand(inventory), f.store.secondary_hand(inventory)),
		(None, Some(other))
	);
	f.store.set_primary_hand(inventory, Some(other));
	f.store.remove_listed(inventory, other);
	assert_eq!(f.store.primary_hand(inventory), Some(other));
}

#[test]
fn removing_an_item_the_list_does_not_hold_changes_nothing() {
	let mut f = Fixture::new();
	let (a, b) = (f.store.add_free_container(), f.store.add_free_container());
	let item = f.put(a, "T.Hammer");
	assert!(!f.store.remove_listed(b, item));
	assert_eq!(f.store.item(item).container(), Some(a));
}

#[test]
fn removal_by_short_type_takes_a_use_from_a_candle_and_keeps_a_hammer_out() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	let candle = f.put(container, "T.Candle");
	let hammer = f.put(container, "T.Hammer");
	assert_eq!(f.store.uses_left(candle), 10);
	assert_eq!(
		f.store.remove_first_of_short_type(container, "Candle"),
		TextRemoval::UseTaken(candle)
	);
	assert_eq!(f.store.uses_left(candle), 9);
	assert_eq!(f.store.remove_first_of_short_type(container, "T.Hammer"), TextRemoval::Nothing);
	assert_eq!(
		f.store.remove_first_of_short_type(container, "Hammer"),
		TextRemoval::Removed(hammer)
	);
	assert_eq!(f.store.container(container).items(), &[candle]);
}

#[test]
fn quirk_q332_leaves_the_candle_listed_without_a_link_and_the_clean_rule_keeps_the_link() {
	for (unlinks, link_left) in [(true, None), (false, Some(()))] {
		let quirks = Quirks {
			remove_by_text_unlinks_item: unlinks,
			..Quirks::default()
		};
		let mut f = Fixture::with_quirks(quirks);
		let container = f.store.add_free_container();
		let candle = f.put(container, "T.Candle");
		f.store.remove_first_of_short_type(container, "Candle");
		assert!(f.store.container(container).lists(candle));
		assert_eq!(f.store.item(candle).container().map(|_| ()), link_left);
	}
}

#[test]
fn remove_one_of_matches_the_full_type_keeps_the_link_and_looks_in_bags_when_asked() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	let (_, inside) = f.bag_in(container);
	let candle = f.put(inside, "T.Candle");
	assert_eq!(
		f.store.remove_one_of(container, "T.Candle", SearchScope::ThisContainer),
		TextRemoval::Nothing
	);
	assert_eq!(
		f.store.remove_one_of(container, "T.Candle", SearchScope::WithBags),
		TextRemoval::UseTaken(candle)
	);
	assert_eq!(f.store.item(candle).container(), Some(inside));
}

#[test]
fn remove_all_takes_every_match_or_the_first_few() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	let nails: Vec<ItemId> = (0..5).map(|_| f.put(container, "T.Nails")).collect();
	let hammer = f.put(container, "T.Hammer");
	assert_eq!(f.store.remove_all_of_type(container, "Nails", Some(2)), nails[..2].to_vec());
	assert_eq!(f.store.remove_all_of_type(container, "T.Nails", None), nails[2..].to_vec());
	assert_eq!(f.store.container(container).items(), &[hammer]);
	assert_eq!(f.store.item(nails[0]).container(), None);
}

#[test]
fn clearing_a_container_unlinks_what_it_held() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	let hammer = f.put(container, "T.Hammer");
	f.store.remove_all_items(container);
	assert!(f.store.container(container).items().is_empty());
	assert_eq!(f.store.item(hammer).container(), None);
}

#[test]
fn the_chain_of_bags_gives_the_outermost_container_and_who_is_inside() {
	let mut f = Fixture::new();
	let inventory = f.store.add_character_inventory();
	let (outer, outer_inside) = f.bag_in(inventory);
	let (inner, inner_inside) = f.bag_in(outer_inside);
	let hammer = f.put(inner_inside, "T.Hammer");
	assert_eq!(f.store.outermost_container(inner_inside), inventory);
	assert_eq!(f.store.outermost_container_of_item(hammer), Some(inventory));
	assert_eq!(f.store.containing_item(inner_inside), Some(inner));
	assert!(
		f.store.is_in_inventory(inner_inside, inventory)
			&& f.store.is_in_inventory(inventory, inventory)
	);
	assert!(f.store.is_inside(inner_inside, inner) && f.store.is_inside(inner_inside, outer));
	assert!(
		!f.store.is_inside(outer_inside, inner),
		"an item that only lies in the container is not inside it"
	);
	assert!(
		f.store.contains_recursive(inventory, hammer)
			&& !f.store.container(inventory).lists(hammer)
	);
}

#[test]
fn a_bag_that_lies_nowhere_is_its_own_outermost_container() {
	let mut f = Fixture::new();
	let bag = f.make("T.Sack");
	let inside = f.store.item(bag).inner_container().unwrap();
	assert_eq!(f.store.outermost_container(inside), inside);
	assert_eq!(f.store.container(inside).container_type(), "Sack");
}

#[test]
fn a_search_visits_the_list_then_each_bag_in_order() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	let first = f.put(container, "T.Hammer");
	let (_, inside) = f.bag_in(container);
	let second = f.put(container, "T.Hammer");
	let in_bag = f.put(inside, "T.Hammer");
	let hammers = |scope| f.store.items_of_type(container, "Hammer", scope);
	assert_eq!(hammers(SearchScope::ThisContainer), vec![first, second]);
	assert_eq!(hammers(SearchScope::WithBags), vec![first, second, in_bag]);
}

#[test]
fn an_item_is_found_by_its_id_here_or_in_the_bags() {
	let mut f = Fixture::new();
	let container = f.store.add_free_container();
	let (_, inside) = f.bag_in(container);
	let deep = f.put(inside, "T.Hammer");
	let id = i64::from(f.store.item(deep).game_id());
	assert_eq!(f.store.item_with_id(container, id, SearchScope::ThisContainer), None);
	assert_eq!(f.store.item_with_id(container, id, SearchScope::WithBags), Some(deep));
}
