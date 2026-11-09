//! The aim and strafe variables the player plugin publishes reach the animation (player-locomotion PL-A1 to PL-A3): through the scheduler,
//! an aiming player that holds a key is in the strafe state, plays the strafe node and its blend picks the clip of the direction of the
//! keys in the body's frame. Only the plumbing: the clips' travel against the body's is in `aim_stock_motion.rs` and `aim_feet.rs`.

mod support;

use pz_player::{PlayerAim, PlayerSpeedSource};
use support::player_game::{Game, game_facing};

/// The clip each key direction plays at the facing east (the screen keys of the compass names `E`, `S`, `W`, `N`: ahead, to the right, back,
/// to the left), from the blend positions of `strafeDefault`.
const CLIP_BY_KEY: [(&str, &str); 4] = [
	("E", "Bob_WalkAim1Hand"),
	("S", "Bob_Strafe_Right"),
	("W", "Bob_WalkBwdAim1Hand"),
	("N", "Bob_Strafe_Left"),
];

const SETTLE_UPDATES: usize = 30;
const HOLD_UPDATES: usize = 30;
const AIM_DISTANCE: f64 = 5.0;

/// A game of a player facing east that aims at a point east of it.
fn aiming_game() -> Option<Game> {
	let mut game = game_facing(PlayerSpeedSource::ClipTravel, 0.0)?;
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	let (east, south) = game.place();
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: true,
		armed: false,
		point: Some((east + AIM_DISTANCE, south)),
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	Some(game)
}

fn number(
	game: &Game,
	name: &str,
) -> f32 {
	game.runner
		.world
		.get::<&pz_animation::AnimationVariables>(game.player)
		.expect("variables")
		.number(name)
}

/// The weight each strafe node clip has now.
fn strafe_clip_weights(game: &Game) -> Vec<(String, f32)> {
	let animator = game.runner.world.get::<&pz_animation::Animator>(game.player).expect("animator");
	let mut weights = Vec::new();
	for live in animator.layers.iter().flat_map(|layer| &layer.nodes) {
		if live.name.starts_with("strafe") && !live.leaving {
			for track in &live.tracks {
				weights.push((track.clip.clone(), live.weight() * track.share));
			}
		}
	}
	weights
}

#[test]
fn aiming_without_keys_sets_the_aim_variables_and_plays_the_aim_node() {
	let Some(game) = aiming_game() else {
		return;
	};
	assert!(game.flag("aim") && game.flag("isStrafing"));
	assert!(!game.flag("isMoving"));
	assert_eq!(game.state(), "aim");
	assert!((number(&game, "StrafeSpeed") - 0.72).abs() < 1e-5);
	assert!((number(&game, "IdleSpeed") - 0.01).abs() < 1e-6, "endurance level 0");
}

#[test]
fn a_key_while_aiming_is_the_strafe_state_with_the_clip_of_its_direction() {
	for (keys, clip) in CLIP_BY_KEY {
		let Some(mut game) = aiming_game() else {
			return;
		};
		game.keys(keys, false, false);
		for _ in 0..HOLD_UPDATES {
			game.tick();
		}
		assert!(game.flag("isMoving") && game.flag("isStrafing") && game.flag("aim"), "{keys}");
		assert_eq!(game.state(), "strafe", "{keys}");
		let weights = strafe_clip_weights(&game);
		let (name, weight) =
			weights.iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("a strafe clip plays");
		assert_eq!(name, clip, "{keys}: {weights:?}");
		assert!(*weight > 0.95, "{keys}: the clip of the direction has the blend");
	}
}

#[test]
fn releasing_the_aim_ends_the_strafe_and_keeps_the_strafe_speed() {
	let Some(mut game) = aiming_game() else {
		return;
	};
	game.keys("E", false, false);
	for _ in 0..HOLD_UPDATES {
		game.tick();
	}
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim::default();
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	assert!(!game.flag("aim") && !game.flag("isStrafing"));
	assert!(
		(number(&game, "StrafeSpeed") - 0.72).abs() < 1e-5,
		"the strafe speed keeps the value of the last aim (player-aiming AIM-S2)"
	);
	assert!(game.flag("isMoving"), "the keys are still held: it walks");
}
