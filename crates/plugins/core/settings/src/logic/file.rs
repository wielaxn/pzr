//! The settings file `pzr-settings.toml`.
//!
//! ```toml
//! profile = "faithful-cosmetic"      # optional; a built-in profile or one defined below
//! include = ["faithful.sim"]         # optional; namespaces added on top of the profile
//! exclude = ["faithful.render.cosmetic"]
//!
//! [switches]                         # final values by switch slug
//! quirk-spawn-last-point = false
//!
//! [profiles.competitive]             # a new profile, by name
//! include = ["faithful"]
//! exclude = ["faithful.render"]
//!
//! [audio]                            # the `audio` module: mode, fmod_dir, master_volume
//! mode = "nosound"
//! ```
//!
//! Every key is optional. An unknown key is an error, so a misspelling cannot pass silently.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::logic::audio::{AudioLayer, AudioText};
use crate::logic::error::SettingsError;
use crate::logic::layer::{FILE_ORIGIN, Layer};
use crate::logic::profile::Profile;

/// The text of the file read into a layer and the profiles it defines.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsFile {
	/// The file's choice of profile, lists and overrides.
	pub layer: Layer,
	/// Profiles the file defines, in name order.
	pub profiles: Vec<Profile>,
	/// The `[audio]` table.
	pub audio: AudioLayer,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileText {
	profile: Option<String>,
	#[serde(default)]
	include: Vec<String>,
	#[serde(default)]
	exclude: Vec<String>,
	#[serde(default)]
	switches: BTreeMap<String, bool>,
	#[serde(default)]
	profiles: BTreeMap<String, ProfileText>,
	#[serde(default)]
	audio: AudioText,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileText {
	#[serde(default)]
	include: Vec<String>,
	#[serde(default)]
	exclude: Vec<String>,
}

/// Reads the text of a settings file. A mistake is an error carrying the reader's line and column.
pub fn parse_settings_file(text: &str) -> Result<SettingsFile, SettingsError> {
	let file: FileText =
		toml::from_str(text).map_err(|e| SettingsError::BadSettingsFile(e.to_string()))?;
	let layer = Layer {
		origin: FILE_ORIGIN.to_owned(),
		profile: file.profile,
		include: file.include,
		exclude: file.exclude,
		switches: file.switches,
	};
	let profiles = file
		.profiles
		.into_iter()
		.map(|(name, p)| Profile {
			name,
			include: p.include,
			exclude: p.exclude,
		})
		.collect();
	let audio = file.audio.into_layer(FILE_ORIGIN)?;
	Ok(SettingsFile {
		layer,
		profiles,
		audio,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_full_file_is_read() {
		let file = parse_settings_file(
			r#"
            profile = "clean"
            include = ["faithful.sim"]
            [switches]
            quirk-x = true
            [profiles.mine]
            include = ["faithful"]
            exclude = ["faithful.net"]
            "#,
		)
		.unwrap();
		assert_eq!(file.layer.profile.as_deref(), Some("clean"));
		assert_eq!(file.layer.include, ["faithful.sim"]);
		assert!(file.layer.switches["quirk-x"]);
		assert_eq!(file.profiles, [Profile::new("mine", &["faithful"], &["faithful.net"])]);
	}

	#[test]
	fn an_empty_file_says_nothing() {
		let file = parse_settings_file("").unwrap();
		assert_eq!(file.layer, Layer::empty(FILE_ORIGIN));
		assert!(file.profiles.is_empty());
	}

	#[test]
	fn mistakes_are_errors_with_a_message() {
		for bad in [
			"profile = ",
			"profile = 3",
			"unknown_key = 1",
			"[switches]\nquirk-x = \"yes\"",
			"[profiles.p]\nincludes = []",
			"include = \"not a list\"",
			"\u{0}\u{1}garbage [[[",
		] {
			let error = parse_settings_file(bad).unwrap_err();
			assert!(matches!(error, SettingsError::BadSettingsFile(ref m) if !m.is_empty()));
		}
	}
}
