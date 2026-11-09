//! Last stage: the swapchain takes the size of the window, and the camera is told it for the next frame.

use pz_camera::ecs::resources::surface::ViewSurface;
use pz_entities::{Res, ResMut};
use pz_platform::SdlBackend;

use crate::display::Display;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;

pub fn resize_display(
	backend: Res<SdlBackend>,
	setup: Res<Late<ClientSetup>>,
	mut display: ResMut<Late<Display>>,
	mut surface: ResMut<ViewSurface>,
) {
	if let Some(size) = backend.platform().pixel_size(setup.get().window) {
		display.get_mut().resize(size);
		surface.0 = Some(display.get().size());
	}
}
