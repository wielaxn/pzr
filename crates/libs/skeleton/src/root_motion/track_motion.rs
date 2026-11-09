use super::DeferredAxis;
use crate::clip::{BoneTrack, Clip};
use crate::sampler::{sample_rotation, sample_vector};
use glam::Quat;

/// How far the root bone of a clip moves the character between two track times, as a horizontal vector in the clip's units (spec
/// animation-clips AC16): the bone's position at `to` minus its position at `from`, taken in the plane of `axis`.
///
/// For a looping track that wrapped between the two times (`wrapped`), the movement is the part from `from` to the end of the clip plus the
/// part from the start to `to`. A clip without position keys on the bone moves nothing.
pub fn track_displacement(
	clip: &Clip,
	root: &BoneTrack,
	axis: DeferredAxis,
	from: f32,
	to: f32,
	wrapped: bool,
) -> [f32; 2] {
	let keys = clip.positions(root);
	let ticks = clip.ticks_per_second as f32;
	let at = |seconds: f32| sample_vector(keys, seconds * ticks).map(|p| axis.horizontal(p));
	let step = |a: f32, b: f32| match (at(a), at(b)) {
		(Some(start), Some(end)) => [end[0] - start[0], end[1] - start[1]],
		_ => [0.0, 0.0],
	};
	if !wrapped {
		return step(from, to);
	}
	let end = clip.duration_seconds();
	let before = step(from, end);
	let after = step(0.0, to);
	[before[0] + after[0], before[1] + after[1]]
}

/// The distance along the horizontal plane's second axis that a clip moves its root bone from the first key to the last, positive
/// forward. This is the "travel" the spec's speed check uses (AC17): for mode `Y` it is the bone's minus-z distance.
pub fn clip_travel(clip: &Clip, root: &BoneTrack, axis: DeferredAxis) -> f32 {
	track_displacement(clip, root, axis, 0.0, clip.duration_seconds(), false)[1]
}

/// How far a clip's root bone turns about the vertical between two instants, in radians, positive towards the way the body angle grows
/// (animation-clips AC16, deferred rotation; the axis and sign are measured on the stock's turn clips, not given by the spec): the twist
/// about the parent's z axis of the bone's rotation at `to` taken from its rotation at `from`, for a clip whose deferred axis is `Z`.
/// For a looping track that wrapped the part to the clip's end and the part from its start are added.
pub fn track_rotation(clip: &Clip, root: &BoneTrack, from: f32, to: f32, wrapped: bool) -> f32 {
	let keys = clip.rotations(root);
	let ticks = clip.ticks_per_second as f32;
	let at = |seconds: f32| sample_rotation(keys, seconds * ticks);
	let step = |a: f32, b: f32| match (at(a), at(b)) {
		(Some(start), Some(end)) => twist_about_z(end * start.inverse()),
		_ => 0.0,
	};
	if !wrapped {
		return step(from, to);
	}
	step(from, clip.duration_seconds()) + step(0.0, to)
}

/// The angle of the rotation `q` about the z axis (the swing-twist twist), in radians.
fn twist_about_z(q: Quat) -> f32 {
	let angle = 2.0 * q.z.atan2(q.w);
	if angle > std::f32::consts::PI {
		angle - std::f32::consts::TAU
	} else if angle < -std::f32::consts::PI {
		angle + std::f32::consts::TAU
	} else {
		angle
	}
}

/// The rotation `now` of a root bone with the turn about the vertical that the clip has made since its start rotation `start` taken out
/// (animation-clips AC20: the drawn model does not turn by the clip's own rotation, the body angle takes the clip's rotation instead). The
/// turn is the one `track_rotation` measures, so what the body angle gains and what the pose loses are the same angle.
pub fn without_turn_since(start: Quat, now: Quat) -> Quat {
	Quat::from_rotation_z(-twist_about_z(now * start.inverse())) * now
}
