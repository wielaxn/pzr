//! Update stage, first step of the stock camera's frame (O1): reads the wheel, the zoom keys, the aim input, the pan key, the pointer pair,
//! the window size and the clocks, once. The aim input and the pointer pair are made here and nowhere else: the pan, the aim point and the
//! player read these values.

use pz_entities::{Out, Res, ResMut};
use pz_input::PhysicalKey;
use pz_input::{ResourceActionState, ResourceInputClock, ResourceMouseState};
use pz_platform::ClientTicks;

use crate::ecs::handoffs::{Sampled, SampledInput};
use crate::ecs::resources::interface_wheel::InterfaceWheel;
use crate::ecs::resources::right_button_hold::RightButtonHold;
use crate::ecs::resources::surface::ViewSurface;
use crate::logic::actions::{is_held, was_pressed};
use crate::logic::aim_gate::{advance_right_button_hold, right_button_aims};
use crate::logic::pointer::game_pointer;
use crate::types::client_action::ClientAction;

/// The wheel's step: Z7a, a wheel up is zoom in (-1), a wheel down zoom out (+1), and the amount is only a sign.
fn wheel_del(steps: &[f32]) -> i32 {
	let sum: f32 = steps.iter().sum();
	if sum > 0.0 {
		-1
	} else if sum < 0.0 {
		1
	} else {
		0
	}
}

/// Z7b: the zoom keys count on their press edge, in is -1 and out +1.
fn key_del(action_state: &ResourceActionState) -> i32 {
	i32::from(was_pressed(action_state, ClientAction::ZoomOut))
		- i32::from(was_pressed(action_state, ClientAction::ZoomIn))
}

/// P10: no mode of this client locks the cursor inside the window, so the pointer pair is always cut to the window.
const CURSOR_LOCKED: bool = false;

// The scheduler takes a system's inputs as parameters, so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn sample_camera_input(
	action_state: Res<ResourceActionState>,
	mouse: Res<ResourceMouseState>,
	interface_wheel: Res<InterfaceWheel>,
	clock: Res<ResourceInputClock>,
	ticks: Res<ClientTicks>,
	surface: Res<ViewSurface>,
	mut right_button: ResMut<RightButtonHold>,
	mut sampled: Out<SampledInput>,
) {
	let Some(window) = surface.0 else {
		return;
	};
	let frame_seconds = ticks.due().elapsed.as_secs_f32();
	right_button.0 = advance_right_button_hold(
		right_button.0,
		mouse.is_down(PhysicalKey::MouseButtonRight),
		frame_seconds,
	);
	sampled.0 = Some(Sampled {
		mouse: game_pointer((mouse.x, mouse.y), window, CURSOR_LOCKED),
		// pzr:dev D056 several wheel notches inside one frame count as one step (the stock polls the wheel once per update, source only); the frame is shorter on a fast display
		wheel_del: wheel_del(interface_wheel.steps_for(&mouse.wheel_steps)),
		key_del: key_del(&action_state),
		// P3a, AIM-A1: the aim key counts at once, the right button after its delay; the player and the pan both read this one value
		aim_held: is_held(&action_state, ClientAction::Aim) || right_button_aims(right_button.0),
		pan_key_held: is_held(&action_state, ClientAction::PanCamera),
		window,
		now_ms: clock.now_ms,
		frame_seconds,
	});
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Oracle `wheel.lua`: one notch up zooms in, one down zooms out; the event Lua saw was +1 up and -1 down.
	#[test]
	fn the_wheel_gives_one_signed_step() {
		assert_eq!(wheel_del(&[1.0]), -1);
		assert_eq!(wheel_del(&[-1.0]), 1);
		assert_eq!(wheel_del(&[1.0, 1.0, 1.0]), -1, "a burst is one step");
		assert_eq!(wheel_del(&[1.0, -1.0]), 0);
		assert_eq!(wheel_del(&[]), 0);
	}
}
