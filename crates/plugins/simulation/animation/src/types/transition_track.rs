//! The clip an entry plays between two nodes (animation-state AS14, AS32).

use pz_skeleton::ease;

/// The clip of a made node's entry in: plays once while the node waits (is held), in the layer of the node.
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionTrack {
	pub clip: String,
	pub time: f32,
	pub speed: f32,
	/// The node that came up and waits: its id in the layer, which a second node of the same definition does not share.
	pub target: u32,
	/// The node that gave way, whose priority and bone weights the clip plays with: its animation state and index.
	pub source_state: String,
	pub source_node: usize,
	/// The seconds the clip takes to fade in and to fade out.
	pub blend_in: f32,
	pub blend_out: f32,
	/// How far up its ramp the clip is, 0 to 1; the weight is the ease curve of it.
	pub progress: f32,
	/// The clip is fading out now: its node gives way, the entry's conditions fail or the clip is near its end.
	pub fading_out: bool,
	/// The clip is near its end: it fades out for good.
	pub ending: bool,
	/// The fade-out reached 0 in an earlier update.
	pub faded_out: bool,
	/// The fade-out reached 0 an update ago: the entry is dropped in this update, after the node's progress moved.
	pub expired: bool,
}

impl TransitionTrack {
	pub fn weight(&self) -> f32 {
		ease(self.progress)
	}
}
