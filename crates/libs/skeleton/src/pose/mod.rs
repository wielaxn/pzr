//! The pose data: bone transforms, a pose, and the skin palette built from one (spec animation-clips AC14).

mod blend_bones;
mod bone_pose;
mod bone_transform;
mod pose_distance;
mod skin_binding;
mod skin_matrices;

use crate::skeleton::MAX_BONES;

/// The size of the skin palette the shader holds (spec models-formats MF9).
pub const SKIN_PALETTE_SIZE: usize = MAX_BONES;

pub use blend_bones::blend_bones;
pub use bone_pose::Pose;
pub use bone_transform::BoneTransform;
pub use pose_distance::pose_distance;
pub use skin_binding::SkinBinding;
pub use skin_matrices::skin_matrices;
