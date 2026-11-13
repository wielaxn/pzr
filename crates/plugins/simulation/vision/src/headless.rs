//! A small headless host for vision: an app with the world and vision plugins over a given terrain, and the few calls the probe, the
//! tests and the benchmark make (add a viewer, step, read the flags). It holds no rules.

use pz_core::LocalPlayerId;
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner};
use pz_stages::SimStage;
use pz_world::ecs::resources::terrain::TerrainWorld;
use pz_world::{SquarePos, Terrain, WorldPlugin};

use crate::ecs::components::looking_viewer::spawn_looking_viewer;
use crate::ecs::components::player_square::PlayerSquare;
use crate::ecs::components::view_radius::ViewRadius;
use crate::ecs::components::viewer::{Viewer, spawn_viewer};
use crate::ecs::plugin::VisionPlugin;
use crate::ecs::resources::map_loading::MapLoading;
use crate::logic::cone::{ConeState, ViewShape};
use crate::logic::field::SightField;
use crate::logic::look::LookInputs;
use crate::logic::memory::SeenMemory;
use crate::logic::server::ServerSight;
use crate::logic::tunables::VisionTunables;
use crate::logic::viewer::ViewerState;

/// Viewers and connected players over a terrain, run on the scheduler.
pub struct VisionHost {
	/// The scheduler the plugins run on.
	pub runner: Runner,
}

impl VisionHost {
	/// A host over `terrain` with the vanilla constants.
	pub fn new(terrain: impl TerrainWorld + 'static) -> VisionHost {
		let mut app = App::new(&SimStage::ALL);
		app.add_plugin(WorldPlugin::with_terrain(Terrain::new(terrain)));
		app.add_plugin(VisionPlugin);
		let runner = app.finish().expect("the world and vision plugins plan");
		VisionHost {
			runner,
		}
	}

	/// Runs one tick.
	pub fn step(&mut self) {
		self.runner.tick();
	}

	/// Adds a viewer between ticks.
	pub fn add_viewer(
		&mut self,
		state: ViewerState,
		radius: ViewRadius,
	) -> Entity {
		let tunables = self.runner.resources.read::<VisionTunables>().expect("vision constants");
		spawn_viewer(&mut self.runner.world, state, radius, &tunables)
	}

	/// Adds a viewer that looks as a player does (the look follows the inputs, the flags are some updates old) between ticks.
	pub fn add_looking_viewer(
		&mut self,
		state: ViewerState,
		inputs: LookInputs,
		radius: ViewRadius,
	) -> Entity {
		let tunables = self.runner.resources.read::<VisionTunables>().expect("vision constants");
		spawn_looking_viewer(&mut self.runner.world, state, inputs, radius, &tunables)
	}

	/// Replaces the look inputs of a looking viewer between ticks.
	pub fn set_look_inputs(
		&mut self,
		viewer: Entity,
		inputs: LookInputs,
	) {
		*self.runner.world.get::<&mut LookInputs>(viewer).expect("a looking viewer") = inputs;
	}

	/// Moves a viewer's cone to where it settles for its state, as if the player had stood a few hundred updates (for harnesses and
	/// tests; the game starts the cone at 0).
	pub fn settle_cone(
		&mut self,
		viewer: Entity,
	) {
		let tunables = self.runner.resources.read::<VisionTunables>().expect("vision constants");
		let state = self.runner.world.get::<&Viewer>(viewer).expect("a viewer").0.clone();
		let mut cone = self.runner.world.get::<&mut ConeState>(viewer).expect("a viewer's cone");
		cone.settle(&state, &tunables.cone);
	}

	/// Replaces a viewer's state between ticks.
	pub fn set_viewer_state(
		&mut self,
		viewer: Entity,
		state: ViewerState,
	) {
		self.runner.world.get::<&mut Viewer>(viewer).expect("a viewer").0 = state;
	}

	/// The flags a viewer had at the end of the last tick.
	pub fn field_of(
		&self,
		viewer: Entity,
	) -> SightField {
		let field = self.runner.world.get::<&SightField>(viewer).expect("a viewer's flags");
		SightField::clone(&field)
	}

	/// The field of view a viewer had at the end of the last tick.
	pub fn shape_of(
		&self,
		viewer: Entity,
	) -> ViewShape {
		*self.runner.world.get::<&ViewShape>(viewer).expect("a viewer's shape")
	}

	/// The smoothed cone of a viewer.
	pub fn cone_of(
		&self,
		viewer: Entity,
	) -> ConeState {
		*self.runner.world.get::<&ConeState>(viewer).expect("a viewer's cone")
	}

	/// Whether a square is in the seen memory of a player.
	pub fn is_seen(
		&self,
		player: LocalPlayerId,
		square: SquarePos,
	) -> bool {
		let seen = self.runner.resources.read::<SeenMemory>().expect("the seen memory");
		seen.is_seen(player, square)
	}

	/// Connects a player to the server's view, standing on `square`.
	pub fn add_server_player(
		&mut self,
		player: LocalPlayerId,
		square: SquarePos,
	) -> Entity {
		let tunables = self.runner.resources.read::<VisionTunables>().expect("vision constants");
		let sight = ServerSight::new(player, &tunables.server);
		drop(tunables);
		self.runner.world.spawn((PlayerSquare(square), sight))
	}

	/// Moves a connected player to another square between ticks.
	pub fn move_server_player(
		&mut self,
		player: Entity,
		square: SquarePos,
	) {
		self.runner.world.get::<&mut PlayerSquare>(player).expect("a connected player").0 = square;
	}

	/// Says whether the server is loading map data.
	pub fn set_map_loading(
		&mut self,
		loading: bool,
	) {
		self.runner.resources.write::<MapLoading>().expect("the map-loading flag").0 = loading;
	}

	/// Whether the server shows a thing on `square` to the connected player.
	pub fn server_sees(
		&self,
		player: Entity,
		square: SquarePos,
	) -> bool {
		self.runner.world.get::<&ServerSight>(player).expect("a connected player").sees(square)
	}
}
