use super::MixTrack;
use super::limits::MAX_MIXED_TRACKS;
use super::weight_budget::share_budget;
use crate::blend::blend_rotations;
use crate::pose::BoneTransform;
use glam::{Quat, Vec3};

/// Mixes the tracks into one pose, bone by bone (spec animation-clips AC12).
///
/// `tracks` are in mixing order ([`super::select_tracks`]). For each bone the budget of 1 goes to the last track first. The position is the
/// sum of the shares times the tracks' positions; the rotation and the scale are blended in turn, each new track with the fraction of its
/// share over the shares so far. When the tracks do not use the whole budget, the rest is taken from the bone's pose of the previous update
/// (`previous`), so a pose fades in from and out to the one the character had; with no previous pose (the first frame) nothing is
/// taken. A bone no track reaches keeps its previous pose, or its rest pose when there is none.
///
/// Inferred, not measured (the rows are source only): the order of the blend toward the previous pose is inferred from the spec's wording "blended with the contributed total as the
/// fraction": the result is the previous pose moved by that fraction toward the mixed pose (a full budget gives the mixed pose).
pub fn mix_pose(
	tracks: &[MixTrack<'_>],
	previous: Option<&[BoneTransform]>,
	rest: &[BoneTransform],
	out: &mut [BoneTransform],
) {
	for bone in 0..out.len() {
		out[bone] = mix_bone(
			tracks,
			bone,
			previous.map(|p| &p[bone]),
			&rest[bone],
			|track| track.pose[bone],
		);
	}
}

/// Mixes one bone over the tracks as [`mix_pose`] does, taking each track's transform of the bone from `transform_in`. The re-parenting
/// pass mixes the placements it works out for a track the same way (spec animation-clips AC20b).
pub(crate) fn mix_bone(
	tracks: &[MixTrack<'_>],
	bone: usize,
	previous: Option<&BoneTransform>,
	rest: &BoneTransform,
	transform_in: impl Fn(&MixTrack<'_>) -> BoneTransform,
) -> BoneTransform {
	let mut weights = [0.0f32; MAX_MIXED_TRACKS];
	let mut shares = [0.0f32; MAX_MIXED_TRACKS];
	let used = tracks.len().min(MAX_MIXED_TRACKS);
	for (slot, track) in weights.iter_mut().zip(tracks) {
		*slot = track.weight_on(bone);
	}
	let leftover = share_budget(&weights[..used], &mut shares[..used]);
	let mut mixed = Accumulator::default();
	// The walk starts at the highest track: it is the first contributor, the next one down is blended into it.
	for (track, share) in tracks.iter().zip(&shares[..used]).rev() {
		if *share > 0.0 {
			mixed.add(&transform_in(track), *share);
		}
	}
	mixed.finish(previous, leftover, rest)
}

/// The running mix of one bone.
#[derive(Default)]
struct Accumulator {
	position: Vec3,
	rotation: Option<Quat>,
	scale: Vec3,
	total: f32,
}

impl Accumulator {
	fn add(&mut self, pose: &BoneTransform, share: f32) {
		self.position += pose.position * share;
		let new_total = self.total + share;
		let fraction = share / new_total;
		self.rotation = Some(match self.rotation {
			Some(so_far) => blend_rotations(so_far, pose.rotation, fraction),
			None => pose.rotation,
		});
		self.scale = if self.total == 0.0 {
			pose.scale
		} else {
			self.scale.lerp(pose.scale, fraction)
		};
		self.total = new_total;
	}

	fn finish(
		self,
		previous: Option<&BoneTransform>,
		leftover: f32,
		rest: &BoneTransform,
	) -> BoneTransform {
		let Some(rotation) = self.rotation else {
			return previous.copied().unwrap_or(*rest);
		};
		let mixed = BoneTransform {
			position: self.position,
			rotation,
			scale: self.scale,
		};
		match previous {
			Some(before) if leftover > 0.0 => BoneTransform {
				position: mixed.position + before.position * leftover,
				rotation: blend_rotations(before.rotation, mixed.rotation, self.total),
				scale: before.scale.lerp(mixed.scale, self.total),
			},
			_ => mixed,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use glam::Quat;

	fn at(x: f32) -> BoneTransform {
		BoneTransform {
			position: Vec3::new(x, 0.0, 0.0),
			..BoneTransform::IDENTITY
		}
	}

	fn track<'a>(layer: u8, weight: f32, pose: &'a [BoneTransform]) -> MixTrack<'a> {
		MixTrack {
			layer,
			priority: 5,
			weight,
			finished: false,
			bone_weights: None,
			pose,
		}
	}

	#[test]
	fn the_higher_layer_spends_the_budget_first() {
		let (low, high) = ([at(10.0)], [at(0.0)]);
		let mut out = [BoneTransform::IDENTITY];
		mix_pose(
			&[track(0, 1.0, &low), track(1, 0.6, &high)],
			None,
			&[at(99.0)],
			&mut out,
		);
		assert!((out[0].position.x - 4.0).abs() < 1e-5);
	}

	#[test]
	fn unspent_budget_is_taken_from_the_previous_pose() {
		let pose = [at(4.0)];
		let before = [at(8.0)];
		let mut out = [BoneTransform::IDENTITY];
		mix_pose(
			&[track(0, 0.25, &pose)],
			Some(&before),
			&[at(99.0)],
			&mut out,
		);
		assert!((out[0].position.x - (0.25 * 4.0 + 0.75 * 8.0)).abs() < 1e-5);
	}

	#[test]
	fn on_the_first_frame_nothing_is_taken_from_a_previous_pose() {
		let pose = [at(4.0)];
		let mut out = [BoneTransform::IDENTITY];
		mix_pose(&[track(0, 1.0, &pose)], None, &[at(99.0)], &mut out);
		assert_eq!(out[0].position.x, 4.0);
		mix_pose(&[], None, &[at(99.0)], &mut out);
		assert_eq!(
			out[0].position.x, 99.0,
			"a bone no track reaches keeps its rest pose"
		);
	}

	#[test]
	fn rotations_blend_in_turn_by_share() {
		let turned = |angle: f32| BoneTransform {
			rotation: Quat::from_rotation_y(angle),
			..BoneTransform::IDENTITY
		};
		let (a, b, c) = ([turned(0.0)], [turned(0.6)], [turned(0.9)]);
		let mut out = [BoneTransform::IDENTITY];
		// Shares 0.5, 0.25, 0.25, spent from the last track: b goes into c with fraction 0.25/0.5, then a into that with 0.5/1.0.
		mix_pose(
			&[track(0, 0.5, &a), track(1, 0.25, &b), track(2, 0.25, &c)],
			None,
			&[BoneTransform::IDENTITY],
			&mut out,
		);
		let expected = blend_rotations(
			blend_rotations(Quat::from_rotation_y(0.9), Quat::from_rotation_y(0.6), 0.5),
			Quat::from_rotation_y(0.0),
			0.5,
		);
		assert!(out[0].rotation.dot(expected) > 0.99999);
	}

	#[test]
	fn a_sub_layer_track_acts_only_on_its_bones() {
		let (base, arm) = ([at(1.0), at(1.0)], [at(5.0), at(5.0)]);
		let weights = [0.0, 1.0];
		let mut masked = track(1, 1.0, &arm);
		masked.bone_weights = Some(&weights);
		let mut out = [BoneTransform::IDENTITY; 2];
		mix_pose(
			&[track(0, 1.0, &base), masked],
			None,
			&[BoneTransform::IDENTITY; 2],
			&mut out,
		);
		assert_eq!((out[0].position.x, out[1].position.x), (1.0, 5.0));
	}
}
