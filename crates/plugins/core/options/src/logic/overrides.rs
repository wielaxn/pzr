//! The `option.NAME=VALUE` pairs of the command line (`--set option.toggleToRun=true`): a value of a stock option for this run only.
//!
//! `option.NAME` is a client option (`options.ini`), `option.server.NAME` a server option and `option.sandbox.NAME` a sandbox variable
//! (`option.sandbox.ZombieLore.Toughness=1`). The engine's own settings are other pairs (`profile`, a switch slug, `number.*`, `key.*`,
//! `audio.*`); the engine settings reader skips the `option.` pairs and this reader skips all the others.

use crate::types::option_error::OptionsError;

/// The prefix that marks a pair as a stock option.
pub const STOCK_OPTION_PREFIX: &str = "option.";
const SERVER_PREFIX: &str = "server.";
const SANDBOX_PREFIX: &str = "sandbox.";

/// The stock option values a run was asked for, by file, in the order given (a later pair for one option wins).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptionOverrides {
	pub client: Vec<(String, String)>,
	pub server: Vec<(String, String)>,
	pub sandbox: Vec<(String, String)>,
}

impl OptionOverrides {
	/// Whether no pair was given.
	pub fn is_empty(&self) -> bool {
		self.client.is_empty() && self.server.is_empty() && self.sandbox.is_empty()
	}
}

/// Takes the `option.` pairs out of the command line's pairs; every other pair is left to the engine settings.
pub fn parse_option_overrides<S: AsRef<str>>(pairs: &[S]) -> Result<OptionOverrides, OptionsError> {
	let mut overrides = OptionOverrides::default();
	for pair in pairs {
		let text = pair.as_ref();
		let Some(rest) = text.trim().strip_prefix(STOCK_OPTION_PREFIX) else {
			continue;
		};
		let bad = |reason: &str| OptionsError::BadOverride {
			text: text.to_owned(),
			reason: reason.to_owned(),
		};
		let (name, value) =
			rest.split_once('=').ok_or_else(|| bad("expected option.NAME=VALUE"))?;
		let (name, value) = (name.trim(), value.trim().to_owned());
		if name.is_empty() {
			return Err(bad("the option name is empty"));
		}
		if let Some(name) = name.strip_prefix(SERVER_PREFIX) {
			overrides.server.push((name.to_owned(), value));
		} else if let Some(name) = name.strip_prefix(SANDBOX_PREFIX) {
			overrides.sandbox.push((name.to_owned(), value));
		} else {
			overrides.client.push((name.to_owned(), value));
		}
	}
	Ok(overrides)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn pairs_go_to_the_file_their_prefix_names_and_other_pairs_are_left_alone() {
		let overrides = parse_option_overrides(&[
			"option.toggleToRun=true",
			"profile=faithful",
			"option.server.PVP=false",
			"option.sandbox.ZombieLore.Toughness=1",
			"toggle-to-sneak=false",
		])
		.expect("pairs");
		assert_eq!(overrides.client, [("toggleToRun".to_owned(), "true".to_owned())]);
		assert_eq!(overrides.server, [("PVP".to_owned(), "false".to_owned())]);
		assert_eq!(overrides.sandbox, [("ZombieLore.Toughness".to_owned(), "1".to_owned())]);
	}

	#[test]
	fn a_pair_without_a_value_or_a_name_is_refused() {
		assert!(parse_option_overrides(&["option.toggleToRun"]).is_err());
		assert!(parse_option_overrides(&["option.=true"]).is_err());
		assert!(parse_option_overrides::<&str>(&[]).expect("none").is_empty());
	}
}
