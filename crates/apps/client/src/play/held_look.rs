//! What the hands add to the character's look: the model of a held item on its prop bone, or a bag's stand-in clothing mesh (spec held-items HI8 to
//! HI10). The renderer is told them as meshes after the garments, hair and beard.

use pz_actors::looks::assembly::{AttachmentValues, HeldCarrier, HeldMesh};
use pz_render_shared::character_model::{
	AttachmentPoint, LookMesh, MeshCarrier, NO_HUE, held_matrix,
};

/// One held mesh as the renderer is told it.
pub fn look_mesh_of_held(held: &HeldMesh) -> LookMesh {
	LookMesh {
		model: held.model.clone(),
		texture: held.texture.clone(),
		tint: held.tint,
		hue: NO_HUE,
		carrier: carrier_of(&held.carrier),
		cut: None,
	}
}

fn carrier_of(carrier: &HeldCarrier) -> MeshCarrier {
	match carrier {
		HeldCarrier::Skinned => MeshCarrier::Skinned,
		HeldCarrier::OnBone {
			bone,
			model_scale,
			item_attachment,
			body_attachment,
		} => MeshCarrier::PlacedOnBone {
			bone: bone.clone(),
			placement: held_matrix(
				*model_scale,
				item_attachment.map(point_of),
				body_attachment.map(point_of),
			)
			.to_cols_array(),
		},
	}
}

fn point_of(values: AttachmentValues) -> AttachmentPoint {
	AttachmentPoint {
		offset: values.offset,
		rotate: values.rotate,
		scale: values.scale,
	}
}
