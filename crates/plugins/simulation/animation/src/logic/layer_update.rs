//! Starting, replacing and fading the nodes of a layer (animation-state AS13, AS14).

use pz_data_characters::animsets::{AnimNode, NodeTransition};

use super::blend_field::{field_shares, primary_entry};
use super::conditions::{NodeNames, node_conditions_hold};
use super::node_speed::node_speed;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::{Layer, LiveNode, LiveTrack, NodeFade, TransitionTrack};

/// A node whose weight is at most this and that is leaving is removed (AS13).
pub const REMOVE_BELOW_WEIGHT: f32 = 0.01;

/// What the update of a layer found out for the caller.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayerReport {
	/// No node of the layer's state passes, for the first update since one did (the "no condition passes" signal).
	pub no_node_passes: bool,
}

/// Whether the "no condition passes" signal goes out for a layer in this update: the layer reports it for the first update since a node passed
/// and is not waiting a late start; the root layer does not announce it while a child state is running, so that a child (a turn clip) is not
/// ended by the root state's lack of a node (the stock's released sprint keeps its turn clip through the 12 updates in which no idle node
/// passes because `isTurning90` is up: `rest_sprint_n`).
pub fn no_condition_signal_goes_out(
	report: LayerReport,
	deferred: bool,
	root_layer: bool,
	child_running: bool,
) -> bool {
	report.no_node_passes && !deferred && !(root_layer && child_running)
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
/// `sub_layer` tells the nodes of a sub-layer go on playing when none of its state's nodes passes (its child state leaves in the next
/// evaluation); the root layer's nodes that no longer pass fade out at once.
pub fn reconcile_layer(
	layer: &mut Layer,
	kind: &KindAnimation,
	variables: &AnimationVariables,
	chosen: &[usize],
	sub_layer: bool,
	draw: &mut impl FnMut() -> f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) -> (LayerReport, LayerChanges) {
	let state = layer.state.clone().unwrap_or_default();
	let leaving = mark_leaving(layer, &state, chosen, sub_layer, kind);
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

/// The live nodes that are not chosen any more start to fade out over their blend-out time. Returns their places in the layer.
fn mark_leaving(
	layer: &mut Layer,
	state: &str,
	chosen: &[usize],
	sub_layer: bool,
	kind: &KindAnimation,
) -> Vec<usize> {
	let mut leaving = Vec::new();
	// When no node of a sub-layer's state passes, its nodes go on (the stock leaves them at full weight for the update in which the child
	// state is removed: trace `anim_turns`, the end of a turn on the spot).
	let none_passes = sub_layer && chosen.is_empty();
	for (place, live) in layer.nodes.iter_mut().enumerate() {
		let still_chosen = layer.state.is_some()
			&& live.state.eq_ignore_ascii_case(state)
			&& (none_passes || chosen.contains(&live.node));
		if live.leaving || still_chosen {
			continue;
		}
		live.leaving = true;
		let blend_out =
			kind.node(&live.state, live.node).map_or(0.0, AnimNode::effective_blend_out);
		live.fade = NodeFade::falling(live_progress(live), blend_out);
		leaving.push(place);
	}
	leaving
}

/// Chosen nodes that are not alive yet start, fading in over their blend-in time. Returns their places in the layer.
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
		// pzr:dev D099 a node chosen again while it fades out takes up where it was (its clip does not start over), not a new instance
		if let Some(place) = layer.nodes.iter().position(|live| {
			live.leaving
				&& !live.held
				&& live.node == index
				&& live.state.eq_ignore_ascii_case(state)
		}) {
			let live = &mut layer.nodes[place];
			live.leaving = false;
			live.fade = NodeFade::rising_from(live_progress(live), node.blend_in);
			entering.push(place);
			continue;
		}
		layer.nodes.push(new_live_node(state, index, node, variables, draw, duration_of));
		entering.push(layer.nodes.len() - 1);
	}
	entering
}

/// How far up its ramp a node is: a node that is held has not begun.
fn live_progress(live: &LiveNode) -> f32 {
	if live.held {
		0.0
	} else {
		live.fade.progress()
	}
}

fn new_live_node(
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
		state: state.to_owned(),
		node: index,
		name: node.name.clone(),
		leaving: false,
		held: false,
		fade: NodeFade::rising(node.blend_in),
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

/// A node of an animator: its layer and its place in the layer.
type Spot = (usize, usize);

/// AS14: for each node that starts while another leaves (in any layer: the pairs across layers are all searched), the first entry of the
/// leaving node's transition list that names the new node and whose conditions pass changes the blend times, or plays a clip between the
/// two.
pub fn apply_transitions(
	layers: &mut [Layer],
	kind: &KindAnimation,
	variables: &AnimationVariables,
	changes: &[LayerChanges],
) {
	let spots = |pick: fn(&LayerChanges) -> &Vec<usize>| -> Vec<Spot> {
		changes
			.iter()
			.enumerate()
			.flat_map(|(layer, c)| pick(c).iter().map(move |place| (layer, *place)))
			.collect()
	};
	let (leaving, entering) = (spots(|c| &c.leaving), spots(|c| &c.entering));
	for new in entering {
		let target_name = layers[new.0].nodes[new.1].name.clone();
		let found = leaving.iter().find_map(|&old| {
			let live = &layers[old.0].nodes[old.1];
			let node = kind.node(&live.state, live.node)?;
			let names = NodeNames {
				this: &node.name,
				source: &node.name,
				target: &target_name,
			};
			let entry = node.transitions.iter().find(|entry| {
				entry.target.eq_ignore_ascii_case(&target_name)
					&& node_conditions_hold(&entry.conditions, variables, &names)
			})?;
			Some((old, entry.clone()))
		});
		if let Some((old, entry)) = found {
			apply_transition(layers, old, new, &entry);
		}
	}
}

fn apply_transition(
	layers: &mut [Layer],
	old: Spot,
	new: Spot,
	entry: &NodeTransition,
) {
	match &entry.clip {
		Some(clip) => hold_for_clip(layers, old, new, entry, clip),
		None => replace_blend_times(layers, old, new, entry),
	}
}

/// AS14 (b): no clip, only the blend times change. The new node rises over the entry's blend-in time; the node that gives way falls over
/// the entry's blend-out time, or over the new node's blend-in time when the entry gives none (the stock's walk to idle falls over the
/// idle's 0.3 s rise, not over its own 0.2 s: trace `anim_loco2`).
fn replace_blend_times(
	layers: &mut [Layer],
	old: Spot,
	new: Spot,
	entry: &NodeTransition,
) {
	if entry.blend_in.is_none() && entry.blend_out.is_none() {
		return;
	}
	if let Some(blend_in) = entry.blend_in {
		let start = layers[new.0].nodes[new.1].fade.start;
		layers[new.0].nodes[new.1].fade = NodeFade::rising_from(start, blend_in);
	}
	let blend_out = entry.blend_out.unwrap_or(layers[new.0].nodes[new.1].fade.duration);
	let leaving = &mut layers[old.0].nodes[old.1];
	leaving.fade = NodeFade::falling(leaving.fade.start, blend_out);
}

/// AS14 (a): a clip plays once at the speed of the entry (or of the new node); the new node waits, held at its start, and the leaving
/// node falls over the time the clip rises in. The clip belongs to the layer of the new node.
fn hold_for_clip(
	layers: &mut [Layer],
	old: Spot,
	new: Spot,
	entry: &NodeTransition,
	clip: &str,
) {
	let blend_in = entry.blend_in.unwrap_or(0.0);
	let target = &mut layers[new.0].nodes[new.1];
	let blend_out = entry.blend_out.unwrap_or(target.fade.duration);
	target.held = true;
	let (target_state, target_node, node_speed) = (target.state.clone(), target.node, target.speed);
	let leaving = &mut layers[old.0].nodes[old.1];
	leaving.fade = NodeFade::falling(leaving.fade.start, blend_in);
	let transition = TransitionTrack {
		clip: clip.to_owned(),
		time: 0.0,
		speed: entry.speed_scale.unwrap_or(node_speed),
		target_state,
		target_node,
		source_state: leaving.state.clone(),
		source_node: leaving.node,
		blend_out,
		fade: NodeFade::rising(blend_in),
		fading_out: false,
	};
	layers[new.0].transitions.push(transition);
}

/// Sets the share of the node's weight each track gets, from the node's blend field and the variables now (AS16). A node that is leaving
/// keeps the shares it had (the stock's run field fades out at its 0.35 and 0.65 while the speed variable moves on: trace `anim_loco2`).
pub fn update_shares(
	layer: &mut Layer,
	kind: &KindAnimation,
	variables: &AnimationVariables,
) {
	for live in layer.nodes.iter_mut().filter(|live| !live.leaving) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		let shares = field_shares(node, variables);
		for track in &mut live.tracks {
			track.share = shares.get(track.entry.unwrap_or(0)).copied().unwrap_or(0.0);
		}
	}
}

/// A transition clip that has played no more than this many updates is new: the node it holds gives way at once, with it.
const UPDATES_A_CLIP_IS_NEW: f32 = 2.5;

/// Moves the fades by one update and removes what is done: leaving nodes that are faint, and transition clips that have faded out. A
/// transition clip that reaches the end of its hold begins to fade out and the node it held starts (AS14).
pub fn advance_fades(
	layer: &mut Layer,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	for live in layer.nodes.iter_mut().filter(|live| !live.held) {
		live.fade.elapsed += seconds;
	}
	for place in 0..layer.transitions.len() {
		step_transition(layer, place, seconds, duration_of);
	}
	let transitions = &layer.transitions;
	layer.nodes.retain(|live| {
		let held_by_clip =
			transitions.iter().any(|t| t.target_state == live.state && t.target_node == live.node);
		let clip_under_way = transitions.iter().any(|t| {
			t.target_state == live.state
				&& t.target_node == live.node
				&& t.time > UPDATES_A_CLIP_IS_NEW * t.speed * seconds
		});
		// A node that gives way while it is still held and its clip has not moved never began: it goes at once, and its transition clip
		// with it (the stock's sprint start passes through a held run node for one update and keeps no idle-to-run clip: trace
		// `anim_loco2`). One whose clip is under way stays, held, until the clip has faded out (the stock's run released 40 updates
		// into the idle-to-run clip: the clip fades out over six updates and carries the player on, `release_run_sa_a_g0`).
		if live.leaving && live.held && !clip_under_way {
			return false;
		}
		!(live.leaving && live.weight() <= REMOVE_BELOW_WEIGHT && !held_by_clip)
	});
	let nodes = &layer.nodes;
	layer.transitions.retain(|t| {
		let finished = t.fading_out && t.weight() <= REMOVE_BELOW_WEIGHT;
		let target_gone =
			!nodes.iter().any(|n| n.state == t.target_state && n.node == t.target_node);
		!(finished || (target_gone && !t.fading_out))
	});
}

fn step_transition(
	layer: &mut Layer,
	place: usize,
	seconds: f32,
	duration_of: &impl Fn(&str) -> Option<f32>,
) {
	let target_gives_way = layer.nodes.iter().any(|live| {
		live.leaving
			&& live.state == layer.transitions[place].target_state
			&& live.node == layer.transitions[place].target_node
	});
	let transition = &mut layer.transitions[place];
	transition.fade.elapsed += seconds;
	if transition.fading_out {
		return;
	}
	if target_gives_way && transition.time > UPDATES_A_CLIP_IS_NEW * transition.speed * seconds {
		// The node the clip held is no longer wanted and the clip is well under way: it fades out at once and the node never starts.
		let mut fade = NodeFade::falling(transition.fade.progress(), transition.blend_out);
		fade.elapsed = seconds;
		transition.fade = fade;
		transition.fading_out = true;
		return;
	}
	let duration = duration_of(&transition.clip).unwrap_or(0.0);
	let remaining = duration - transition.time;
	if remaining > transition.blend_out * transition.speed {
		return;
	}
	// The clip begins to fade out in this update, and the node it held begins to rise in it (the trace shows both with one update of ramp).
	let (state, node, blend_out) =
		(transition.target_state.clone(), transition.target_node, transition.blend_out);
	let played = if duration > 0.0 {
		transition.time / duration
	} else {
		0.0
	};
	let mut fade = NodeFade::falling(transition.fade.progress(), blend_out);
	fade.elapsed = seconds;
	transition.fade = fade;
	transition.fading_out = true;
	if let Some(held) =
		layer.nodes.iter_mut().find(|live| live.held && live.state == state && live.node == node)
	{
		held.held = false;
		held.fade = NodeFade::rising(blend_out);
		held.fade.elapsed = seconds;
		// The node takes up its cycle at the phase the transition clip has reached (animation-state AS17, AS-T11).
		for track in &mut held.tracks {
			if let Some(own) = duration_of(&track.clip) {
				track.time = played * own;
			}
		}
	}
}

#[cfg(test)]
mod tests {
	#[test]
	fn the_root_layer_does_not_announce_a_missing_node_while_a_child_state_runs() {
		let report = LayerReport {
			no_node_passes: true,
		};
		assert!(no_condition_signal_goes_out(report, false, true, false));
		assert!(!no_condition_signal_goes_out(report, false, true, true));
		assert!(
			no_condition_signal_goes_out(report, false, false, true),
			"a child layer still reports its own"
		);
		assert!(!no_condition_signal_goes_out(report, true, true, false), "a late start waits");
		assert!(!no_condition_signal_goes_out(LayerReport::default(), false, true, false));
	}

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
