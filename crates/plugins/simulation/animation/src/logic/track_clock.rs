//! The time of the tracks of a layer: sync, then one step each (animation-state AS17, animation-clips AC7).

use pz_data_characters::animsets::AnimNode;
use pz_skeleton::{TimeAdvance, advance_track_time};

use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::{Layer, LiveNode, TrackStep};

/// Looping tracks of one layer with sync tracking on are kept in step: the track of the highest weight is the sync track and every other
/// one is moved to the same fraction of its own duration (AS17). Held nodes do not take part.
fn sync_looping_tracks(
	layer: &mut Layer,
	kind: &KindAnimation,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	let mut leader: Option<(f32, f32)> = None;
	for live in layer.nodes.iter().filter(|live| !live.held) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		if !(node.looped && node.sync_tracking) {
			continue;
		}
		for track in &live.tracks {
			let (Some(duration), weight) = (duration_of(&track.clip), live.weight() * track.share)
			else {
				continue;
			};
			if duration > 0.0 && leader.is_none_or(|(best, _)| weight > best) {
				leader = Some((weight, track.time / duration));
			}
		}
	}
	let Some((_, fraction)) = leader else {
		return;
	};
	for live in layer.nodes.iter_mut().filter(|live| !live.held) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		if !(node.looped && node.sync_tracking) {
			continue;
		}
		for track in &mut live.tracks {
			if let Some(duration) = duration_of(&track.clip) {
				track.time = fraction * duration;
			}
		}
	}
}

/// Moves every playing track of the layer by `seconds` times its node's speed, after the sync, and reports each step.
pub fn advance_layer_tracks(
	layer: &mut Layer,
	layer_index: usize,
	kind: &KindAnimation,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> Vec<TrackStep> {
	sync_looping_tracks(layer, kind, duration_of);
	let mut steps = Vec::new();
	for live in layer.nodes.iter_mut().filter(|live| !live.held) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		steps.extend(advance_node_tracks(live, node, layer_index, seconds, duration_of));
	}
	for transition in &mut layer.transitions {
		steps.extend(advance_transition(transition, kind, layer_index, seconds, duration_of));
	}
	steps
}

fn advance_node_tracks(
	live: &mut LiveNode,
	node: &AnimNode,
	layer_index: usize,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> Vec<TrackStep> {
	let weight = live.weight();
	let started = live.fresh;
	live.fresh = false;
	let mut steps = Vec::new();
	for track in &mut live.tracks {
		let from = track.time;
		let duration = duration_of(&track.clip).unwrap_or(0.0);
		let moved = advance_track_time(from, seconds * live.speed, duration, node.looped);
		track.time = moved.position;
		track.finished = !node.looped && duration > 0.0 && track.time >= duration;
		let end_reached = reaches_end_event(node, live.speed, duration, from, &moved);
		steps.push(TrackStep {
			layer: layer_index,
			state: live.state.clone(),
			node: live.node,
			primary: track.primary,
			node_started: started,
			finished: moved.finished,
			end_reached,
			ended: track.finished,
			leaving: live.leaving,
			priority: node.priority,
			clip: track.clip.clone(),
			from,
			to: moved.position,
			wrapped: moved.looped,
			weight: weight * track.share,
			root_bone_weight: 1.0,
			deferred_bone: node.deferred_bone.clone(),
			deferred_axis: node.deferred_axis.clone(),
			use_deferred_movement: node.use_deferred_movement,
			use_deferred_rotation: node.use_deferred_rotation,
			deferred_rotation_scale: node.deferred_rotation_scale,
			reversed: node.reversed,
		});
	}
	steps
}

/// AS19: the moment a node's `End` event fires in this step: the track looped or finished, or, for a node that fades out early, the track
/// crossed the point that is its fall time (in clip seconds: the time times the node's speed) before the end of the clip.
fn reaches_end_event(
	node: &AnimNode,
	speed: f32,
	duration: f32,
	from: f32,
	moved: &TimeAdvance,
) -> bool {
	if !node.early_transition_out || node.looped || duration <= 0.0 {
		return moved.looped || moved.finished;
	}
	let early = duration - node.own_fall_seconds() * speed;
	from < early && moved.position >= early
}

/// A transition clip plays once at its speed with the priority and root-motion rule of the node it came from.
fn advance_transition(
	transition: &mut crate::types::TransitionTrack,
	kind: &KindAnimation,
	layer_index: usize,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> Option<TrackStep> {
	let node = kind.node(&transition.source_state, transition.source_node)?;
	let from = transition.time;
	let duration = duration_of(&transition.clip).unwrap_or(0.0);
	let moved = advance_track_time(from, seconds * transition.speed, duration, false);
	transition.time = moved.position;
	Some(TrackStep {
		layer: layer_index,
		state: transition.source_state.clone(),
		node: transition.source_node,
		primary: false,
		node_started: false,
		finished: moved.finished,
		end_reached: false,
		ended: false,
		leaving: true,
		priority: node.priority,
		clip: transition.clip.clone(),
		from,
		to: moved.position,
		wrapped: false,
		weight: transition.weight(),
		root_bone_weight: 1.0,
		deferred_bone: node.deferred_bone.clone(),
		deferred_axis: node.deferred_axis.clone(),
		use_deferred_movement: node.use_deferred_movement,
		use_deferred_rotation: node.use_deferred_rotation,
		deferred_rotation_scale: node.deferred_rotation_scale,
		reversed: false,
	})
}
