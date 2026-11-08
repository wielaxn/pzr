//! The world plugin: the terrain as a resource and the systems of the World stage that change it.

use std::sync::Mutex;

use pz_entities::{Plugin, PluginCtx};
use pz_stages::{SimStage, insert_unless_present};

use crate::ecs::resources::chunk_demand::ChunkDemand;
use crate::ecs::resources::object_health::{ObjectDamageRequests, ObjectHealth};
use crate::ecs::resources::refused_edits::RefusedEdits;
use crate::ecs::resources::state_requests::StateRequests;
use crate::ecs::resources::terrain::Terrain;
use crate::ecs::systems::apply_object_damage::{apply_object_damage, damage_is_waiting};
use crate::ecs::systems::apply_world_edits::{apply_world_edits, edits_are_pending};
use crate::ecs::systems::make_demanded_chunks::{make_demanded_chunks, some_area_is_demanded};
use crate::ecs::systems::record_state_changes::{record_state_changes, requests_are_waiting};
use crate::ecs::systems::release_unneeded_chunks::release_unneeded_chunks;
use crate::logic::build::{WorldBuildError, WorldBuilder, WorldRecipe};
use crate::logic::edit::WorldCommands;
use crate::logic::shutoff::{ShutoffDays, ShutoffModes};
use pz_core::WorldSeed;

/// Gives an app a [`Terrain`] and the World stage systems that make chunks, take damage from doors and windows, record state changes as
/// edits and apply the edits.
///
/// Building a world for a seed is the startup step: [`WorldPlugin::from_recipe`] runs the builder before the app is made, and the
/// plugin hands the finished terrain to the app when it is built (a plugin has no startup stage of its own).
pub struct WorldPlugin {
	terrain: Mutex<Option<Terrain>>,
	shutoff_days: Option<ShutoffDays>,
}

impl WorldPlugin {
	/// A plugin that holds `terrain` until it is built into an app.
	pub fn with_terrain(terrain: Terrain) -> WorldPlugin {
		WorldPlugin {
			terrain: Mutex::new(Some(terrain)),
			shutoff_days: None,
		}
	}

	/// The startup draw of the days the public water, the grid and the alarm batteries stop (spec `data/sandbox-options.md` D5): the
	/// days are drawn now from the seed and the sandbox choices, and the app gets them as the [`ShutoffDays`] resource.
	pub fn drawing_shutoff_days(
		mut self,
		modes: ShutoffModes,
		seed: &WorldSeed,
	) -> WorldPlugin {
		self.shutoff_days = Some(ShutoffDays::draw(modes, seed));
		self
	}

	/// The startup step: builds the world the recipe describes (map files, basements, erosion) and holds it as the terrain.
	pub fn from_recipe(recipe: WorldRecipe) -> Result<WorldPlugin, WorldBuildError> {
		let map = WorldBuilder::build(recipe)?;
		Ok(WorldPlugin::with_terrain(Terrain::new(map)))
	}
}

impl Plugin for WorldPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let held = self.terrain.lock().expect("the plugin's terrain lock").take();
		if let Some(terrain) = held {
			ctx.resources.insert(terrain);
		}
		if let Some(days) = self.shutoff_days {
			insert_unless_present(ctx, days);
		}
		insert_unless_present(ctx, WorldCommands::new());
		insert_unless_present(ctx, RefusedEdits::default());
		insert_unless_present(ctx, StateRequests::default());
		insert_unless_present(ctx, ObjectDamageRequests::default());
		insert_unless_present(ctx, ObjectHealth::default());
		insert_unless_present(ctx, ChunkDemand::default());
		let stage = SimStage::World;
		// pzr:opt D005 the world's systems carry run conditions, so a tick with nothing to do costs only the conditions (map_files, world_doors)
		ctx.add_system(stage, make_demanded_chunks).run_if(some_area_is_demanded);
		ctx.add_system(stage, release_unneeded_chunks)
			.after(make_demanded_chunks)
			.run_if(some_area_is_demanded);
		ctx.add_system(stage, apply_object_damage)
			.before(record_state_changes)
			.run_if(damage_is_waiting);
		ctx.add_system(stage, record_state_changes).run_if(requests_are_waiting);
		ctx.add_exclusive(stage, apply_world_edits)
			.after(record_state_changes)
			.run_if(edits_are_pending);
	}
}
