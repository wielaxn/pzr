//! The leaves of the garage doors on the stock map (spec `spec/sim/world-interaction.md` WI5 step 7): one toggle moves every leaf of the door, whatever
//! the number of leaves (the map holds doors of two to five). Skipped, with a message, when the install is not on this machine.

use std::path::PathBuf;

use pz_core::WorldSeed;
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_world::edit::WorldCommands;
use pz_world::{
	BasementSource, DoorFound, ErosionSetup, SquareArea, SquarePos, Toggler, WorldBuilder,
	WorldLoad, WorldMap, WorldRecipe, WorldView, door_on_edge, other_leaves, toggle_door,
	toggle_edits, toggle_facts,
};

/// A garage with a four-leaf door in a west edge: the leaves stand at x 10769, y 10260 to 10263.
const FOUR_LEAF_DOOR: (i32, i32) = (10769, 10260);
const FOUR_LEAVES: i32 = 4;
/// The streets of Muldraugh that are checked, as centres of areas of `CHECKED_AREA_RADIUS` squares.
const CHECKED_AREA_CENTRES: [(i32, i32); 3] = [(10700, 9600), (10760, 9900), (10770, 10200)];
const CHECKED_AREA_RADIUS: i32 = 110;
/// The most leaves a door of the map has.
const MOST_LEAVES: usize = 6;
/// The fewest garage doors the checked areas must hold for the check to mean something.
const FEWEST_LEAVES_SEEN: usize = 40;

fn world() -> Option<WorldMap> {
	let install = match oracle_install() {
		Ok(install) => install,
		Err(reason) => {
			eprintln!("skipped: the install is not available ({reason})");
			return None;
		}
	};
	let mut erosion = ErosionSetup::default_in(&repo_root());
	erosion.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	let mut recipe = WorldRecipe::new(install, erosion);
	recipe.seed = WorldSeed::new("pzr");
	recipe.basements = BasementSource::Off;
	Some(WorldBuilder::build(recipe).expect("the world builds"))
}

fn garage_door_at(
	world: &WorldMap,
	at: SquarePos,
	north: bool,
) -> Option<DoorFound> {
	door_on_edge(world as &dyn WorldView, at, north).filter(|door| door.sprite.garage)
}

#[test]
fn every_leaf_of_the_four_leaf_door_of_the_garage_at_10769_10260_moves_with_any_one_of_them() {
	let Some(mut world) = world() else {
		return;
	};
	world.ensure_area(SquareArea::around(FOUR_LEAF_DOOR.0, FOUR_LEAF_DOOR.1, 12));
	for leaf in 0..FOUR_LEAVES {
		let at = SquarePos::new(FOUR_LEAF_DOOR.0, FOUR_LEAF_DOOR.1 + leaf, 0);
		let door = garage_door_at(&world, at, false).expect("a garage door leaf");
		let mut others: Vec<i32> =
			other_leaves(&world, &door).iter().map(|other| other.site.square.y).collect();
		others.sort_unstable();
		let expected: Vec<i32> = (0..FOUR_LEAVES)
			.filter(|other| *other != leaf)
			.map(|other| FOUR_LEAF_DOOR.1 + other)
			.collect();
		assert_eq!(others, expected, "the leaf at y {}", at.y);
	}
}

/// The player opens the door through one leaf, from inside the garage or outside it, whichever the door lets him: every leaf of the door shows its
/// open picture afterwards, not only the leaves that happened to stand within two squares with another number.
#[test]
fn one_toggle_of_any_leaf_of_the_four_leaf_door_opens_all_four() {
	let Some(mut world) = world() else {
		return;
	};
	world.ensure_area(SquareArea::around(FOUR_LEAF_DOOR.0, FOUR_LEAF_DOOR.1, 12));
	let mut entities = pz_world::types::Entities::new();
	for asked in 0..FOUR_LEAVES {
		let before = open_leaves(&world);
		assert_eq!(before, [false; 4], "every leaf starts shut");
		let at = SquarePos::new(FOUR_LEAF_DOOR.0, FOUR_LEAF_DOOR.1 + asked, 0);
		let door = garage_door_at(&world, at, false).expect("a garage door leaf");
		let edits = [FOUR_LEAF_DOOR.0 - 1, FOUR_LEAF_DOOR.0 + 1]
			.into_iter()
			.map(|side| Toggler {
				square: SquarePos::new(side, at.y, 0),
				at: (f64::from(side) + 0.5, f64::from(at.y) + 0.5),
				is_player: true,
			})
			.find_map(|toggler| {
				let result = toggle_door(&toggle_facts(&world, &door, &toggler, &[]));
				result.flipped.then(|| toggle_edits(&world, &door, &result))
			})
			.expect("the door opens from one side of it");
		let mut commands = WorldCommands::new();
		edits.into_iter().for_each(|edit| commands.record(edit));
		let applied = world.editor(&mut entities).apply_all(&mut commands);
		assert!(applied.refused.is_empty(), "refused edits: {:?}", applied.refused);
		assert_eq!(open_leaves(&world), [true; 4], "the leaf at y {} opened the door", at.y);
		shut_the_door_again(&mut world, &mut entities);
	}
}

/// Whether each leaf of the four-leaf door shows its open picture, leaf by leaf from the first square.
fn open_leaves(world: &WorldMap) -> [bool; 4] {
	let mut open = [false; 4];
	for (leaf, state) in open.iter_mut().enumerate() {
		let at = SquarePos::new(FOUR_LEAF_DOOR.0, FOUR_LEAF_DOOR.1 + leaf as i32, 0);
		let found = garage_door_at(world, at, false).expect("a garage door leaf");
		*state = found.sprite.shows_open && found.state.open;
	}
	open
}

/// The leaves shut again, one by one, so that the next leaf asked starts from the map's door.
fn shut_the_door_again(
	world: &mut WorldMap,
	entities: &mut pz_world::types::Entities,
) {
	let mut commands = WorldCommands::new();
	for leaf in 0..FOUR_LEAVES {
		let at = SquarePos::new(FOUR_LEAF_DOOR.0, FOUR_LEAF_DOOR.1 + leaf, 0);
		let found = garage_door_at(world, at, false).expect("a garage door leaf");
		pz_world::flip_one_leaf_edits(world, &found)
			.into_iter()
			.for_each(|edit| commands.record(edit));
	}
	let applied = world.editor(entities).apply_all(&mut commands);
	assert!(applied.refused.is_empty(), "refused edits: {:?}", applied.refused);
}

/// Every garage door leaf of the areas moves with a row of leaves of at most six that stand side by side, and the row is the same from every
/// leaf of it.
#[test]
fn every_garage_door_of_the_streets_is_one_row_that_each_of_its_leaves_gives() {
	let Some(mut world) = world() else {
		return;
	};
	let mut leaves_seen = 0;
	for (cx, cy) in CHECKED_AREA_CENTRES {
		world.ensure_area(SquareArea::around(cx, cy, CHECKED_AREA_RADIUS));
		for y in cy - CHECKED_AREA_RADIUS..cy + CHECKED_AREA_RADIUS {
			for x in cx - CHECKED_AREA_RADIUS..cx + CHECKED_AREA_RADIUS {
				for north in [true, false] {
					let Some(door) = garage_door_at(&world, SquarePos::new(x, y, 0), north) else {
						continue;
					};
					leaves_seen += 1;
					assert_row_of_leaves(&world, &door);
				}
			}
		}
	}
	assert!(leaves_seen > FEWEST_LEAVES_SEEN, "the areas hold garage doors ({leaves_seen} leaves)");
}

fn assert_row_of_leaves(
	world: &WorldMap,
	door: &DoorFound,
) {
	let along = |leaf: &DoorFound| {
		if door.site.north {
			leaf.site.square.x
		} else {
			leaf.site.square.y
		}
	};
	let row_of = |leaf: &DoorFound| {
		let mut row: Vec<DoorFound> = other_leaves(world, leaf);
		row.push(leaf.clone());
		row.sort_by_key(along);
		row
	};
	let row = row_of(door);
	let at = door.site.square;
	assert!(row.len() <= MOST_LEAVES, "at most {MOST_LEAVES} leaves of the door at {at:?}");
	for pair in row.windows(2) {
		assert_eq!(
			along(&pair[1]),
			along(&pair[0]) + 1,
			"the leaves of the door at {at:?} are side by side"
		);
	}
	for leaf in &row {
		assert_eq!(
			row_of(leaf),
			row,
			"the row of the door at {at:?} seen from the leaf at {:?}",
			leaf.site.square
		);
	}
}
