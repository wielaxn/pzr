use super::*;

fn tables() -> SpecTables {
	SpecTables::built_in().expect("the spec tables parse")
}

#[test]
fn soil_class_is_the_table_entry_of_the_moisture_and_mineral_tenths() {
	let tables = tables();
	assert_eq!(tables.soil_class(0.0, 0.0), 0);
	assert_eq!(tables.soil_class(0.55, 0.25), 7); // row 5, column 2
	assert_eq!(tables.soil_class(0.45, 0.55), 5); // row 4, column 5
	assert_eq!(tables.soil_class(0.95, 0.95), 9);
}

#[test]
fn a_moisture_of_one_or_more_uses_the_last_row() {
	let tables = tables();
	assert_eq!(tables.soil_class(1.0, 0.0), 6);
	assert_eq!(tables.soil_class(1.5, 0.0), 6);
	assert_eq!(tables.soil_class(0.0, 1.0), 3);
	assert_eq!(
		tables.soil_class(f32::NAN, f32::NAN),
		0,
		"nothing to fail on"
	);
}

#[test]
fn growth_chances_follow_the_noise_value() {
	let tables = tables();
	assert_eq!(
		tables.chances_at(54),
		GrowthChances {
			tree: 1,
			bush: 13,
			plant: 7
		}
	);
	assert_eq!(
		tables.chances_at(49),
		GrowthChances {
			tree: 0,
			bush: 3,
			plant: 7
		}
	);
	assert_eq!(tables.chances_at(0), GrowthChances::default());
}

#[test]
fn a_noise_value_outside_the_table_grows_nothing() {
	let tables = tables();
	assert_eq!(tables.chances_at(100), GrowthChances::default());
	assert_eq!(tables.chances_at(-1), GrowthChances::default());
	assert_eq!(tables.chances_at(i32::MAX), GrowthChances::default());
}

#[test]
fn choice_lists_hold_kind_numbers_one_below_the_listed_numbers() {
	let tables = tables();
	// Soil class 0 trees, listed as 2, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5.
	assert_eq!(
		tables.choice_list(Category::Tree, 0),
		[1, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4]
	);
}

#[test]
fn every_soil_class_has_a_list_of_each_category() {
	let tables = tables();
	for soil in 0..SOIL_CLASSES as u8 {
		for category in [Category::Tree, Category::Bush, Category::Plant] {
			assert!(!tables.choice_list(category, soil).is_empty());
		}
	}
	assert!(tables.choice_list(Category::Grass, 0).is_empty());
	assert!(
		tables
			.choice_list(Category::Tree, SOIL_CLASSES as u8)
			.is_empty()
	);
}

#[test]
fn the_permutation_is_perlins() {
	let permutation = read_permutation(PERMUTATION_TSV).unwrap();
	assert_eq!(permutation[..4], [151, 160, 137, 91]);
	assert_eq!(permutation[253..], [61, 156, 180]);
	let mut sorted = permutation.to_vec();
	sorted.sort_unstable();
	assert!(
		sorted
			.iter()
			.enumerate()
			.all(|(index, &value)| usize::from(value) == index)
	);
}

#[test]
fn malformed_tables_are_refused_without_a_panic() {
	let header = "a\tb\n";
	assert!(read_permutation(&format!("{header}0\t5\n1\t300\n")).is_err());
	assert!(
		read_permutation(&format!("{header}0\t5\n")).is_err(),
		"too short"
	);
	assert!(
		read_permutation(&format!("{header}1\t5\n")).is_err(),
		"out of order"
	);
	assert!(read_soil(&format!("{header}0\t0\t0\n")).is_err());
	assert!(read_soil(&format!("{header}0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t99\n")).is_err());
	assert!(
		read_chances(&format!("{header}0\t1\t2\t3\n")).is_err(),
		"too short"
	);
	assert!(
		read_chances(&format!("{header}5\t1\t2\t3\n")).is_err(),
		"out of order"
	);
	assert!(
		read_chances(&format!("{header}0\t1\t2\n")).is_err(),
		"column missing"
	);
	assert!(
		read_lists(&format!("{header}tree\t0\t0\t2\n"), Category::Tree).is_err(),
		"other classes empty"
	);
	assert!(
		read_lists(&format!("{header}tree\t0\t1\t2\n"), Category::Tree).is_err(),
		"slot gap"
	);
	assert!(read_lists(&format!("{header}tree\t99\t0\t2\n"), Category::Tree).is_err());
	assert!(
		read_lists(&format!("{header}tree\t0\t0\t0\n"), Category::Tree).is_err(),
		"kind 0 is listed from 1"
	);
	assert!(read_noise_layers(&format!("{header}square\t0\t999\t0.5\t3\n")).is_err());
	assert!(read_noise_layers(&format!("{header}square\t0\t16\tfast\t3\n")).is_err());
}

#[test]
fn noise_layers_keep_their_order_and_the_missing_noise_is_empty() {
	let text = "h\nsquare\t0\t16\t0.5\t3\nsquare\t1\t32\t2\t5\nother\t0\t1\t1\t1\n";
	let layers = read_noise_layers(text).unwrap();
	assert_eq!(layers.get("square").len(), 2);
	assert_eq!(
		layers.get("square")[1],
		NoiseLayer {
			seed: 32,
			frequency: 2.0,
			weight: 5.0
		}
	);
	assert!(layers.get("kudzu").is_empty());
}
