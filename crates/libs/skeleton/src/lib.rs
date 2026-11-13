//! The pure maths of animated models: skeleton, clip sampler, pose mixer, skin matrices and root motion (spec `render/animation-clips.md`).
//!
//! Nothing here reads a file or touches the ECS or the GPU. The clip types ([`Clip`] and its keys) are plain data that the file readers
//! (`pz-data-models`) fill; the animation plugin calls these functions every update:
//!
//! 1. advance each track's clock ([`advance_track_time`]) and fade its weight ([`fade_weight`], [`ease`]);
//! 2. sample each track's clip ([`sample_clip`]);
//! 3. order the tracks ([`select_tracks`]) and mix them ([`mix_pose`]);
//! 4. turn the local pose into model transforms ([`Skeleton::model_transforms`]) and a mesh's skin palette ([`skin_matrices`]);
//! 5. read the character's movement from the root bone ([`root_motion_step`]);
//! 6. for a person, twist the spine toward the aim ([`twist_upper_body`]) and re-parent the legs, clavicles and held items
//!    ([`reparent_bones`]) before the model transforms.

mod blend;
mod clip;
mod ease;
mod mixer;
mod pose;
mod reparent;
mod root_motion;
mod sampler;
mod skeleton;
mod track_time;
mod twist;

pub use blend::blend_rotations;
pub use clip::{BoneTrack, Clip, ClipLibrary, Keyed, RotationKey, VectorKey};
pub use ease::{ease, fade_weight};
pub use glam::{self, Affine3A, Mat4, Quat, Vec3};
pub use mixer::{
	LAYER_COUNT, MAX_MIXED_TRACKS, MIN_BONE_CONTRIBUTION, MIN_TRACK_WEIGHT, MixTrack, mix_pose,
	normalise_first_layer, select_tracks, share_budget,
};
pub use pose::{
	BoneTransform, Pose, SKIN_PALETTE_SIZE, SkinBinding, blend_bones, pose_distance, skin_matrices,
};
pub use reparent::{ReparentedBone, ReparentedBones, reparent_bones};
pub use root_motion::{
	DEFAULT_ROOT_MOTION_BONE, DeferredAxis, MotionScales, TrackMovement, absolute_twist,
	clip_speed, clip_travel, root_motion_step, track_displacement, track_rotation,
	without_turn_since,
};
pub use sampler::{
	ClipBinding, rotation_from_file_key, sample_clip, sample_rotation, sample_vector,
};
pub use skeleton::{BoneSpec, MAX_BONES, Skeleton, SkeletonError};
pub use track_time::{TimeAdvance, advance_track_time, sample_time};
pub use twist::{
	TwistBones, TwistRequest, full_turn, heading, turn_bone_about_vertical, twist_step,
	twist_upper_body, wrap_angle,
};
