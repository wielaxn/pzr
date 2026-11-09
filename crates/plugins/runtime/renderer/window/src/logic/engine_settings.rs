//! The rules the settings decide for a window run: the render rules, the camera's rules, the player's rules and the keys. The names the
//! settings may use are the whole engine's (`pz-engine-settings`), so `--set`, the settings file and `--profile` accept every switch,
//! number and key action of every plugin, whichever of these functions reads them.

use pz_camera::logic::rules::CameraRules;
use pz_camera::types::key_bindings::KeyBindings;
use pz_engine_settings::{Settings, resolve_engine_settings_from_file};
use pz_player::PlayerRules;
use pz_render_shared::rules::RenderRules;

use crate::logic::options::Options;

/// Every setting of the run: the settings file and the `--set` and `--profile` pairs, against the registry of the whole engine.
pub fn client_settings(options: &Options) -> Result<Settings, String> {
	resolve_engine_settings_from_file(options.settings_file.as_deref(), &options.settings)
}

/// The render rules the settings decide. With nothing written down the profile is `faithful-cosmetic`: the stock picture's content with
/// the cleaner look. `--profile faithful` gives the stock picture.
pub fn render_rules(options: &Options) -> Result<RenderRules, String> {
	let settings = client_settings(options)?;
	Ok(RenderRules::from_settings(&settings.switches).with_numbers(&settings.numbers))
}

/// The camera's rules under the same settings: the stock camera in the faithful profiles, without its quirks under `clean`.
pub fn camera_rules(options: &Options) -> Result<CameraRules, String> {
	Ok(CameraRules::from_settings(&client_settings(options)?.switches))
}

/// The player's rules under the same settings and numbers: the wall clearance is on in `faithful-cosmetic` (the default) and `clean`, off
/// in `faithful`; the run, sprint and sneak keys act as the control options say (the stock's way unless changed).
pub fn player_rules(options: &Options) -> Result<PlayerRules, String> {
	let settings = client_settings(options)?;
	Ok(PlayerRules::from_settings(&settings.switches, &settings.numbers))
}

/// The keys bound to the client's actions: the stock's bindings file (its defaults without one) for the actions the stock binds, our
/// defaults for ours, with the `[keys]` table and the `key.ACTION=KEY` pairs on top.
pub fn key_bindings(options: &Options) -> Result<KeyBindings, String> {
	KeyBindings::from_sources(&options.stock_keys, &client_settings(options)?.keys)
}
