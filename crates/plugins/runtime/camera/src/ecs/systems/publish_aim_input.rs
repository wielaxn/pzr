//! Update stage, after the camera's input is read (O1): the aim input and the mouse are published for the player that aims.

use pz_entities::{In, Res, ResMut};
use pz_input::{PhysicalKey, ResourceMouseState};

use crate::ecs::handoffs::SampledInput;
use crate::ecs::resources::aim_input::AimInput;

/// Publishes the aim input, and with it whether the attack button (the left mouse button) is down. The button is a state, not a press: the player
/// reads it at each update and swings while its aim state is on (player-combat PA1, weapon-melee PB1).
pub fn publish_aim_input(
	sampled: In<SampledInput>,
	mouse: Res<ResourceMouseState>,
	mut aim: ResMut<AimInput>,
) {
	let input = sampled.value();
	*aim = AimInput {
		held: input.aim_held,
		mouse: input.mouse,
		attack_held: mouse.is_down(PhysicalKey::MouseButtonLeft),
	};
}
