use crate::pose::BoneTransform;

/// One playing track as the mixer sees it: its place in the order, its weight and the pose its clip gives at the current time.
#[derive(Debug, Clone, Copy)]
pub struct MixTrack<'a> {
	/// The layer: 0 is the root layer, higher layers are the sub-layers of the animation state (spec animation-state AS8).
	pub layer: u8,
	/// The node's priority inside the layer (default 5).
	pub priority: i32,
	/// The track's blend weight, 0 to 1 (the fade of its node, [`crate::ease`]).
	pub weight: f32,
	/// A track of a clip that does not loop and has played to its end.
	pub finished: bool,
	/// The weight of each bone on this track, for a sub-layer track; `None` is weight 1 on every bone (the root layer).
	pub bone_weights: Option<&'a [f32]>,
	/// The clip sampled at the track's time ([`crate::sample_clip`]).
	pub pose: &'a [BoneTransform],
}

impl MixTrack<'_> {
	/// The weight this track has on one bone: the track weight times the bone's weight.
	pub fn weight_on(&self, bone: usize) -> f32 {
		let bone_weight = self.bone_weights.map_or(1.0, |weights| weights[bone]);
		self.weight * bone_weight
	}
}
