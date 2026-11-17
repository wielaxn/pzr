//! The player against a house front whose windows were opened or smashed (spec `sim/object-collision.md`, "Window shutters and porch posts"; owner report
//! of 2026-11-15, windows opened with the interact key and then walked at): an open window, a smashed window and one with its glass out still stop the
//! WALKING player at the wall's edge, shuttered or not; the way through is the climb, not the walk (spec doors-windows W1, player-collision PK2).
//! Skipped with a message without the install.

use pz_collision::{CollisionView, TerrainCollision};
use pz_core::local_config::{oracle_install, repo_root};
use pz_entities::hecs::World as Entities;
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::object_state::{ObjectState, WindowState, picture_after_flip, window_on_edge};
use pz_world::{ErosionSetup, SquareArea, SquarePos, Terrain, WorldBuilder, WorldLoad, WorldRecipe};

/// The south front of the shuttered house of the start map: a north-edge window on each of these squares of row 9490.
const FRONT_ROW: i32 = 9490;
const WINDOW_SQUARES: [i32; 2] = [10761, 10767];

fn real_terrain() -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut map = WorldBuilder::build(WorldRecipe::new(&install, setup)).ok()?;
	map.ensure_area(SquareArea::around(WINDOW_SQUARES[0] + 3, FRONT_ROW, 12));
	Some(Terrain::new(map))
}

fn put_window_in_state(
	terrain: &mut Terrain,
	x: i32,
	state: impl Fn(WindowState) -> WindowState,
	show_open_picture: bool,
) {
	let square = SquarePos::new(x, FRONT_ROW, 0);
	let mut commands = WorldCommands::new();
	{
		let world = terrain.view();
		let window = window_on_edge(&*world, square, true).expect("a window on the north edge");
		if show_open_picture {
			let sprite = picture_after_flip(&*world, &window, true).expect("an open picture");
			commands.record(WorldEdit::ReplaceSprite { pos: square, index: window.site.index, sprite });
		}
		commands.record(WorldEdit::SetObjectState {
			pos: square,
			index: window.site.index,
			state: ObjectState::Window(state(window.state)),
		});
	}
	terrain.apply(&mut commands, &mut Entities::new());
}

fn every_window_still_stops_the_walk(terrain: &Terrain) {
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	for x in WINDOW_SQUARES {
		assert!(view.edge_blocker((x, FRONT_ROW), (x, FRONT_ROW - 1)).is_some(), "the window at {x} must stop a walk from the front");
		assert!(view.edge_blocker((x, FRONT_ROW - 1), (x, FRONT_ROW)).is_some(), "and from inside");
	}
}

#[test]
fn an_open_window_stops_the_walking_player_like_a_shut_one() {
	let Some(mut terrain) = real_terrain() else {
		eprintln!("skipped: no install");
		return;
	};
	for x in WINDOW_SQUARES {
		put_window_in_state(&mut terrain, x, |state| WindowState { open: true, ..state }, true);
	}
	every_window_still_stops_the_walk(&terrain);
}

#[test]
fn a_smashed_window_and_one_with_its_glass_out_stop_the_walking_player() {
	let Some(mut terrain) = real_terrain() else {
		eprintln!("skipped: no install");
		return;
	};
	put_window_in_state(&mut terrain, WINDOW_SQUARES[0], |state| WindowState { smashed: true, ..state }, false);
	put_window_in_state(&mut terrain, WINDOW_SQUARES[1], |state| WindowState { glass_removed: true, ..state }, false);
	every_window_still_stops_the_walk(&terrain);
}
