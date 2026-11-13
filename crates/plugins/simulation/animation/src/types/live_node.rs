//! A node of an animation state that is playing, fading in or fading out.

use pz_skeleton::ease;

use super::found_entry::FoundEntry;
use super::live_track::LiveTrack;

/// A node that is alive in a layer.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveNode {
	/// A number no other node of the layer has had, which a transition clip names the node it waits for by.
	pub id: u32,
	/// The animation state the node belongs to, and its place in that state's node list.
	pub state: String,
	pub node: usize,
	pub name: String,
	/// The node is no longer chosen and fades out.
	pub leaving: bool,
	/// The layer was given another state, or none, while the node lived: it only falls to its removal and is never chosen again
	/// (animation-state AS27). A node that is only inactive because its conditions failed while the layer's state stayed may be chosen
	/// again.
	pub handed_over: bool,
	/// A transition clip plays before the node starts: its tracks stand at the start and its progress does not move (animation-state AS14).
	pub held: bool,
	/// How far up its ramp the node is, 0 to 1: it goes up while the node is chosen and down while it is not, each over its own time
	/// (animation-state AS13, AS31, AS33). The weight is the ease curve of it.
	pub progress: f32,
	/// The entry the node was made through: the rise time comes from it for the node's whole life, every return included (AS31, AS34).
	pub entry_in: Option<FoundEntry>,
	/// The entry of a node that came up while this one gave way: the fall time comes from it (AS33).
	pub entry_out: Option<FoundEntry>,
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
			ease(self.progress)
		}
	}
}
