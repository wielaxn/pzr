//! Starting, replacing and fading the nodes of a layer (animation-state AS13, AS14).

use pz_data_characters::animsets::AnimNode;

use super::blend_field::{field_shares, primary_entry};
use super::entry_clip::{
	drop_expired_clips, entry_clip_lives, remove_faded_nodes, start_entry_clip, step_entry_clips,
};
use super::entry_search::find_entries;
use super::node_progress::{fall_seconds, rise_seconds, step_progress};
use super::node_speed::node_speed;
use super::outline_ties::NodeTies;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::{Layer, LiveNode, LiveTrack};

/// The variable that says the character moves (a direction key is held).
const MOVING_VARIABLE: &str = "isMoving";

/// What the update of a layer found out for the caller.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayerReport {
	/// No node of the layer's state passes, for the first update since one did (the "no condition passes" signal).
	pub no_node_passes: bool,
}

/// The places (in the layer) of the nodes that began to leave and of the nodes that started in one update of a layer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerChanges {
	pub leaving: Vec<usize>,
	pub entering: Vec<usize>,
}

/// Makes the layer's live nodes agree with the `chosen` nodes of its animation state: nodes no longer chosen start to fade out and
/// newly chosen nodes start. The transitions between the nodes that leave and the nodes that start, in this layer or another, are applied
/// afterwards by [`apply_transitions`], which needs every layer's changes.
///
/// `sub_layer` tells the layer is a child state's: while the character stands still and none of its state's nodes passes, its nodes go on
/// playing (its child state leaves in the next evaluation); the root layer's nodes that no longer pass fade out at once, and so do a sub-layer's
/// while the character moves.
pub fn reconcile_layer(
	layer: &mut Layer,
	kind: &KindAnimation,
	variables: &AnimationVariables,
	chosen: &[usize],
	sub_layer: bool,
	draw: &mut impl FnMut() -> f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> (LayerReport, LayerChanges) {
	remove_faded_nodes(layer);
	let state = layer.state.clone().unwrap_or_default();
	hand_over_nodes_of_other_states(layer);
	let holds_while_none_pass = sub_layer && !variables.flag(MOVING_VARIABLE);
	let leaving = mark_leaving(layer, &state, chosen, holds_while_none_pass);
	let entering = start_entering(layer, &state, chosen, kind, variables, draw, duration_of);
	(
		report(layer, chosen),
		LayerChanges {
			leaving,
			entering,
		},
	)
}

fn report(
	layer: &mut Layer,
	chosen: &[usize],
) -> LayerReport {
	if layer.state.is_none() || !chosen.is_empty() {
		layer.signalled_no_node = false;
		return LayerReport::default();
	}
	let first = !layer.signalled_no_node;
	layer.signalled_no_node = true;
	LayerReport {
		no_node_passes: first,
	}
}

/// AS27: when the layer is given another state, or no state, every node it has of another state is handed over: it may only fall to its
/// removal.
fn hand_over_nodes_of_other_states(layer: &mut Layer) {
	let state = layer.state.clone();
	for live in &mut layer.nodes {
		let in_state = state.as_ref().is_some_and(|state| live.state.eq_ignore_ascii_case(state));
		live.handed_over |= !in_state;
	}
}

/// The live nodes that are not chosen any more start to fade out. Returns their places in the layer.
fn mark_leaving(
	layer: &mut Layer,
	state: &str,
	chosen: &[usize],
	holds_while_none_pass: bool,
) -> Vec<usize> {
	let mut leaving = Vec::new();
	// When no node of a sub-layer's state passes and the character stands still, its nodes go on: the stock leaves them at full weight for the
	// update in which the child state is removed (trace `anim_turns`, the end of a turn on the spot; 646 such updates of the harness logs,
	// where the 984 updates in which a key is down show the node falling at once).
	let none_passes = holds_while_none_pass && chosen.is_empty();
	for (place, live) in layer.nodes.iter_mut().enumerate() {
		let still_chosen = layer.state.is_some()
			&& live.state.eq_ignore_ascii_case(state)
			&& (none_passes || chosen.contains(&live.node));
		if live.leaving || still_chosen {
			continue;
		}
		live.leaving = true;
		leaving.push(place);
	}
	leaving
}

/// Chosen nodes that are not alive yet start. Returns their places in the layer.
fn start_entering(
	layer: &mut Layer,
	state: &str,
	chosen: &[usize],
	kind: &KindAnimation,
	variables: &AnimationVariables,
	draw: &mut impl FnMut() -> f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> Vec<usize> {
	let mut entering = Vec::new();
	for index in chosen.iter().copied() {
		let alive = layer.nodes.iter().any(|live| {
			!live.leaving && live.node == index && live.state.eq_ignore_ascii_case(state)
		});
		let Some(node) = kind.node(state, index) else {
			continue;
		};
		if alive {
			continue;
		}
		if let Some(place) = layer.nodes.iter().position(|live| {
			live.leaving
				&& !live.handed_over
				&& live.node == index
				&& live.state.eq_ignore_ascii_case(state)
		}) {
			// A node that fails its conditions while the layer's state stays is only inactive: chosen again it goes up from where it is,
			// with its clip going on, and no transition entry applies to it (AS27, AS28).
			let live = &mut layer.nodes[place];
			live.leaving = false;
			continue;
		}
		let id = layer.nodes_made;
		layer.nodes_made += 1;
		layer.nodes.push(new_live_node(id, state, index, node, variables, draw, duration_of));
		entering.push(layer.nodes.len() - 1);
	}
	entering
}

fn new_live_node(
	id: u32,
	state: &str,
	index: usize,
	node: &AnimNode,
	variables: &AnimationVariables,
	draw: &mut impl FnMut() -> f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> LiveNode {
	let speed = node_speed(node, variables, &mut *draw);
	let mut tracks = new_tracks(node);
	choose_clip(node, &mut tracks, draw);
	start_part_way(node, &mut tracks, draw, duration_of);
	LiveNode {
		id,
		state: state.to_owned(),
		node: index,
		name: node.name.clone(),
		leaving: false,
		handed_over: false,
		held: false,
		progress: 0.0,
		entry_in: None,
		entry_out: None,
		speed,
		fresh: true,
		tracks,
	}
}

/// A node with other clips to play picks one of them, with equal chances, each time it starts (animation-state AS9). The pick replaces the
/// clip of the node's own track.
fn choose_clip(
	node: &AnimNode,
	tracks: &mut [LiveTrack],
	draw: &mut impl FnMut() -> f32,
) {
	if node.alternate_clips.is_empty() {
		return;
	}
	let count = node.alternate_clips.len() + 1;
	let pick = ((draw() * count as f32) as usize).min(count - 1);
	if pick == 0 {
		return;
	}
	if let Some(primary) = tracks.iter_mut().find(|track| track.primary) {
		primary.clip.clone_from(&node.alternate_clips[pick - 1]);
	}
}

/// A node with a random advance fraction starts that fraction of its clip in at most, drawn evenly; its tracks start at the same part.
fn start_part_way(
	node: &AnimNode,
	tracks: &mut [LiveTrack],
	draw: &mut impl FnMut() -> f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	if node.random_advance <= 0.0 {
		return;
	}
	let part = draw() * node.random_advance;
	for track in tracks {
		track.time = part * duration_of(&track.clip).unwrap_or(0.0);
	}
}

fn new_tracks(node: &AnimNode) -> Vec<LiveTrack> {
	if node.blend_entries.is_empty() {
		return vec![track(&node.clip, None, true)];
	}
	let primary = primary_entry(node);
	node.blend_entries
		.iter()
		.enumerate()
		.map(|(entry, blend)| track(&blend.clip, Some(entry), entry == primary))
		.collect()
}

fn track(
	clip: &str,
	entry: Option<usize>,
	primary: bool,
) -> LiveTrack {
	LiveTrack {
		clip: clip.to_owned(),
		entry,
		primary,
		time: 0.0,
		share: 0.0,
		finished: false,
	}
}

/// AS30: the entries the nodes made in this update come through are found and kept by both nodes of each pair. The entry kept as a made
/// node's entry in decides its rise time (AS31); when it has a clip, the clip plays once and the node waits for it (AS32).
pub fn apply_transitions(
	layers: &mut [Layer],
	kind: &KindAnimation,
	variables: &AnimationVariables,
	changes: &[LayerChanges],
) {
	for new in find_entries(layers, kind, variables, changes) {
		start_entry_clip(layers, kind, new);
	}
}

/// Sets the share of the node's weight each track gets, from the node's blend field and the variables now (AS16). A node that is leaving
/// keeps the shares it had (the stock's run field fades out at its 0.35 and 0.65 while the speed variable moves on: trace `anim_loco2`).
pub fn update_shares(
	layer: &mut Layer,
	kind: &KindAnimation,
	variables: &AnimationVariables,
	ties: &NodeTies,
) {
	for live in layer.nodes.iter_mut().filter(|live| !live.leaving) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		let shares =
			field_shares(node, variables, ties.rule(&kind.set.name, &live.state, &node.name));
		for track in &mut live.tracks {
			track.share = shares.get(track.entry.unwrap_or(0)).copied().unwrap_or(0.0);
		}
	}
}

/// Moves the nodes of the layer by one update: the clips of the entries first (they decide which nodes are held), then the nodes' progress
/// (AS13, AS32).
pub fn advance_fades(
	layer: &mut Layer,
	kind: &KindAnimation,
	variables: &AnimationVariables,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	step_entry_clips(layer, kind, variables, seconds, duration_of);
	advance_node_progress(layer, kind, seconds);
	drop_expired_clips(layer);
}

/// AS13: every node that is not held goes up or down by this update's step, over the times its entries give (AS31, AS33).
fn advance_node_progress(
	layer: &mut Layer,
	kind: &KindAnimation,
	seconds: f32,
) {
	let clips = &layer.transitions;
	for live in layer.nodes.iter_mut().filter(|live| !live.held) {
		let entry_clip_lives = entry_clip_lives(clips, live.id);
		let (rise, fall) = kind.node(&live.state, live.node).map_or((0.0, 0.0), |node| {
			(rise_seconds(live, node, entry_clip_lives), fall_seconds(live, node))
		});
		step_progress(live, seconds, rise, fall);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn duration(_: &str) -> Option<f32> {
		Some(2.0)
	}

	#[test]
	fn a_node_with_other_clips_picks_one_with_equal_chances() {
		let mut node = AnimNode::with_defaults("idle", "A");
		node.alternate_clips = vec!["B".into(), "C".into()];
		let picked = |draw: f32| {
			let mut tracks = new_tracks(&node);
			choose_clip(&node, &mut tracks, &mut || draw);
			tracks[0].clip.clone()
		};
		assert_eq!(
			(picked(0.0), picked(0.4), picked(0.7), picked(0.99)),
			("A".into(), "B".into(), "C".into(), "C".into())
		);
	}

	#[test]
	fn a_random_advance_starts_a_part_of_the_clip_in_and_no_advance_draws_nothing() {
		let mut node = AnimNode::with_defaults("idle", "A");
		let mut tracks = new_tracks(&node);
		start_part_way(&node, &mut tracks, &mut || panic!("no draw is needed"), &duration);
		assert_eq!(tracks[0].time, 0.0);
		node.random_advance = 0.5;
		start_part_way(&node, &mut tracks, &mut || 0.5, &duration);
		assert!((tracks[0].time - 0.5).abs() < 1e-6, "a quarter of the 2 s clip");
	}
}
