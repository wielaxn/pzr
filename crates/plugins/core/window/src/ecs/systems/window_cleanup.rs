//! Last stage: real windows whose entity (or handle) is gone are closed. Exclusive, so it runs on the main thread.

use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::components::window_handle::WindowHandle;
use crate::ecs::resources::sdl_backend::SdlBackend;

pub fn window_cleanup(
	world: &mut World,
	resources: &Resources,
) {
	let Some(mut backend) = resources.write::<SdlBackend>() else {
		return;
	};
	let alive: Vec<u32> =
		world.query::<&WindowHandle>().iter().map(|handle| handle.sdl_id).collect();
	backend.platform_mut().close_windows_except(&alive);
}
