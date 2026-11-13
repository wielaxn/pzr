//! What the bone log notes of the player's bones at one update.

use pz_animation::logic::mixed_tracks::BoneMatrices;

/// A clip that was mixed into the pose.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackSample {
	pub clip: String,
	pub layer: u8,
	pub weight: f32,
	pub time: f32,
	/// The weight the track has on each bone.
	pub bone_weights: Vec<f32>,
	/// The clip's own local matrix of each bone at that time; empty when the log does not keep them.
	pub locals: Vec<[f32; 16]>,
}

/// The angle variables of the player (radians, east 0, south a quarter turn).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerAngles {
	/// The body angle.
	pub angle: f32,
	/// The angle the player wants to face, the forward direction.
	pub target_angle: f32,
	pub twist_angle: f32,
	pub shoulder_twist_angle: f32,
	pub target_twist_angle: f32,
	pub shoulder_twist_weight: f32,
	pub character_allows_twist: bool,
	pub aiming: bool,
}

/// The names and parents of the bones, once for a log.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneNames {
	pub names: Vec<String>,
	pub parents: Vec<Option<usize>>,
}

/// The player's bones after one update.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneSample {
	/// The update's number: the `n` of the position log's row of the same update.
	pub update: u64,
	pub player: PlayerAngles,
	pub bones: Vec<BoneMatrices>,
	pub tracks: Vec<TrackSample>,
}
