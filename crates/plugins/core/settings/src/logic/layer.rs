//! One link of the precedence chain: built-in default, then the settings file, then the command line. Each link is
//! a `Layer`; a later layer beats an earlier one.

use std::collections::BTreeMap;

use crate::logic::error::SettingsError;
use crate::logic::namespace::is_well_formed_word;
use crate::logic::profile::{DEFAULT_PROFILE, Rule, rules_from_lists};

/// Label of the layer that holds the built-in default.
pub const DEFAULT_ORIGIN: &str = "built-in default";
/// Label of the layer read from `pzr-settings.toml`.
pub const FILE_ORIGIN: &str = "settings file";
/// Label of the layer read from `key=value` pairs on the command line.
pub const COMMAND_LINE_ORIGIN: &str = "command line";

const PROFILE_KEY: &str = "profile";
const AUDIO_KEY_PREFIX: &str = "audio.";
const NUMBER_KEY_PREFIX: &str = "number.";
const KEY_BINDING_PREFIX: &str = "key.";
/// The pairs of the stock's own options (`option.toggleToRun=true`), read by `pz-options`, not by the engine settings.
const STOCK_OPTION_PREFIX: &str = "option.";
const INCLUDE_KEY: &str = "include";
const EXCLUDE_KEY: &str = "exclude";

/// What one source says. Choosing a profile starts afresh: a layer with a profile drops the includes, excludes and
/// switch overrides of the layers before it, then applies the profile, then its own lists and overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
	/// Where this layer came from, for `explain`.
	pub origin: String,
	/// The profile this layer chooses, if any.
	pub profile: Option<String>,
	/// Namespaces to include on top of the profile.
	pub include: Vec<String>,
	/// Namespaces to exclude on top of the profile.
	pub exclude: Vec<String>,
	/// Final values by switch slug.
	pub switches: BTreeMap<String, bool>,
}

impl Layer {
	/// A layer that says nothing yet.
	pub fn empty(origin: &str) -> Layer {
		Layer {
			origin: origin.to_owned(),
			profile: None,
			include: Vec::new(),
			exclude: Vec::new(),
			switches: BTreeMap::new(),
		}
	}

	/// The layer's include and exclude lists as rules.
	pub fn rules(&self) -> Vec<Rule> {
		rules_from_lists(&self.include, &self.exclude, &self.origin)
	}
}

/// The lowest layer: the player-facing default profile and nothing else.
pub fn default_layer() -> Layer {
	Layer {
		profile: Some(DEFAULT_PROFILE.to_owned()),
		..Layer::empty(DEFAULT_ORIGIN)
	}
}

/// Reads command-line `key=value` pairs. Keys are `profile`, `include`, `exclude` (a comma-separated list; a key
/// given twice adds to it) or a switch slug with `true` or `false`. A repeated `profile` or slug: the last wins.
pub fn parse_command_line_overrides<S: AsRef<str>>(pairs: &[S]) -> Result<Layer, SettingsError> {
	let mut layer = Layer::empty(COMMAND_LINE_ORIGIN);
	for pair in pairs {
		apply_pair(&mut layer, pair.as_ref())?;
	}
	Ok(layer)
}

fn apply_pair(
	layer: &mut Layer,
	text: &str,
) -> Result<(), SettingsError> {
	let bad = |reason: &str| SettingsError::BadOverride {
		text: text.to_owned(),
		reason: reason.to_owned(),
	};
	let (key, value) = text.split_once('=').ok_or_else(|| bad("expected key=value"))?;
	let (key, value) = (key.trim(), value.trim());
	match key {
		// The `audio.*` pairs are read by `audio::parse_audio_overrides`.
		audio_key if audio_key.starts_with(AUDIO_KEY_PREFIX) => {}
		// The `number.*` pairs are read by `numbers::parse_number_overrides`.
		number_key if number_key.starts_with(NUMBER_KEY_PREFIX) => {}
		// The `option.*` pairs are the stock's options (options.ini, the server ini, the sandbox variables): `pz-options` reads them.
		stock if stock.starts_with(STOCK_OPTION_PREFIX) => {}
		// The `key.*` pairs are read by `keys::parse_key_overrides`.
		binding if binding.starts_with(KEY_BINDING_PREFIX) => {}
		PROFILE_KEY if is_well_formed_word(value) => layer.profile = Some(value.to_owned()),
		PROFILE_KEY => return Err(bad("a profile name is lowercase words joined by hyphens")),
		INCLUDE_KEY => layer.include.extend(split_list(value)),
		EXCLUDE_KEY => layer.exclude.extend(split_list(value)),
		slug if is_well_formed_word(slug) => {
			layer.switches.insert(
				slug.to_owned(),
				parse_flag(value).ok_or_else(|| bad("the value must be true or false"))?,
			);
		}
		_ => {
			return Err(bad("the key is not profile, include, exclude or a switch slug"));
		}
	}
	Ok(())
}

fn split_list(value: &str) -> impl Iterator<Item = String> + '_ {
	value.split(',').map(str::trim).filter(|word| !word.is_empty()).map(str::to_owned)
}

fn parse_flag(value: &str) -> Option<bool> {
	match value {
		"true" => Some(true),
		"false" => Some(false),
		_ => None,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn pairs_set_profile_lists_and_switches() {
		let layer = parse_command_line_overrides(&[
			"profile=clean",
			"include=faithful.sim, faithful.net",
			"exclude=faithful.sim.combat",
			"quirk-x=false",
		])
		.unwrap();
		assert_eq!(layer.profile.as_deref(), Some("clean"));
		assert_eq!(layer.include, ["faithful.sim", "faithful.net"]);
		assert_eq!(layer.exclude, ["faithful.sim.combat"]);
		assert!(!layer.switches["quirk-x"]);
		assert_eq!(layer.origin, COMMAND_LINE_ORIGIN);
	}

	#[test]
	fn the_stock_option_pairs_are_left_to_the_options_plugin() {
		let layer =
			parse_command_line_overrides(&["option.toggleToRun=true", "option.server.PVP=false"])
				.unwrap();
		assert!(layer.switches.is_empty() && layer.profile.is_none());
	}

	#[test]
	fn bad_pairs_are_errors_not_panics() {
		for bad in [
			"",
			"novalue",
			"=true",
			"quirk-x=maybe",
			"Quirk X=true",
			"profile=Bad Name",
			"quirk-x=",
		] {
			assert!(parse_command_line_overrides(&[bad]).is_err(), "{bad:?} should be refused");
		}
	}
}
