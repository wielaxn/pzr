//! What one track did in one update, for the systems after the one that moved it.

/// A track's movement in time during one update.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackStep {
	pub layer: usize,
	/// The node the track belongs to: its animation state and place in the state's list, and whether the track is the node's primary one.
	pub state: String,
	pub node: usize,
	pub primary: bool,
	/// The node was started in this update.
	pub node_started: bool,
	/// The track stopped at the end of a clip that does not loop, in this update.
	pub finished: bool,
	/// The track reached the moment its node's `End` event fires (animation-state AS19): the clip ended or looped, or, for a node that
	/// fades out early (`m_EarlyTransitionOut`), the clip came within the node's fall time of its end.
	pub end_reached: bool,
	/// The clip is a one-shot that has played to its end: on a layer above 0 it no longer counts for the movement, the turn or the mix
	/// (animation-clips AC11), so it cannot hold the actor still.
	pub ended: bool,
	/// The node is fading out: it fires no events.
	pub leaving: bool,
	pub priority: i32,
	pub clip: String,
	/// The time before the step, after the sync (animation-state AS17), and the time after it, in seconds of the clip.
	pub from: f32,
	pub to: f32,
	/// The clip played past its end and started again.
	pub wrapped: bool,
	/// The final weight of the track: node weight times blend field share.
	pub weight: f32,
	/// The weight the track has on the root-motion bone: 1 on the root layer, the node's bone weight on a sub-layer (animation-state AS18).
	/// A sub-layer node that does not list the bone moves nothing and leaves the budget to the layers below. Filled in after the step
	/// (`logic::root_bone_weight`), 1 until then.
	pub root_bone_weight: f32,
	/// The node's root-motion rule: the bone, the axis letter, whether the clip's movement moves the actor.
	pub deferred_bone: String,
	pub deferred_axis: String,
	pub use_deferred_movement: bool,
	/// The node turns the body by the clip's own rotation of the root bone, scaled (animation-state AS23).
	pub use_deferred_rotation: bool,
	pub deferred_rotation_scale: f32,
	pub reversed: bool,
}
