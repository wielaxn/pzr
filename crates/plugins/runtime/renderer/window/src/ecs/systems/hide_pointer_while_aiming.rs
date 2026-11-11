//! Last stage: the window's pointer is hidden while the player aims and shown again at once when the aim ends (spec
//! render.aimring.pointer.hidden.001). The window plugin brings the real window in line in the next frame.

use pz_entities::Resources;
use pz_entities::hecs::World;
use pz_platform::{PrimaryWindow, Window};

use crate::ecs::resources::aim_marker::AimMarker;

pub fn hide_pointer_while_aiming(
	world: &mut World,
	resources: &Resources,
) {
	let Some(marker) = resources.read::<AimMarker>() else {
		return;
	};
	set_pointer_visible(world, !marker.hides_pointer);
}

/// Sets whether the primary window shows the mouse's pointer.
pub fn set_pointer_visible(
	world: &mut World,
	visible: bool,
) {
	for (window, _) in world.query_mut::<(&mut Window, &PrimaryWindow)>() {
		window.cursor_visible = visible;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_primary_window_takes_the_pointer_state_and_other_windows_keep_theirs() {
		let mut world = World::new();
		let primary = world.spawn((Window::default(), PrimaryWindow));
		let other = world.spawn((Window::default(),));
		set_pointer_visible(&mut world, false);
		assert!(!world.get::<&Window>(primary).expect("window").cursor_visible);
		assert!(world.get::<&Window>(other).expect("window").cursor_visible);
		set_pointer_visible(&mut world, true);
		assert!(world.get::<&Window>(primary).expect("window").cursor_visible);
	}
}
