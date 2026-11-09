use crate::skeleton::Skeleton;

/// The bones that are re-parented and their new parents, in the order they are made (spec animation-clips AC20b).
const REPARENTED_NAMES: [(&str, &str); 6] = [
	("Bip01_L_Thigh", "Bip01"),
	("Bip01_R_Thigh", "Bip01"),
	("Bip01_L_Clavicle", "Bip01_Spine1"),
	("Bip01_R_Clavicle", "Bip01_Spine1"),
	("Bip01_Prop1", "Bip01_R_Hand"),
	("Bip01_Prop2", "Bip01_L_Hand"),
];

/// A bone that hangs on another bone than its own parent for the pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReparentedBone {
	pub bone: usize,
	pub new_parent: usize,
}

/// The six re-parented bones of a person's skeleton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReparentedBones(pub [ReparentedBone; 6]);

impl ReparentedBones {
	/// The re-parented bones of `skeleton`, or `None` when it lacks any of them or of their new parents.
	pub fn find(skeleton: &Skeleton) -> Option<Self> {
		let mut found = [ReparentedBone {
			bone: 0,
			new_parent: 0,
		}; 6];
		for (slot, (bone, new_parent)) in found.iter_mut().zip(REPARENTED_NAMES) {
			*slot = ReparentedBone {
				bone: skeleton.index_of(bone)?,
				new_parent: skeleton.index_of(new_parent)?,
			};
		}
		Some(Self(found))
	}
}
