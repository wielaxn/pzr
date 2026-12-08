//! The pose of an actor: every playing track sampled and mixed (animation-clips AC9 to AC12, animation-state AS18).

use pz_data_characters::animsets::{AnimNode, BoneWeight};
use pz_skeleton::{
	DeferredAxis, MixTrack, Pose, ReparentedBones, Skeleton, TwistBones, TwistRequest, Vec3,
	mix_pose, normalise_first_layer, reparent_bones, sample_clip, sample_rotation, sample_time,
	sample_vector, select_tracks, twist_upper_body, without_turn_since,
};

use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::types::{Layer, LiveTrack, PoseFinish};

/// AS18: the bones a sub-layer node plays on when it lists none, and their weights; each goes to the bone's descendants too (the neck
/// carries the shoulders, arms and head), in this order, so a later bone's weight replaces an earlier one's below it.
const DEFAULT_SUB_LAYER_BONES: [(&str, f32); 5] = [
	("Bip01_Spine1", 0.5),
	("Bip01_Neck", 1.0),
	("Bip01_BackPack", 1.0),
	("Bip01_Prop1", 1.0),
	("Bip01_Prop2", 1.0),
];

// pzr:dev D099 the root-motion bone is held at its clip's start track by track before the mix, and a node that turns the body by its clip's rotation draws without that turn
/// A track with its sampled pose, waiting to be mixed; the clip and its time say what it is (the bone log names them).
pub(crate) struct Sampled<'a> {
	pub(crate) clip: &'a str,
	pub(crate) time: f32,
	pub(crate) layer: u8,
	pub(crate) priority: i32,
	pub(crate) weight: f32,
	pub(crate) finished: bool,
	pub(crate) bone_weights: Option<Vec<f32>>,
	pub(crate) pose: Pose,
}

/// A root-motion bone and where the clip started it: the bone is not drawn moving, the movement goes to the character (AC15).
struct HeldBone {
	bone: usize,
	axis: DeferredAxis,
	start: Vec3,
}

/// The mix of all tracks of the layers, on top of `previous` (the final pose of the update before, which supplies the weight the tracks
/// leave unspent), finished as `finish` says. `None` when the clip store has no skeleton.
pub fn mix_actor_pose(
	layers: &[Layer],
	kind: &KindAnimation,
	clips: &ClipStore,
	previous: Option<&Pose>,
	finish: &PoseFinish,
) -> Option<Pose> {
	let skeleton = clips.skeleton()?;
	let sampled = sample_all_tracks(layers, kind, clips, skeleton);
	Some(mix_sampled(skeleton, &sampled, previous, finish))
}

/// The sampled tracks selected, ordered, mixed on top of `previous` and finished as `finish` says.
pub(crate) fn mix_sampled(
	skeleton: &Skeleton,
	sampled: &[Sampled<'_>],
	previous: Option<&Pose>,
	finish: &PoseFinish,
) -> Pose {
	let mut tracks: Vec<MixTrack<'_>> = sampled
		.iter()
		.map(|track| MixTrack {
			layer: track.layer,
			priority: track.priority,
			weight: track.weight,
			finished: track.finished,
			bone_weights: track.bone_weights.as_deref(),
			pose: &track.pose,
		})
		.collect();
	select_tracks(&mut tracks);
	if previous.is_none() {
		normalise_first_layer(&mut tracks);
	}
	let mut mixed = Pose::rest(skeleton);
	mix_pose(&tracks, previous.map(|pose| &**pose), skeleton.rest_pose(), &mut mixed);
	if let PoseFinish::Person {
		twist,
	} = finish
	{
		finish_person(skeleton, &tracks, previous, twist.as_ref(), &mut mixed);
	}
	mixed
}

/// AC19b, AC20b: the pose of a person after the mix. The six bones that are re-parented are not taken from the mix: the re-parenting pass
/// makes them again, after the twist, from the tracks and the previous final pose. A skeleton without the bones of either pass is left as
/// mixed.
fn finish_person(
	skeleton: &Skeleton,
	tracks: &[MixTrack<'_>],
	previous: Option<&Pose>,
	twist: Option<&TwistRequest>,
	pose: &mut Pose,
) {
	if let (Some(request), Some(bones)) = (twist, TwistBones::find(skeleton)) {
		twist_upper_body(skeleton, &bones, pose, request);
	}
	if let Some(bones) = ReparentedBones::find(skeleton) {
		reparent_bones(skeleton, &bones, tracks, previous.map(|pose| &**pose), pose);
	}
}

pub(crate) fn sample_all_tracks<'a>(
	layers: &'a [Layer],
	kind: &KindAnimation,
	clips: &ClipStore,
	skeleton: &Skeleton,
) -> Vec<Sampled<'a>> {
	let mut sampled = Vec::new();
	for (layer_index, layer) in layers.iter().enumerate() {
		for live in layer.nodes.iter().filter(|live| !live.held) {
			let Some(node) = kind.node(&live.state, live.node) else {
				continue;
			};
			let bone_weights = (layer_index > 0).then(|| bone_weight_array(node, skeleton));
			for track in &live.tracks {
				let weight = live.weight() * track.share;
				let pose = node_track_pose(clips, skeleton, node, track);
				if let Some(pose) = pose.filter(|_| weight > 0.0) {
					let layer = layer_index.min(usize::from(u8::MAX)) as u8;
					sampled.push(Sampled {
						clip: &track.clip,
						time: track.time,
						layer,
						priority: node.priority,
						weight,
						finished: track.finished,
						bone_weights: bone_weights.clone(),
						pose,
					});
				}
			}
		}
		for transition in &layer.transitions {
			let Some(node) = kind.node(&transition.source_state, transition.source_node) else {
				continue;
			};
			let bone_weights = (layer_index > 0).then(|| bone_weight_array(node, skeleton));
			let mut pose = sample_track(clips, skeleton, &transition.clip, transition.time, false);
			if let (Some(pose), Some(held)) =
				(pose.as_mut(), held_bone(clips, skeleton, node, &transition.clip))
			{
				hold_at_start(pose, &held);
			}
			if let Some(pose) = pose.filter(|_| transition.weight() > 0.0) {
				let layer = layer_index.min(usize::from(u8::MAX)) as u8;
				sampled.push(Sampled {
					clip: &transition.clip,
					time: transition.time,
					layer,
					priority: node.priority,
					weight: transition.weight(),
					finished: false,
					bone_weights,
					pose,
				});
			}
		}
	}
	sampled
}

/// The pose a track of a node gives at its time: the clip sampled, the root-motion bone held at its start (AC15) and, for a node that turns
/// the body by its clip, the clip's turn taken out (AC20).
pub(crate) fn node_track_pose(
	clips: &ClipStore,
	skeleton: &Skeleton,
	node: &AnimNode,
	track: &LiveTrack,
) -> Option<Pose> {
	let mut pose = sample_track(clips, skeleton, &track.clip, track.time, node.reversed);
	if let (Some(pose), Some(held)) = (pose.as_mut(), held_bone(clips, skeleton, node, &track.clip))
	{
		hold_at_start(pose, &held);
	}
	if node.use_deferred_rotation {
		take_out_clip_turn(clips, skeleton, &track.clip, &node.deferred_bone, pose.as_mut());
	}
	pose
}

fn sample_track(
	clips: &ClipStore,
	skeleton: &Skeleton,
	name: &str,
	time: f32,
	reversed: bool,
) -> Option<Pose> {
	let clip = clips.clip(name)?;
	let binding = clips.binding(name)?;
	let mut pose = Pose::identity(skeleton.len());
	sample_clip(
		skeleton,
		clip,
		binding,
		sample_time(time, clip.duration_seconds(), reversed),
		&mut pose,
	);
	Some(pose)
}

/// AS18: the weight a sub-layer node has on each bone of the skeleton: the node's list (a bone gives its weight to all its children too
/// unless the entry says `includeDescendants` false), or the default list; a bone not listed has weight 0. A bone takes the weight of its own entry,
/// else of the nearest entry above it that reaches it: the entries are applied from the bones nearest the root to the bones furthest from it, so a
/// listed bone keeps its weight whatever order the file lists them in (the aim shove lists the whole body at 0.2 last and still pushes with the arms
/// at 1; weapon-melee PB8).
pub fn bone_weight_array(
	node: &AnimNode,
	skeleton: &Skeleton,
) -> Vec<f32> {
	let mut weights = vec![0.0; skeleton.len()];
	if node.bone_weights.is_empty() {
		for (bone, weight) in DEFAULT_SUB_LAYER_BONES {
			set_bone_weight(&mut weights, skeleton, bone, weight, true);
		}
	} else {
		let mut listed: Vec<&BoneWeight> = node.bone_weights.iter().collect();
		listed.sort_by_key(|entry| bone_depth(skeleton, &entry.bone));
		for BoneWeight {
			bone,
			weight,
			include_descendants,
		} in listed
		{
			set_bone_weight(&mut weights, skeleton, bone, *weight, *include_descendants);
		}
	}
	weights
}

/// How many bones lie between the bone and the root of the skeleton; a bone the skeleton does not have is as deep as the root.
fn bone_depth(
	skeleton: &Skeleton,
	bone: &str,
) -> usize {
	let mut depth = 0;
	let mut ancestor = skeleton.index_of(bone).and_then(|index| skeleton.parent(index));
	while let Some(parent) = ancestor {
		depth += 1;
		ancestor = skeleton.parent(parent);
	}
	depth
}

fn set_bone_weight(
	weights: &mut [f32],
	skeleton: &Skeleton,
	bone: &str,
	weight: f32,
	with_descendants: bool,
) {
	let Some(index) = skeleton.index_of(bone) else {
		return;
	};
	weights[index] = weight;
	if !with_descendants {
		return;
	}
	// Bones come parent first, so one pass finds every descendant.
	for (child, slot) in weights.iter_mut().enumerate().skip(index + 1) {
		let mut ancestor = skeleton.parent(child);
		while let Some(parent) = ancestor {
			if parent == index {
				*slot = weight;
				break;
			}
			ancestor = skeleton.parent(parent);
		}
	}
}

/// The root-motion bone of a node on a clip and the position the clip starts it at; `None` when the node does not move the actor by it
/// or the clip does not animate the bone.
fn held_bone(
	clips: &ClipStore,
	skeleton: &Skeleton,
	node: &AnimNode,
	clip_name: &str,
) -> Option<HeldBone> {
	if !node.use_deferred_movement {
		return None;
	}
	let clip = clips.clip(clip_name)?;
	let keys = clip.positions(clip.track(&node.deferred_bone)?);
	Some(HeldBone {
		bone: skeleton.index_of(&node.deferred_bone)?,
		axis: DeferredAxis::from_letter(&node.deferred_axis).unwrap_or_default(),
		start: sample_vector(keys, 0.0)?,
	})
}

/// AC20: a track whose node turns the body by the clip's rotation draws without that turn: the root bone's rotation loses the turn about the
/// vertical the clip has made since its start, which the body angle shows instead.
fn take_out_clip_turn(
	clips: &ClipStore,
	skeleton: &Skeleton,
	clip_name: &str,
	bone_name: &str,
	pose: Option<&mut Pose>,
) {
	let (Some(pose), Some(clip), Some(bone)) =
		(pose, clips.clip(clip_name), skeleton.index_of(bone_name))
	else {
		return;
	};
	let Some(track) = clip.track(bone_name) else {
		return;
	};
	if let Some(start) = sample_rotation(clip.rotations(track), 0.0) {
		pose[bone].rotation = without_turn_since(start, pose[bone].rotation);
	}
}

/// AC15: the horizontal position of a track's root-motion bone is held at where its clip started it (the height stays as the clip moves it),
/// so the drawn body does not slide while the clip's travel moves the character. Held track by track, before the mix: a bone that other
/// tracks move as well gets their positions in its share, and a track that comes or goes does not jump the body.
fn hold_at_start(
	pose: &mut Pose,
	held: &HeldBone,
) {
	let position = &mut pose[held.bone].position;
	position.x = held.start.x;
	match held.axis {
		// Horizontal is x and z in the first mode and x and y in the second (the height is the other axis).
		DeferredAxis::Y => position.z = held.start.z,
		DeferredAxis::Z => position.y = held.start.y,
	}
}
