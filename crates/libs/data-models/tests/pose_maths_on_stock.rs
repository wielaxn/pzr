//! The pose maths of `pz-skeleton` on the stock clips: the conventions of the files, the skin offsets, and the root-motion speeds of
//! `tests/oracle/anim/check_root_motion.py` (spec animation-clips AC14, AC17, AC17b). Skipped when the install is not there.

mod common;

use common::{media_folder, stock_clip_file, stock_model_file};
use pz_skeleton::{
	BoneTransform, ClipBinding, DEFAULT_ROOT_MOTION_BONE, DeferredAxis, Mat4, MotionScales,
	SkinBinding, clip_speed, clip_travel, rotation_from_file_key, sample_clip, skin_matrices,
};

fn speed_of(media: &std::path::Path, clip_path: &str, node_speed: f32) -> f32 {
	let file = stock_clip_file(media, clip_path);
	let clip = &file.clips[0];
	let root = clip
		.track(DEFAULT_ROOT_MOTION_BONE)
		.expect("the clip has a root-motion bone");
	let travel = clip_travel(clip, root, DeferredAxis::Y);
	clip_speed(
		travel,
		clip.duration_seconds(),
		node_speed,
		MotionScales::default(),
	)
}

#[test]
fn the_walk_clips_reproduce_the_measured_speeds_within_one_percent() {
	let Some(media) = media_folder() else { return };
	// (clip, node speed from the stock nodes, measured tiles per second), spec AC17 and AC17b. The player rows are the client-rates G2
	// lines at the full variable: walk 1.4609 + 0.8985, run 2.3576 + 2.8585, sprint 3.2858 + 3.0487, slowest walk 1.4609.
	let rows = [
		("Bob/Bob_WalkSlow", 1.04, 1.4609),
		("Bob/Bob_Walk", 1.04, 1.4609 + 0.8985),
		("Bob/Bob_Run", 1.04, 2.3576 + 2.8585),
		("Bob/Bob_Sprint", 0.96, 3.2858 + 3.0487),
		("Zombie/Zombie_Walk", 0.92, 1.217),
		("Zombie/Zombie_Walk3", 0.80, 1.269),
		("Zombie/Zombie_Walk4", 0.60, 1.428),
		("Zombie/Zombie_Walk3", 0.92, 1.459),
		("Zombie/Zombie_Sprint", 0.80, 3.629),
		("Zombie/Zombie_Walk5", 0.80, 0.469),
		("Zombie/Zombie_Walk2", 0.64, 0.639),
		("Zombie/Zombie_Walk5", 0.72, 0.425),
	];
	for (clip, node_speed, measured) in rows {
		let predicted = speed_of(&media, clip, node_speed);
		let error = predicted / measured - 1.0;
		assert!(
			error.abs() < 0.01,
			"{clip} at node speed {node_speed}: predicted {predicted:.3}, measured {measured}, error {:+.2} %",
			error * 100.0
		);
	}
}

#[test]
fn a_rotation_key_and_the_rest_matrix_of_the_same_bone_agree_under_the_conjugate_reading() {
	let Some(media) = media_folder() else { return };
	let file = stock_clip_file(&media, "Bob/Bob_Walk");
	let skeleton = file.skeleton().unwrap();
	let clip = &file.clips[0];
	// These bones start the walk at their rest rotation (spec AC3 data: the first pelvis and spine keys).
	for bone in ["Bip01_Pelvis", "Bip01_Spine"] {
		let first_key = rotation_from_file_key(clip.rotations(clip.track(bone).unwrap())[0].value);
		let rest = skeleton.rest_pose()[skeleton.index_of(bone).unwrap()].rotation;
		assert!(
			first_key.dot(rest).abs() > 0.9999,
			"{bone}: key {first_key:?} against rest {rest:?}"
		);
	}
}

#[test]
fn the_bind_pose_clip_gives_identity_skin_matrices_for_the_body_mesh() {
	let Some(media) = media_folder() else { return };
	// The skin offsets are the inverse of the pose that the clip `Bob_TPose` holds at its first instant (the frames of a model or clip
	// file are a different rest pose). Sampling that instant, mixing nothing, and multiplying by the offsets must give the identity: this
	// checks the row/column convention, the quaternion reading, the scale-rotation-position order and the parent chain together.
	let clip_file = stock_clip_file(&media, "Bob/Bob_TPose");
	let skeleton = clip_file.skeleton().unwrap();
	let clip = &clip_file.clips[0];
	let skin = stock_model_file(&media, "Skinned/MaleBody")
		.meshes
		.remove(0)
		.skin
		.unwrap();

	let mut pose = vec![BoneTransform::IDENTITY; skeleton.len()];
	sample_clip(
		&skeleton,
		clip,
		&ClipBinding::new(&skeleton, clip),
		0.0,
		&mut pose,
	);
	let mut model = vec![Mat4::IDENTITY; skeleton.len()];
	skeleton.model_transforms(&pose, &mut model);
	let binding = SkinBinding::new(&skeleton, skin.bones.iter().map(|b| b.bone.as_str()));
	let offsets: Vec<Mat4> = skin
		.bones
		.iter()
		.map(|b| Mat4::from_cols_array(&b.offset))
		.collect();
	let mut palette = vec![Mat4::IDENTITY; skin.bones.len()];
	skin_matrices(&model, &binding, &offsets, &mut palette);

	for (matrix, bone) in palette.iter().zip(&skin.bones) {
		let worst = matrix
			.to_cols_array()
			.iter()
			.zip(Mat4::IDENTITY.to_cols_array())
			.map(|(a, b)| (a - b).abs())
			.fold(0.0, f32::max);
		assert!(
			worst < 3e-3,
			"{}: skin matrix off the identity by {worst}",
			bone.bone
		);
	}
	assert_eq!(
		skin.bones.len(),
		28,
		"every one of the body's skin bones is on the skeleton"
	);
}

#[test]
fn sampling_the_first_instant_of_a_clip_gives_a_pose_for_every_bone() {
	let Some(media) = media_folder() else { return };
	let file = stock_clip_file(&media, "Bob/Bob_Walk");
	let skeleton = file.skeleton().unwrap();
	let clip = &file.clips[0];
	let binding = ClipBinding::new(&skeleton, clip);
	let mut pose = vec![BoneTransform::IDENTITY; skeleton.len()];
	sample_clip(&skeleton, clip, &binding, 0.0, &mut pose);
	let root = skeleton.index_of("Translation_Data").unwrap();
	assert_eq!(pose[root].position.to_array(), [0.0, 0.0, 0.0]);
	sample_clip(
		&skeleton,
		clip,
		&binding,
		clip.duration_seconds(),
		&mut pose,
	);
	assert!(
		(pose[root].position.z + 0.944_882).abs() < 1e-5,
		"the root bone has travelled the clip's distance"
	);
}
