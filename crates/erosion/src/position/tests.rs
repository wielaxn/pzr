use super::*;
use crate::draw_table::DrawTable;

fn tables() -> ErosionTables {
	ErosionTables::new(DrawTable::uniform(0)).expect("the spec tables parse")
}

#[test]
fn a_pick_scales_the_draw_to_the_options() {
	assert_eq!(pick(13, 101), 13);
	assert_eq!(pick(0, 5), 0);
	assert_eq!(pick(99, 4), 3);
	assert_eq!(pick(50, 4), 2);
	assert_eq!(pick(99, 1), 0);
}

#[test]
fn a_pick_never_leaves_the_options() {
	for draw in 0..=255u8 {
		for options in 1..=30 {
			assert!(pick(draw, options) < options);
		}
	}
	assert_eq!(pick(50, 0), 0, "no options, no failure");
}

#[test]
fn the_magic_number_is_the_draw_over_100_except_where_the_float_product_falls_one_short() {
	assert_eq!(magic_number(0), 0.0);
	assert_eq!(magic_number(13), 0.13);
	assert_eq!(magic_number(99), 0.99);
	// 0.53f32 * 100f32 is 52.999996, which cuts to 52.
	assert_eq!(magic_number(53), 0.52);
	assert_eq!(magic_number(59), 0.58);
}

#[test]
fn the_noise_of_a_square_matches_the_game() {
	let noise = tables().square_noise(10657, 9344);
	assert_eq!(noise.value, 38);
	assert_eq!(noise.float, 0.382_806_63);
}

#[test]
fn the_soil_of_a_chunk_matches_the_game() {
	let soil = tables().chunk_soil(1332, 1168);
	assert_eq!(soil.class, 7);
	assert_eq!(soil.moisture, 0.582_476_6);
	assert_eq!(soil.minerals, 0.208_325_19);
}

#[test]
fn the_soil_of_a_square_is_the_soil_of_its_chunk() {
	let tables = tables();
	// Squares 10656 to 10663 and 9344 to 9351 are chunk (1332, 1168).
	for (x, y) in [(10656, 9344), (10663, 9351), (10660, 9347)] {
		assert_eq!(tables.soil_class_at(x, y), 7);
	}
	assert_eq!(
		tables.soil_class_at(10656, 9344),
		tables.chunk_soil(1332, 1168).class
	);
}

#[test]
fn the_draw_number_comes_from_the_draw_table() {
	let tables = ErosionTables::new(DrawTable::from_fn(|x, y| ((x + y) % 100) as u8)).unwrap();
	assert_eq!(tables.draw_number(10, 20), 30);
	assert_eq!(tables.draw_number(100, 110), 30);
}

#[test]
fn a_bad_draw_table_file_stops_loading() {
	let error = ErosionTables::load(std::path::Path::new("no/such/draw-table.bin")).unwrap_err();
	assert!(error.to_string().contains("erosion_prepare"));
}
