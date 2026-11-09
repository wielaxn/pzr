use crate::clip::Clip;
use crate::skeleton::Skeleton;

/// Which track of a clip animates which bone of a skeleton. Built once for a clip and a skeleton, then used for every sample.
///
/// A track for a bone the skeleton does not have is dropped; a bone without a track keeps its rest transform (spec animation-clips AC5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipBinding {
	track_of_bone: Vec<Option<usize>>,
}

impl ClipBinding {
	/// Matches the clip's tracks to the skeleton's bones by name, ignoring case.
	pub fn new(skeleton: &Skeleton, clip: &Clip) -> Self {
		let mut track_of_bone = vec![None; skeleton.len()];
		for (track_index, track) in clip.bones.iter().enumerate() {
			if let Some(bone) = skeleton.index_of(&track.bone) {
				track_of_bone[bone].get_or_insert(track_index);
			}
		}
		Self { track_of_bone }
	}

	/// The track that animates a bone.
	pub fn track_of(&self, bone: usize) -> Option<usize> {
		self.track_of_bone[bone]
	}
}
