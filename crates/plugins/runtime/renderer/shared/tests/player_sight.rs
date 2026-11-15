//! The cut-away map's could-see and can-see flags come from `pz-vision` (spec `spec/render/vision.md` V5 to V7, V12, V35).

use std::path::Path;

use pz_render_shared::scene::Facing;
use pz_render_shared::world::cutaway::Player;
use pz_render_shared::world::{
	Area, ModelledSight, RenderTables, RenderWorld, SquareFactsCache, build_square_map,
};
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};

const SIZE: i32 = 21;

/// An open field of 21 by 21 squares with a solid wall block at each of `blocks`.
fn field(blocks: &[(i32, i32)]) -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[
		("grass_0", &[], &[]),
		("block_0", &["solid"], &[]),
		("roof_0", &["solidfloor"], &[]),
	]));
	for y in 0..SIZE {
		for x in 0..SIZE {
			let sprite = if blocks.contains(&(x, y)) {
				"block_0"
			} else {
				"grass_0"
			};
			world = world.with_square((x, y, 0), &[FlatObject::plain(sprite)]);
		}
	}
	world
}

fn flags_of(
	world: &FlatWorld,
	at: (i32, i32),
) -> (bool, bool) {
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(world, &tables);
	let player = Player {
		x: 10.5,
		y: 10.5,
		level: 0,
		facing: Facing::North,
		flagged: None,
	};
	let area = Area {
		low: (0, 0),
		high: (SIZE, SIZE),
	};
	let map = build_square_map(&render_world, area, &player, &ModelledSight);
	assert!(map.contains(at.0, at.1, 0), "the square exists");
	(map.could_see(at.0, at.1, 0), map.can_see(at.0, at.1, 0))
}

#[test]
fn a_solid_block_hides_the_squares_behind_it_and_the_players_own_square_is_always_seen() {
	let world = field(&[(10, 7)]);
	assert_eq!(flags_of(&world, (10, 5)), (false, false), "behind the block");
	assert_eq!(flags_of(&world, (10, 10)), (true, true), "his own square");
	assert!(flags_of(&world, (14, 7)).0, "beside the block");
}

#[test]
fn a_square_ahead_in_the_open_is_seen_and_one_behind_him_is_seen_but_not_in_view() {
	let world = field(&[]);
	assert_eq!(flags_of(&world, (10, 5)), (true, true));
	let (could, can) = flags_of(&world, (10, 16));
	assert!(could && !can, "behind the player: line clear, outside the cone");
}

/// Every square of a world with a few blocks, seen by players at many places and facings: the sight of a world that keeps its squares
/// (worked out when the rules ask) is the sight worked out for the whole area at once.
#[test]
fn the_sight_a_kept_world_works_out_when_asked_is_the_sight_of_the_whole_area_worked_out_at_once() {
	let world = field(&[(10, 7), (11, 7), (6, 12), (14, 14), (14, 15), (3, 3), (4, 3), (9, 17)]);
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let kept = SquareFactsCache::default();
	let from_scratch = RenderWorld::new(&world, &tables);
	let keeping = RenderWorld::new(&world, &tables).with_facts_cache(&kept);
	let area = Area {
		low: (0, 0),
		high: (SIZE, SIZE),
	};
	let facings = [
		Facing::North,
		Facing::East,
		Facing::South,
		Facing::West,
		Facing::NorthEast,
		Facing::SouthWest,
	];
	let mut compared = 0;
	for (index, facing) in facings.into_iter().enumerate() {
		for step in 0..9 {
			let player = Player {
				x: 5.2 + step as f64 * 1.3,
				y: 4.7 + index as f64 * 2.1,
				level: 0,
				facing,
				flagged: None,
			};
			let eager = build_square_map(&from_scratch, area, &player, &ModelledSight);
			let asked = build_square_map(&keeping, area, &player, &ModelledSight);
			for place in eager.places_on(0) {
				let (x, y, z) = place;
				assert_eq!(
					asked.could_see(x, y, z),
					eager.could_see(x, y, z),
					"could see {place:?} of {player:?}"
				);
				assert_eq!(
					asked.can_see(x, y, z),
					eager.can_see(x, y, z),
					"can see {place:?} of {player:?}"
				);
				compared += 1;
			}
		}
	}
	assert!(compared > 20_000);
}

/// An open field with a roof of solid floor on level 1 over x 8 to 12 and y 8 to 12.
fn field_with_a_roof() -> FlatWorld {
	let mut world = field(&[]);
	for y in 8..13 {
		for x in 8..13 {
			world = world.with_square((x, y, 1), &[FlatObject::plain("roof_0")]);
		}
	}
	world
}

fn sight_from_the_roof(
	world: &FlatWorld,
	facts_cache: Option<&SquareFactsCache>,
) -> impl Fn(i32, i32, i32) -> (bool, bool) {
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let mut render_world = RenderWorld::new(world, &tables);
	if let Some(cache) = facts_cache {
		render_world = render_world.with_facts_cache(cache);
	}
	let player = Player {
		x: 10.5,
		y: 10.5,
		level: 1,
		facing: Facing::North,
		flagged: None,
	};
	let area = Area {
		low: (0, 0),
		high: (SIZE, SIZE),
	};
	let map = build_square_map(&render_world, area, &player, &ModelledSight);
	move |x, y, z| (map.could_see(x, y, z), map.can_see(x, y, z))
}

#[test]
fn v35_a_player_on_a_roof_sees_the_ground_beyond_it_and_not_the_ground_under_it() {
	let world = field_with_a_roof();
	let sight = sight_from_the_roof(&world, None);
	assert_eq!(sight(10, 10, 1), (true, true), "his own square");
	assert!(!sight(10, 11, 0).0, "the ground under the roof");
	assert!(sight(10, 1, 0).0, "the ground far to the north");
	assert!(sight(10, 1, 0).1, "in front of him, inside the cone");
	let (could, can) = sight(10, 19, 0);
	assert!(could && !can, "the ground far behind him: a clear line, outside the cone");
}

#[test]
fn v35_the_sight_across_levels_a_kept_world_works_out_when_asked_is_the_sight_worked_out_at_once() {
	let world = field_with_a_roof();
	let kept = SquareFactsCache::default();
	let asked = sight_from_the_roof(&world, Some(&kept));
	let eager = sight_from_the_roof(&world, None);
	for level in 0..=2 {
		for y in 0..SIZE {
			for x in 0..SIZE {
				assert_eq!(asked(x, y, level), eager(x, y, level), "({x}, {y}, {level})");
			}
		}
	}
}

/// A played game's flags are the renewal's view and not the place and facing of the picture (`vision-smooth.md` VS1): the player stands facing north, the
/// flags were worked out while he looked south from a place two squares away.
#[test]
fn a_player_with_a_flagged_view_has_the_flags_of_that_view() {
	use pz_render_shared::types::flagged_view::FlaggedView;
	let world = field(&[]);
	let tables = RenderTables::open(Path::new("/nonexistent-install"));
	let render_world = RenderWorld::new(&world, &tables);
	let flagged = FlaggedView {
		position: (10.5, 8.5),
		axis: (0.0, 1.0),
		cone_degrees: 144.0,
	};
	let player = Player {
		x: 10.5,
		y: 10.5,
		level: 0,
		facing: Facing::North,
		flagged: Some(flagged),
	};
	let area = Area {
		low: (0, 0),
		high: (SIZE, SIZE),
	};
	let map = build_square_map(&render_world, area, &player, &ModelledSight);
	assert!(map.can_see(10, 16, 0), "the view looked south: the square ahead of it is seen");
	assert!(
		!map.can_see(10, 3, 0),
		"and the one behind the flagged view is not, though the player faces it"
	);
	assert!(map.could_see(10, 3, 0), "the line is clear: could-see does not depend on the look");
	assert!(map.can_see(10, 8, 0), "the flagged view's own square is can-see");
}
