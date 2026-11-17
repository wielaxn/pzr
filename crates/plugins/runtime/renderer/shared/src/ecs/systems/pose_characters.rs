//! Plan: the pose of each 3D body. A character with no pose is in its bind pose.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{CharacterBodies, PosedBodies};
use crate::ecs::resources::played_body::PlayedBody;
use crate::types::posed_body::PosedBody;

/// Gives each body the palettes of the played character's pose (the host's [`PlayedBody::pose`] on the body's own skeleton), or its bind pose.
pub fn pose_characters(
	bodies: In<CharacterBodies>,
	played: Res<PlayedBody>,
	mut posed: Out<PosedBodies>,
) {
	for body in &bodies.0 {
		posed.0.push(PosedBody::of(body, played.pose.as_ref()));
	}
}

#[cfg(test)]
mod tests {
	use std::sync::Arc;

	use pz_skeleton::{BoneSpec, Mat4, Skeleton};

	use super::*;
	use crate::character_model::{
		BindPose, BodyModel, BodyPlacement, BodyPose, BodySex, DressedMesh, ModelVertex,
		body_footprint, model_space_of_pose,
	};
	use crate::types::body_to_draw::BodyToDraw;

	fn one_bone_model(bone: &str) -> Arc<BodyModel> {
		Arc::new(BodyModel {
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
			bone_names: vec![bone.to_owned()],
			bone_offsets: vec![Mat4::IDENTITY.to_cols_array()],
		})
	}

	fn skeleton() -> Arc<Skeleton> {
		Arc::new(
			Skeleton::new(vec![
				BoneSpec {
					name: "root".to_owned(),
					parent: None,
					rest: Mat4::IDENTITY,
				},
				BoneSpec {
					name: "head".to_owned(),
					parent: Some(0),
					rest: Mat4::from_translation(pz_skeleton::Vec3::new(0.0, 0.9, 0.0)),
				},
			])
			.unwrap(),
		)
	}

	fn body_of(
		skeleton: &Arc<Skeleton>,
		meshes: Vec<DressedMesh>,
	) -> BodyToDraw {
		let footprint = body_footprint(&meshes[0].model);
		BodyToDraw {
			meshes: meshes.into(),
			rest: Arc::new(BindPose {
				skeleton: skeleton.clone(),
				model_space: model_space_of_pose(skeleton, skeleton.rest_pose()),
			}),
			placement: BodyPlacement {
				feet_pixel: (0.0, 0.0),
				feet_key: 0.0,
				angle: 0.0,
				sex: BodySex::Male,
				origin: (0, 0),
			},
			footprint,
			own_tile: (0, 0, 0),
			shadow: None,
		}
	}

	/// A body of the body mesh and a static garment on the head bone: each mesh gets the palette of its own bones from the one pose, in the order given.
	#[test]
	fn every_mesh_gets_the_palette_of_its_own_bones_from_the_one_pose() {
		let skeleton = skeleton();
		let body = one_bone_model("root");
		let cap = one_bone_model("head");
		let to_draw = body_of(
			&skeleton,
			vec![
				DressedMesh::plain(body.clone()),
				DressedMesh {
					model: cap.clone(),
					tint: [0.5, 0.25, 1.0],
					hue: 0.125,
				},
			],
		);
		let bound = PosedBody::of(&to_draw, None);
		assert_eq!(bound.meshes.len(), 2);
		assert!(
			Arc::ptr_eq(&bound.meshes[0].model, &body) && Arc::ptr_eq(&bound.meshes[1].model, &cap)
		);
		// at rest the body's root does not move and the carried cap stands at its bone, 0.9 up
		assert_eq!(bound.meshes[0].palette.matrices[0], Mat4::IDENTITY.to_cols_array());
		assert_eq!(bound.meshes[1].palette.matrices[0][13], 0.9);
		assert_eq!((bound.meshes[1].tint, bound.meshes[1].hue), ([0.5, 0.25, 1.0], 0.125));
		// a pose that moves the head bone moves the cap and leaves the root's mesh alone
		let mut moved = skeleton.rest_pose().to_vec();
		moved[1].position.x = 0.5;
		let pose = BodyPose {
			skeleton: skeleton.clone(),
			local: Arc::from(moved),
		};
		let posed = PosedBody::of(&to_draw, Some(&pose));
		assert_eq!(posed.meshes[0].palette, bound.meshes[0].palette);
		assert_eq!(posed.meshes[1].palette.matrices[0][12], 0.5);
		assert_ne!(posed.signature, bound.signature);
	}
}
