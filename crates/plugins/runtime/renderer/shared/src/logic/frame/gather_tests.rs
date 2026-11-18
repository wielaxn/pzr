//! The partition of a picture's squares into plain lists and squares the cut-away rules touch.

use std::path::Path;

use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};

use super::*;
use crate::frame::{area_of_window, keep_cuts_in_reach};
use crate::projection::FollowedPosition;
use crate::scene::Facing;
use crate::view::{Lighting, ViewDescription};
use crate::world::cutaway::{
	BuildingRect, CutFlags, SquareFacts, SquareMap, WallPieces, select_cuts,
};
use crate::world::{
	DrawPass, Edge, ModelledSight, ObjectRole, Opening, RenderTables, SquareFactsCache,
	build_square_map,
};

fn object(
	shown: &str,
	role: ObjectRole,
) -> ObjectSprites {
	ObjectSprites {
		shown: shown.to_owned(),
		attached: Vec::new(),
		lamp_overlay: None,
		lift_units: 0,
		kind: None,
		pass: DrawPass::Ordinary,
		role,
		is_tree: false,
		near_fade: false,
		grid_offset: None,
		door_open: false,
		roof_overhang: false,
		ambient_lit: false,
		source_index: None,
	}
}

/// One object of every role the cut-away rules tell apart, on a square.
fn objects_of_every_role() -> Vec<ObjectSprites> {
	let wall = |north, west, opening| ObjectRole::Wall {
		north,
		west,
		drawn_whole: false,
		opening,
	};
	vec![
		object("floors_01_1", ObjectRole::Floor),
		object("walls_01_1", wall(true, false, None)),
		object("walls_01_2", wall(false, true, None)),
		object("walls_01_3", wall(true, true, None)),
		object("walls_01_4", wall(true, false, Some(Opening::Window))),
		object("walls_01_5", wall(false, true, Some(Opening::Door))),
		object("walls_01_6", ObjectRole::CornerPost),
		object("fixtures_doors_01_1", ObjectRole::Door(Edge::North)),
		object("fixtures_doors_01_2", ObjectRole::Door(Edge::West)),
		object("fixtures_windows_01_1", ObjectRole::Window(Edge::North)),
		object("fixtures_windows_01_2", ObjectRole::Window(Edge::West)),
		curtain("curtains_01_1", Edge::North, (0, 0)),
		curtain("curtains_01_2", Edge::West, (0, 0)),
		curtain("curtains_01_3", Edge::North, (0, 1)),
		curtain("curtains_01_4", Edge::West, (1, 0)),
		object("furniture_01_1", ObjectRole::Other),
		ObjectSprites {
			roof_overhang: true,
			..object("roofs_30_09_1", ObjectRole::Other)
		},
	]
}

fn curtain(
	shown: &str,
	edge: Edge,
	window_square: (i32, i32),
) -> ObjectSprites {
	object(
		shown,
		ObjectRole::Curtain {
			edge,
			window_square,
		},
	)
}

/// A map of 9 by 9 squares round (10, 10) where every square has both walls, a corner post and objects, and the player sees them all.
fn walled_block() -> SquareMap {
	let mut map = SquareMap::new();
	let facts = SquareFacts {
		object_count: 1,
		walls: WallPieces {
			north_wall_like: true,
			west_wall_like: true,
			corner_post: false,
		},
		..SquareFacts::default()
	};
	for x in 6..15 {
		for y in 6..15 {
			map.insert_with_sight((x, y, 0), facts.clone(), (true, true));
		}
	}
	map
}

fn player() -> Player {
	Player {
		x: 11.5,
		y: 12.5,
		level: 0,
		facing: Facing::South,
		flagged: None,
	}
}

fn plan_with(
	flagged: Option<((i32, i32, i32), u8)>,
	collapsed: Vec<BuildingRect>,
) -> CutawayPlan {
	let mut flags = CutFlags::default();
	if let Some((place, bits)) = flagged {
		flags.add(place, bits);
	}
	CutawayPlan {
		level: 0,
		roof_overhangs_by_tile_type: true,
		flags,
		squares: std::sync::Arc::new(walled_block()),
		collapsed,
	}
}

fn contents() -> SquareContents {
	SquareContents {
		objects: objects_of_every_role(),
	}
}

#[test]
fn a_square_no_rule_touches_draws_the_plain_list() {
	let square = contents();
	let plan = plan_with(None, Vec::new());
	let under = RawSquare::under(&square, (10, 10, 0), &plan, &player(), &Highlights::default());
	let plain = RawSquare::plain(&square);
	assert_eq!(under.sprites, plain.sprites);
	assert_eq!(under.overlays, plain.overlays);
}

/// The set the doc of [`FLAG_READERS`] states: a flag on a square changes the look of the squares at these offsets from it and of no
/// other square. Checked on every role, with every flag value, over the squares round the flagged one.
#[test]
fn a_cut_flag_changes_the_look_of_the_squares_the_readers_table_names_and_of_no_other() {
	let square = contents();
	let reader_offsets: Vec<(i32, i32)> = FLAG_READERS.to_vec();
	let mut changed_somewhere = 0;
	for bits in [1_u8, 2, 3] {
		for dx in -3..=3 {
			for dy in -3..=3 {
				let flagged = (10, 10, 0);
				let reader = (10 + dx, 10 + dy, 0);
				let with = plan_with(Some((flagged, bits)), Vec::new());
				let without = plan_with(None, Vec::new());
				let seen = RawSquare::under(&square, reader, &with, &player(), &Highlights::default());
				let unseen = RawSquare::under(&square, reader, &without, &player(), &Highlights::default());
				let changed = seen.sprites != unseen.sprites;
				changed_somewhere += usize::from(changed);
				let named = reader_offsets.contains(&(dx, dy));
				assert!(
					!changed || named,
					"a flag {bits} at {flagged:?} changed the square at offset ({dx}, {dy})"
				);
			}
		}
	}
	assert!(changed_somewhere > 0, "the flags change something, or the test shows nothing");
}

#[test]
fn an_overhanging_roof_piece_fades_on_the_camera_level_inside_the_grown_rectangle_of_a_collapsed_building_and_only_there()
 {
	let square = contents();
	let building = (8, 8, 4, 4);
	let faded = |place| {
		let plan = plan_with(None, vec![building]);
		let under = RawSquare::under(&square, place, &plan, &player(), &Highlights::default());
		let plain = RawSquare::plain(&square);
		(under.sprites != plain.sprites, roof_pieces_fade_at(place, &plan))
	};
	assert_eq!(faded((7, 8, 0)), (true, true), "one square west of the building");
	assert_eq!(faded((6, 8, 0)), (false, false), "two squares west of it");
	assert_eq!(faded((11, 11, 0)), (true, true));
	assert_eq!(faded((12, 12, 0)), (true, true), "one square past its far edge");
	assert_eq!(faded((13, 12, 0)), (false, false), "two squares past it");
	assert_eq!(faded((7, 8, 1)), (false, false), "another level than the camera's");
}

/// A field of grass with a row of north walls, a table and a curtain, in a world that keeps nothing or keeps its squares.
fn field() -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[
		("grass_0", &[], &[]),
		("wall_n", &["collideN", "cutN"], &["WallN"]),
		("table_0", &["solid"], &[]),
	]));
	for y in 0..24 {
		for x in 0..24 {
			let mut objects = vec![FlatObject::plain("grass_0")];
			if y == 12 && (6..18).contains(&x) {
				objects.push(FlatObject::plain("wall_n"));
			}
			if (x, y) == (10, 11) {
				objects.push(FlatObject::plain("table_0"));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

/// A square's place with its sprites' names, alphas and whether each is cut.
type Listing = Vec<((i32, i32, i32), Vec<(String, f32, bool)>)>;

fn names_of(squares: &[SquareList]) -> Listing {
	squares
		.iter()
		.map(|square| {
			let sprites = square
				.sprites
				.sprites
				.iter()
				.map(|s| (s.name.clone(), s.alpha, s.cut.is_some()))
				.collect();
			(square.position, sprites)
		})
		.collect()
}

#[test]
fn the_squares_of_a_world_that_keeps_its_lists_are_the_squares_of_one_that_keeps_nothing() {
	let world = field();
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let kept = SquareFactsCache::default();
	let rules = RenderRules::FAITHFUL;
	let mut library = SpriteLibrary::open(Path::new("/nonexistent-install"));
	let mut previous = Vec::new();
	for step in 0..12 {
		let view = ViewDescription {
			player: 0,
			camera: FollowedPosition {
				x: 8.2 + f64::from(step) * 0.7,
				y: 13.3 - f64::from(step) * 0.4,
				level: 0.0,
			},
			facing: Facing::South,
			zoom: 1.0,
			target_size: (640, 360),
			lighting: Lighting::Off,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		};
		let shot = Shot::for_view(&view);
		let camera = view.projection_camera();
		let scratch = RenderWorld::new(&world, &tables);
		let keeping = RenderWorld::new(&world, &tables).with_facts_cache(&kept);
		let mut lists = Vec::new();
		for render_world in [scratch, keeping] {
			let plan = cutaway_of(&shot, &camera, &render_world);
			let mut watch = Stopwatch::start();
			let world_camera = camera.world_picture();
			lists.push(gather_all(
				&shot,
				&world_camera,
				&render_world,
				&mut library,
				&plan,
				&rules,
				&mut watch,
			));
		}
		let (from_scratch, kept_lists) = (names_of(&lists[0]), names_of(&lists[1]));
		assert!(!from_scratch.is_empty());
		assert_eq!(kept_lists, from_scratch, "step {step}");
		assert_ne!(kept_lists, previous, "the camera moved");
		previous = kept_lists;
	}
}

/// The cut-away plan of a shot, made by the pieces the renderer's systems run in turn.
fn cutaway_of(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
) -> CutawayPlan {
	let player = player_of(shot);
	let area = area_of_window(camera, player.level);
	let map = build_square_map(world, area, &player, &ModelledSight);
	let chosen = select_cuts(&map, &player);
	CutawayPlan {
		level: player.level,
		roof_overhangs_by_tile_type: true,
		flags: keep_cuts_in_reach(&chosen.flags, camera),
		squares: std::sync::Arc::new(map),
		collapsed: chosen.collapsed,
	}
}

/// The squares of a picture, made by the steps the renderer's systems run in turn.
fn gather_all(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	plan: &CutawayPlan,
	rules: &RenderRules,
	watch: &mut Stopwatch,
) -> Vec<SquareList> {
	let visible = visible_tiles(shot, camera, world, plan);
	let grids = find_kept_lists(shot, &visible, world, rules).map(|wanted| {
		let (shapes, raws) = split_missing_lists(wanted);
		let finished = finish(raws, world, library, rules, false, watch);
		keep_missing_lists(shapes, finished, &visible, world, rules)
	});
	let entries = choose_square_entries(shot, &[], &[], &Highlights::default(), &visible, grids.as_deref(), world, plan, watch);
	let raws = raw_square_lists(&entries, shot, world, plan, &Highlights::default());
	let made = finish(raws, world, library, rules, true, watch);
	assemble_square_lists(entries, made, shot)
}

/// The steps the renderer's systems run in turn on raw lists: sprites loaded, west doors repainted, cut walls cut down (for made lists),
/// images found.
fn finish(
	mut raws: Vec<RawSquare>,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	rules: &RenderRules,
	cuts_apply: bool,
	watch: &mut Stopwatch,
) -> Vec<SquareSprites> {
	load_square_sprites(&raws, library);
	watch.lap("load sprites");
	if rules.west_doors_from_skin {
		repaint_west_doors(&mut raws, library, world.door_skins());
	}
	if cuts_apply {
		cut_walls_down(&mut raws, library);
	}
	watch.lap("doors and cut walls");
	find_square_images(raws, library)
}
