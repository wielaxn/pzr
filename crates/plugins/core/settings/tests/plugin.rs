//! The plugin gives an app the resolved settings; a missing file says nothing.

mod common;

use std::path::Path;

use common::{COMBAT, sample_registry};
use pz_entities::{App, StageId};
use pz_settings::{Settings, SettingsPlugin};

#[test]
fn the_app_holds_the_resolved_settings() {
	let plugin = SettingsPlugin::from_text(
		&sample_registry(),
		Some("[switches]\nquirk-alpha-swing = false\n"),
		&["audio.mode=nosound"],
	)
	.unwrap();
	let mut app = App::new(&[StageId(0)]);
	app.add_plugin(plugin);
	let runner = app.finish().unwrap();
	let settings = runner.resources.read::<Settings>().unwrap();
	assert_eq!(settings.switch(COMBAT.slug), Some(false));
	assert_eq!(settings.audio.mode.value, "nosound");
}

#[test]
fn a_missing_file_is_no_file() {
	let from_file = SettingsPlugin::from_file::<&str>(
		&sample_registry(),
		Path::new("/nonexistent/pzr-settings.toml"),
		&[],
	);
	assert!(from_file.is_ok());
}
