//! One playing clip of a node.

/// A clip playing inside a node: its time and its share of the node's weight.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveTrack {
	pub clip: String,
	/// The entry of the node's blend field this track belongs to; `None` for the single track of a plain node.
	pub entry: Option<usize>,
	/// The clip is the node's own (the events fire from it).
	pub primary: bool,
	/// Seconds into the clip, after the last update.
	pub time: f32,
	/// The share of the node's weight the blend field gives this track now (animation-state AS16).
	pub share: f32,
	pub finished: bool,
}
