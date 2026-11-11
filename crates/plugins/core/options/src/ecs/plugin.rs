//! The options plugin: loads the stock options once, when the app is built, and keeps them as resources.

use pz_entities::{Plugin, PluginCtx};

use crate::ecs::resources::aim_marker_options::AimMarkerOptions;
use crate::ecs::resources::control_options::ControlOptions;
use crate::ecs::resources::graphics_options::GraphicsOptions;
use crate::ecs::resources::sound_options::SoundOptions;
use crate::ecs::resources::zoom_options::ZoomOptions;
use crate::logic::load::{LoadedOptions, load_options};
use crate::logic::overrides::OptionOverrides;
use crate::types::option_error::OptionsError;
use crate::types::option_files::OptionFiles;

/// Gives an app the stock options: [`ClientOptionsStore`](crate::ClientOptionsStore), [`ServerSettings`](crate::ServerSettings),
/// [`SandboxVariables`](crate::SandboxVariables) and the typed groups of the client options.
///
/// As with the settings plugin, the read is the start-up step: it happens when the plugin value is made (where a mistake can still be
/// reported to the caller) and `build` only puts the result into the app.
pub struct OptionsPlugin {
	loaded: LoadedOptions,
}

impl OptionsPlugin {
	/// Reads the files and applies the overrides.
	pub fn load(
		files: &OptionFiles,
		overrides: &OptionOverrides,
	) -> Result<OptionsPlugin, OptionsError> {
		Ok(OptionsPlugin::from_loaded(load_options(files, overrides)?))
	}

	/// The plugin over options a host already loaded.
	pub fn from_loaded(loaded: LoadedOptions) -> OptionsPlugin {
		OptionsPlugin {
			loaded,
		}
	}

	/// The stock's defaults and no file (tests, tools that need no options file).
	pub fn defaults() -> OptionsPlugin {
		OptionsPlugin::from_loaded(
			load_options(&OptionFiles::NONE, &OptionOverrides::default())
				.expect("no file and no override cannot fail"),
		)
	}
}

impl Plugin for OptionsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let options = self.loaded.client.options();
		ctx.resources.insert(ControlOptions::from_options(options));
		ctx.resources.insert(SoundOptions::from_options(options));
		ctx.resources.insert(GraphicsOptions::from_options(options));
		ctx.resources.insert(ZoomOptions::from_options(options));
		ctx.resources.insert(AimMarkerOptions::from_options(options));
		ctx.resources.insert(self.loaded.client.clone());
		ctx.resources.insert(self.loaded.server.clone());
		ctx.resources.insert(self.loaded.sandbox.clone());
		ctx.resources.insert(self.loaded.keys.clone());
	}
}
