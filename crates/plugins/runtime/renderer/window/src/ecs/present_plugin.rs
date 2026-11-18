//! The presentation plugin: the part of a frame that asks the scene thread for the picture of the camera, takes its answers, puts the
//! exact canvas on the picture texture and shows it on the window. The program fills the late slots once the window and the GPU are open;
//! until then the systems do not run.

use pz_camera::ecs::systems::sample_camera_input::sample_camera_input;
use pz_entities::{Plugin, PluginCtx, PluginKey, Resources, deps};
use pz_platform::WindowPlugin;
use pz_render_shared::stopwatch::Stopwatch;
use pz_stages::FrameStage;

use crate::display::Display;
use crate::ecs::resources::aim_marker::AimMarker;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::composer::Composer;
use crate::ecs::resources::frame_laps::FrameLaps;
use crate::ecs::resources::game_world::GameWorld;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_body_state::PlayedBodyState;
use crate::ecs::resources::played_floor_items::PlayedFloorItems;
use crate::ecs::resources::played_object_highlights::PlayedObjectHighlights;
use crate::ecs::resources::played_object_swings::PlayedObjectSwings;
use crate::ecs::resources::played_other_bodies::PlayedOtherBodies;
use crate::ecs::resources::played_sky::PlayedSky;
use crate::ecs::resources::played_place::PlayedCharacter;
use crate::ecs::resources::presentation::Presentation;
use crate::ecs::systems::ask_scene::ask_scene;
use crate::ecs::systems::compose_picture::compose_picture;
use crate::ecs::systems::decide_exit::decide_exit;
use crate::ecs::systems::end_wait_lap::end_wait_lap;
use crate::ecs::systems::follow_played_character::follow_played_character;
use crate::ecs::systems::hide_pointer_while_aiming::hide_pointer_while_aiming;
use crate::ecs::systems::note_floor_items::note_floor_items;
use crate::ecs::systems::note_object_highlights::note_object_highlights;
use crate::ecs::systems::note_object_swings::note_object_swings;
use crate::ecs::systems::note_other_bodies::note_other_bodies;
use crate::ecs::systems::note_world_revision::note_world_revision;
use crate::ecs::systems::plan_aim_marker::plan_aim_marker;
use crate::ecs::systems::present_loading::present_loading;
use crate::ecs::systems::present_picture::present_picture;
use crate::ecs::systems::read_window_outcome::read_window_outcome;
use crate::ecs::systems::resize_display::resize_display;
use crate::ecs::systems::take_scene_messages::take_scene_messages;
use crate::logic::summary::RunSummary;
use crate::logic::timing::TimingLog;
use crate::scene_state::SceneState;
use crate::scene_thread::SceneThread;

/// Whether the program has opened the window and the GPU and filled the slots.
pub fn presentation_is_open(resources: &Resources) -> bool {
	resources.read::<Late<ClientSetup>>().is_some_and(|setup| setup.0.is_some())
}

/// Adds the presentation systems to the Last stage, in the order a pass takes them. The program inserts the
/// [`Camera`](pz_camera::logic::camera::Camera) resource before the plugin is built.
pub struct PresentPlugin;

impl Plugin for PresentPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![WindowPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Late::<ClientSetup>::default());
		ctx.resources.insert(Late::<Display>::default());
		ctx.resources.insert(Late::<SceneThread>::default());
		ctx.resources.insert(Late::<Composer>::default());
		ctx.resources.insert(Late::<TimingLog>::default());
		ctx.resources.insert(SceneState::default());
		ctx.resources.insert(Presentation::default());
		ctx.resources.insert(PlayedCharacter::default());
		ctx.resources.insert(PlayedBodyState::default());
		ctx.resources.insert(PlayedSky::default());
		ctx.resources.insert(PlayedFloorItems::default());
		ctx.resources.insert(PlayedObjectSwings::default());
		ctx.resources.insert(PlayedObjectHighlights::default());
		ctx.resources.insert(PlayedOtherBodies::default());
		ctx.resources.insert(AimMarker::default());
		ctx.resources.insert(GameWorld::default());
		ctx.resources.insert(RunSummary::default());
		ctx.resources.insert(FrameLaps(Stopwatch::start()));

		// The camera reads the followed character in the same frame, so the follow system runs before the first system of the camera's frame.
		ctx.add_system(FrameStage::Update, follow_played_character).before(sample_camera_input);

		let stage = FrameStage::Last;
		ctx.add_system(stage, end_wait_lap);
		ctx.add_system(stage, read_window_outcome).after(end_wait_lap).run_if(presentation_is_open);
		ctx.add_system(stage, resize_display)
			.after(read_window_outcome)
			.run_if(presentation_is_open);
		ctx.add_system(stage, note_world_revision)
			.after(resize_display)
			.run_if(presentation_is_open);
		ctx.add_system(stage, note_floor_items)
			.after(note_world_revision)
			.run_if(presentation_is_open);
		ctx.add_system(stage, note_object_swings)
			.after(note_floor_items)
			.run_if(presentation_is_open);
		ctx.add_system(stage, note_object_highlights)
			.after(note_object_swings)
			.run_if(presentation_is_open);
		ctx.add_system(stage, note_other_bodies)
			.after(note_object_highlights)
			.run_if(presentation_is_open);
		ctx.add_system(stage, ask_scene).after(note_other_bodies).run_if(presentation_is_open);
		ctx.add_system(stage, take_scene_messages).after(ask_scene).run_if(presentation_is_open);
		ctx.add_system(stage, plan_aim_marker)
			.after(take_scene_messages)
			.run_if(presentation_is_open);
		ctx.add_exclusive(stage, hide_pointer_while_aiming).after(plan_aim_marker);
		ctx.add_system(stage, compose_picture).after(plan_aim_marker).run_if(presentation_is_open);
		ctx.add_system(stage, decide_exit).after(compose_picture).run_if(presentation_is_open);
		ctx.add_system(stage, present_loading).after(decide_exit).run_if(presentation_is_open);
		ctx.add_system(stage, present_picture).after(present_loading).run_if(presentation_is_open);
	}
}
