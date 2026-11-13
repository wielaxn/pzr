//! Animation stage: the look angle of a person who is a viewer (vision spec V37 a).

use pz_entities::Query;
use pz_player::BodyTurn;
use pz_vision::LookInputs;

use crate::ecs::components::torso_twist::TorsoTwist;

/// Writes the look angle of every viewer that has look inputs: the animation's body angle plus its twist angle, in degrees on the map, as
/// the twist stands after this update's step. The head and shoulder bones do not enter (V37 c).
pub fn set_look_angle(mut people: Query<(&BodyTurn, &TorsoTwist, &mut LookInputs)>) {
	for (body, twist, inputs) in people.iter() {
		inputs.look_degrees = body.0.angle.to_degrees() + f64::from(twist.twist).to_degrees();
	}
}
