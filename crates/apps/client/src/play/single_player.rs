//! A single-player game: the simulation plugins in this process (the server's own assembly, in the single-player mode), the player's
//! character, and the keys walking it. The camera follows the character.

use pz_actors::ecs::components::character::new_character;
use pz_actors::placement::{Facing, Position};
use pz_actors::{CharacterSpec, LocalPlayer, WalkIntent, WalkPlugin};
use pz_audio::LocalListener;
use pz_core::LocalPlayerId;
use pz_entities::hecs::Entity;
use pz_entities::{Runner, Stepping};
use pz_items::inventory::ItemStore;
use pz_lua_api::LuaHost;
use pz_persistence::save_now;
use pz_render_shared::projection::FollowedPosition;
use pz_server::simulation::{SimulationSetup, build_simulation};

use crate::args::ClientRun;
use crate::play::{Play, PlayInput};
use crate::types::play_summary::PlaySummary;

/// Whole ticks one frame may run to catch up; the rest of a long stall is dropped.
const MAX_CATCH_UP: u32 = 5;

/// The world and the player.
pub struct SinglePlayer {
	runner: Runner,
	player: Entity,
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
		let simulation = build_simulation(&setup, None, |app| {
			app.add_plugin(WalkPlugin);
		})?;
		for problem in &simulation.problems {
			eprintln!("WARNING: save: {problem}");
		}
		let mut runner = simulation.runner;
		runner.set_stepping(Stepping::Fixed {
			tick_rate: f64::from(setup.mode.tick_rate().per_second()),
			max_catch_up: MAX_CATCH_UP,
		});
		let player = spawn_player(&mut runner, at);
		Ok(SinglePlayer {
			runner,
			player,
			saves_on_exit: setup.save.is_some(),
			_lua: lua,
		})
	}

	fn player_at(&self) -> Option<FollowedPosition> {
		let position = self.runner.world.get::<&Position>(self.player).ok()?;
		Some(FollowedPosition {
			x: position.x,
			y: position.y,
			level: f64::from(position.level),
		})
	}
}

fn setup_from(run: &ClientRun) -> SimulationSetup {
	let mut setup = SimulationSetup::single_player(run.window.install.clone());
	setup.settings_file = run.window.settings_file.clone();
	setup.settings = run.window.settings.clone();
	setup.save = run.save.clone();
	setup.lua = run.lua;
	setup
}

/// The local player's character, standing at `at`, heard from.
fn spawn_player(
	runner: &mut Runner,
	at: FollowedPosition,
) -> Entity {
	let bundle = {
		let mut items =
			runner.resources.write::<ItemStore>().expect("the actors plugin's item store");
		new_character(&mut items, CharacterSpec::default())
	};
	let place = Position {
		x: at.x,
		y: at.y,
		level: at.level as i32,
	};
	let player = runner.world.spawn(bundle);
	runner
		.world
		.insert(player, (place, Facing(0.0), LocalListener(LocalPlayerId(0)), LocalPlayer))
		.expect("the player was just made");
	player
}

impl Play for SinglePlayer {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<FollowedPosition> {
		if let Some(mut intent) = self.runner.resources.write::<WalkIntent>() {
			intent.direction = input.held.world_direction();
		}
		self.runner.run_frame(input.elapsed);
		self.player_at()
	}

	fn summary(&self) -> serde_json::Value {
		PlaySummary {
			mode: "single-player",
			ticks: self.runner.ticks(),
			player: self.player_at().map(|at| [at.x, at.y, at.level]),
			..PlaySummary::default()
		}
		.to_json()
	}

	fn finish(&mut self) {
		if self.saves_on_exit {
			save_now(&mut self.runner);
		}
	}
}
