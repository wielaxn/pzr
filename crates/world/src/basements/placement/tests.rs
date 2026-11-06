//! Tests of basement placement on invented stamps and locations (spec map-extras.md B6).

use super::*;
use pz_data_maps::basements::StairDirection;

fn definition(name: &str, stair: (i32, i32), direction: StairDirection) -> BasementDefinition {
	BasementDefinition {
		name: name.to_owned(),
		width: 0,
		height: 0,
		stair_x: stair.0,
		stair_y: stair.1,
		stair_direction: direction,
	}
}

fn basement(
	name: &str,
	size: (i32, i32),
	stair: (i32, i32),
	direction: StairDirection,
	levels: i32,
) -> CatalogBasement {
	CatalogBasement {
		definition: definition(name, stair, direction),
		width: size.0,
		height: size.1,
		levels,
		highest_room_level: levels - 1,
	}
}

fn location(
	zone: (i32, i32, i32, i32),
	stair: (i32, i32),
	direction: StairDirection,
) -> SpawnLocation {
	SpawnLocation {
		x: zone.0,
		y: zone.1,
		z: 0,
		width: zone.2,
		height: zone.3,
		stair_x: zone.0 + stair.0,
		stair_y: zone.1 + stair.1,
		direction,
		access: Some("ba_a".to_owned()),
		choices: None,
	}
}

fn catalog() -> Catalog {
	let mut access = HashMap::new();
	let mut definition = definition("ba_a", (0, 2), StairDirection::North);
	definition.width = 1;
	definition.height = 2;
	access.insert("ba_a".to_owned(), CatalogAccess { definition });
	Catalog {
		basements: vec![
			basement("small_n", (4, 4), (1, 0), StairDirection::North, 1),
			basement("wide_n", (8, 4), (1, 0), StairDirection::North, 1),
			basement("small_w", (4, 4), (0, 1), StairDirection::West, 1),
			basement("tall_n", (4, 4), (1, 0), StairDirection::North, 6),
		],
		access,
		left_out: Vec::new(),
	}
}

const ANY_CELL: &dyn Fn((i32, i32)) -> bool = &|_| true;

fn names(choices: &[&CatalogBasement]) -> Vec<String> {
	choices.iter().map(|b| b.definition.name.clone()).collect()
}

#[test]
fn choices_have_the_locations_stair_direction_and_fit_inside_the_zone() {
	let catalog = catalog();
	let near = location((100, 100, 5, 5), (2, 1), StairDirection::North);
	assert_eq!(
		names(&choices_for(&near, &catalog, &[], ANY_CELL)),
		["small_n", "tall_n"],
		"wide_n is 8 across and the zone 5"
	);
	let west = location((100, 100, 5, 5), (1, 1), StairDirection::West);
	assert_eq!(choices_for(&west, &catalog, &[], ANY_CELL).len(), 1);
}

#[test]
fn a_basement_overlapping_an_earlier_one_on_a_shared_level_is_not_offered() {
	let catalog = catalog();
	let loc = location((100, 100, 12, 12), (2, 1), StairDirection::North);
	let first = basement_placement(&loc, &catalog.basements[0]).unwrap();
	assert_eq!((first.x, first.y, first.z), (101, 101, -1));
	let again = location((102, 100, 12, 12), (2, 1), StairDirection::North);
	let near = choices_for(&again, &catalog, std::slice::from_ref(&first), ANY_CELL);
	assert!(
		near.is_empty(),
		"every stamp reaches level -1 and the boxes meet"
	);
	let far = location((200, 100, 12, 12), (2, 1), StairDirection::North);
	assert_eq!(choices_for(&far, &catalog, &[first], ANY_CELL).len(), 3);
}

#[test]
fn the_level_ranges_include_both_ends_and_only_basements_count() {
	let catalog = catalog();
	let mut tall_at = location((100, 100, 1, 1), (0, 0), StairDirection::North);
	tall_at.choices = Some(vec!["tall_n".to_owned()]);
	let tall = basement_placement(&tall_at, &catalog.basements[3]).unwrap();
	assert_eq!(
		(tall.z, tall.x, tall.y),
		(-6, 99, 100),
		"a one-square location uses its corner"
	);
	for (level, offered) in [(-4, false), (-1, false), (0, false), (1, true), (2, true)] {
		let mut small_at = location((100, 100, 1, 1), (0, 0), StairDirection::North);
		small_at.z = level;
		small_at.choices = Some(vec!["small_n".to_owned()]);
		let found = choices_for(&small_at, &catalog, std::slice::from_ref(&tall), ANY_CELL);
		assert_eq!(!found.is_empty(), offered, "level {level}");
	}
	let access = Placement {
		name: "ba_a".into(),
		z: 0,
		..tall.clone()
	};
	let loc = location((100, 100, 12, 12), (2, 1), StairDirection::North);
	assert_eq!(choices_for(&loc, &catalog, &[access], ANY_CELL).len(), 3);
}

#[test]
fn named_choices_keep_their_order_and_repeats_and_skip_unknown_names() {
	let catalog = catalog();
	let mut loc = location((100, 100, 12, 12), (2, 1), StairDirection::North);
	loc.choices = Some(vec![
		"tall_n".into(),
		"nobody".into(),
		"small_n".into(),
		"tall_n".into(),
	]);
	assert_eq!(
		names(&choices_for(&loc, &catalog, &[], ANY_CELL)),
		["tall_n", "small_n", "tall_n"]
	);
	loc.choices = Some(vec!["small_w".into()]);
	assert!(
		choices_for(&loc, &catalog, &[], ANY_CELL).is_empty(),
		"wrong direction"
	);
}

#[test]
fn a_zone_one_square_wide_ignores_the_stair_offset_for_its_origin_but_not_for_the_checks() {
	let catalog = catalog();
	let loc = location((100, 100, 1, 9), (3, 1), StairDirection::North);
	let small = &catalog.basements[0];
	let placed = basement_placement(&loc, small).unwrap();
	assert_eq!(
		(placed.x, placed.y),
		(99, 100),
		"corner minus the definition's stair numbers"
	);
	let at_stair = stair_origin(&loc, &small.definition).unwrap();
	assert_eq!(at_stair, (102, 101), "the checks use the stair square");
}

#[test]
fn cells_outside_the_map_offer_nothing() {
	let catalog = catalog();
	let loc = location((100, 100, 12, 12), (2, 1), StairDirection::North);
	assert!(choices_for(&loc, &catalog, &[], &|_| false).is_empty());
}

#[test]
fn the_access_stamp_meets_the_placed_basements_stair_at_the_locations_level() {
	let catalog = catalog();
	let loc = location((100, 100, 12, 12), (2, 3), StairDirection::North);
	let chosen = &catalog.basements[0];
	let basement = basement_placement(&loc, chosen).unwrap();
	let placed = access_placement(&loc, &catalog, (&basement, chosen)).unwrap();
	assert_eq!(
		(placed.x, placed.y, placed.z, placed.width, placed.height),
		(102, 101, 0, 1, 2)
	);
	let mut unnamed = loc.clone();
	unnamed.access = Some("nothing".to_owned());
	assert_eq!(
		access_placement(&unnamed, &catalog, (&basement, chosen)),
		None
	);
	unnamed.access = None;
	assert_eq!(
		access_placement(&unnamed, &catalog, (&basement, chosen)),
		None
	);
}

#[test]
fn a_seed_text_gives_the_same_world_every_time_and_every_choice_is_drawn() {
	let catalog = catalog();
	let locations = [location((100, 100, 12, 12), (2, 1), StairDirection::North)];
	let mut counts: HashMap<String, u32> = HashMap::new();
	for n in 0..2000 {
		let seed = format!("seed{n}");
		let placed = place_world(&seed, &locations, &catalog, ANY_CELL);
		assert_eq!(placed, place_world(&seed, &locations, &catalog, ANY_CELL));
		*counts.entry(placed[0].name.clone()).or_default() += 1;
		assert_eq!(placed[1].name, "ba_a");
	}
	let wide = f64::from(counts["wide_n"]);
	assert!(
		(wide - 2000.0 / 3.0).abs() < 5.0 * (2000.0_f64 * 2.0 / 9.0).sqrt(),
		"{counts:?}"
	);
}

#[test]
fn a_location_without_choices_draws_nothing() {
	let catalog = catalog();
	let nowhere = location((100, 100, 2, 2), (0, 0), StairDirection::North);
	let loc = location((100, 100, 12, 12), (2, 1), StairDirection::North);
	let with_blank = place_world("x", &[nowhere, loc.clone()], &catalog, ANY_CELL);
	assert_eq!(with_blank, place_world("x", &[loc], &catalog, ANY_CELL));
}

#[test]
fn huge_numbers_do_not_panic() {
	let catalog = catalog();
	let mut loc = location(
		(i32::MAX - 3, i32::MIN + 3, 40, 40),
		(0, 0),
		StairDirection::North,
	);
	loc.z = i32::MIN;
	loc.stair_x = i32::MIN;
	let _ = place_world("x", &[loc], &catalog, ANY_CELL);
}
