//! The bones the aim shove's node plays on (weapon-melee PB8; animation-state AS18): the shove of an aiming player pushes with both arms, so the arms
//! carry the shove's weight 1 although the node's list ends with the whole body at 0.2.

mod support;

use pz_animation::install::{load_animation_library, load_clip_store};
use pz_animation::logic::pose_mixing::bone_weight_array;

// ledger: weapon.melee.shove.look.001
#[test]
fn the_aim_shove_plays_on_the_arms_at_full_weight_and_on_the_rest_of_the_body_at_a_fifth() {
	let Some(media) = support::media() else {
		return;
	};
	let library = load_animation_library(&media, &["player"]).expect("the data reads");
	let clips = load_clip_store(&media, &["Bob"], 4).expect("the clips read");
	let skeleton = clips.skeleton().expect("a skeleton");
	let kind = library.kind("player").expect("the player kind");
	let node = kind
		.set
		.state("shoveAim")
		.and_then(|state| state.nodes.iter().find(|node| node.name == "ShoveAim"))
		.expect("the aim shove's node");
	let weights = bone_weight_array(node, skeleton);
	let weight = |name: &str| weights[skeleton.index_of(name).expect(name)];
	for (bone, want) in [
		("Bip01_Spine1", 1.0),
		("Bip01_Neck", 1.0),
		("Bip01_L_UpperArm", 1.0),
		("Bip01_R_UpperArm", 1.0),
		("Bip01_L_Hand", 1.0),
		("Bip01_R_Hand", 1.0),
		("Bip01_Head", 1.0),
		("Bip01_Prop1", 1.0),
		("Bip01_Spine", 0.4),
		("Bip01_Pelvis", 0.2),
		("Bip01_L_Thigh", 0.2),
		("Bip01", 0.2),
	] {
		assert!((weight(bone) - want).abs() < 1e-6, "{bone}: {} against {want}", weight(bone));
	}
}
