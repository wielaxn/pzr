//! The vision plugin: the client's chain of four systems and the server's block, in the Vision stage.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, insert_unless_present};
use pz_world::WorldPlugin;

use crate::ecs::resources::map_loading::MapLoading;
use crate::ecs::systems::move_view_cone::move_view_cone;
use crate::ecs::systems::remember_seen_squares::remember_seen_squares;
use crate::ecs::systems::shape_view::shape_view;
use crate::ecs::systems::update_server_sight::update_server_sight;
use crate::ecs::systems::work_out_sight::work_out_sight;
use crate::logic::memory::SeenMemory;
use crate::logic::tunables::VisionTunables;

/// Gives an app the vision constants (vanilla unless the host inserted others), an empty seen memory and the map-loading flag, and
/// runs every viewer's cone, shape, flags and memory, and every connected player's block, once per tick.
///
/// A viewer is an entity made with [`spawn_viewer`](crate::ecs::components::viewer::spawn_viewer); a connected player is an entity
/// with a [`PlayerSquare`](crate::ecs::components::player_square::PlayerSquare) and a [`ServerSight`](crate::logic::server::ServerSight).
pub struct VisionPlugin;

impl Plugin for VisionPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![WorldPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, VisionTunables::default());
		insert_unless_present(ctx, SeenMemory::new());
		insert_unless_present(ctx, MapLoading::default());
		let stage = SimStage::Vision;
		ctx.add_system(stage, move_view_cone);
		ctx.add_system(stage, shape_view).after(move_view_cone);
		ctx.add_system(stage, work_out_sight).after(shape_view);
		ctx.add_system(stage, remember_seen_squares).after(work_out_sight);
		ctx.add_system(stage, update_server_sight);
	}
}
