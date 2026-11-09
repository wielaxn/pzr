//! The action state machine on the stock player group: child states, history and the events (animation-state AS4 to AS6, player-states PS2
//! to PS6), and the pose of a walking player.

mod support;

use pz_animation::logic::player_variables::player_defaults;
use pz_animation::{AnimationPose, AnimationVariables};
use support::{Rig, media};

fn set(
	rig: &mut Rig,
	actor: pz_entities::hecs::Entity,
	flags: &[(&str, bool)],
) {
	let mut variables: AnimationVariables = player_defaults();
	for (name, value) in flags {
		variables.set_flag(name, *value);
	}
	*rig.variables(actor) = variables;
}

#[test]
fn a_turn_adds_a_child_state_and_its_transition_out_removes_it() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &[]);
	let actor = rig.spawn("player", player_defaults());
	set(&mut rig, actor, &[("isTurning", true)]);
	rig.tick();
	assert_eq!(rig.state(actor), ("idle".to_owned(), vec!["turning".to_owned()]));
	set(&mut rig, actor, &[("isTurning", false)]);
	rig.tick();
	assert_eq!(rig.state(actor), ("idle".to_owned(), vec![]));
}

#[test]
fn an_event_reaches_the_transition_for_one_evaluation_only() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &[]);
	let actor = rig.spawn("player", player_defaults());
	rig.runner
		.world
		.get::<&mut pz_animation::ReportedEvents>(actor)
		.unwrap()
		.report("EventClimbFence");
	rig.tick();
	assert_eq!(rig.state(actor).0, "climbFence");
	// The event is gone: nothing sends the machine back through it again.
	let (state, _) = rig.state(actor);
	rig.tick();
	assert!(rig.runner.world.get::<&pz_animation::ReportedEvents>(actor).unwrap().0.is_empty());
	assert_eq!(rig.state(actor).0, state);
}

#[test]
fn a_walking_player_has_a_pose_of_finite_bone_transforms() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", player_defaults());
	set(&mut rig, actor, &[("isMoving", true)]);
	for _ in 0..90 {
		rig.tick();
	}
	let pose = rig.runner.world.get::<&AnimationPose>(actor).unwrap();
	let pose = pose.0.as_ref().expect("a pose was mixed");
	assert!(pose.len() >= 35, "{} bones", pose.len());
	assert!(pose.iter().all(|bone| bone.position.is_finite()
		&& bone.rotation.is_finite()
		&& (bone.rotation.length() - 1.0).abs() < 1e-3));
}

/// Animation-clips AC15: the root-motion bone is held at its start in the drawn pose while the clip's travel moves the character.
#[test]
fn the_root_motion_bone_does_not_slide_in_the_pose() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", player_defaults());
	set(&mut rig, actor, &[("isMoving", true)]);
	for _ in 0..60 {
		rig.tick();
	}
	let bone = rig
		.runner
		.resources
		.read::<pz_animation::ClipStore>()
		.unwrap()
		.skeleton()
		.unwrap()
		.index_of("Translation_Data")
		.unwrap();
	let mut positions = Vec::new();
	for _ in 0..40 {
		rig.tick();
		positions.push(
			rig.runner.world.get::<&AnimationPose>(actor).unwrap().0.as_ref().unwrap()[bone]
				.position,
		);
	}
	let first = positions[0];
	assert!(
		positions.iter().all(|p| (p.x - first.x).abs() < 1e-4 && (p.z - first.z).abs() < 1e-4),
		"the bone slid: {positions:?}"
	);
}
