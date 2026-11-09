//! The aiming pose of the player: the spine twist and the re-parenting (animation-clips AC19b, AC19c, AC20b; ledger `anim.player.aimstance.001`).
//! With the right button held the stock draws the shoulders at one heading and the shoulder line at -68.9 degrees in every key direction
//! against the facing, however the strafe clip below is turned: the twist straightens the upper body and the legs keep the clip's pose.

#[path = "support/model_pose.rs"]
mod model_pose;
mod support;

use model_pose::{FACINGS, KEY_DIRECTIONS, aiming_player};
use pz_skeleton::{Mat4, heading};
use support::player_game::Game;

/// AC19c: the shoulder line ends at -68.9 degrees (measured -69.4 to -68.5) and the shoulders at 22.0 (21.2 to 22.3), with weapons or not, in
/// every one of the 64 pointer and key cases.
const SHOULDER_LINE_DEGREES: f32 = -68.9;
const SHOULDERS_DEGREES: f32 = 22.0;
const TOLERANCE_DEGREES: f32 = 1.5;
/// The stock's dumps are of the aim after this many updates of the keys.
const UPDATES: usize = 90;

fn model_matrices(game: &Game) -> Option<(pz_skeleton::Skeleton, Vec<Mat4>)> {
	let clips = game.runner.resources.read::<pz_animation::ClipStore>()?;
	let skeleton = clips.skeleton()?.clone();
	let pose = game.pose()?;
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(&pose, &mut models);
	Some((skeleton, models))
}

/// The heading in degrees of the shoulders' bone, and of the line from the left to the right upper arm.
fn shoulder_headings(game: &Game) -> Option<(f32, f32)> {
	let (skeleton, models) = model_matrices(game)?;
	let bone = |name: &str| skeleton.index_of(name).expect(name);
	let shoulders = heading(&models[bone("Bip01_Spine1")]).to_degrees();
	let line = models[bone("Bip01_R_UpperArm")].w_axis - models[bone("Bip01_L_UpperArm")].w_axis;
	Some((shoulders, line.x.atan2(line.z).to_degrees()))
}

#[test]
fn the_shoulders_and_the_shoulder_line_end_at_the_same_heading_in_every_case() {
	let mut worst = (0.0f32, String::new());
	for facing in FACINGS {
		for keys in KEY_DIRECTIONS {
			let Some(mut game) = aiming_player(facing, keys) else {
				return;
			};
			for _ in 0..UPDATES {
				game.tick();
			}
			let (shoulders, line) = shoulder_headings(&game).expect("a pose");
			let off =
				(shoulders - SHOULDERS_DEGREES).abs().max((line - SHOULDER_LINE_DEGREES).abs());
			if off > worst.0 {
				worst = (
					off,
					format!(
						"facing {facing:.2} keys {keys}: shoulders {shoulders:.1}, line {line:.1}"
					),
				);
			}
		}
	}
	eprintln!("the worst case is {:.2} degrees off: {}", worst.0, worst.1);
	assert!(worst.0 <= TOLERANCE_DEGREES, "{:.2} degrees off at {}", worst.0, worst.1);
}
