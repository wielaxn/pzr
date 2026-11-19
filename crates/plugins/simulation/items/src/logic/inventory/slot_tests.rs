//! The character's slots of spec `sim/inventory-engine.md` CE1 to CE5: hands, worn list, attached list, drops. The same rules are checked
//! against the stock by the probe `tests/oracle/items/s1_equip_wear.lua`.

use pz_data_items::items::ItemLoad;

use super::{ContainerId, FloorSquare, Hand, HandChange, ItemId, ItemStore, WearRules};
use crate::logic::quirks::Quirks;
use crate::logic::test_support::one;

const HAT: &str = "base:hat";
const SHIRT: &str = "base:tshirt";
const SHOES: &str = "base:shoes";
const JACKET: &str = "base:jacket";
const HOODED_JACKET: &str = "base:jacket_hat";
/// The world age in hours the drops of these tests are made at.
const DROP_TIME: f64 = 12.0;
const SQUARE: FloorSquare = FloorSquare {
	x: 10,
	y: 20,
	z: 0,
};

fn scripts() -> ItemLoad {
	one("module T {
		item Bat { ItemType = base:weapon, Weight = 2.0, }
		item Knife { ItemType = base:weapon, Weight = 0.5, }
		item Shoes { ItemType = base:clothing, Weight = 1.0, }
		item Boots { ItemType = base:clothing, Weight = 2.0, }
		item Filler { ItemType = base:normal, Weight = 1.0, }
		item Axe { ItemType = base:weapon, Weight = 3.0, }
	}")
}

/// The order hat, T-shirt, shoes and a hooded jacket that pushes the hat and the jacket off.
struct Layers;

impl WearRules for Layers {
	fn position(
		&self,
		location: &str,
	) -> Option<usize> {
		[HAT, SHIRT, JACKET, HOODED_JACKET, SHOES].iter().position(|known| *known == location)
	}

	fn excludes(
		&self,
		first: &str,
		second: &str,
	) -> bool {
		let pushes = |a: &str, b: &str| a == HOODED_JACKET && [HAT, JACKET].contains(&b);
		pushes(first, second) || pushes(second, first)
	}
}

struct Fixture {
	load: ItemLoad,
	store: ItemStore,
	inventory: ContainerId,
}

impl Fixture {
	fn new() -> Fixture {
		let mut store = ItemStore::new(Quirks::default());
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
	) -> ItemId {
		let script = self.load.catalog.get(full_type).expect("test item exists");
		self.store.create_item(script, &self.load.catalog)
	}

	fn carry(
		&mut self,
		full_type: &str,
	) -> ItemId {
		let item = self.make(full_type);
		self.store.add_item(self.inventory, item);
		item
	}

	fn wear(
		&mut self,
		location: &str,
		item: ItemId,
	) -> Vec<ItemId> {
		self.store.wear_item(self.inventory, location, item, &Layers)
	}
}

#[test]
fn a_hand_takes_an_item_and_reports_the_change_once() {
	let mut f = Fixture::new();
	let bat = f.carry("T.Bat");
	let change = f.store.set_primary_hand(f.inventory, Some(bat));
	assert_eq!(
		change,
		Some(HandChange {
			hand: Hand::Primary,
			now: Some(bat)
		})
	);
	assert_eq!(f.store.set_primary_hand(f.inventory, Some(bat)), None);
	assert_eq!(f.store.equip_holder(bat), Some(f.inventory));
}

#[test]
fn a_two_handed_weapon_and_another_item_stay_in_their_hands() {
	let mut f = Fixture::new();
	let (axe, knife) = (f.carry("T.Axe"), f.carry("T.Knife"));
	f.store.set_secondary_hand(f.inventory, Some(knife));
	f.store.set_primary_hand(f.inventory, Some(axe));
	assert_eq!(f.store.secondary_hand(f.inventory), Some(knife));
}

#[test]
fn the_equip_link_stays_while_the_item_is_in_the_other_hand() {
	let mut f = Fixture::new();
	let (bat, knife) = (f.carry("T.Bat"), f.carry("T.Knife"));
	f.store.set_primary_hand(f.inventory, Some(bat));
	f.store.set_secondary_hand(f.inventory, Some(bat));
	f.store.set_primary_hand(f.inventory, Some(knife));
	assert_eq!(f.store.equip_holder(bat), Some(f.inventory));
	f.store.set_secondary_hand(f.inventory, None);
	assert_eq!(f.store.equip_holder(bat), None);
}

#[test]
fn removing_from_the_hands_reports_each_hand_cleared_and_nothing_for_an_item_in_none() {
	let mut f = Fixture::new();
	let (knife, bat) = (f.carry("T.Knife"), f.carry("T.Bat"));
	f.store.set_primary_hand(f.inventory, Some(knife));
	f.store.set_secondary_hand(f.inventory, Some(knife));
	let changes = f.store.remove_from_hands(f.inventory, knife);
	assert_eq!(
		changes,
		[
			HandChange {
				hand: Hand::Primary,
				now: None
			},
			HandChange {
				hand: Hand::Secondary,
				now: None
			}
		]
	);
	assert!(f.store.remove_from_hands(f.inventory, bat).is_empty());
}

#[test]
fn removing_a_held_item_from_the_inventory_releases_the_hand_and_reports_it() {
	let mut f = Fixture::new();
	let bat = f.carry("T.Bat");
	f.store.set_primary_hand(f.inventory, Some(bat));
	let changes = f.store.remove_and_release_hands(f.inventory, bat);
	assert_eq!(
		changes,
		[HandChange {
			hand: Hand::Primary,
			now: None
		}]
	);
	assert_eq!(f.store.primary_hand(f.inventory), None);
}

#[test]
fn removing_a_worn_item_from_the_inventory_leaves_it_worn() {
	let mut f = Fixture::new();
	let shoes = f.carry("T.Shoes");
	f.wear(SHOES, shoes);
	f.store.remove_and_release_hands(f.inventory, shoes);
	assert_eq!(f.store.worn_items(f.inventory), [shoes]);
	assert!(f.store.is_equipped(shoes) && f.store.is_worn_by_anyone(shoes));
}

// ledger: sim.clothing.wear.001
#[test]
fn the_worn_list_is_in_the_layering_order_not_the_order_of_wearing() {
	let mut f = Fixture::new();
	let (shoes, shirt, hat) = (f.carry("T.Shoes"), f.carry("T.Boots"), f.carry("T.Filler"));
	f.wear(SHOES, shoes);
	f.wear(SHIRT, shirt);
	f.wear(HAT, hat);
	let locations: Vec<&str> =
		f.store.worn_entries(f.inventory).iter().map(|worn| worn.location.as_str()).collect();
	assert_eq!(locations, [HAT, SHIRT, SHOES]);
}

#[test]
fn wearing_at_a_worn_location_replaces_the_item_and_returns_it() {
	let mut f = Fixture::new();
	let (shoes, boots) = (f.carry("T.Shoes"), f.carry("T.Boots"));
	f.wear(SHOES, shoes);
	assert_eq!(f.wear(SHOES, boots), [shoes]);
	assert_eq!(f.store.worn_items(f.inventory), [boots]);
}

#[test]
fn wearing_removes_exactly_the_items_whose_location_excludes_the_new_one() {
	let mut f = Fixture::new();
	let (hat, shirt, jacket) = (f.carry("T.Filler"), f.carry("T.Shoes"), f.carry("T.Boots"));
	f.wear(HAT, hat);
	f.wear(SHIRT, shirt);
	assert_eq!(f.wear(HOODED_JACKET, jacket), [hat]);
	assert_eq!(f.store.worn_items(f.inventory), [shirt, jacket]);
}

#[test]
fn taking_off_an_item_that_is_not_worn_does_nothing() {
	let mut f = Fixture::new();
	let (shoes, boots) = (f.carry("T.Shoes"), f.carry("T.Boots"));
	f.wear(SHOES, shoes);
	assert!(!f.store.remove_worn(f.inventory, boots));
	assert!(f.store.remove_worn(f.inventory, shoes));
	assert!(f.store.worn_items(f.inventory).is_empty());
	assert!(f.store.container(f.inventory).lists(shoes));
}

#[test]
fn clearing_the_worn_list_returns_what_was_worn() {
	let mut f = Fixture::new();
	let (hat, shoes) = (f.carry("T.Filler"), f.carry("T.Shoes"));
	f.wear(SHOES, shoes);
	f.wear(HAT, hat);
	assert_eq!(f.store.clear_worn(f.inventory), [hat, shoes]);
	assert!(f.store.worn_items(f.inventory).is_empty());
}

#[test]
fn a_replaced_item_that_no_longer_fits_is_dropped_and_one_with_room_stays() {
	let mut f = Fixture::new();
	let (shoes, boots) = (f.carry("T.Shoes"), f.make("T.Boots"));
	f.wear(SHOES, shoes);
	assert!(f.store.drop_what_has_no_room(f.inventory, &[shoes], SQUARE, DROP_TIME).is_empty());
	let filler = f.carry("T.Filler");
	f.store.item_mut(filler).set_actual_weight(60.0);
	let replaced = f.wear(SHOES, boots);
	assert_eq!(f.store.drop_what_has_no_room(f.inventory, &replaced, SQUARE, DROP_TIME), [shoes]);
	assert!(!f.store.container(f.inventory).lists(shoes));
	assert_eq!(f.store.floor_items(SQUARE).len(), 1);
	assert_eq!(f.store.floor_square_of(shoes), Some(SQUARE));
}

#[test]
fn an_item_dropped_from_the_hands_leaves_them_and_the_inventory_and_lies_inside_its_square() {
	let mut f = Fixture::new();
	let bat = f.carry("T.Bat");
	f.store.set_primary_hand(f.inventory, Some(bat));
	let drop = f.store.drop_from_hands(f.inventory, bat, SQUARE, DROP_TIME);
	assert_eq!(
		drop.hand_changes,
		[HandChange {
			hand: Hand::Primary,
			now: None
		}]
	);
	assert!(!f.store.container(f.inventory).lists(bat));
	let lying = f.store.floor_items(SQUARE);
	assert_eq!(lying.len(), 1);
	assert!((0.1..=0.9).contains(&lying[0].x) && (0.1..=0.9).contains(&lying[0].y));
}

#[test]
fn several_dropped_items_stack_on_one_square_in_the_order_dropped() {
	let mut f = Fixture::new();
	let (bat, knife) = (f.carry("T.Bat"), f.carry("T.Knife"));
	f.store.drop_from_hands(f.inventory, bat, SQUARE, DROP_TIME);
	f.store.drop_from_hands(f.inventory, knife, SQUARE, DROP_TIME);
	let order: Vec<ItemId> = f.store.floor_items(SQUARE).iter().map(|lying| lying.item).collect();
	assert_eq!(order, [bat, knife]);
}

#[test]
fn a_character_has_no_attached_list_until_one_is_made() {
	let mut f = Fixture::new();
	let axe = f.carry("T.Axe");
	f.store.set_attached(f.inventory, "Axe Back", axe);
	assert!(f.store.attached_entries(f.inventory).is_empty());
	f.store.init_attached(f.inventory, "Human");
	f.store.set_attached(f.inventory, "Axe Back", axe);
	assert_eq!(f.store.attached_at(f.inventory, "Axe Back"), Some(axe));
	assert!(f.store.container(f.inventory).lists(axe));
}

#[test]
fn removing_an_attached_item_keeps_its_slot_fields() {
	let mut f = Fixture::new();
	let axe = f.carry("T.Axe");
	f.store.init_attached(f.inventory, "Human");
	f.store.item_mut(axe).fields_mut().set_attached_slot(1);
	f.store.set_attached(f.inventory, "Axe Back", axe);
	assert!(f.store.remove_attached(f.inventory, axe));
	assert!(f.store.attached_entries(f.inventory).is_empty());
	assert_eq!(f.store.item(axe).fields().attached_slot(), 1);
}

#[test]
fn an_item_in_a_hotbar_slot_weighs_seven_tenths_unless_held() {
	let mut f = Fixture::new();
	let axe = f.carry("T.Axe");
	f.store.item_mut(axe).fields_mut().set_attached_slot(1);
	assert!((f.store.carried_weight(f.inventory) - 2.1).abs() < 1e-5);
	f.store.set_primary_hand(f.inventory, Some(axe));
	assert!((f.store.carried_weight(f.inventory) - 0.9).abs() < 1e-5);
}
