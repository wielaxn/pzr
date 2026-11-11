//! What the client plays beside the window: the simulation it owns for a single-player game, or the session it holds with a server.
//! The frame runner (`pz-render-window`) asks the active [`Play`] for the place the camera follows, once a frame.

pub mod animation_data;
pub mod connected;
pub mod connected_world;
pub mod look_choice;
pub mod played_player;
pub mod player_look;
pub mod player_plugins;
pub mod position_log;
pub mod script_run;
pub mod script_window;
pub mod single_player;
pub mod spawn_player;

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
