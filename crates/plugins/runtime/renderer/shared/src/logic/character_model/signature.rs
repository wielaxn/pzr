//! A number that is equal for two bodies that are drawn the same.

use std::hash::{Hash, Hasher};

use std::sync::Arc;

use super::dressed_mesh::PosedMesh;
use super::placement::BodyPlacement;
use crate::types::body_shadow::BodyShadow;

/// The signature of a body's exact place, depth, facing, meshes, their colours, pose and shadow. Two bodies with the same signature draw the same pixels,
/// so a canvas that holds one needs no redraw for the other; it is never zero (zero marks the sprites of the world).
pub fn body_signature(
	placement: &BodyPlacement,
	meshes: &[PosedMesh],
	shadow: Option<&BodyShadow>,
) -> u64 {
	let mut hasher = std::collections::hash_map::DefaultHasher::new();
	// the place in the world, not in the picture: a larger canvas and the window's picture of the same body must agree
	let world_x = placement.feet_pixel.0 as i64 + placement.origin.0;
	let world_y = placement.feet_pixel.1 as i64 + placement.origin.1;
	world_x.hash(&mut hasher);
	world_y.hash(&mut hasher);
	placement.feet_key.to_bits().hash(&mut hasher);
	placement.angle.to_bits().hash(&mut hasher);
	placement.sex.hash(&mut hasher);
	for mesh in meshes {
		// the model's address stands for the model: a model is kept alive for as long as a mesh holds it
		(Arc::as_ptr(&mesh.model) as usize).hash(&mut hasher);
		mesh.tint.map(f32::to_bits).hash(&mut hasher);
		mesh.hue.to_bits().hash(&mut hasher);
		for matrix in &mesh.palette.matrices {
			matrix.map(f32::to_bits).hash(&mut hasher);
		}
	}
	if let Some(shadow) = shadow {
		shadow.strength.to_bits().hash(&mut hasher);
		shadow.height_levels.to_bits().hash(&mut hasher);
		[shadow.reach.half_width, shadow.reach.front, shadow.reach.back].map(f32::to_bits).hash(&mut hasher);
	}
	hasher.finish().max(1)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::character_model::{BodyModel, BodySex, SkinPalette};

	fn placement(angle: f32) -> BodyPlacement {
		BodyPlacement {
			feet_pixel: (640.0, 416.0),
			feet_key: 300.25,
			angle,
			sex: BodySex::Male,
			origin: (0, 0),
		}
	}

	fn model() -> Arc<BodyModel> {
		Arc::new(BodyModel {
			sex: BodySex::Male,
			vertices: Vec::new(),
			indices: Vec::new(),
			texture: pz_assets::RgbaImage {
				width: 1,
				height: 1,
				pixels: vec![255; 4],
			},
			bone_names: Vec::new(),
			bone_offsets: Vec::new(),
		})
	}

	fn mesh(
		model: &Arc<BodyModel>,
		palette: SkinPalette,
	) -> PosedMesh {
		PosedMesh {
			model: model.clone(),
			palette: Arc::new(palette),
			tint: [1.0; 3],
			hue: 0.0,
		}
	}

	#[test]
	fn the_same_body_has_the_same_signature_and_any_change_makes_another() {
		let model = model();
		let meshes = [mesh(&model, SkinPalette::identity(4))];
		let base = body_signature(&placement(0.5), &meshes, None);
		assert_eq!(base, body_signature(&placement(0.5), &meshes, None));
		assert_ne!(base, body_signature(&placement(0.6), &meshes, None));
		let mut moved = placement(0.5);
		moved.feet_key += 0.01;
		assert_ne!(base, body_signature(&moved, &meshes, None));
		// the same body in a picture that starts elsewhere in the world is the same body
		let mut shifted = placement(0.5);
		shifted.feet_pixel.0 -= 300.0;
		shifted.origin.0 += 300;
		assert_eq!(base, body_signature(&shifted, &meshes, None));
		let mut posed = SkinPalette::identity(4);
		posed.matrices[2][12] = 0.1;
		assert_ne!(base, body_signature(&placement(0.5), &[mesh(&model, posed)], None));
	}

	#[test]
	fn another_mesh_list_or_another_tint_makes_another_signature() {
		let (body, hair) = (model(), model());
		let palette = SkinPalette::identity(4);
		let alone = [mesh(&body, palette.clone())];
		let with_hair = [mesh(&body, palette.clone()), mesh(&hair, palette.clone())];
		let base = body_signature(&placement(0.5), &with_hair, None);
		assert_ne!(base, body_signature(&placement(0.5), &alone, None));
		let mut dyed = with_hair.clone();
		dyed[1].tint = [0.5, 0.4, 0.3];
		assert_ne!(base, body_signature(&placement(0.5), &dyed, None));
		let mut turned = with_hair.clone();
		turned[1].hue = 0.25;
		assert_ne!(base, body_signature(&placement(0.5), &turned, None));
	}
}
