//! Fluid container rules checked on small invented fluid books. Expected values are the spec's own examples
//! (spec/sim/items-containers.md L2 to L8); the oracle cases run in `tests/sim_cases`.

use pz_data_items::fluids::BlendFilter;

use super::{FluidBook, FluidContainer, FluidId, FluidInfo, can_transfer, transfer};
use crate::logic::quirks::Quirks;

const WATER: usize = 0;
const BLOOD: usize = 1;
const PETROL: usize = 2;
const BEER: usize = 3;
const CATEGORY_BEVERAGE: usize = 0;
const CATEGORY_FUEL: usize = 9;

fn info(
	name: &str,
	categories: &[usize],
	whitelist: Option<BlendFilter>,
) -> FluidInfo {
	FluidInfo {
		name: name.to_owned(),
		categories: categories.to_vec(),
		whitelist,
		blacklist: None,
		colour: [0.5, 0.25, 0.0],
		properties: [0.0; 14],
		poison_level: 0,
		has_properties: false,
	}
}

fn only_categories(categories: &[usize]) -> Option<BlendFilter> {
	Some(BlendFilter {
		categories: categories.to_vec(),
		..BlendFilter::default()
	})
}

/// Water and Beer take any beverage, Petrol only fuel, Blood has an empty whitelist.
fn book() -> FluidBook {
	FluidBook::from_infos(vec![
		info("Water", &[CATEGORY_BEVERAGE], None),
		info("Blood", &[], Some(BlendFilter::default())),
		info("Petrol", &[CATEGORY_FUEL], only_categories(&[CATEGORY_FUEL])),
		info("Beer", &[CATEGORY_BEVERAGE], only_categories(&[CATEGORY_BEVERAGE])),
	])
}

fn id(
	book: &FluidBook,
	index: usize,
) -> FluidId {
	book.find(["Water", "Blood", "Petrol", "Beer"][index]).expect("the test book has the fluid")
}

fn container_with(
	capacity: f32,
	quirks: Quirks,
) -> FluidContainer {
	let mut container = FluidContainer::new(quirks);
	container.set_capacity(capacity);
	container
}

#[test]
fn adding_is_limited_to_the_room_left_and_ignores_zero_and_negative_amounts() {
	let book = book();
	let water = id(&book, WATER);
	let mut tank = container_with(1.0, Quirks::default());
	tank.add_fluid(&book, water, -1.0);
	assert!(tank.is_empty());
	tank.add_fluid(&book, water, 0.7);
	tank.add_fluid(&book, water, 0.7);
	assert_eq!(tank.amount(), 1.0);
	assert!(tank.is_full());
	assert_eq!(tank.free_capacity(), 0.0);
}

#[test]
fn removing_takes_every_fluid_in_proportion_to_its_share() {
	let book = book();
	let (water, beer) = (id(&book, WATER), id(&book, BEER));
	let mut tank = container_with(2.0, Quirks::default());
	tank.add_fluid(&book, water, 0.5);
	tank.add_fluid(&book, beer, 0.5);
	tank.amount();
	tank.remove_fluid(0.5);
	assert_eq!(tank.specific_fluid_amount(water), 0.25);
	assert_eq!(tank.specific_fluid_amount(beer), 0.25);
}

#[test]
fn blood_blends_with_water_but_not_beer_or_petrol_and_petrol_only_with_itself() {
	let book = book();
	let quirks = Quirks::default();
	let mut blood_tank = container_with(2.0, quirks);
	blood_tank.add_fluid(&book, id(&book, BLOOD), 0.5);
	assert!(blood_tank.can_add_fluid(&book, id(&book, WATER)));
	assert!(!blood_tank.can_add_fluid(&book, id(&book, BEER)));
	assert!(!blood_tank.can_add_fluid(&book, id(&book, PETROL)));
	let mut petrol_tank = container_with(2.0, quirks);
	petrol_tank.add_fluid(&book, id(&book, PETROL), 0.5);
	assert!(petrol_tank.can_add_fluid(&book, id(&book, PETROL)));
	assert!(!petrol_tank.can_add_fluid(&book, id(&book, WATER)));
}

#[test]
fn with_quirk_q085_off_an_empty_whitelist_allows_nothing_but_the_fluid_itself() {
	let book = book();
	let quirks = Quirks {
		empty_blend_list_allows_everything: false,
		..Quirks::default()
	};
	let mut tank = container_with(2.0, quirks);
	tank.add_fluid(&book, id(&book, BLOOD), 0.5);
	assert!(!tank.can_add_fluid(&book, id(&book, WATER)));
	assert!(tank.can_add_fluid(&book, id(&book, BLOOD)));
}

#[test]
fn shrinking_q083_cuts_only_after_a_read_and_by_the_old_capacity() {
	let book = book();
	let water = id(&book, WATER);
	let mut read_first = container_with(1.0, Quirks::default());
	read_first.add_fluid(&book, water, 0.8);
	read_first.amount();
	read_first.set_capacity(0.5);
	assert_eq!(read_first.specific_fluid_amount(water), 0.4_f32);

	let mut not_read = container_with(1.0, Quirks::default());
	not_read.add_fluid(&book, water, 0.8);
	not_read.set_capacity(0.5);
	assert_eq!(not_read.entries()[0].amount, 0.8_f32);
}

#[test]
fn shrinking_with_quirk_q083_off_always_fits_the_contents_to_the_new_capacity() {
	let book = book();
	let water = id(&book, WATER);
	let quirks = Quirks {
		fluid_shrink_depends_on_last_read: false,
		..Quirks::default()
	};
	let mut tank = container_with(1.0, quirks);
	tank.add_fluid(&book, water, 0.8);
	tank.set_capacity(0.5);
	assert_eq!(tank.specific_fluid_amount(water), 0.5);
}

#[test]
fn a_total_just_below_capacity_reads_as_full_unless_quirk_q086_is_off() {
	let book = book();
	let water = id(&book, WATER);
	let mut faithful = container_with(1.0, Quirks::default());
	faithful.add_fluid(&book, water, 0.9995);
	assert_eq!(faithful.amount(), 1.0);
	assert_eq!(faithful.specific_fluid_amount(water), 0.9995);

	let quirks = Quirks {
		fluid_amount_snaps_to_capacity: false,
		..Quirks::default()
	};
	let mut exact = container_with(1.0, quirks);
	exact.add_fluid(&book, water, 0.9995);
	assert_eq!(exact.amount(), 0.9995);
}

#[test]
fn transfer_moves_the_smallest_of_the_amount_asked_the_source_and_the_room() {
	let book = book();
	let water = id(&book, WATER);
	let mut source = container_with(1.0, Quirks::default());
	let mut target = container_with(1.0, Quirks::default());
	source.add_fluid(&book, water, 0.5);
	assert!(can_transfer(&book, &mut source, &mut target));
	transfer(&book, &mut source, &mut target, 0.3);
	assert_eq!(source.amount(), 0.5_f32 - 0.3_f32);
	assert_eq!(target.amount(), 0.3);
	transfer(&book, &mut source, &mut target, 5.0);
	assert!(source.is_empty());
	assert_eq!(target.amount(), 0.5);
	assert!(!can_transfer(&book, &mut source, &mut target));
}
