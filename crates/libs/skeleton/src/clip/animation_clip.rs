use super::{BoneTrack, RotationKey, VectorKey};

/// One animation clip: the keys of every animated bone.
///
/// The clip's name is the name of the animation set inside the file, not the file name (spec animation-clips AC4). All keys of the
/// clip live in three lists (`rotation_keys`, `scale_keys`, `position_keys`) and each bone track points into them, so a clip is
/// four allocations however many bones it has.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
	/// The animation set's name.
	pub name: String,
	/// Ticks in one second (4,800 in every stock file).
	pub ticks_per_second: u32,
	/// The time of the last key of any bone, in ticks.
	pub last_tick: u32,
	/// One entry per animated bone, in the file's order.
	pub bones: Vec<BoneTrack>,
	/// All rotation keys, bone after bone.
	pub rotation_keys: Vec<RotationKey>,
	/// All scale keys, bone after bone.
	pub scale_keys: Vec<VectorKey>,
	/// All position keys, bone after bone.
	pub position_keys: Vec<VectorKey>,
}

impl Clip {
	/// The clip's length in seconds (the last key tick over the tick rate).
	pub fn duration_seconds(&self) -> f32 {
		self.last_tick as f32 / self.ticks_per_second as f32
	}

	/// The track of a bone, matched ignoring case.
	pub fn track(&self, bone: &str) -> Option<&BoneTrack> {
		self.bones
			.iter()
			.find(|t| t.bone.eq_ignore_ascii_case(bone))
	}

	/// The rotation keys of a track.
	pub fn rotations(&self, track: &BoneTrack) -> &[RotationKey] {
		&self.rotation_keys[track.rotation.start as usize..track.rotation.end as usize]
	}

	/// The scale keys of a track.
	pub fn scales(&self, track: &BoneTrack) -> &[VectorKey] {
		&self.scale_keys[track.scale.start as usize..track.scale.end as usize]
	}

	/// The position keys of a track.
	pub fn positions(&self, track: &BoneTrack) -> &[VectorKey] {
		&self.position_keys[track.position.start as usize..track.position.end as usize]
	}
}
