//! Plan: the pose of each 3D body. Until the animation plugin's pose reaches the renderer the body is in its bind pose.

use std::sync::Arc;

use pz_entities::{In, Out, Res};

use crate::character_model::{bind_pose_palette, body_signature, skin_palette_of_pose};
use crate::ecs::handoffs::{CharacterBodies, PosedBodies};
use crate::ecs::resources::played_body::PlayedBody;
use crate::types::posed_body::PosedBody;

/// Gives each body the skin palette of the played character's pose (the host's [`PlayedBody::pose`] on the body's own skeleton), or its bind pose.
pub fn pose_characters(
	bodies: In<CharacterBodies>,
	played: Res<PlayedBody>,
	mut posed: Out<PosedBodies>,
) {
	for body in &bodies.0 {
		let palette = Arc::new(match &played.pose {
			Some(pose) => skin_palette_of_pose(&body.model, &pose.skeleton, &pose.local),
			None => bind_pose_palette(&body.model),
		});
		posed.0.push(PosedBody {
			signature: body_signature(&body.placement, &palette),
			model: body.model.clone(),
			placement: body.placement,
			footprint: body.footprint.clone(),
			palette,
			own_tile: body.own_tile,
		});
	}
}

#[cfg(test)]
mod tests {
	use std::sync::Arc;

	use pz_skeleton::{BoneSpec, BoneTransform, Mat4, Skeleton};

	use crate::character_model::{BodyModel, ModelVertex, skin_palette_of_pose};
	use crate::character_model::{BodyPose, BodySex, bind_pose_palette};

	fn one_bone_model() -> BodyModel {
		BodyModel {
			sex: BodySex::Male,
			vertices: vec![ModelVertex {
				position: [0.0; 3],
				normal: [0.0, 1.0, 0.0],
				uv: [0.0; 2],
				bones: [0; 4],
				weights: [1.0, 0.0, 0.0, 0.0],
			}],
			indices: vec![0, 0, 0],
			texture: pz_assets::RgbaImage {
				width: 1,
				height: 1,
				pixels: vec![255; 4],
			},
			bone_names: vec!["root".to_owned()],
			bone_offsets: vec![Mat4::IDENTITY.to_cols_array()],
		}
	}

	/// The pose of the animation plugin on a skeleton gives the palette that moves the vertices of the bone; the rest pose gives the bind palette.
	#[test]
	fn a_pose_moves_the_palette_off_the_bind_pose_and_the_rest_pose_does_not() {
		let skeleton = Arc::new(
			Skeleton::new(vec![BoneSpec {
				name: "root".to_owned(),
				parent: None,
				rest: Mat4::IDENTITY,
			}])
			.unwrap(),
		);
		let model = one_bone_model();
		let rest: Arc<[BoneTransform]> = Arc::from(vec![BoneTransform::IDENTITY]);
		let rest_pose = BodyPose {
			skeleton: skeleton.clone(),
			local: rest,
		};
		assert_eq!(
			skin_palette_of_pose(&model, &rest_pose.skeleton, &rest_pose.local),
			bind_pose_palette(&model)
		);
		let mut moved = BoneTransform::IDENTITY;
		moved.position.x = 0.5;
		let moved_pose = BodyPose {
			skeleton,
			local: Arc::from(vec![moved]),
		};
		let palette = skin_palette_of_pose(&model, &moved_pose.skeleton, &moved_pose.local);
		assert_ne!(palette, bind_pose_palette(&model));
		assert_eq!(palette.matrices[0][12], 0.5);
		assert_ne!(moved_pose, rest_pose);
	}
}
