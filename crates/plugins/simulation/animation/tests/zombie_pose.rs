//! Only people are twisted and re-parented (animation-clips AC19a, AC20b): the pose of an idle zombie is the plain mix of its tracks, exactly,
//! and the same actor given the twist components of a person is finished differently.

mod support;

use pz_animation::logic::pose_mixing::mix_actor_pose;
use pz_animation::types::PoseFinish;
use pz_animation::{
	AnimationLibrary, AnimationPose, AnimationVariables, Animator, ClipStore, TwistSwitch,
	person_twist,
};
use pz_skeleton::Pose;
use support::{Rig, media};

const UPDATES: usize = 40;
/// A turn that would show in any bone the twist reaches, radians.
const ASKED_TWIST: f32 = 0.8;

fn pose_of(
	rig: &Rig,
	actor: pz_entities::hecs::Entity,
) -> Option<Pose> {
	rig.runner.world.get::<&AnimationPose>(actor).expect("a pose").0.clone()
}

#[test]
fn an_idle_zombies_pose_is_the_plain_mix_of_its_tracks() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["zombie"], &["Zombie"]);
	let actor = rig.spawn("zombie", AnimationVariables::default());
	for _ in 0..UPDATES {
		rig.tick();
	}
	let before = pose_of(&rig, actor).expect("a pose");
	rig.tick();
	let after = pose_of(&rig, actor).expect("a pose");
	let library = rig.runner.resources.read::<AnimationLibrary>().expect("the library");
	let clips = rig.runner.resources.read::<ClipStore>().expect("the clips");
	let animator = rig.runner.world.get::<&Animator>(actor).expect("an animator");
	let plain = mix_actor_pose(
		&animator.layers,
		library.kind("zombie").expect("the zombie kind"),
		&clips,
		Some(&before),
		&PoseFinish::Plain,
	)
	.expect("a pose");
	assert_eq!(after, plain);
}

#[test]
fn the_twist_components_make_the_same_actor_a_person_with_a_different_pose() {
	let Some(media) = media() else {
		return;
	};
	let mut zombie = Rig::new(&media, &["zombie"], &["Zombie"]);
	let mut person = Rig::new(&media, &["zombie"], &["Zombie"]);
	let plain = zombie.spawn("zombie", AnimationVariables::default());
	let twisted = person.spawn("zombie", AnimationVariables::default());
	let (angles, _) = person_twist();
	person
		.runner
		.world
		.insert(
			twisted,
			(
				pz_animation::TorsoTwist {
					shoulder: ASKED_TWIST,
					..angles
				},
				TwistSwitch {
					on: true,
					weight: 1.0,
					aiming: true,
				},
			),
		)
		.expect("the components go on");
	for _ in 0..UPDATES {
		zombie.tick();
		person.tick();
	}
	assert_ne!(pose_of(&zombie, plain), pose_of(&person, twisted));
}
