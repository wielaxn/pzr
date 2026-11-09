//! The drawn pose of an aiming player that moves: the arms hang low and loose, as the aim stance's idle clip holds them, in every key
//! direction at every facing. A sub-layer node with no bone list plays on the default bones of animation-state AS18 and on everything
//! below them in the skeleton, the arms among them (the neck is their parent); reading the list as the named bones alone left the arms to
//! the strafing clips, and the clip of the strafe to the player's right holds both hands at the height of the shoulder, a raised forearm
//! with a fist.

#[path = "support/model_pose.rs"]
mod model_pose;
mod support;

use model_pose::{FACINGS, KEY_DIRECTIONS, aiming_player, bone_positions};
use pz_skeleton::{Mat4, Pose, sample_clip};
use support::player_game::Game;

const SHOULDERS: [&str; 2] = ["Bip01_L_UpperArm", "Bip01_R_UpperArm"];
const ELBOWS: [&str; 2] = ["Bip01_L_Forearm", "Bip01_R_Forearm"];
const HANDS: [&str; 2] = ["Bip01_L_Hand", "Bip01_R_Hand"];
/// The aim stance's idle clip: the pose the arms are meant to hang in.
const AIM_IDLE_CLIP: &str = "Bob_IdleAim1Hand";
/// How much of the idle clip's drop the arms must keep: half. The strafe clip that raises the hands lifts them by 0.2 above the idle's
/// gap, so a threshold at half the gap separates the two.
const KEPT_SHARE_OF_DROP: f32 = 0.5;
const SETTLE_UPDATES: usize = 20;
const WATCHED_UPDATES: usize = 130;

/// How far below the shoulder the elbow and the hand are in the aim idle clip (model units), per side.
fn idle_drops(game: &Game) -> Option<([f32; 2], [f32; 2])> {
	let clips = game.runner.resources.read::<pz_animation::ClipStore>()?;
	let (skeleton, clip, binding) =
		(clips.skeleton()?, clips.clip(AIM_IDLE_CLIP)?, clips.binding(AIM_IDLE_CLIP)?);
	let mut pose = Pose::identity(skeleton.len());
	sample_clip(skeleton, clip, binding, 0.0, &mut pose);
	let mut models = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(&pose, &mut models);
	let height = |name: &str| models[skeleton.index_of(name).unwrap()].w_axis.y;
	let drop = |bones: [&str; 2]| [0, 1].map(|side| height(SHOULDERS[side]) - height(bones[side]));
	Some((drop(ELBOWS), drop(HANDS)))
}

fn drops_now(game: &Game) -> Option<([f32; 2], [f32; 2])> {
	let [lu, ru, le, re, lh, rh] = bone_positions(
		game,
		[SHOULDERS[0], SHOULDERS[1], ELBOWS[0], ELBOWS[1], HANDS[0], HANDS[1]],
	)?;
	Some(([lu[1] - le[1], ru[1] - re[1]], [lu[1] - lh[1], ru[1] - rh[1]]))
}

#[test]
fn the_arms_of_an_aiming_walker_hang_as_low_as_the_aim_idle_clip_holds_them() {
	let mut worst = (f32::MAX, String::new());
	for facing in FACINGS {
		for keys in KEY_DIRECTIONS {
			let Some(mut game) = aiming_player(facing, keys) else {
				return;
			};
			let Some((elbow_drop, hand_drop)) = idle_drops(&game) else {
				return;
			};
			for update in 0..SETTLE_UPDATES + WATCHED_UPDATES {
				game.tick();
				if update < SETTLE_UPDATES {
					continue;
				}
				let (elbows, hands) = drops_now(&game).expect("a pose");
				for side in 0..2 {
					let hand_margin = hands[side] - KEPT_SHARE_OF_DROP * hand_drop[side];
					let elbow_margin = elbows[side] - KEPT_SHARE_OF_DROP * elbow_drop[side];
					let margin = hand_margin.min(elbow_margin);
					if margin < worst.0 {
						worst = (
							margin,
							format!("facing {facing:.2} keys {keys} update {update} side {side}"),
						);
					}
				}
			}
		}
	}
	eprintln!(
		"the least margin over the kept share of the idle clip's drop: {:.3} at {}",
		worst.0, worst.1
	);
	assert!(worst.0 >= 0.0, "an arm is held up: {:.3} short at {}", -worst.0, worst.1);
}

/// The weight the aim node (no bone list of its own) gives each bone: the default list of AS18, with the weight of each going to the bones
/// below it. The legs and the root bones have none, so the aim layer leaves the legs to the strafe clips and the movement to their travel.
#[test]
fn the_aim_node_plays_on_the_upper_body_and_leaves_the_legs_and_the_root_alone() {
	let Some(media) = support::media() else {
		return;
	};
	let library =
		pz_animation::install::load_animation_library(&media, &["player"]).expect("the data reads");
	let clips =
		pz_animation::install::load_clip_store(&media, &["Bob"], 4).expect("the clips read");
	let skeleton = clips.skeleton().expect("a skeleton");
	let kind = library.kind("player").expect("the player kind");
	let node = kind
		.set
		.state("aim-strafe")
		.and_then(|state| state.nodes.iter().find(|node| node.name == "aim"))
		.expect("the aim node");
	let weights = pz_animation::logic::pose_mixing::bone_weight_array(node, skeleton);
	let weight = |name: &str| weights[skeleton.index_of(name).expect(name)];
	for (bone, want) in [
		("Bip01_Spine1", 0.5),
		("Bip01_Neck", 1.0),
		("Bip01_Head", 1.0),
		("Bip01_L_UpperArm", 1.0),
		("Bip01_R_Hand", 1.0),
		("Bip01_BackPack", 1.0),
		("Bip01_Prop1", 1.0),
		("Bip01_Pelvis", 0.0),
		("Bip01_Spine", 0.0),
		("Bip01_L_Thigh", 0.0),
		("Bip01_R_Foot", 0.0),
		("Bip01", 0.0),
		("Translation_Data", 0.0),
	] {
		assert_eq!(weight(bone), want, "{bone}");
	}
}
