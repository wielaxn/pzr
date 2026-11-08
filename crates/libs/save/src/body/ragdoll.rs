//! Ragdoll bones of a body (spec save.corpse.001, K8).

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::Reader;
use crate::writer::Writer;

/// The most bones a body saves; a reader refuses a larger count.
pub const MAX_RAGDOLL_BONES: usize = 256;

/// One bone of a ragdoll body: its index and its pose.
#[derive(Debug, Clone, PartialEq)]
pub struct RagdollBone {
	/// The bone's index in the skeleton.
	pub index: i32,
	/// Position (x, y, z).
	pub position: [f32; 3],
	/// Rotation as a quaternion (x, y, z, w).
	pub rotation: [f32; 4],
	/// Scale (x, y, z).
	pub scale: [f32; 3],
}

impl RagdollBone {
	/// Reads the bone count and the bones. A dedicated server writes a count of 0.
	pub(crate) fn read_list(reader: &mut Reader) -> SaveResult<Vec<Self>> {
		let count = reader.length_i32("ragdoll bone count")?;
		if count > MAX_RAGDOLL_BONES {
			return Err(reader.error(SaveErrorKind::Invalid("ragdoll bone count above 256")));
		}
		reader.list(count, |r| {
			Ok(Self {
				index: r.i32()?,
				position: r.f32_array()?,
				rotation: r.f32_array()?,
				scale: r.f32_array()?,
			})
		})
	}

	/// Writes the bone count and the bones.
	pub(crate) fn write_list(writer: &mut Writer, bones: &[Self]) -> SaveResult<()> {
		if bones.len() > MAX_RAGDOLL_BONES {
			return Err(crate::writer::too_many("ragdoll bones", bones.len()));
		}
		writer.list_i32(bones, "ragdoll bones", |w, bone| {
			w.i32(bone.index);
			w.f32_array(&bone.position);
			w.f32_array(&bone.rotation);
			w.f32_array(&bone.scale);
			Ok(())
		})
	}
}
