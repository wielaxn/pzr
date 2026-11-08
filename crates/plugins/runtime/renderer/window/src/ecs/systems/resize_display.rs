//! Last stage: the swapchain takes the size of the window.

use pz_entities::{Res, ResMut};
use pz_platform::SdlBackend;

use crate::display::Display;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;

pub fn resize_display(
	backend: Res<SdlBackend>,
	setup: Res<Late<ClientSetup>>,
	mut display: ResMut<Late<Display>>,
) {
	if let Some(size) = backend.platform().pixel_size(setup.get().window) {
		display.get_mut().resize(size);
	}
}
