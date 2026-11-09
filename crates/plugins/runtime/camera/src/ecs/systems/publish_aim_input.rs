//! Update stage, after the camera's input is read (O1): the aim input and the mouse are published for the player that aims.

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::SampledInput;
use crate::ecs::resources::aim_input::AimInput;

pub fn publish_aim_input(
	sampled: In<SampledInput>,
	mut aim: ResMut<AimInput>,
) {
	let input = sampled.value();
	*aim = AimInput {
		held: input.aim_held,
		mouse: input.mouse,
	};
}
