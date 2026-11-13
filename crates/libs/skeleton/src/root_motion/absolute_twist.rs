use crate::clip::{BoneTrack, Clip};
use crate::sampler::sample_rotation;
use glam::{Quat, Vec3};

/// The turn of a clip's root bone about the vertical at one instant, counted from the clip's own frame of reference, in radians (spec
/// animation-clips AC16a (2)): the angle in the horizontal plane that the bone's rotation gives to the bone's x axis. A turn-around clip
/// has about a quarter turn at its first key and its half turn later (`Bob_RunToTurn180L` reads 90 degrees at 0 and minus 86 at 0.73 s).
/// `None` for a bone without rotation keys.
pub fn absolute_twist(clip: &Clip, root: &BoneTrack, seconds: f32) -> Option<f32> {
	let ticks = clip.ticks_per_second as f32;
	let rotation = sample_rotation(clip.rotations(root), seconds * ticks)?;
	Some(heading_of(rotation))
}

/// The angle in the horizontal plane that the rotation `q` gives to the x axis, in radians (animation-clips AC16a (2)).
pub(super) fn heading_of(q: Quat) -> f32 {
	let x_axis = q * Vec3::X;
	x_axis.y.atan2(x_axis.x)
}

/// An angle wrapped into minus pi to plus pi.
pub(super) fn wrapped_to_half_turns(angle: f32) -> f32 {
	let wrapped = (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
	wrapped - std::f32::consts::PI
}
