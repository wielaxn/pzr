//! A single-player game: the simulation plugins in this process (the server's own assembly, in the single-player mode), the player's
//! character, and the keys moving it (walk, run, sprint and sneak, stopped by the squares of the world). The camera follows the character.

use std::cell::OnceCell;
use std::sync::Arc;

use pz_engine_settings::engine_registry;
use pz_lua_api::LuaHost;
use pz_persistence::save_now;
use pz_render_shared::character_model::CharacterLook;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::projection::FollowedPosition;
use pz_server::simulation::{SimulationSetup, build_simulation};

use crate::args::ClientRun;
use crate::play::animation_data::load_player_animation;
use crate::play::look_choice::LookChoice;
use crate::play::played_player::PlayedPlayer;
use crate::play::player_look::build_player_look;
use crate::play::player_plugins::{add_path_follow, add_player_plugins, add_viewer_plugin};
use crate::play::{Play, PlayInput, PlayedPlace};
use crate::types::play_summary::PlaySummary;

/// The world and the player.
pub struct SinglePlayer {
	played: PlayedPlayer,
	saves_on_exit: bool,
	/// The look to dress the player in, and the body texture it made, the first time a picture asks for the body.
	choice: LookChoice,
	install: std::path::PathBuf,
	look: OnceCell<Option<Arc<CharacterLook>>>,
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
			add_path_follow(app);
			add_viewer_plugin(app);
		})?;
		for problem in &simulation.problems {
			eprintln!("WARNING: save: {problem}");
		}
		let tick_rate = f64::from(setup.mode.tick_rate().per_second());
		let played = PlayedPlayer::start(simulation.runner, run, at, tick_rate)?;
		let player = SinglePlayer {
			played,
			saves_on_exit: setup.save.is_some(),
			choice: run.look.clone(),
			install: setup.install.clone(),
			look: OnceCell::new(),
			_lua: lua,
		};
		player.check_make_up_names()?;
		Ok(player)
	}
}

impl SinglePlayer {
	/// Turns the standing player to face `angle` (radians, east 0, south a quarter turn) before the first update.
	pub fn face_at_start(
		&mut self,
		angle: f64,
	) {
		self.played.face_at_start(angle);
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

impl SinglePlayer {
	/// The look, or the plain skin with one warning when it cannot be made.
	fn dress_or_warn(&self) -> Option<Arc<CharacterLook>> {
		self.dress_the_player().unwrap_or_else(|why| {
			eprintln!("WARNING: look: {why}");
			None
		})
	}

	/// A run that asks for make-up builds the look at the start, so a name the shipped table does not have stops the run with the names it has.
	fn check_make_up_names(&self) -> Result<(), String> {
		if self.choice.make_up.is_empty() {
			return Ok(());
		}
		let look = self.dress_the_player()?;
		let _ = self.look.set(look);
		Ok(())
	}

	/// The look of the player: the body texture and the meshes, none for a plain body. The shipped Lua is booted for the body locations when this
	/// run has no VM of its own (and dropped again after).
	fn dress_the_player(&self) -> Result<Option<Arc<CharacterLook>>, String> {
		if !self.choice.needs_look() {
			return Ok(None);
		}
		let own_vm;
		let lua = match &self._lua {
			Some(lua) => lua,
			None => {
				own_vm = LuaHost::boot(&self.install, None)
					.map_err(|why| format!("the Lua does not boot: {why}"))?;
				&own_vm
			}
		};
		build_player_look(lua, &self.install, &self.choice).map(|look| Some(look.look))
	}
}

impl Play for SinglePlayer {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<PlayedPlace> {
		self.played.step(&input)
	}

	fn played_body(&self) -> Option<PlayedBody> {
		let mut body = self.played.played_body();
		body.look = self.look.get_or_init(|| self.dress_or_warn()).clone();
		body.sex = self.choice.body_sex();
		Some(body)
	}

	fn trace_note(&self) -> Option<String> {
		self.played.trace_note()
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
