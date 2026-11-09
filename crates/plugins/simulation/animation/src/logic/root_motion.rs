//! How far the playing clips move the actor in one update (animation-clips AC15, AC16).

use pz_skeleton::{
	DeferredAxis, MotionScales, TrackMovement, root_motion_step, sample_time, track_displacement,
	track_rotation,
};

use crate::ecs::resources::clip_store::ClipStore;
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

/// The side of a track's displacement, as stored for the character's right. The side axis of a clip whose movement bone reads in the
/// first axis mode (`Y`, the `Translation_Data` bone of the walking and strafing clips) runs to the character's left, so a left strafe has
/// a positive side: measured against the stock's aiming player, whose recorded places follow the clips' sums only with the side turned
/// the other way (`tests/aim_stock_motion.rs`, 48 scenarios). The second mode (`Z`, the root bone of the turn-around clips) is kept as it
/// was fitted to the stock's reversals: its side is a few thousandths of a tile an update and not measured.
const Y_MODE_SIDE_TO_RIGHT: f32 = -1.0;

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
	let side_to_right = if axis == DeferredAxis::Y {
		Y_MODE_SIDE_TO_RIGHT
	} else {
		1.0
	};
	Some(TrackMovement {
		displacement: [side * side_to_right, forward],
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
