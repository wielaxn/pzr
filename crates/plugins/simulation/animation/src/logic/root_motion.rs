//! How far the playing clips move the actor in one update (animation-clips AC15, AC16).

use pz_skeleton::{
	DeferredAxis, MotionScales, TrackMovement, root_motion_step, sample_time, track_displacement,
	track_rotation,
};

use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::turn_lean::turn_lean;
use crate::types::TrackStep;

/// The movement of one update in the character's frame (`x` to its right, `y` forward), in tiles, with the motion scale applied, and the part
/// of it that comes from clips that turn the body themselves (see [`track_movement`] for the side). The steps are put in the order the mixer uses (layer, priority, weight, all
/// ascending) and the root-motion budget is spent from the last.
pub fn update_movement(
	steps: &[TrackStep],
	clips: &ClipStore,
) -> ([f32; 2], [f32; 2]) {
	let mut ordered: Vec<&TrackStep> =
		steps.iter().filter(|step| step.use_deferred_movement && counts(step)).collect();
	ordered.sort_by(|a, b| {
		a.layer.cmp(&b.layer).then(a.priority.cmp(&b.priority)).then(a.weight.total_cmp(&b.weight))
	});
	let movements: Vec<TrackMovement> =
		ordered.iter().filter_map(|step| track_movement(step, clips)).collect();
	// The other tracks' part: the turning clips still spend their share of the budget, with no displacement.
	let without_turning: Vec<TrackMovement> = ordered
		.iter()
		.filter_map(|step| {
			track_movement(step, clips).map(|movement| TrackMovement {
				displacement: if step.use_deferred_rotation {
					[0.0, 0.0]
				} else {
					movement.displacement
				},
				..movement
			})
		})
		.collect();
	let total = root_motion_step(&movements, MotionScales::default());
	let others = root_motion_step(&without_turning, MotionScales::default());
	(total, [total[0] - others[0], total[1] - others[1]])
}

/// The lean of the travel direction of the turn-around clip that carries most of the turn, in radians (`turn_lean`): the clip with the
/// largest share of the root-motion weight among the tracks that turn the body.
pub fn update_turn_lean(steps: &[TrackStep]) -> f32 {
	steps
		.iter()
		.filter(|step| step.use_deferred_rotation && counts(step))
		.max_by(|a, b| (a.weight * a.root_bone_weight).total_cmp(&(b.weight * b.root_bone_weight)))
		.map_or(0.0, |step| turn_lean(&step.clip, step.to))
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
	let [side, forward] = track_displacement(clip, root, axis, from, to, step.wrapped);
	Some(TrackMovement {
		displacement: [side * SIDE_TO_RIGHT, forward],
		weight: step.weight * step.root_bone_weight,
		uses_movement: true,
	})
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
