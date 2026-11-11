//! The setter API of the client options, for the Lua class that will stand for the game's option object: a change goes to the store and
//! to every typed group at once, and a save writes the file.

use pz_entities::Resources;

use crate::ecs::resources::aim_marker_options::AimMarkerOptions;
use crate::ecs::resources::client_options_store::ClientOptionsStore;
use crate::ecs::resources::control_options::ControlOptions;
use crate::ecs::resources::graphics_options::GraphicsOptions;
use crate::ecs::resources::sound_options::SoundOptions;
use crate::ecs::resources::zoom_options::ZoomOptions;
use crate::types::option_error::OptionsError;

/// Changes a client option (by name, in any letter case; the value as the file spells it) and brings the typed groups in step. The stock's
/// rules decide the value: one it refuses is an error and nothing changes. The file is not written until [`save_client_options`].
pub fn set_client_option(
	resources: &Resources,
	name: &str,
	text: &str,
) -> Result<(), OptionsError> {
	let mut store = resources.write::<ClientOptionsStore>().ok_or_else(missing_store)?;
	store.set(name, text)?;
	refresh_groups(resources, &store);
	Ok(())
}

/// Writes the client options file when a change is waiting. Says whether it wrote (not when nothing changed or no file is named).
pub fn save_client_options(resources: &Resources) -> Result<bool, OptionsError> {
	let mut store = resources.write::<ClientOptionsStore>().ok_or_else(missing_store)?;
	if !store.has_unsaved_changes() {
		return Ok(false);
	}
	store.save()
}

/// Puts the typed groups back in step with the store.
pub fn refresh_groups(
	resources: &Resources,
	store: &ClientOptionsStore,
) {
	let options = store.options();
	if let Some(mut group) = resources.write::<ControlOptions>() {
		*group = ControlOptions::from_options(options);
	}
	if let Some(mut group) = resources.write::<SoundOptions>() {
		*group = SoundOptions::from_options(options);
	}
	if let Some(mut group) = resources.write::<GraphicsOptions>() {
		*group = GraphicsOptions::from_options(options);
	}
	if let Some(mut group) = resources.write::<ZoomOptions>() {
		*group = ZoomOptions::from_options(options);
	}
	if let Some(mut group) = resources.write::<AimMarkerOptions>() {
		*group = AimMarkerOptions::from_options(options);
	}
}

fn missing_store() -> OptionsError {
	OptionsError::File {
		path: "options.ini".to_owned(),
		reason: "the app has no OptionsPlugin".to_owned(),
	}
}
