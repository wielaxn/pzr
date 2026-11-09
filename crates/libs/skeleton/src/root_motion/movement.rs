use super::MotionScales;
use crate::mixer::MIN_BONE_CONTRIBUTION;

/// What one live track contributes to the character's movement in one update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackMovement {
	/// The root bone's displacement over the update ([`super::track_displacement`]), in clip units.
	pub displacement: [f32; 2],
	/// The track's root-motion weight: the track weight times the root bone's weight on its layer.
	pub weight: f32,
	/// False for a node that says it does not use deferred movement: it contributes nothing and does not use up the budget.
	pub uses_movement: bool,
}

/// The character's movement for one update from its tracks in mixing order (spec animation-clips AC16): the tracks are walked from the
/// last, each with a budget of 1 as in the pose mixer; a track whose weight is `MIN_BONE_CONTRIBUTION` or less is skipped; the movement
/// is the sum of the displacements times their shares, times the motion scale. The result is before the turn by the character's body
/// angle, which the caller applies.
///
/// Not stated by the spec: whether a node that does not use deferred movement still spends budget is not stated; it does not here.
pub fn root_motion_step(tracks: &[TrackMovement], scales: MotionScales) -> [f32; 2] {
	let mut budget = 1.0f32;
	let mut sum = [0.0f32; 2];
	for track in tracks.iter().rev() {
		if !track.uses_movement || track.weight <= MIN_BONE_CONTRIBUTION {
			continue;
		}
		let share = track.weight.min(budget);
		budget = (budget - track.weight).max(0.0);
		sum[0] += track.displacement[0] * share;
		sum[1] += track.displacement[1] * share;
	}
	[sum[0] * scales.motion, sum[1] * scales.motion]
}

/// The speed a clip gives a character that plays it alone at a node speed, in tiles per second: the clip's travel times the motion scale
/// times the node speed over the clip's length (spec animation-clips AC17).
pub fn clip_speed(
	travel: f32,
	duration_seconds: f32,
	node_speed: f32,
	scales: MotionScales,
) -> f32 {
	travel * scales.motion / duration_seconds * node_speed
}
