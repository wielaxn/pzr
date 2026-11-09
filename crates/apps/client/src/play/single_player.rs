//! A single-player game: the simulation plugins in this process (the server's own assembly, in the single-player mode), the player's
//! character, and the keys moving it (walk, run, sprint and sneak, stopped by the squares of the world). The camera follows the character.

use pz_engine_settings::engine_registry;
use pz_lua_api::LuaHost;
use pz_persistence::save_now;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::projection::FollowedPosition;
use pz_server::simulation::{SimulationSetup, build_simulation};

use crate::args::ClientRun;
use crate::play::animation_data::load_player_animation;
use crate::play::played_player::PlayedPlayer;
use crate::play::player_plugins::add_player_plugins;
use crate::play::{Play, PlayInput, PlayedPlace};
use crate::types::play_summary::PlaySummary;

/// The world and the player.
pub struct SinglePlayer {
	played: PlayedPlayer,
	saves_on_exit: bool,
	// Held for as long as the world ticks: the VM belongs to this thread.
	_lua: Option<LuaHost>,
}

impl SinglePlayer {
	/// Builds the world of the install, and puts the player where the scene's shot looks.
	pub fn start(
		run: &ClientRun,
		at: FollowedPosition,
	) -> Result<SinglePlayer, String> {
		let setup = setup_from(run);
		let lua = if setup.lua {
			Some(LuaHost::boot(&setup.install, None)?)
		} else {
			None
		};
		let animation = if run.animation {
			load_player_animation(&setup.install)
		} else {
			None
		};
		let simulation = build_simulation(&setup, None, |app| {
			add_player_plugins(app, run, animation);
		})?;
		for problem in &simulation.problems {
			eprintln!("WARNING: save: {problem}");
		}
		let tick_rate = f64::from(setup.mode.tick_rate().per_second());
		let played = PlayedPlayer::start(simulation.runner, run, at, tick_rate)?;
		Ok(SinglePlayer {
			played,
			saves_on_exit: setup.save.is_some(),
			_lua: lua,
		})
	}
}

fn setup_from(run: &ClientRun) -> SimulationSetup {
	let mut setup = SimulationSetup::single_player(run.window.install.clone());
	setup.settings_file = run.window.settings_file.clone();
	setup.settings = run.window.settings.clone();
	// the one registry of the engine, so the simulation accepts every switch, number and key the client does
	setup.registry = Some(engine_registry());
	setup.save = run.save.clone();
	setup.lua = run.lua;
	// the stock's server options and sandbox variables of the cache folder (the stock's defaults without one)
	setup.server_settings = run.options.server.clone();
	setup.sandbox = run.options.sandbox.clone();
	setup
}

impl Play for SinglePlayer {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<PlayedPlace> {
		self.played.step(&input)
	}

	fn played_body(&self) -> Option<PlayedBody> {
		Some(self.played.played_body())
	}

	fn summary(&self) -> serde_json::Value {
		PlaySummary {
			mode: "single-player",
			ticks: self.played.ticks(),
			player: self.played.at().map(|at| [at.x, at.y, at.level]),
			..PlaySummary::default()
		}
		.to_json()
	}

	fn finish(&mut self) {
		self.played.finish();
		if self.saves_on_exit {
			save_now(&mut self.played.runner);
		}
	}
}
