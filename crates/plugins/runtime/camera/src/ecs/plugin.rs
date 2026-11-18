//! The controls plugin: the client's key bindings, the stock camera's frame and the viewer camera's systems.
//!
//! One frame of the stock camera runs in the Update stage in the order of spec O1: read the input, choose the pan source, update the pan,
//! step the zoom target, step the zoom, recentre on the followed character, publish the frame state. Nothing of it runs while nobody is
//! played; the free viewer camera runs then, and publishes the same [`CameraFrame`].

use pz_entities::{Plugin, PluginCtx, PluginKey, Resources, deps};
use pz_input::logic::input_map::input_map_bind_button;
use pz_input::logic::modified_key::input_map_bind_modified_key;
use pz_input::{InputPlugin, IntoAction, ResourceInputMap};
use pz_platform::WindowPlugin;
use pz_stages::FrameStage;

use crate::ecs::live_options::BoundClientKeys;
use crate::ecs::resources::aim_input::AimInput;
use crate::ecs::resources::follow::{CameraWorld, FollowedCharacter};
use crate::ecs::resources::frame::CameraFrame;
use crate::ecs::resources::options::CameraOptions;
use crate::ecs::resources::pan_memory::PanMemory;
use crate::ecs::resources::interface_wheel::InterfaceWheel;
use crate::ecs::resources::right_button_hold::RightButtonHold;
use crate::ecs::resources::surface::ViewSurface;
use crate::ecs::systems::choose_auto_zoom_target::choose_auto_zoom_target;
use crate::ecs::systems::choose_pan_source::choose_pan_source;
use crate::ecs::systems::drag_camera::drag_camera;
use crate::ecs::systems::pan_camera::pan_camera;
use crate::ecs::systems::publish_aim_input::publish_aim_input;
use crate::ecs::systems::publish_camera_frame::publish_camera_frame;
use crate::ecs::systems::publish_free_camera_frame::publish_free_camera_frame;
use crate::ecs::systems::quit_on_escape::quit_on_escape;
use crate::ecs::systems::recentre_on_character::recentre_on_character;
use crate::ecs::systems::reset_camera::reset_camera;
use crate::ecs::systems::reset_zoom_on_resize::reset_zoom_on_resize;
use crate::ecs::systems::sample_camera_input::sample_camera_input;
use crate::ecs::systems::scroll_zoom_target::scroll_zoom_target;
use crate::ecs::systems::step_zoom::step_zoom;
use crate::ecs::systems::update_pan::update_pan;
use crate::ecs::systems::zoom_camera::zoom_camera;
use crate::logic::camera::Camera;
use crate::logic::rules::CameraRules;
use crate::logic::zoom_list::ZoomList;
use crate::logic::zoom_state::ZoomState;
use crate::types::key_bindings::KeyBindings;

/// Whether a character is played and the window's size is known: the stock camera runs.
pub fn follows_a_character(resources: &Resources) -> bool {
	let character = resources.read::<FollowedCharacter>().is_some_and(|c| c.0.is_some());
	let surface = resources.read::<ViewSurface>().is_some_and(|s| s.0.is_some());
	character && surface
}

/// The opposite: the free viewer camera runs.
pub fn follows_nobody(resources: &Resources) -> bool {
	!follows_a_character(resources)
}

/// Binds the client's keys and adds the camera systems to the Update stage. The program inserts the [`Camera`] resource (the viewer
/// camera, and where the stock zoom starts) before the plugin is built.
pub struct ClientControlsPlugin {
	rules: Option<CameraRules>,
	options: CameraOptions,
	keys: Option<KeyBindings>,
	/// Whether the Quit action (Escape) ends the run: on for the viewer and the plain game, off where the interface takes Escape.
	escape_quits: bool,
}

impl Default for ClientControlsPlugin {
	fn default() -> ClientControlsPlugin {
		ClientControlsPlugin {
			rules: None,
			options: CameraOptions::default(),
			keys: None,
			escape_quits: true,
		}
	}
}

impl ClientControlsPlugin {
	/// The plugin with the camera rules the settings decided and the camera's options.
	pub fn new(
		rules: CameraRules,
		options: CameraOptions,
	) -> ClientControlsPlugin {
		ClientControlsPlugin {
			rules: Some(rules),
			options,
			keys: None,
			escape_quits: true,
		}
	}

	/// The plugin without the quit action: a program whose interface owns Escape (the menu and its pause screen) ends the run itself.
	pub fn without_quit_action(mut self) -> ClientControlsPlugin {
		self.escape_quits = false;
		self
	}

	/// The plugin with these keys instead of the stock's (the settings' `[keys]` table decided them).
	pub fn with_key_bindings(
		mut self,
		keys: KeyBindings,
	) -> ClientControlsPlugin {
		self.keys = Some(keys);
		self
	}
}

impl Plugin for ClientControlsPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![InputPlugin, WindowPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if let Some(mut input_map) = ctx.resources.write::<ResourceInputMap>() {
			let keys = self.keys.clone().unwrap_or_else(KeyBindings::stock);
			for (key, action) in keys.pairs {
				input_map_bind_button(&mut input_map, action.into_action(), key);
			}
			for (modified, action) in keys.modified {
				input_map_bind_modified_key(
					&mut input_map,
					action.into_action(),
					modified.modifiers,
					modified.key,
				);
			}
		}
		ctx.resources.insert(BoundClientKeys(self.keys.clone().unwrap_or_else(KeyBindings::stock)));
		self.insert_stock_camera(ctx);
		self.add_viewer_systems(ctx);
		add_stock_systems(ctx);
	}
}

impl ClientControlsPlugin {
	fn insert_stock_camera(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let rules = self.rules.unwrap_or(CameraRules::FAITHFUL);
		let start_zoom =
			ctx.resources.read::<Camera>().map_or(1.0, |camera| camera.zoom_factor() as f32);
		let list = ZoomList::from_option_text(&self.options.zoom_levels_text)
			.unwrap_or_else(|_| ZoomList::built_in());
		let mut zoom = ZoomState::new(list, start_zoom)
			.with_scaling_for_wide_windows(rules.zoom_scaled_for_wide_windows);
		zoom.set_automatic(self.options.auto_zoom);
		zoom.set_enabled(self.options.zoom_enabled);
		ctx.resources.insert(InterfaceWheel::following(&rules));
		ctx.resources.insert(rules);
		ctx.resources.insert(self.options.clone());
		ctx.resources.insert(zoom);
		ctx.resources.insert(FollowedCharacter::default());
		ctx.resources.insert(CameraWorld::default());
		ctx.resources.insert(ViewSurface::default());
		ctx.resources.insert(PanMemory::default());
		ctx.resources.insert(AimInput::default());
		ctx.resources.insert(RightButtonHold::default());
		ctx.resources.insert(CameraFrame::default());
	}

	fn add_viewer_systems(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let stage = FrameStage::Update;
		if self.escape_quits {
			ctx.add_system(stage, quit_on_escape);
		}
		// pzr:dev D012 camera rules run in the order reset, zoom, drag, pan inside a frame; events are not applied in arrival order
		ctx.add_system(stage, reset_camera).run_if(follows_nobody);
		ctx.add_system(stage, zoom_camera).after(reset_camera).run_if(follows_nobody);
		ctx.add_system(stage, drag_camera).after(zoom_camera).run_if(follows_nobody);
		ctx.add_system(stage, pan_camera).after(drag_camera).run_if(follows_nobody);
		ctx.add_system(stage, publish_free_camera_frame).after(pan_camera).run_if(follows_nobody);
	}
}

fn add_stock_systems(ctx: &mut PluginCtx<'_>) {
	let stage = FrameStage::Update;
	ctx.add_system(stage, sample_camera_input).run_if(follows_a_character);
	ctx.add_system(stage, publish_aim_input).run_if(follows_a_character);
	ctx.add_system(stage, choose_pan_source).run_if(follows_a_character);
	ctx.add_system(stage, update_pan).run_if(follows_a_character);
	ctx.add_system(stage, reset_zoom_on_resize).run_if(follows_a_character);
	ctx.add_system(stage, scroll_zoom_target)
		.after(reset_zoom_on_resize)
		.run_if(follows_a_character);
	ctx.add_system(stage, choose_auto_zoom_target)
		.after(scroll_zoom_target)
		.run_if(follows_a_character);
	ctx.add_system(stage, step_zoom).after(choose_auto_zoom_target).run_if(follows_a_character);
	ctx.add_system(stage, recentre_on_character).after(step_zoom).run_if(follows_a_character);
	ctx.add_system(stage, publish_camera_frame).run_if(follows_a_character);
}
