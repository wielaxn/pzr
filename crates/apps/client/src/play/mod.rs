//! What the client plays beside the window: the simulation it owns for a single-player game, or the session it holds with a server.
//! The frame runner (`pz-render-window`) asks the active [`Play`] for the place the camera follows, once a frame.

pub mod animation_data;
pub mod bone_log;
pub mod body_visibility;
pub mod character_look;
pub mod held_look;
pub mod client_game;
pub mod connected;
pub mod connected_world;
pub mod door_request;
pub mod drawn_pose_trace;
pub mod flag_log;
pub mod game_floor_items;
pub mod game_sky;
pub mod game_weather;
pub mod look_choice;
pub mod played_player;
pub mod player_look;
pub mod player_plugins;
pub mod position_log;
pub mod script_run;
pub mod script_window;
pub mod single_player;
pub mod spawn_player;
pub mod zombie_commands;
pub mod zombie_look;
pub mod zombie_targets;

use pz_render_shared::projection::FollowedPosition;
pub use pz_render_window::play::{CameraFacts, Play, PlayInput, PlayedPlace};

use crate::args::ClientRun;
use crate::logic::mode::Mode;

/// Starts the play the run names; the plain viewer has none. `at` is where the scene's shot looks, where a single-player game puts the
/// player.
pub fn start(
	run: &ClientRun,
	at: FollowedPosition,
) -> Result<Option<Box<dyn Play>>, String> {
	match &run.mode {
		Mode::Viewer | Mode::Menu => Ok(None),
		Mode::SinglePlayer => Ok(Some(Box::new(single_player::SinglePlayer::start(run, at)?))),
		Mode::Connect(address) => Ok(Some(Box::new(connected::Connected::start(run, *address)?))),
	}
}

/// [`start`] for a key script: a single-player game puts its player facing `facing` (radians) when the script gives one.
pub fn start_for_script(
	run: &ClientRun,
	at: FollowedPosition,
	facing: Option<f64>,
) -> Result<Box<dyn Play>, String> {
	if let (Mode::SinglePlayer, Some(angle)) = (&run.mode, facing) {
		let mut game = single_player::SinglePlayer::start(run, at)?;
		game.face_at_start(angle);
		return Ok(Box::new(game));
	}
	start(run, at)?.ok_or_else(|| "a key script needs a single-player game".to_owned())
}
