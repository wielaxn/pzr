//! How far the playing clips move the actor in one update (animation-clips AC15, AC16).

use pz_skeleton::{
	DeferredAxis, MotionScales, TrackMovement, absolute_twist, root_motion_step, sample_time,
	track_displacement, track_rotation,
};

use crate::ecs::resources::clip_store::ClipStore;
use crate::types::TrackStep;

/// The animation-set folders whose nodes are turn clips: their movement is the clip's own turn taken out of its travel (animation-clips
/// AC16a (2)).
const TURN_CLIP_STATE_PREFIX: &str = "turning";

/// The movement of one update in the character's frame (`x` to its right, `y` forward), in tiles, with the motion scale applied (animation-clips
/// AC16a): every live track in the order the mixer uses (layer, priority, weight, all ascending) is walked from the last with a budget of 1.
/// The player turns it by the body angle of this update.
pub fn update_movement(
	steps: &[TrackStep],
	clips: &ClipStore,
) -> [f32; 2] {
	let mut ordered: Vec<(usize, &TrackStep)> = steps
		.iter()
		.enumerate()
		.filter(|(_, step)| step.use_deferred_movement && counts(step))
		.collect();
	// fitted: of two tracks that tie in layer, priority and weight the one listed first is walked last and takes the budget: the stock's scramble get-up
	// with the run held (two nodes, to the walk and to the run, play at weight 1 together) moves 1.01 tiles, which is the run clip's travel alone
	ordered.sort_by(|(index_a, a), (index_b, b)| {
		a.layer
			.cmp(&b.layer)
			.then(a.priority.cmp(&b.priority))
			.then(a.weight.total_cmp(&b.weight))
			.then(index_b.cmp(index_a))
	});
	let movements: Vec<TrackMovement> =
		ordered.iter().filter_map(|(_, step)| track_movement(step, clips)).collect();
	root_motion_step(&movements, MotionScales::default())
}

/// The side of a track's displacement, as stored for the character's right. The side axis of every clip's movement bone runs to the
/// character's left, so a left strafe has a positive side: measured against the stock's aiming player, whose recorded places follow the
/// clips' sums only with the side turned the other way (`tests/aim_stock_motion.rs`, 48 scenarios), and against the stock's turn-around
/// clips (`Bip01`, axis mode `Z`), whose second half moves the player to the side the flipped axis gives (core-c, `reversal_run_ad`).
const SIDE_TO_RIGHT: f32 = -1.0;

fn track_movement(
	step: &TrackStep,
	clips: &ClipStore,
) -> Option<TrackMovement> {
	let clip = clips.clip(&step.clip)?;
	let root = clip.track(&step.deferred_bone)?;
	let axis = DeferredAxis::from_letter(&step.deferred_axis).unwrap_or_default();
	let duration = clip.duration_seconds();
	let (from, to) = (
		sample_time(step.from, duration, step.reversed),
		sample_time(step.to, duration, step.reversed),
	);
	let travel = track_displacement(clip, root, axis, from, to, step.wrapped);
	let [side, forward] = if is_turn_clip(step) {
		with_own_twist_taken_out(travel, absolute_twist(clip, root, to))
	} else {
		travel
	};
	Some(TrackMovement {
		displacement: [side * SIDE_TO_RIGHT, forward],
		weight: step.weight * step.root_bone_weight,
		uses_movement: true,
	})
}

fn is_turn_clip(step: &TrackStep) -> bool {
	step.state.to_ascii_lowercase().starts_with(TURN_CLIP_STATE_PREFIX)
}

/// AC16a (2): the step of a turn clip keeps its length and is turned by minus the clip's own absolute twist at the time it has now, plus a
/// quarter turn, and reversed, so that what is left is the travel in the frame of the body as the clip itself turns it.
fn with_own_twist_taken_out(
	[x, y]: [f32; 2],
	twist: Option<f32>,
) -> [f32; 2] {
	let length = x.hypot(y);
	let (Some(twist), true) = (twist, length > 0.0) else {
		return [0.0, 0.0];
	};
	let (sin, cos) = (-(twist + std::f32::consts::FRAC_PI_2)).sin_cos();
	let (unit_x, unit_y) = (x / length, y / length);
	let turned = [unit_x * cos - unit_y * sin, unit_x * sin + unit_y * cos];
	[-turned[0] * length, -turned[1] * length]
}

/// How far the playing clips turn the body in one update, in radians with the rotation scale, and the weight of the tracks that turn it.
/// The budget of 1 is spent from the highest track down as for the movement; a track's turn is the twist about the vertical of its root
/// bone's rotation between the two times (`track_rotation`), times the node's rotation scale and 1.1. The sign and axis are measured: the
/// stock's `getDeferredAngleDelta` equals this within 0.7 percent on the walking turn-around (`tests/root_motion_turn.rs`).
pub fn update_rotation(
	steps: &[TrackStep],
	clips: &ClipStore,
) -> (f32, f32) {
	let mut ordered: Vec<&TrackStep> =
		steps.iter().filter(|step| step.use_deferred_rotation && counts(step)).collect();
	ordered.sort_by(|a, b| {
		a.layer.cmp(&b.layer).then(a.priority.cmp(&b.priority)).then(a.weight.total_cmp(&b.weight))
	});
	let scales = MotionScales::default();
	let (mut budget, mut turn, mut weight) = (1.0f32, 0.0f32, 0.0f32);
	for step in ordered.iter().rev() {
		let track_weight = step.weight * step.root_bone_weight;
		if track_weight <= pz_skeleton::MIN_BONE_CONTRIBUTION {
			continue;
		}
		let share = track_weight.min(budget);
		budget = (budget - track_weight).max(0.0);
		if let Some(angle) = track_turn(step, clips) {
			turn += angle * share * step.deferred_rotation_scale * scales.rotation;
			weight += share;
		}
	}
	(turn, weight)
}

fn track_turn(
	step: &TrackStep,
	clips: &ClipStore,
) -> Option<f32> {
	let clip = clips.clip(&step.clip)?;
	let root = clip.track(&step.deferred_bone)?;
	let duration = clip.duration_seconds();
	let (from, to) = (
		sample_time(step.from, duration, step.reversed),
		sample_time(step.to, duration, step.reversed),
	);
	Some(track_rotation(clip, root, from, to, step.wrapped))
}

/// A one-shot clip on a layer above 0 that has played to its end is left out (animation-clips AC11): it neither moves nor turns the actor
/// nor spends the budget of the tracks below it. Without this a finished turn clip at weight 1 held the player still and the body angle
/// with it (the clips' turn replaces the steady turn by that weight), for as long as the keys asked for a turn the body could not make.
fn counts(step: &TrackStep) -> bool {
	!(step.ended && step.layer > 0)
}
