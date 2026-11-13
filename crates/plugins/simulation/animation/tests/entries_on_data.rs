//! The entries a node is made through, on the stock player set (animation-state AS30 to AS34, AS37): which entry a made node and an
//! outgoing node keep, and the rise and fall times they give. Skipped when the install is missing.

mod support;

use pz_animation::install::{load_animation_library, load_clip_store_where};
use pz_animation::logic::layer_update::{
	LayerChanges, advance_fades, apply_transitions, reconcile_layer, update_shares,
};
use pz_animation::logic::outline_ties::NodeTies;
use pz_animation::logic::player_variables::player_defaults;
use pz_animation::types::Layer;
use pz_animation::{AnimationVariables, IdleBlendVariant, KindAnimation};
use pz_skeleton::ease;
use support::media;

const SECONDS: f32 = 1.0 / 60.0;
const WEIGHT_TOLERANCE: f32 = 0.002;
/// The idle blend's variant the stock trace this test reads was captured with.
const TRACE_TIES: NodeTies = NodeTies {
	variant: IdleBlendVariant::X,
	world_seed: 0,
};

/// The clip the idle node's entry to the run node plays (AS37).
const IDLE_TO_RUN: &str = "Bob_IdleToRun";

/// The root layer (the action state) and the turn layer (its child state).
const ROOT: usize = 0;
const TURN: usize = 1;

struct Rig {
	/// The length of the clip the idle node's entry to the run node plays, when the rig was made with it.
	idle_to_run_seconds: Option<f32>,
	kind: KindAnimation,
	variables: AnimationVariables,
	layers: Vec<Layer>,
}

impl Rig {
	fn new() -> Option<Rig> {
		Rig::with_clip_lengths(false)
	}

	/// A rig that knows the length of `Bob_IdleToRun`, for the entries that play it.
	fn with_idle_to_run() -> Option<Rig> {
		Rig::with_clip_lengths(true)
	}

	fn with_clip_lengths(idle_to_run: bool) -> Option<Rig> {
		let media = media()?;
		let library = load_animation_library(&media, &["player"]).ok()?;
		let kind = library.kind("player")?.clone();
		let idle_to_run_seconds = if idle_to_run {
			let store =
				load_clip_store_where(&media, &["Bob"], 1, |name| name == IDLE_TO_RUN).ok()?;
			store.duration(IDLE_TO_RUN)
		} else {
			None
		};
		Some(Rig {
			idle_to_run_seconds,
			kind,
			variables: player_defaults(),
			layers: vec![Layer::playing("run"), Layer::playing("turningMovement180")],
		})
	}

	/// The place of a node of a state by its name.
	fn place(
		&self,
		state: &str,
		name: &str,
	) -> usize {
		let nodes = &self.kind.set.state(state).expect("a state").nodes;
		nodes.iter().position(|node| node.name == name).unwrap_or_else(|| {
			panic!(
				"no node {name} in {state}: {:?}",
				nodes.iter().map(|n| &n.name).collect::<Vec<_>>()
			)
		})
	}

	fn set_state(
		&mut self,
		layer: usize,
		state: Option<&str>,
	) {
		self.layers[layer].state = state.map(str::to_owned);
	}

	/// One update of the animator with the nodes chosen in each layer (the system's `update_nodes` for one actor).
	fn update(
		&mut self,
		chosen: [&[usize]; 2],
	) {
		let idle_to_run = self.idle_to_run_seconds;
		let duration = move |clip: &str| {
			if clip == IDLE_TO_RUN {
				idle_to_run
			} else {
				Some(2.0)
			}
		};
		let mut changes: Vec<LayerChanges> = Vec::new();
		for (index, layer) in self.layers.iter_mut().enumerate() {
			let (_, layer_changes) = reconcile_layer(
				layer,
				&self.kind,
				&self.variables,
				chosen[index],
				index > 0,
				&mut || 0.5,
				&duration,
			);
			changes.push(layer_changes);
		}
		apply_transitions(&mut self.layers, &self.kind, &self.variables, &changes);
		for layer in &mut self.layers {
			update_shares(layer, &self.kind, &self.variables, &TRACE_TIES);
			advance_fades(layer, &self.kind, &self.variables, SECONDS, &duration);
			for clip in &mut layer.transitions {
				let length = duration(&clip.clip).unwrap_or(0.0);
				clip.time = (clip.time + SECONDS * clip.speed).min(length);
			}
		}
	}

	/// The weights of the nodes of a name in a layer, in the order they were made.
	fn weights(
		&self,
		layer: usize,
		name: &str,
	) -> Vec<f32> {
		self.layers[layer]
			.nodes
			.iter()
			.filter(|live| live.name == name)
			.map(|l| l.weight())
			.collect()
	}
}

fn close(
	got: f32,
	want: f32,
) -> bool {
	(got - want).abs() < WEIGHT_TOLERANCE
}

/// The ease curve of a node that has risen `steps` steps of `1/over`.
fn after(
	steps: u32,
	over: f32,
) -> f32 {
	ease((steps as f32 / over).min(1.0))
}

/// A run node made while a turn node of the other layer is falling: the turn node's entry (0.1 s, no clip) gives it its rise.
fn run_made_beside_a_falling_turn_node(rig: &mut Rig) -> (usize, usize) {
	let (turn, run) =
		(rig.place("turningMovement180", "turn_run_180R"), rig.place("run", "defaultRun"));
	for _ in 0..12 {
		rig.update([&[], &[turn]]);
	}
	rig.set_state(TURN, None);
	for _ in 0..2 {
		rig.update([&[], &[]]);
	}
	(turn, run)
}

#[test]
fn a_run_node_made_while_a_turn_node_still_falls_rises_over_the_turn_nodes_entry() {
	let Some(mut rig) = Rig::new() else {
		return;
	};
	let (_, run) = run_made_beside_a_falling_turn_node(&mut rig);
	let turn_alive = rig.layers[TURN].nodes.iter().any(|live| live.name == "turn_run_180R");
	assert!(turn_alive, "the turn node is handed over and still falling");
	for step in 1..=6 {
		rig.update([&[run], &[]]);
		let got = rig.weights(ROOT, "defaultRun")[0];
		assert!(close(got, after(step, 6.0)), "step {step}: {got}");
	}
	let entry = rig.layers[ROOT].nodes[0].entry_in.as_ref().expect("an entry in");
	assert_eq!(entry.transition.blend_in, Some(0.1));
	assert!(entry.transition.clip.is_none());
}

#[test]
fn a_run_node_made_when_no_turn_node_is_alive_rises_over_its_own_blend_time() {
	let Some(mut rig) = Rig::new() else {
		return;
	};
	let run = rig.place("run", "defaultRun");
	rig.update([&[], &[]]);
	for step in 1..=5 {
		rig.update([&[run], &[]]);
		let got = rig.weights(ROOT, "defaultRun")[0];
		assert!(close(got, after(step, 21.0)), "step {step}: {got}");
	}
	assert!(rig.layers[ROOT].nodes[0].entry_in.is_none());
}

#[test]
fn a_node_chosen_again_keeps_the_entries_of_its_birth() {
	let Some(mut rig) = Rig::new() else {
		return;
	};
	let (_, run) = run_made_beside_a_falling_turn_node(&mut rig);
	for _ in 0..3 {
		rig.update([&[run], &[]]);
	}
	let risen = rig.layers[ROOT].nodes[0].progress;
	rig.update([&[], &[]]);
	rig.update([&[run], &[]]);
	let live = &rig.layers[ROOT].nodes[0];
	assert!(!live.leaving && live.entry_in.is_some(), "the same node came back with its entry");
	let expected = risen - 1.0 / 21.0 + 1.0 / 6.0;
	assert!(
		(live.progress - expected).abs() < 1e-4,
		"it falls 1/21 (its own time) and rises 1/6 (the entry's time) again: {} against {expected}",
		live.progress
	);
}

#[test]
fn a_node_whose_layer_changed_its_state_is_never_chosen_again_and_a_new_node_is_made_beside_it() {
	let Some(mut rig) = Rig::new() else {
		return;
	};
	let (turn, _) = run_made_beside_a_falling_turn_node(&mut rig);
	rig.set_state(TURN, Some("turningMovement180"));
	rig.update([&[], &[turn]]);
	rig.update([&[], &[turn]]);
	let weights = rig.weights(TURN, "turn_run_180R");
	assert_eq!(weights.len(), 2, "the handed-over node and a new one: {weights:?}");
	assert!(rig.layers[TURN].nodes[0].leaving && !rig.layers[TURN].nodes[1].leaving);
}

#[test]
fn the_last_entry_found_is_the_one_a_node_keeps() {
	let Some(mut rig) = Rig::new() else {
		return;
	};
	let (idle, run) = (rig.place("idle", "Idle"), rig.place("run", "defaultRun"));
	let turn = rig.place("turningMovement180", "turn_run_180R");
	rig.set_state(ROOT, Some("idle"));
	rig.update([&[idle], &[turn]]);
	rig.set_state(TURN, None);
	rig.set_state(ROOT, Some("run"));
	// The idle node gives way and the turn node is handed over in the update the run node is made: the root layer's outgoing node is tried
	// first, the turn node's entry is the last found.
	rig.update([&[run], &[]]);
	let live = &rig.layers[ROOT].nodes.iter().find(|live| live.name == "defaultRun").unwrap();
	let entry = live.entry_in.as_ref().expect("an entry in");
	assert!(entry.transition.clip.is_none());
	assert_eq!(entry.source_state, "turningMovement180");
}

/// The updates of the stock's run `adspam_rest_run_se_p4_o1` (animation-state AS32) at which the run node is not active.
fn run_node_is_active(update: u32) -> bool {
	!(70..74).contains(&update) && !(80..84).contains(&update) && !(90..94).contains(&update)
}

/// Weights per update from 45 to 96: the clip `Bob_IdleToRun` of the entry from `Idle`, and the run node it holds back. The node stays at 0
/// while the clip fades in, holds, fades out because the node is not active and fades in again; it rises 1/6 an update while the clip fades
/// out at its end (0.1 s), falls 1/21 while it is not active, and comes back at 1/6 in the update after the clip's weight reached 0 and
/// at 1/21 afterwards.
const CLIP_WEIGHTS: [(u32, f32); 12] = [
	(45, 0.0556),
	(46, 0.2222),
	(47, 0.5),
	(50, 1.0),
	(70, 0.9444),
	(73, 0.2222),
	(74, 0.5),
	(77, 1.0),
	(80, 0.9444),
	(88, 0.9444),
	(92, 0.0556),
	(93, 0.0),
];
const NODE_WEIGHTS: [(u32, f32); 9] = [
	(87, 0.0),
	(88, 0.0556),
	(89, 0.2222),
	(90, 0.163),
	(91, 0.1134),
	(92, 0.0726),
	(93, 0.0408),
	(94, 0.1915),
	(96, 0.3277),
];

#[test]
fn an_entry_clip_holds_its_node_at_zero_follows_it_and_hands_over_at_its_end() {
	let Some(mut rig) = Rig::with_idle_to_run() else {
		return;
	};
	let (idle, run) = (rig.place("idle", "Idle"), rig.place("run", "defaultRun"));
	rig.set_state(ROOT, Some("idle"));
	for _ in 0..30 {
		rig.update([&[idle], &[]]);
	}
	rig.set_state(ROOT, Some("run"));
	for update in 45..=96 {
		let chosen: &[usize] = if run_node_is_active(update) {
			&[run]
		} else {
			&[]
		};
		rig.update([chosen, &[]]);
		let clip = rig.layers[ROOT].transitions.first().map_or(0.0, |clip| clip.weight());
		let nodes = rig.weights(ROOT, "defaultRun");
		assert_eq!(nodes.len(), 1, "update {update}: the held node is not removed or made again");
		if let Some((_, want)) = CLIP_WEIGHTS.iter().find(|(at, _)| *at == update) {
			assert!(close(clip, *want), "update {update}: the clip is at {clip}, not {want}");
		}
		if let Some((_, want)) = NODE_WEIGHTS.iter().find(|(at, _)| *at == update) {
			assert!(
				close(nodes[0], *want),
				"update {update}: the node is at {}, not {want}",
				nodes[0]
			);
		}
		if update < 88 {
			assert_eq!(nodes[0], 0.0, "update {update}: the clip holds the node at 0");
		}
	}
	assert!(rig.layers[ROOT].transitions.is_empty(), "the entry is gone");
}

#[test]
fn a_node_with_a_clip_entry_is_removed_once_the_clip_is_quiet() {
	let Some(mut rig) = Rig::with_idle_to_run() else {
		return;
	};
	let (idle, run) = (rig.place("idle", "Idle"), rig.place("run", "defaultRun"));
	rig.set_state(ROOT, Some("idle"));
	for _ in 0..30 {
		rig.update([&[idle], &[]]);
	}
	rig.set_state(ROOT, Some("run"));
	for _ in 0..3 {
		rig.update([&[run], &[]]);
	}
	let alive: Vec<usize> = (0..4)
		.map(|_| {
			rig.update([&[], &[]]);
			rig.weights(ROOT, "defaultRun").len()
		})
		.collect();
	assert_eq!(
		alive,
		[1, 1, 1, 0],
		"the node stays while its clip is louder than 0.01, and goes at the start of the update after"
	);
}

#[test]
fn the_nodes_of_a_new_state_are_made_in_the_update_the_state_is_set() {
	let Some(mut rig) = Rig::new() else {
		return;
	};
	let moving = rig.place("turningMovement180", "turn_run_180R");
	let idle = rig.place("turningIdle180", "turn_idle_180R");
	for _ in 0..3 {
		rig.update([&[], &[moving]]);
	}
	rig.set_state(TURN, Some("turningIdle180"));
	rig.update([&[], &[idle]]);
	assert_eq!(rig.weights(TURN, "turn_idle_180R").len(), 1, "made in the update the state is set");
	assert!(rig.weights(TURN, "turn_idle_180R")[0] > 0.0);
	assert!(rig.layers[TURN].nodes.iter().any(|live| live.name == "turn_run_180R" && live.leaving));
}
