//! A node of an animation state that is playing, fading in or fading out.

use super::live_track::LiveTrack;
use super::node_fade::NodeFade;

/// A node that is alive in a layer.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveNode {
	/// The animation state the node belongs to, and its place in that state's node list.
	pub state: String,
	pub node: usize,
	pub name: String,
	/// The node is no longer chosen and fades out.
	pub leaving: bool,
	/// A transition clip plays before the node starts: its tracks stand at the start and its weight stays 0 (animation-state AS14).
	pub held: bool,
	pub fade: NodeFade,
	/// The playing speed fixed when the node started (animation-state AS15).
	pub speed: f32,
	/// The node has not yet had an update: its `Start` events fire in it.
	pub fresh: bool,
	pub tracks: Vec<LiveTrack>,
}

impl LiveNode {
	/// The weight of the node now.
	pub fn weight(&self) -> f32 {
		if self.held {
			0.0
		} else {
			self.fade.weight()
		}
	}
}
