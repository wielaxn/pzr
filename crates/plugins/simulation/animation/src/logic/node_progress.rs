//! How long a node takes to rise and to fall, and one update's step of its progress (animation-state AS13, AS31, AS33).

use pz_data_characters::animsets::AnimNode;

use crate::types::LiveNode;

/// The seconds the node takes to go from 0 to 1, read afresh every update from the entry it was made through (AS31):
/// - no entry: the node's blend time;
/// - an entry without a clip: its blend-in time, else its blend-out time, else the node's blend time, for the node's whole life;
/// - an entry with a clip: its blend-out time (else the node's blend time) while the clip lives, the node's blend time after.
pub fn rise_seconds(
	live: &LiveNode,
	node: &AnimNode,
	entry_clip_lives: bool,
) -> f32 {
	let Some(entry) = &live.entry_in else {
		return node.blend_in;
	};
	let transition = &entry.transition;
	if transition.clip.is_some() {
		return if entry_clip_lives {
			transition.blend_out.unwrap_or(node.blend_in)
		} else {
			node.blend_in
		};
	}
	transition.blend_in.or(transition.blend_out).unwrap_or(node.blend_in)
}

/// The seconds the node takes to go from 1 to 0, read afresh every update from the entry of the node that came up while it gave way (AS33):
/// - no entry: the node's own fall time;
/// - an entry without a clip: its blend-out time, else its blend-in time, else the node's own;
/// - an entry with a clip: its blend-in time, else the node's own.
pub fn fall_seconds(
	live: &LiveNode,
	node: &AnimNode,
) -> f32 {
	let own = node.own_fall_seconds();
	let Some(entry) = &live.entry_out else {
		return own;
	};
	let transition = &entry.transition;
	if transition.clip.is_some() {
		return transition.blend_in.unwrap_or(own);
	}
	transition.blend_out.or(transition.blend_in).unwrap_or(own)
}

/// One update of a node's progress: up by the update's seconds over the rise time while the node is chosen, down over the fall time while
/// it is not. A time of 0 jumps at once.
pub fn step_progress(
	live: &mut LiveNode,
	seconds: f32,
	rise: f32,
	fall: f32,
) {
	live.progress = if live.leaving {
		go_down(live.progress, seconds, fall)
	} else {
		go_up(live.progress, seconds, rise)
	};
}

fn go_up(
	progress: f32,
	seconds: f32,
	time: f32,
) -> f32 {
	if time <= 0.0 {
		return 1.0;
	}
	(progress + seconds / time).min(1.0)
}

fn go_down(
	progress: f32,
	seconds: f32,
	time: f32,
) -> f32 {
	if time <= 0.0 {
		return 0.0;
	}
	(progress - seconds / time).max(0.0)
}
