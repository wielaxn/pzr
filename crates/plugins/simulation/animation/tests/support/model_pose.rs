//! The drawn pose of the animated player in model space, for the tests that look at where limbs are: bone positions after the last update,
//! the aim held at a far point so that the body keeps its facing, and the keys of the eight compass directions.

#![allow(dead_code)]

use pz_player::{PlayerAim, PlayerSpeedSource};
use pz_skeleton::Mat4;

use crate::support::player_game::{Game, game_facing};

/// The eight facings of the body, in radians (east 0, south a quarter turn), and the eight key directions (the compass names of
/// `Game::keys`: world directions).
pub const FACINGS: [f64; 8] = [
	0.0,
	std::f64::consts::FRAC_PI_4,
	std::f64::consts::FRAC_PI_2,
	3.0 * std::f64::consts::FRAC_PI_4,
	std::f64::consts::PI,
	-3.0 * std::f64::consts::FRAC_PI_4,
	-std::f64::consts::FRAC_PI_2,
	-std::f64::consts::FRAC_PI_4,
];
pub const KEY_DIRECTIONS: [&str; 8] = ["E", "SE", "S", "SW", "W", "NW", "N", "NE"];

/// Updates the player stands before the aim, and with the aim before the keys (the aim stance has settled).
const STAND_UPDATES: usize = 30;
const AIM_UPDATES: usize = 60;
/// A point this many tiles away in the facing direction: the pointer stays where it is while the player moves.
const AIM_DISTANCE: f64 = 400.0;

/// A player facing `facing` that has settled into the aim stance at a far point and then holds the keys of `compass`, or `None` without an install.
pub fn aiming_player(
	facing: f64,
	compass: &str,
) -> Option<Game> {
	let mut game = game_facing(PlayerSpeedSource::ClipTravel, facing)?;
	for _ in 0..STAND_UPDATES {
		game.tick();
	}
	let (east, south) = game.place();
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: true,
		armed: false,
		point: Some((east + facing.cos() * AIM_DISTANCE, south + facing.sin() * AIM_DISTANCE)),
	};
	for _ in 0..AIM_UPDATES {
		game.tick();
	}
	game.keys(compass, false, false);
	Some(game)
}

/// The model-space position of each named bone after the last update.
pub fn bone_positions<const N: usize>(
	game: &Game,
	names: [&str; N],
) -> Option<[[f32; 3]; N]> {
	let clips = game.runner.resources.read::<pz_animation::ClipStore>()?;
	let skeleton = clips.skeleton()?;
	let pose = game.pose()?;
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(&pose, &mut models);
	let mut out = [[0.0; 3]; N];
	for (slot, name) in out.iter_mut().zip(names) {
		let column = models[skeleton.index_of(name)?].w_axis;
		*slot = [column.x, column.y, column.z];
	}
	Some(out)
}
