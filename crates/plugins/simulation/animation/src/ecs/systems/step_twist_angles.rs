//! Animation stage: a person's twist and shoulder twist step toward the angle the character wants to face (animation-clips AC19).

use pz_actors::placement::Facing;
use pz_entities::{Query, Res, Time};
use pz_player::BodyTurn;
use pz_player::logic::turning::shortest_turn;

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animator::Animator;
use crate::ecs::components::torso_twist::TorsoTwist;
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::logic::maximum_twist::maximum_twist;
use crate::logic::torso_twist::step_torso_twist;

pub fn step_twist_angles(
	library: Res<AnimationLibrary>,
	time: Res<Time>,
	mut people: Query<(&BodyTurn, &Facing, &AnimationKind, &Animator, &mut TorsoTwist)>,
) {
	let seconds = time.delta() as f32;
	for (body, facing, kind, animator, twist) in people.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let target = shortest_turn(body.0.angle, facing.0) as f32;
		*twist = step_torso_twist(*twist, target, maximum_twist(&animator.layers, kind), seconds);
	}
}
