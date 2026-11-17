//! A character body with the skin palettes it is drawn with.

use std::sync::Arc;

use pz_skeleton::Mat4;

use crate::character_model::{
	BodyFootprint, BodyPlacement, BodyPose, PosedMesh, body_signature, model_space_of_pose,
	reach_of_pose, skin_palette_of_model_space,
};
use crate::types::body_shadow::BodyShadow;
use crate::types::body_to_draw::BodyToDraw;

/// A body ready for the 3D pass: its meshes with their palettes, where it stands, and the signature of all of that.
#[derive(Debug, Clone)]
pub struct PosedBody {
	/// The meshes in drawing order, the body mesh first. They are all drawn at the body's placement, so they share its depth rule.
	pub meshes: Vec<PosedMesh>,
	pub placement: BodyPlacement,
	pub footprint: BodyFootprint,
	pub own_tile: (i32, i32, i32),
	/// The shadow on the ground, its quad grown to the pose's feet and head; `None`: none is drawn.
	pub shadow: Option<BodyShadow>,
	/// Equal for two bodies that are drawn the same (`character_model::footprint`).
	pub signature: u64,
}

impl PosedBody {
	/// Gives a body the palettes of a pose: each mesh makes its own from the one pose of the skeleton. A body with no pose is in its bind pose.
	pub fn of(
		body: &BodyToDraw,
		pose: Option<&BodyPose>,
	) -> PosedBody {
		// pzr:dev D125 a static mesh follows the transform of its carrying bone and gets no offset from an attachment of the item's own model script
		let (skeleton, model_space): (_, Vec<Mat4>) = match pose {
			Some(pose) => (&pose.skeleton, model_space_of_pose(&pose.skeleton, &pose.local)),
			None => (&body.rest.skeleton, body.rest.model_space.clone()),
		};
		let meshes: Vec<PosedMesh> = body
			.meshes
			.iter()
			.map(|mesh| PosedMesh {
				palette: Arc::new(skin_palette_of_model_space(&mesh.model, skeleton, &model_space)),
				model: mesh.model.clone(),
				tint: mesh.tint,
				hue: mesh.hue,
			})
			.collect();
		let shadow = body.shadow.as_ref().map(|shadow| BodyShadow {
			reach: reach_of_pose(skeleton, &model_space, &body.placement),
			..shadow.clone()
		});
		PosedBody {
			signature: body_signature(&body.placement, &meshes, shadow.as_ref()),
			meshes,
			placement: body.placement,
			footprint: body.footprint.clone(),
			own_tile: body.own_tile,
			shadow,
		}
	}
}
