//! Update stage: the real windows are brought in line with their configuration. Exclusive, so it runs on the main thread.

use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::components::window::Window;
use crate::ecs::components::window_handle::WindowHandle;
use crate::ecs::resources::sdl_backend::SdlBackend;

/// Applies the configuration of each window that differs from what was applied. A flash request is carried out once and cleared.
pub fn window_update(
	world: &mut World,
	resources: &Resources,
) {
	let Some(mut backend) = resources.write::<SdlBackend>() else {
		return;
	};
	for (config, handle) in world.query_mut::<(&mut Window, &mut WindowHandle)>() {
		if *config == handle.applied {
			continue;
		}
		backend.platform_mut().apply_changes(handle.sdl_id, &handle.applied, config);
		config.flash_request = false;
		handle.applied = config.clone();
	}
}
