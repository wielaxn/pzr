//! Update stage: every window entity that has no real window yet gets one. Exclusive, so it runs on the main thread.

use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};

use crate::ecs::components::window::Window;
use crate::ecs::components::window_handle::WindowHandle;
use crate::ecs::resources::loop_control::LoopControl;
use crate::ecs::resources::sdl_backend::SdlBackend;

/// Opens the real window of each new window entity and gives the entity its [`WindowHandle`]. A window that cannot be opened stops the
/// loop with the reason in [`LoopControl::failure`].
pub fn window_create(
	world: &mut World,
	resources: &Resources,
) {
	let Some(mut backend) = resources.write::<SdlBackend>() else {
		return;
	};
	let new_windows: Vec<(Entity, Window)> = world
		.query::<(Entity, &Window)>()
		.without::<&WindowHandle>()
		.iter()
		.map(|(entity, config)| (entity, config.clone()))
		.collect();
	for (entity, config) in new_windows {
		match backend.platform_mut().create_window(entity, &config) {
			Ok(sdl_id) => {
				let handle = WindowHandle {
					sdl_id,
					applied: config,
				};
				let _ = world.insert_one(entity, handle);
			}
			Err(error) => report_failure(resources, error.to_string()),
		}
	}
}

fn report_failure(
	resources: &Resources,
	reason: String,
) {
	if let Some(mut control) = resources.write::<LoopControl>() {
		control.stop_requested = true;
		control.failure = Some(reason);
	}
}
