//! The controls plugin: the client's key bindings and the systems that move the camera from the player's actions.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_input::logic::input_map::input_map_bind_button;
use pz_input::{InputPlugin, IntoAction, PhysicalKey, ResourceInputMap};
use pz_platform::WindowPlugin;
use pz_stages::FrameStage;

use crate::ecs::systems::drag_camera::drag_camera;
use crate::ecs::systems::pan_camera::pan_camera;
use crate::ecs::systems::quit_on_escape::quit_on_escape;
use crate::ecs::systems::reset_camera::reset_camera;
use crate::ecs::systems::zoom_camera::zoom_camera;
use crate::types::client_action::ClientAction;

/// Every key the client binds, with the action it drives.
const KEY_BINDINGS: [(PhysicalKey, ClientAction); 15] = [
	(PhysicalKey::KeyW, ClientAction::PanUp),
	(PhysicalKey::KeyArrowUp, ClientAction::PanUp),
	(PhysicalKey::KeyS, ClientAction::PanDown),
	(PhysicalKey::KeyArrowDown, ClientAction::PanDown),
	(PhysicalKey::KeyA, ClientAction::PanLeft),
	(PhysicalKey::KeyArrowLeft, ClientAction::PanLeft),
	(PhysicalKey::KeyD, ClientAction::PanRight),
	(PhysicalKey::KeyArrowRight, ClientAction::PanRight),
	(PhysicalKey::KeyEqual, ClientAction::ZoomIn),
	(PhysicalKey::KeyNumpadAdd, ClientAction::ZoomIn),
	(PhysicalKey::KeyMinus, ClientAction::ZoomOut),
	(PhysicalKey::KeyNumpadSubtract, ClientAction::ZoomOut),
	(PhysicalKey::KeyR, ClientAction::ResetView),
	(PhysicalKey::KeyHome, ClientAction::ResetView),
	(PhysicalKey::KeyEscape, ClientAction::Quit),
];

/// Binds the client's keys and adds the camera systems to the Update stage. The program inserts the [`Camera`](crate::logic::camera::Camera)
/// resource before the plugin is built.
pub struct ClientControlsPlugin;

impl Plugin for ClientControlsPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![InputPlugin, WindowPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if let Some(mut input_map) = ctx.resources.write::<ResourceInputMap>() {
			for (key, action) in KEY_BINDINGS {
				input_map_bind_button(&mut input_map, action.into_action(), key);
			}
		}
		let stage = FrameStage::Update;
		ctx.add_system(stage, quit_on_escape);
		// pzr:dev D012 camera rules run in the order reset, zoom, drag, pan inside a frame; events are not applied in arrival order
		ctx.add_system(stage, reset_camera);
		ctx.add_system(stage, zoom_camera).after(reset_camera);
		ctx.add_system(stage, drag_camera).after(zoom_camera);
		ctx.add_system(stage, pan_camera).after(drag_camera);
	}
}
