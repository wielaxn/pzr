//! Worlds and helpers of the traversal tests that stand on stairs or fall: a stairwell, a floor, and the player placed in them.

#![allow(dead_code)]

use pz_actors::placement::{Facing, Position};
use pz_animation::{ActionMachine, AnimationVariables};
use pz_core::local_config::oracle_install;
use pz_player::logic::turning::BodyAngle;
use pz_player::{BodyTurn, Height, PlayerSpeedSource};
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog, flat_catalog_with_types};

use super::player_game::{Game, game_in_world};

pub const SIDE: i32 = 40;
/// The column of the stairwell and the rows of its top and bottom pieces.
pub const COLUMN: i32 = 20;
pub const TOP_ROW: i32 = 10;
pub const BOTTOM_ROW: i32 = 12;

/// A floor on level 0.
pub fn flat_floor() -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[("floor_0", &["solidfloor"], &[])]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			world = world.with_square((x, y, 0), &[FlatObject::plain("floor_0")]);
		}
	}
	world
}

/// A floor on level 0, a stairs climbing north in column 20 (bottom piece in row 12, middle 11, top 10) and a floor on level 1 over every
/// square but the three of the stairs, which are empty squares (the opening).
pub fn stairwell() -> FlatWorld {
	let tiles = flat_catalog_with_types(&[
		("floor_0", None, &["solidfloor"], &[]),
		("stairs_b", Some("stairsBN"), &[], &[]),
		("stairs_m", Some("stairsMN"), &[], &[]),
		("stairs_t", Some("stairsTN"), &[], &[]),
	]);
	let mut world = FlatWorld::new(tiles);
	for y in 0..SIDE {
		for x in 0..SIDE {
			world = world.with_square((x, y, 0), &[FlatObject::plain("floor_0")]);
			let in_well = x == COLUMN && (TOP_ROW..=BOTTOM_ROW).contains(&y);
			let floor: &[FlatObject] = if in_well {
				&[]
			} else {
				&[FlatObject::plain("floor_0")]
			};
			world = world.with_square((x, y, 1), floor);
		}
	}
	for (row, name) in
		[(BOTTOM_ROW, "stairs_b"), (BOTTOM_ROW - 1, "stairs_m"), (TOP_ROW, "stairs_t")]
	{
		world = world.with_square(
			(COLUMN, row, 0),
			&[FlatObject::plain("floor_0"), FlatObject::plain(name)],
		);
	}
	world
}

/// A floor on level 0 and a roof on level 1 over every square west of column `edge`; the squares of level 1 from the edge on exist and
/// are empty (a drop).
pub fn roof_with_an_edge(edge: i32) -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[("floor_0", &["solidfloor"], &[])]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			world = world.with_square((x, y, 0), &[FlatObject::plain("floor_0")]);
			let roof: &[FlatObject] = if x < edge {
				&[FlatObject::plain("floor_0")]
			} else {
				&[]
			};
			world = world.with_square((x, y, 1), roof);
		}
	}
	world
}

/// A game on the install's clips over `world`, or `None` without the install.
pub fn game_over(world: FlatWorld) -> Option<Game> {
	if oracle_install().is_err() {
		return None;
	}
	game_in_world(PlayerSpeedSource::ClipTravel, 0.0, world, |_| {})
}

/// Puts the player at a place and level, facing `facing`, standing.
pub fn place(
	game: &mut Game,
	at: (f64, f64, i32),
	facing: f64,
) {
	let mut position = game.runner.world.get::<&mut Position>(game.player).expect("position");
	*position = Position {
		x: at.0,
		y: at.1,
		level: at.2,
	};
	game.runner.world.get::<&mut BodyTurn>(game.player).expect("body").0 =
		BodyAngle::facing(facing);
	game.runner.world.get::<&mut Facing>(game.player).expect("facing").0 = facing;
}

/// Puts the player at `height` levels over the floor, at the place it stands, facing east.
pub fn release_at(
	game: &mut Game,
	height: f64,
) {
	let level = height.floor();
	game.runner.world.get::<&mut Position>(game.player).expect("position").level = level as i32;
	game.runner.world.get::<&mut Height>(game.player).expect("height").above_level = height - level;
}

/// The player's height in levels.
pub fn height(game: &Game) -> f64 {
	let position = game.runner.world.get::<&Position>(game.player).expect("position");
	let above = game.runner.world.get::<&Height>(game.player).expect("height").above_level;
	f64::from(position.level) + above
}

pub fn level(game: &Game) -> i32 {
	game.runner.world.get::<&Position>(game.player).expect("position").level
}

/// Whether a fall is in progress.
pub fn airborne(game: &Game) -> bool {
	game.runner.world.get::<&Height>(game.player).expect("height").fall.is_some()
}

/// The action state, in lower case.
pub fn state(game: &Game) -> String {
	game.runner.world.get::<&ActionMachine>(game.player).expect("machine").0.current.to_lowercase()
}

pub fn variables(game: &Game) -> AnimationVariables {
	(*game.runner.world.get::<&AnimationVariables>(game.player).expect("variables")).clone()
}
