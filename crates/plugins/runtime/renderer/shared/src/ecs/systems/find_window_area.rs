//! Extract: the squares that can show in the window.

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{Setup, WindowArea};
use crate::ecs::resources::request::RenderRequest;
use crate::frame::area_of_window;

/// The rectangle of squares, on the player's level, that the window can show (all levels use it).
pub fn find_window_area(
	setup: In<Setup>,
	request: Res<RenderRequest>,
	mut area: Out<WindowArea>,
) {
	area.0 = Some(area_of_window(&request.current().camera, setup.value().player.level));
}
