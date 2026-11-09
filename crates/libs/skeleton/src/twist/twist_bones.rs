use crate::skeleton::Skeleton;

/// The twist bones in the order they turn (spec animation-clips AC19b).
const TWIST_BONE_NAMES: [&str; 5] = [
	"Bip01_Pelvis",
	"Bip01_Spine",
	"Bip01_Spine1",
	"Bip01_Neck",
	"Bip01_Head",
];

/// The five twist bones of a skeleton, found by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwistBones {
	pub pelvis: usize,
	pub spine: usize,
	/// The shoulders' bone: turned a second time when the character aims.
	pub shoulders: usize,
	pub neck: usize,
	pub head: usize,
}

impl TwistBones {
	/// The twist bones of `skeleton`, or `None` when it lacks one (an animal's skeleton, a mannequin).
	pub fn find(skeleton: &Skeleton) -> Option<Self> {
		let [pelvis, spine, shoulders, neck, head] =
			TWIST_BONE_NAMES.map(|name| skeleton.index_of(name));
		Some(Self {
			pelvis: pelvis?,
			spine: spine?,
			shoulders: shoulders?,
			neck: neck?,
			head: head?,
		})
	}

	/// The bones in the order of their steps (spec AC19b): pelvis, spine, shoulders, neck, then the shoulders again when aiming, otherwise
	/// the head. The totals in steps are 1, 2, 4, 5, 5 when aiming and 1, 2, 3, 4, 5 when not.
	pub fn steps(&self, aiming: bool) -> [usize; 5] {
		let last = if aiming { self.shoulders } else { self.head };
		[self.pelvis, self.spine, self.shoulders, self.neck, last]
	}
}
