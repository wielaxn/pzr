//! Input stage: the pointer, the buttons that are down and the wheel, read from the raw events in the order they came.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::mouse_state::ResourceMouseState;
use crate::ecs::resources::raw_input::ResourceRawInput;
use crate::types::physical_key::PhysicalKey;

const MOUSE_BUTTONS: [PhysicalKey; 5] = [
	PhysicalKey::MouseButtonLeft,
	PhysicalKey::MouseButtonMiddle,
	PhysicalKey::MouseButtonRight,
	PhysicalKey::MouseButtonBack,
	PhysicalKey::MouseButtonForward,
];

pub fn input_update_mouse_state(
	raw_input: Res<ResourceRawInput>,
	mut mouse: ResMut<ResourceMouseState>,
) {
	mouse.wheel_steps.clear();
	for event in &raw_input.events {
		match event.physical_input {
			PhysicalKey::MousePositionX => mouse.x = event.value,
			PhysicalKey::MousePositionY => mouse.y = event.value,
			PhysicalKey::MouseWheelY => mouse.wheel_steps.push(event.value),
			button if MOUSE_BUTTONS.contains(&button) => {
				note_button(&mut mouse, button, event.pressed);
			}
			_ => {}
		}
	}
}

fn note_button(
	mouse: &mut ResourceMouseState,
	button: PhysicalKey,
	pressed: bool,
) {
	mouse.down.retain(|down| *down != button);
	if pressed {
		mouse.down.push(button);
		let at = (mouse.x, mouse.y);
		mouse.press_position.insert(button, at);
	}
}
