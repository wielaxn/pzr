//! The feet of an aiming player that moves do not slide: the foot that is down moves back along the body in the mesh frame as fast as the
//! body moves forward along it, whichever way the keys point at whichever facing (the strafe clips' travel and the body's step agree in
//! direction and size). The mesh frame is the renderer's: mesh -z is the front of the character, mesh +x its left, a mesh unit is 1.5 tiles.
//!
//! The yardstick is the same measure on the plain walk: the stock's walking clips move the body by their own travel (animation-clips AC17)
//! and their stance foot slips by about a third of the body's step by this measure (the foot is not a point), so an aiming player is
//! checked against that, not against zero.

#[path = "support/model_pose.rs"]
mod model_pose;
mod support;

use model_pose::{FACINGS, KEY_DIRECTIONS, aiming_player, bone_positions};
use pz_player::{PlayerAim, PlayerSpeedSource};
use support::player_game::{Game, game_facing};

/// Tiles in one unit of the body mesh.
const BODY_UNIT_TILES: f64 = 1.5;
const FEET: [&str; 2] = ["Bip01_L_Foot", "Bip01_R_Foot"];
const SETTLE_UPDATES: usize = 100;
const MEASURED_UPDATES: usize = 111;
const RELEASE_UPDATES: usize = 20;
/// The walking baseline settles longer: it has the walk's start-up to get through.
const WALK_SETTLE_UPDATES: usize = 250;
/// An aiming step may slip this much more than the plain walk does, as a share of the body's step.
const SLIP_ALLOWANCE: f64 = 0.05;
/// The share of updates in which the foot that is down moves the way the body's step says (backward along the body).
const LEAST_AGREEING_SHARE: f64 = 0.95;

/// How the stance foot did over some updates: the slip as a share of the body's step, and the share of updates it moved the right way.
struct FootTravel {
	slip: f64,
	agreeing: f64,
}

fn mesh_step_of_body(
	game: &Game,
	from: (f64, f64),
	to: (f64, f64),
) -> (f64, f64) {
	let angle = game.runner.world.get::<&pz_player::BodyTurn>(game.player).expect("a body").0.angle;
	let (sin, cos) = angle.sin_cos();
	let step = (to.0 - from.0, to.1 - from.1);
	let forward = step.0 * cos + step.1 * sin;
	let right = -step.0 * sin + step.1 * cos;
	// A foot that stays put in the world moves in the mesh frame against the body: back (mesh +z) as the body goes forward, to the mesh's
	// left (+x) as it goes right.
	(right / BODY_UNIT_TILES, forward / BODY_UNIT_TILES)
}

/// Runs `updates` more updates and measures the stance foot: the foot whose own step is the nearer to the one that keeps it still in the world.
fn measure(
	game: &mut Game,
	updates: usize,
) -> FootTravel {
	let (mut slips, mut moved, mut agreeing) = (0.0, 0.0, 0usize);
	let mut feet = bone_positions(game, FEET).expect("a pose");
	let mut place = game.place();
	for _ in 0..updates {
		game.tick();
		let now = bone_positions(game, FEET).expect("a pose");
		let body = mesh_step_of_body(game, place, game.place());
		let steps = [0, 1].map(|foot| {
			(f64::from(now[foot][0] - feet[foot][0]), f64::from(now[foot][2] - feet[foot][2]))
		});
		let slip_of = |step: (f64, f64)| (step.0 - body.0).hypot(step.1 - body.1);
		let stance = if slip_of(steps[0]) < slip_of(steps[1]) {
			steps[0]
		} else {
			steps[1]
		};
		slips += slip_of(stance);
		moved += body.0.hypot(body.1);
		agreeing += usize::from(stance.0 * body.0 + stance.1 * body.1 > 0.0);
		feet = now;
		place = game.place();
	}
	FootTravel {
		slip: slips / moved,
		agreeing: agreeing as f64 / updates as f64,
	}
}

/// The plain walk east from standing, the yardstick.
fn walking_slip() -> Option<f64> {
	let mut game = game_facing(PlayerSpeedSource::ClipTravel, 0.0)?;
	for _ in 0..30 {
		game.tick();
	}
	game.keys("E", false, false);
	for _ in 0..WALK_SETTLE_UPDATES {
		game.tick();
	}
	Some(measure(&mut game, MEASURED_UPDATES).slip)
}

#[test]
fn the_stance_foot_of_an_aiming_walker_moves_against_the_body_at_the_body_speed() {
	let Some(yardstick) = walking_slip() else {
		return;
	};
	let mut worst = (0.0f64, String::new());
	let mut least_agreeing = (1.0f64, String::new());
	for facing in FACINGS {
		for keys in KEY_DIRECTIONS {
			let Some(mut game) = aiming_player(facing, keys) else {
				return;
			};
			for _ in 0..SETTLE_UPDATES {
				game.tick();
			}
			let travel = measure(&mut game, MEASURED_UPDATES);
			let label = format!("facing {facing:.2} keys {keys}");
			if travel.slip > worst.0 {
				worst = (travel.slip, label.clone());
			}
			if travel.agreeing < least_agreeing.0 {
				least_agreeing = (travel.agreeing, label);
			}
		}
	}
	eprintln!(
		"walking slip {yardstick:.3}; aiming: worst slip {:.3} at {}, least agreeing share {:.3} at {}",
		worst.0, worst.1, least_agreeing.0, least_agreeing.1
	);
	assert!(worst.0 <= yardstick + SLIP_ALLOWANCE, "the feet slide: {:.3} at {}", worst.0, worst.1);
	assert!(
		least_agreeing.0 >= LEAST_AGREEING_SHARE,
		"the stance foot goes the wrong way: {:.3} at {}",
		least_agreeing.0,
		least_agreeing.1
	);
}

/// The keys that need no turn of the body when the aim is let go: within a quarter turn of the facing (ahead and to the near side).
const KEYS_WITHOUT_A_TURN: [&str; 4] = ["E", "SE", "NE", "N"];

#[test]
fn the_feet_keep_their_hold_in_the_first_updates_after_the_aim_is_let_go() {
	let Some(yardstick) = walking_slip() else {
		return;
	};
	for keys in KEYS_WITHOUT_A_TURN {
		let Some(mut game) = aiming_player(0.0, keys) else {
			return;
		};
		for _ in 0..SETTLE_UPDATES {
			game.tick();
		}
		*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim::default();
		let travel = measure(&mut game, RELEASE_UPDATES);
		eprintln!(
			"released at keys {keys}: slip {:.3}, agreeing {:.2}",
			travel.slip, travel.agreeing
		);
		assert!(
			travel.slip <= yardstick + SLIP_ALLOWANCE,
			"{keys}: the feet slide ({:.3})",
			travel.slip
		);
		assert!(travel.agreeing >= LEAST_AGREEING_SHARE, "{keys}: the foot goes the wrong way");
	}
}
