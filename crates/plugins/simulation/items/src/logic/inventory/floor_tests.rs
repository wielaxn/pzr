//! World item objects (spec `sim/world-containers.md` WC14 to WC17, WC23): the place, the drop time, the zero-offset replacement, the turn an item gets,
//! the order of the world object list and the flags.

use pz_data_items::items::ItemLoad;

use super::{FloorPlacement, FloorSpecial, FloorSquare, ItemId, ItemStore, NO_DROP_TIME};
use crate::logic::quirks::Quirks;
use crate::logic::test_support::one;

const SQUARE: FloorSquare = FloorSquare {
	x: 10,
	y: 20,
	z: 0,
};
const OTHER_SQUARE: FloorSquare = FloorSquare {
	x: 11,
	y: 20,
	z: 0,
};
/// How many items the draws are looked at over.
const DRAWS: usize = 300;

fn scripts() -> ItemLoad {
	one(
		"module T { item Nails { ItemType = base:normal, Weight = 0.1, } item Generator { ItemType = base:normal, Weight = 40.0, } }",
	)
}

struct Fixture {
	load: ItemLoad,
	store: ItemStore,
}

impl Fixture {
	fn new() -> Fixture {
		Fixture {
			load: scripts(),
			store: ItemStore::new(Quirks::default()),
		}
	}

	fn item(&mut self) -> ItemId {
		let script = self.load.catalog.get("T.Nails").expect("test item exists");
		self.store.create_item(script, &self.load.catalog)
	}
}

#[test]
fn an_item_is_put_where_the_call_says_with_the_time_it_was_made() {
	let mut f = Fixture::new();
	let nails = f.item();
	f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.4, 0.5, 0.25, 36.5));
	let lying = f.store.floor_object(nails).expect("the item lies there");
	assert_eq!((lying.x, lying.y, lying.z, lying.drop_time), (0.4, 0.5, 0.25, 36.5));
	assert_eq!(lying.special, FloorSpecial::Plain);
	assert!(!lying.ignore_removal && !lying.extended_placement);
	assert_eq!(f.store.floor_square_of(nails), Some(SQUARE));
}

#[test]
fn an_offset_of_exactly_zero_is_drawn_in_thousandths_below_one() {
	let mut f = Fixture::new();
	let (mut seen_x, mut seen_y) = (Vec::new(), Vec::new());
	for _ in 0..DRAWS {
		let nails = f.item();
		f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.0, 0.0, 0.0, NO_DROP_TIME));
		let lying = f.store.floor_object(nails).unwrap();
		seen_x.push(lying.x);
		seen_y.push(lying.y);
	}
	for seen in [seen_x, seen_y] {
		assert!(seen.iter().all(|offset| (0.0..1.0).contains(offset)));
		assert!(
			seen.iter().all(|offset| ((offset * 1000.0).round() - offset * 1000.0).abs() < 1e-3),
			"whole thousandths"
		);
		assert!(
			seen.iter().any(|offset| *offset > 0.9) && seen.iter().any(|offset| *offset < 0.1),
			"spread over the square"
		);
	}
}

#[test]
fn a_height_of_zero_is_kept_and_only_x_and_y_are_replaced() {
	let mut f = Fixture::new();
	let nails = f.item();
	f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.0, 0.5, 0.0, 1.0));
	let lying = f.store.floor_object(nails).unwrap();
	assert_eq!((lying.y, lying.z), (0.5, 0.0));
}

#[test]
fn an_item_without_a_turn_gets_a_whole_number_of_degrees_and_one_with_a_turn_keeps_it() {
	let mut f = Fixture::new();
	let mut turns = Vec::new();
	for _ in 0..DRAWS {
		let nails = f.item();
		assert_eq!(f.store.item(nails).fields().world_z_rotation(), None);
		f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
		turns.push(f.store.item(nails).fields().world_z_rotation().expect("a turn was drawn"));
	}
	assert!(turns.iter().all(|turn| (0..360).contains(turn)));
	assert!(
		turns.iter().any(|turn| *turn > 270) && turns.iter().any(|turn| *turn < 90),
		"spread over the circle"
	);
	let turned = f.item();
	f.store.item_mut(turned).fields_mut().set_world_z_rotation(90);
	f.store.place_on_floor_with(SQUARE, turned, FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
	assert_eq!(f.store.item(turned).fields().world_z_rotation(), Some(90));
}

#[test]
fn the_world_object_list_keeps_the_order_the_items_were_added_in_and_a_moved_item_goes_last() {
	let mut f = Fixture::new();
	let items: Vec<ItemId> = (0..3).map(|_| f.item()).collect();
	for (at, &item) in items.iter().enumerate() {
		f.store.place_on_floor_with(
			SQUARE,
			item,
			FloorPlacement::at(0.1 + at as f32 / 10.0, 0.5, 0.0, 0.0),
		);
	}
	let order = |f: &Fixture, square| {
		f.store.floor_items(square).iter().map(|lying| lying.item).collect::<Vec<_>>()
	};
	assert_eq!(order(&f, SQUARE), items);
	f.store.place_on_floor_with(OTHER_SQUARE, items[0], FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
	assert_eq!(order(&f, SQUARE), [items[1], items[2]]);
	assert_eq!(order(&f, OTHER_SQUARE), [items[0]]);
}

#[test]
fn an_item_put_on_a_floor_leaves_its_container() {
	let mut f = Fixture::new();
	let crate_ = f.store.add_free_container();
	let nails = f.item();
	f.store.add_item(crate_, nails);
	f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
	assert!(f.store.container(crate_).items().is_empty());
	assert_eq!(f.store.item(nails).container(), None);
}

#[test]
fn the_two_flags_are_set_on_the_object_and_do_nothing_for_an_item_on_no_floor() {
	let mut f = Fixture::new();
	let nails = f.item();
	f.store.set_ignore_removal(nails, true);
	assert!(f.store.floor_object(nails).is_none());
	f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
	f.store.set_ignore_removal(nails, true);
	f.store.set_extended_placement(nails, true);
	let lying = f.store.floor_object(nails).unwrap();
	assert!(lying.ignore_removal && lying.extended_placement);
	f.store.place_on_floor_with(SQUARE, nails, FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
	assert!(
		!f.store.floor_object(nails).unwrap().ignore_removal,
		"a new object starts with the flags clear"
	);
}

#[test]
fn a_generator_lying_on_a_square_is_found_there_and_nowhere_else() {
	let mut f = Fixture::new();
	let generator = f.item();
	let plain = f.item();
	f.store.place_on_floor_with(
		SQUARE,
		generator,
		FloorPlacement {
			special: FloorSpecial::Generator,
			..FloorPlacement::at(0.5, 0.5, 0.0, 0.0)
		},
	);
	f.store.place_on_floor_with(OTHER_SQUARE, plain, FloorPlacement::at(0.5, 0.5, 0.0, 0.0));
	assert_eq!(f.store.generator_on(SQUARE), Some(generator));
	assert_eq!(f.store.generator_on(OTHER_SQUARE), None);
	assert!(f.store.remove_from_floor(generator));
	assert_eq!(f.store.generator_on(SQUARE), None);
}

#[test]
fn a_drop_without_a_place_lies_inside_the_square_away_from_its_edges() {
	let mut f = Fixture::new();
	for _ in 0..DRAWS {
		let nails = f.item();
		f.store.place_on_floor(SQUARE, nails, 5.0);
		let lying = f.store.floor_object(nails).unwrap();
		assert!((0.1..=0.9).contains(&lying.x) && (0.1..=0.9).contains(&lying.y));
		assert_eq!(lying.drop_time, 5.0);
	}
}
