//! The clip of an entry: its life while the node it came up with waits, and the removal of nodes it holds back (animation-state AS32, AS35).

use super::conditions::{NodeNames, node_conditions_hold};
use super::entry_search::Spot;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::{Layer, LiveNode, TransitionTrack};

/// A node whose weight is at most this and that is not active is removed, unless a clip of its entry is still louder (AS35).
pub const REMOVE_BELOW_WEIGHT: f32 = 0.01;

/// AS32: the clip of a made node's entry in starts in the update the node is made and plays once at the speed of the entry (or of the node);
/// the node waits, held at weight 0, while the clip fades in and holds. The clip belongs to the layer of the made node.
pub fn start_entry_clip(
	layers: &mut [Layer],
	kind: &KindAnimation,
	new: Spot,
) {
	let target = &mut layers[new.0].nodes[new.1];
	let Some(entry) = target.entry_in.clone() else {
		return;
	};
	let (Some(clip), Some(node)) = (&entry.transition.clip, kind.node(&target.state, target.node))
	else {
		return;
	};
	target.held = true;
	let track = TransitionTrack {
		clip: clip.clone(),
		time: 0.0,
		speed: entry.transition.speed_scale.unwrap_or(target.speed),
		target: target.id,
		source_state: entry.source_state,
		source_node: entry.source_node,
		blend_in: entry.transition.blend_in.unwrap_or(0.0),
		blend_out: entry.transition.blend_out.unwrap_or(node.blend_in),
		progress: 0.0,
		fading_out: false,
		ending: false,
		faded_out: false,
		expired: false,
	};
	layers[new.0].transitions.push(track);
}

/// Whether the clip of the entry the node was made through is still alive.
pub fn entry_clip_lives(
	clips: &[TransitionTrack],
	node_id: u32,
) -> bool {
	clips.iter().any(|track| track.target == node_id)
}

/// How loud the clip of the entry of a node is (0 when there is none).
fn entry_clip_weight(
	layer: &Layer,
	node_id: u32,
) -> f32 {
	layer
		.transitions
		.iter()
		.filter(|track| track.target == node_id)
		.map(TransitionTrack::weight)
		.fold(0.0, f32::max)
}

/// AS35: at the start of an update a live node is removed when it is not active, its weight is at most 0.01 and no clip of its entry is louder than that: a node held
/// at weight 0 by a clip that is fading in or holding stays.
pub fn remove_faded_nodes(layer: &mut Layer) {
	let loud_clips: Vec<u32> = layer
		.nodes
		.iter()
		.filter(|live| entry_clip_weight(layer, live.id) > REMOVE_BELOW_WEIGHT)
		.map(|live| live.id)
		.collect();
	layer.nodes.retain(|live| {
		!(live.leaving && live.weight() <= REMOVE_BELOW_WEIGHT && !loud_clips.contains(&live.id))
	});
}

/// One update of every clip of an entry in the layer: it fades in while its node is active and its entry's conditions pass and fades out
/// when they stop, when the node is not active and when the clip is near its end; the node is held while the clip fades in or holds. The
/// entry is dropped at once when the clip has played to its length before the fade-out finished (the node then rises over its own blend
/// time in this update), and in the update after the fade-out reached 0 ([`drop_expired_clips`], after the nodes' progress moved).
pub fn step_entry_clips(
	layer: &mut Layer,
	kind: &KindAnimation,
	variables: &AnimationVariables,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	let mut tracks = std::mem::take(&mut layer.transitions);
	tracks.retain_mut(|track| {
		step_entry_clip(track, &mut layer.nodes, kind, variables, seconds, duration_of)
	});
	layer.transitions = tracks;
}

/// The clips whose fade-out reached 0 an update ago are dropped; the node's progress has moved with them alive.
pub fn drop_expired_clips(layer: &mut Layer) {
	layer.transitions.retain(|track| !track.expired);
}

/// One update of one clip; false when the entry is dropped at once.
fn step_entry_clip(
	track: &mut TransitionTrack,
	nodes: &mut [LiveNode],
	kind: &KindAnimation,
	variables: &AnimationVariables,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> bool {
	if track.faded_out {
		track.expired = true;
		return true;
	}
	let duration = duration_of(&track.clip).unwrap_or(0.0);
	let Some(live) = nodes.iter_mut().find(|live| live.id == track.target) else {
		track.fading_out = true;
		step_clip_progress(track, seconds);
		return true;
	};
	if track.time >= duration {
		live.held = false;
		return false;
	}
	let wanted = !live.leaving && entry_conditions_hold(live, track, kind, variables);
	if !track.ending && duration - track.time <= track.blend_out * track.speed {
		track.ending = true;
		take_up_cycle(live, track.time / duration, duration_of);
	}
	track.fading_out = track.ending || !wanted;
	step_clip_progress(track, seconds);
	live.held = !track.fading_out;
	true
}

/// Whether the conditions of the entry still pass, with the node that gave way as `$source` and the node that came up as `$target`.
fn entry_conditions_hold(
	live: &LiveNode,
	track: &TransitionTrack,
	kind: &KindAnimation,
	variables: &AnimationVariables,
) -> bool {
	let (Some(entry), Some(source)) =
		(&live.entry_in, kind.node(&track.source_state, track.source_node))
	else {
		return true;
	};
	let names = NodeNames {
		this: &source.name,
		source: &source.name,
		target: &live.name,
	};
	node_conditions_hold(&entry.transition.conditions, variables, &names)
}

/// The clip goes up over its blend-in time while it fades in and down over its blend-out time while it fades out (a time of 0 jumps).
fn step_clip_progress(
	track: &mut TransitionTrack,
	seconds: f32,
) {
	if track.fading_out {
		let step = if track.blend_out > 0.0 {
			seconds / track.blend_out
		} else {
			1.0
		};
		track.progress = (track.progress - step).max(0.0);
		track.faded_out = track.progress <= 0.0;
	} else {
		let step = if track.blend_in > 0.0 {
			seconds / track.blend_in
		} else {
			1.0
		};
		track.progress = (track.progress + step).min(1.0);
	}
}

/// The node takes up its cycle at the phase the clip has reached when the clip begins to fade out (animation-state AS17, AS-T11).
fn take_up_cycle(
	live: &mut LiveNode,
	played: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	for track in &mut live.tracks {
		if let Some(own) = duration_of(&track.clip) {
			track.time = played * own;
		}
	}
}
