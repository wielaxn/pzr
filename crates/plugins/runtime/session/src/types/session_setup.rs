//! What a session is made with besides the world.

use std::path::PathBuf;

use pz_climate::ClimateManager;
use pz_options::{SandboxVariables, ServerSettings};
use pz_settings::Registry;

use super::session_role::SessionRole;
use super::session_zombies::SessionZombies;

/// The seed of the world's random streams when the host names none.
pub const DEFAULT_RANDOM_SEED: u64 = 0x5EED_0001;

/// The role, the engine settings the plugins read, the random seed and the stock's options the session holds.
#[derive(Debug, Clone)]
pub struct SessionSetup {
	pub role: SessionRole,
	pub settings_file: Option<PathBuf>,
	/// `key=value` settings from the command line.
	pub settings: Vec<String>,
	/// The switches, numbers and key actions the settings may name; none: the dedicated server's own, which has none.
	pub registry: Option<Registry>,
	pub random_seed: u64,
	/// The stock's server options the game is set up with.
	pub server_settings: ServerSettings,
	/// The stock's sandbox variables.
	pub sandbox: SandboxVariables,
	/// The climate manager the game starts with (the one the loading screen's build made, so the noise offsets are the game's); none: the plugin's own.
	pub climate: Option<ClimateManager>,
	/// Which zombies the session runs.
	pub zombies: SessionZombies,
}

impl SessionSetup {
	/// A session for `role` with the stock's defaults and no settings file.
	pub fn new(role: SessionRole) -> SessionSetup {
		SessionSetup {
			role,
			settings_file: None,
			settings: Vec::new(),
			registry: None,
			random_seed: DEFAULT_RANDOM_SEED,
			server_settings: ServerSettings::defaults(),
			sandbox: SandboxVariables::defaults(),
			climate: None,
			zombies: SessionZombies::default(),
		}
	}
}
