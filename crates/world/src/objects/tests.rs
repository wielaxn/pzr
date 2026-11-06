//! Object creation rules (spec map-files.md O2 to O14) on invented sprites.

use std::collections::HashMap;

use super::*;
use pz_data_maps::testing::two_folders;
use pz_data_tiles::{Sprite, flag_index, object_type_index};

/// An invented sprite: name, id, object type, flags, properties.
fn sprite(
	name: &str,
	id: i32,
	kind: Option<&str>,
	flags: &[&str],
	props: &[(&str, &str)],
) -> (String, Sprite) {
	let mut s = Sprite {
		name: Some(name.to_owned()),
		id,
		object_type: kind.map(|k| object_type_index(k).expect("a test object type")),
		..Sprite::default()
	};
	s.flags = flags
		.iter()
		.map(|f| flag_index(f).expect("a test flag"))
		.collect();
	s.properties = props
		.iter()
		.map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
		.collect();
	(name.to_owned(), s)
}

fn sprites() -> TileSprites {
	let table: HashMap<String, Sprite> = [
		sprite("floor_0", 1, None, &["solidfloor", "diamondFloor"], &[]),
		sprite("floor_1", 2, None, &["solidfloor", "diamondFloor"], &[]),
		sprite(
			"floor_2",
			3,
			None,
			&["solidfloor", "diamondFloor", "EntityScript"],
			&[],
		),
		sprite("blends_natural_0", 4, None, &["solidfloor"], &[]),
		sprite("wall_0", 10, Some("wall"), &["cutW"], &[]),
		sprite("wall_1", 11, Some("wall"), &["cutN"], &[]),
		sprite("door_0", 20, Some("doorW"), &["doorW"], &[]),
		sprite("frame_0", 30, Some("windowFW"), &["WindowW"], &[]),
		sprite(
			"win_0",
			40,
			None,
			&["windowN", "cutW"],
			&[("SmashedTileOffset", "2"), ("OpenTileOffset", "1")],
		),
		sprite("win_1", 41, None, &[], &[]),
		sprite("win_2", 42, None, &[], &[]),
		sprite("curtain_0", 50, Some("curtainN"), &[], &[]),
		sprite("curtain_4", 54, Some("curtainN"), &[], &[]),
		sprite("curtain_5", 55, Some("curtainN"), &[], &[]),
		sprite("overlay_0", 60, None, &["WallOverlay", "attachedN"], &[]),
		sprite("overlay_1", 61, None, &["WallOverlay"], &[]),
		sprite("rug_0", 70, None, &["FloorOverlay"], &[]),
		sprite("vegetation_trees_0", 80, Some("tree"), &[], &[]),
		sprite("e_tree_0", 81, Some("tree"), &[], &[]),
		sprite(
			"fridge_0",
			90,
			None,
			&["container"],
			&[("container", "fridge"), ("Freezer", "")],
		),
		sprite(
			"bush_0",
			91,
			None,
			&["container"],
			&[("container", "fruitbusha")],
		),
		sprite(
			"oven_0",
			92,
			None,
			&["container"],
			&[("container", "stove")],
		),
		sprite("tv_0", 93, None, &[], &[("signal", "tv")]),
		sprite("pole_0", 94, None, &[], &[("signal", "other")]),
		sprite(
			"table_0",
			100,
			None,
			&[],
			&[("StackReplaceTileOffset", "5")],
		),
		sprite("table_5", 105, None, &[], &[]),
		sprite("plain_window_0", 110, None, &["windowW"], &[]),
		sprite("counter_0", 120, None, &[], &[("CountertopAttach", "")]),
		sprite("counter_top_0", 121, None, &[], &[("Countertop", "")]),
	]
	.into_iter()
	.collect();
	TileSprites::new(table)
}

/// Places tiles on a fresh square, then O14; returns (shown sprite, kind, tile, attached, special) per object.
/// One placed object as the tests read it: shown sprite, kind, tile, attached sprites, special.
type Placed = (String, &'static str, String, Vec<String>, bool);

fn place(sprites: &mut TileSprites, tiles: &[&str]) -> Vec<Placed> {
	let mut square = SquareObjects::default();
	for tile in tiles {
		let key = sprites.key(tile).expect("a test sprite");
		square.place_tile(sprites, key);
	}
	square.apply_stack_replacements(sprites);
	square
		.objects
		.iter()
		.map(|o| {
			let name = |k| sprites.name(k).to_owned();
			(
				name(o.visible_sprite()),
				o.kind.lua_name(),
				name(o.tile),
				o.attached.iter().map(|&a| name(a)).collect(),
				o.special,
			)
		})
		.collect()
}

fn shown(placed: &[Placed]) -> Vec<&str> {
	placed.iter().map(|p| p.0.as_str()).collect()
}

#[test]
fn a_diamond_floor_on_a_diamond_floor_replaces_its_sprite_unless_it_is_an_entity() {
	let mut s = sprites();
	let placed = place(&mut s, &["floor_0", "rug_0", "floor_1"]);
	assert_eq!(placed.len(), 1);
	assert_eq!(
		(placed[0].0.as_str(), placed[0].2.as_str()),
		("floor_1", "floor_0")
	);
	assert!(
		placed[0].3.is_empty(),
		"the replaced floor loses its attachments"
	);
	let placed = place(&mut s, &["floor_2", "floor_1"]);
	assert_eq!(shown(&placed), ["floor_1"]);
	assert_eq!(placed[0].2, "floor_1");
}

#[test]
fn walls_go_before_the_last_door_and_only_objects_at_the_end_are_special() {
	let mut s = sprites();
	let placed = place(&mut s, &["door_0", "wall_0"]);
	assert_eq!(shown(&placed), ["wall_0", "door_0"]);
	assert_eq!((placed[1].1, placed[1].4), ("Door", true));
	assert!(!placed[0].4);
}

#[test]
fn a_window_frame_attaches_to_a_wall_cut_on_its_side_or_stands_alone() {
	let mut s = sprites();
	let placed = place(&mut s, &["wall_0", "frame_0"]);
	assert_eq!(placed[0].3, ["frame_0"]);
	let placed = place(&mut s, &["wall_1", "frame_0"]);
	assert_eq!(placed[1].1, "IsoWindowFrame");
}

#[test]
fn a_smashed_window_tile_makes_the_intact_window_and_changes_the_definitions_for_later_squares() {
	let mut s = sprites();
	let placed = place(&mut s, &["win_2"]);
	assert_eq!(
		(placed[0].0.as_str(), placed[0].1, placed[0].4),
		("win_2", "Window", true)
	);
	let window = s.key("win_0").unwrap();
	let rule = s.rule;
	assert!(
		s.has(window, rule.cut_n) && !s.has(window, rule.cut_w),
		"a north window is cut north only"
	);
	for other in ["win_1", "win_2"] {
		let key = s.key(other).unwrap();
		assert!(s.has(key, rule.window_n) && s.property(key, "SmashedTileOffset") == Some("2"));
	}
	let later = place(&mut s, &["win_0", "overlay_0"]);
	assert_eq!(
		later[0].3,
		["overlay_0"],
		"the overlay finds the window by its new north cut"
	);
}

#[test]
fn wall_overlays_need_a_host_and_floor_overlays_need_a_floor() {
	let mut s = sprites();
	assert_eq!(place(&mut s, &["wall_0", "overlay_1"])[0].3, ["overlay_1"]);
	let alone = place(&mut s, &["overlay_1"]);
	assert_eq!((alone.len(), alone[0].1), (1, "IsoObject"));
	assert!(place(&mut s, &["rug_0"]).is_empty());
}

#[test]
fn closed_curtains_show_the_open_sprite_and_keep_their_tile() {
	let mut s = sprites();
	let placed = place(&mut s, &["curtain_0", "curtain_5"]);
	assert_eq!(shown(&placed), ["curtain_4", "curtain_5"]);
	assert_eq!(placed[0].2, "curtain_0");
}

#[test]
fn vegetation_trees_need_a_natural_floor_and_a_tree_replaces_an_earlier_tree() {
	let mut s = sprites();
	assert_eq!(
		shown(&place(&mut s, &["floor_0", "vegetation_trees_0"])),
		["floor_0"]
	);
	let placed = place(
		&mut s,
		&["blends_natural_0", "vegetation_trees_0", "e_tree_0"],
	);
	assert_eq!(shown(&placed), ["blends_natural_0", "e_tree_0"]);
	assert_eq!(placed[1].1, "Tree");
}

#[test]
fn containers_come_from_the_container_property_and_the_freezer() {
	let mut s = sprites();
	let mut square = SquareObjects::default();
	for tile in ["fridge_0", "bush_0", "oven_0", "tv_0", "pole_0"] {
		let key = s.key(tile).unwrap();
		square.place_tile(&mut s, key);
	}
	let found: Vec<(&str, Vec<String>)> = square
		.objects
		.iter()
		.map(|o| (o.kind.lua_name(), o.containers.clone()))
		.collect();
	assert_eq!(
		found,
		[
			("IsoObject", vec!["fridge".to_owned(), "freezer".to_owned()]),
			("IsoObject", vec![]),
			("Stove", vec!["stove".to_owned()]),
			("Television", vec![]),
		]
	);
}

#[test]
fn stack_replacement_takes_the_sprite_that_many_ids_further() {
	let mut s = sprites();
	let placed = place(&mut s, &["table_0"]);
	assert_eq!(
		(placed[0].0.as_str(), placed[0].2.as_str()),
		("table_5", "table_0")
	);
}

#[test]
fn a_window_placed_after_a_door_stays_after_it_because_placement_reads_the_definitions() {
	let mut s = sprites();
	let placed = place(&mut s, &["door_0", "plain_window_0"]);
	assert_eq!(shown(&placed), ["door_0", "plain_window_0"]);
	// The window now has cutW, yet a second window still goes after the door.
	let placed = place(&mut s, &["door_0", "plain_window_0"]);
	assert_eq!(shown(&placed), ["door_0", "plain_window_0"]);
}

#[test]
fn a_countertop_attaches_to_the_last_counter_or_becomes_a_plain_object() {
	let mut s = sprites();
	let placed = place(&mut s, &["counter_0", "counter_top_0"]);
	assert_eq!(placed.len(), 1);
	assert_eq!(placed[0].3, ["counter_top_0"]);
	let alone = place(&mut s, &["counter_top_0"]);
	assert_eq!((alone[0].1, alone[0].3.len()), ("IsoObject", 0));
}

#[test]
fn the_highest_folder_gives_the_columns_it_has_tiles_for() {
	let grid = two_folders();
	let tiles = chunk_tiles(&grid, (4 * 32 + 25, 28 * 32 + 25));
	let squares: Vec<((i32, u8, u8), Vec<String>)> = tiles.squares.into_iter().collect();
	assert_eq!(
		squares,
		[
			((0, 0, 0), vec!["floor_a".to_owned()]),
			((0, 0, 1), vec!["floor_b".to_owned()])
		],
		"column 0,0 is the high folder's at every level"
	);
}
