//! Net stage (the end of the tick): notes the local player's bones, the tracks they were mixed from and the angle variables of the twist,
//! for the bone log.

use pz_actors::LocalPlayer;
use pz_actors::placement::Facing;
use pz_animation::logic::mixed_tracks::{MixedTrack, mixed_tracks, pose_matrices};
use pz_animation::{
	AnimationKind, AnimationLibrary, AnimationPose, Animator, ClipStore, DrawnPose, TorsoTwist,
	TwistSwitch,
};
use pz_entities::{Query, Res, ResMut, Time};
use pz_player::BodyTurn;

use crate::ecs::resources::bone_samples::BoneSamples;
use crate::types::bone_sample::{BoneNames, BoneSample, PlayerAngles, TrackSample};

type PlayerParts<'a> = (
	&'a AnimationKind,
	&'a Animator,
	&'a AnimationPose,
	Option<&'a DrawnPose>,
	&'a BodyTurn,
	&'a Facing,
	Option<&'a TorsoTwist>,
	Option<&'a TwistSwitch>,
	&'a LocalPlayer,
);

fn bone_names(clips: &ClipStore) -> Option<BoneNames> {
	let skeleton = clips.skeleton()?;
	Some(BoneNames {
		names: (0..skeleton.len()).map(|bone| skeleton.name(bone).to_owned()).collect(),
		parents: (0..skeleton.len()).map(|bone| skeleton.parent(bone)).collect(),
	})
}

fn track_sample(
	track: MixedTrack,
	keep_locals: bool,
) -> TrackSample {
	let locals = if keep_locals {
		track.local_rows()
	} else {
		Vec::new()
	};
	TrackSample {
		clip: track.clip,
		layer: track.layer,
		weight: track.weight,
		time: track.time,
		bone_weights: track.bone_weights,
		locals,
	}
}

fn player_angles(
	body: &BodyTurn,
	facing: &Facing,
	twist: Option<&TorsoTwist>,
	switch: Option<&TwistSwitch>,
) -> PlayerAngles {
	let twist = twist.copied().unwrap_or_default();
	let switch = switch.copied().unwrap_or_default();
	PlayerAngles {
		angle: body.0.angle as f32,
		target_angle: facing.0 as f32,
		twist_angle: twist.twist,
		shoulder_twist_angle: twist.shoulder,
		target_twist_angle: twist.target,
		shoulder_twist_weight: switch.weight,
		character_allows_twist: switch.on,
		aiming: switch.aiming,
	}
}

/// Notes the local player's bones after the tick, when the update is one the log wants.
pub fn sample_player_bones(
	time: Res<Time>,
	library: Res<AnimationLibrary>,
	clips: Res<ClipStore>,
	mut samples: ResMut<BoneSamples>,
	mut players: Query<PlayerParts<'_>>,
) {
	let update = time.ticks() + 1;
	if !samples.notes(update) {
		return;
	}
	let Some(skeleton) = clips.skeleton() else {
		return;
	};
	for (kind, animator, pose, drawn, body, facing, twist, switch, _) in players.iter() {
		// The bones noted are the ones the player is drawn with (Q339): the drawn pose when it has one.
		let pose = drawn.map_or(pose.0.as_ref(), |drawn| drawn.pose.as_ref());
		let (Some(pose), Some(kind)) = (pose, library.kind(&kind.0)) else {
			continue;
		};
		let aim_settled = drawn.is_some_and(|drawn| drawn.aim_settled);
		if samples.names.is_none() {
			samples.names = bone_names(&clips);
		}
		let keep_locals = samples.keep_track_locals;
		let tracks = mixed_tracks(&animator.layers, kind, &clips, update == 1, aim_settled)
			.into_iter()
			.map(|track| track_sample(track, keep_locals))
			.collect();
		samples.waiting.push(BoneSample {
			update,
			player: player_angles(body, facing, twist, switch),
			bones: pose_matrices(skeleton, pose),
			tracks,
		});
	}
}
