//! Q339: with the aim held, tapping a movement key hands the nodes over each time and the simulated arms drift into the strafing clip's pose;
//! the drawn pose of a player that has one keeps them in the aim pose. The simulated pose, the node weights and the place stay the stock's.

#[path = "support/model_pose.rs"]
mod model_pose;
mod support;

use model_pose::aiming_player;
use pz_animation::{AnimationPose, Animator, DrawnPose};
use pz_skeleton::{Mat4, Pose};
use support::player_game::Game;

const HANDS: [&str; 2] = ["Bip01_L_Hand", "Bip01_R_Hand"];
const ARM_BONES: [&str; 6] = [
	"Bip01_L_UpperArm",
	"Bip01_L_Forearm",
	"Bip01_L_Hand",
	"Bip01_R_UpperArm",
	"Bip01_R_Forearm",
	"Bip01_R_Hand",
];
/// A key that strafes a player who faces east.
const STRAFE_KEYS: &str = "S";
const STEADY_UPDATES: usize = 60;
const TAP_CYCLES: usize = 12;
/// Updates a key is held and let go in a tap (the owner's taps are 6 to 10 updates).
const TAP_UPDATES: usize = 7;
/// The arm bones' local transforms of the drawn pose may differ from the steady ones by this much, per matrix element.
const ARMS_HELD_WITHIN: f32 = 0.01;
/// Taps must pull the simulated hands at least this far (model units) from their steady place, or the test shows nothing.
const SIMULATED_DRIFT_AT_LEAST: f32 = 0.1;

fn player_with_drawn_pose() -> Option<Game> {
	let mut game = aiming_player(0.0, "")?;
	game.runner.world.insert_one(game.player, DrawnPose::default()).expect("the player exists");
	Some(game)
}

fn hand_positions(
	game: &Game,
	pose: &Pose,
) -> [[f32; 3]; 2] {
	let clips = game.runner.resources.read::<pz_animation::ClipStore>().expect("the clips");
	let skeleton = clips.skeleton().expect("a skeleton");
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(pose, &mut models);
	HANDS.map(|name| models[skeleton.index_of(name).expect("a hand")].w_axis.truncate().to_array())
}

fn drawn_pose(game: &Game) -> Pose {
	game.runner
		.world
		.get::<&DrawnPose>(game.player)
		.expect("a drawn pose")
		.pose
		.clone()
		.expect("mixed")
}

fn simulated_pose(game: &Game) -> Pose {
	game.runner.world.get::<&AnimationPose>(game.player).expect("a pose").0.clone().expect("mixed")
}

fn distance(
	a: [[f32; 3]; 2],
	b: [[f32; 3]; 2],
) -> f32 {
	(0..2)
		.map(|hand| (0..3).map(|axis| (a[hand][axis] - b[hand][axis]).powi(2)).sum::<f32>().sqrt())
		.fold(0.0, f32::max)
}

fn arm_local_difference(
	game: &Game,
	a: &Pose,
	b: &Pose,
) -> f32 {
	let clips = game.runner.resources.read::<pz_animation::ClipStore>().expect("the clips");
	let skeleton = clips.skeleton().expect("a skeleton");
	ARM_BONES
		.iter()
		.map(|name| {
			let bone = skeleton.index_of(name).expect("an arm bone");
			let (a, b) = (a[bone].to_matrix().to_cols_array(), b[bone].to_matrix().to_cols_array());
			a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max)
		})
		.fold(0.0, f32::max)
}

/// The player has strafed with the aim held until the nodes are steady.
fn steady_strafing_player() -> Option<(Game, Pose)> {
	let mut game = player_with_drawn_pose()?;
	game.keys(STRAFE_KEYS, false, false);
	for _ in 0..STEADY_UPDATES {
		game.tick();
	}
	let steady = drawn_pose(&game);
	Some((game, steady))
}

#[test]
fn the_drawn_arms_stay_in_the_aim_pose_through_taps_while_the_simulated_ones_drift() {
	let Some((mut game, steady)) = steady_strafing_player() else {
		return;
	};
	let steady_hands = hand_positions(&game, &steady);
	let (mut worst_drawn, mut worst_simulated) = (0.0f32, 0.0f32);
	for cycle in 0..TAP_CYCLES * 2 {
		game.keys(
			if cycle % 2 == 0 {
				""
			} else {
				STRAFE_KEYS
			},
			false,
			false,
		);
		for _ in 0..TAP_UPDATES {
			game.tick();
			let drawn = drawn_pose(&game);
			worst_drawn = worst_drawn.max(arm_local_difference(&game, &drawn, &steady));
			worst_simulated = worst_simulated
				.max(distance(hand_positions(&game, &simulated_pose(&game)), steady_hands));
		}
	}
	eprintln!(
		"worst drawn arm difference {worst_drawn:.4}, worst simulated hand drift {worst_simulated:.3}"
	);
	assert!(
		worst_simulated > SIMULATED_DRIFT_AT_LEAST,
		"the taps must move the simulated hands ({worst_simulated:.3}), or the test shows nothing"
	);
	assert!(worst_drawn < ARMS_HELD_WITHIN, "the drawn arms moved by {worst_drawn:.4}");
}

#[test]
fn a_player_with_a_drawn_pose_moves_and_animates_as_one_without() {
	let (Some(mut with), Some(mut without)) = (player_with_drawn_pose(), aiming_player(0.0, ""))
	else {
		return;
	};
	for cycle in 0..TAP_CYCLES * 2 {
		let keys = if cycle % 2 == 0 {
			STRAFE_KEYS
		} else {
			""
		};
		with.keys(keys, false, false);
		without.keys(keys, false, false);
		for _ in 0..TAP_UPDATES {
			with.tick();
			without.tick();
			assert_eq!(with.place(), without.place());
			assert_eq!(simulated_pose(&with), simulated_pose(&without));
			let nodes = |game: &Game| {
				game.runner.world.get::<&Animator>(game.player).unwrap().layers.clone()
			};
			assert_eq!(nodes(&with), nodes(&without));
		}
	}
}

#[test]
fn an_aim_that_is_still_rising_is_not_held_so_the_arms_blend_in() {
	let Some(mut game) =
		support::player_game::game_facing(pz_player::PlayerSpeedSource::ClipTravel, 0.0)
	else {
		return;
	};
	game.runner.world.insert_one(game.player, DrawnPose::default()).expect("the player exists");
	for _ in 0..30 {
		game.tick();
	}
	let (east, south) = game.place();
	*game.runner.resources.write::<pz_player::PlayerAim>().expect("the aim") =
		pz_player::PlayerAim {
			held: true,
			armed: false,
			point: Some((east + 400.0, south)),
		};
	game.tick();
	game.tick();
	assert!(!game.runner.world.get::<&DrawnPose>(game.player).unwrap().aim_settled);
	assert_eq!(drawn_pose(&game), simulated_pose(&game));
}
