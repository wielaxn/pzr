//! Key bindings as settings: the `[keys]` table of the settings file and the `key.ACTION=KEY[,KEY]` command-line pairs. Each action is
//! declared by the crate that reads it ([`KeyDecl`]); this code only carries the names, last source wins: settings file, then command
//! line. The crate that reads the keys turns a name into a key and refuses a name it does not know.

use std::collections::BTreeMap;

use crate::logic::error::SettingsError;
use crate::logic::file::parse_settings_file;
use crate::logic::layer::{COMMAND_LINE_ORIGIN, FILE_ORIGIN};
use crate::logic::namespace::is_well_formed_word;
use crate::logic::registry::Registry;

/// The prefix of a key binding on the command line.
pub const KEY_PREFIX: &str = "key.";

/// The keys of each action that the settings rebind: action name to key names. An action not in the map keeps its declared keys.
pub type KeyNames = BTreeMap<String, Vec<String>>;

/// The `key.` command-line pairs. A pair that is not a `key.` pair is left alone. Several keys for one action are joined by `,`
/// (`key.sneak=C,Left Ctrl`); an empty value unbinds the action.
pub fn parse_key_overrides<S: AsRef<str>>(pairs: &[S]) -> Result<KeyNames, SettingsError> {
	let mut keys = KeyNames::new();
	for pair in pairs {
		let text = pair.as_ref();
		let Some((name, value)) = text.split_once('=') else {
			continue;
		};
		let Some(action) = name.trim().strip_prefix(KEY_PREFIX) else {
			continue;
		};
		if !is_well_formed_word(action) {
			return Err(SettingsError::BadOverride {
				text: text.to_owned(),
				reason: "a key action's name is lowercase words joined by hyphens".to_owned(),
			});
		}
		let names = value.split(',').map(str::trim).filter(|key| !key.is_empty());
		keys.insert(action.to_owned(), names.map(str::to_owned).collect());
	}
	Ok(keys)
}

/// The key names of the whole chain, checked against the declared actions: the `[keys]` table of the settings file text (if any), then
/// the `key.` pairs. An action nobody declares is an error that lists the declared ones.
pub fn load_keys<S: AsRef<str>>(
	registry: &Registry,
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<KeyNames, SettingsError> {
	let from_file = match file_text {
		Some(text) => parse_settings_file(text)?.keys,
		None => KeyNames::new(),
	};
	let from_command_line = parse_key_overrides(command_line)?;
	check_declared(registry, &from_file, FILE_ORIGIN, false)?;
	check_declared(registry, &from_command_line, COMMAND_LINE_ORIGIN, true)?;
	let mut keys = from_file;
	keys.extend(from_command_line);
	Ok(keys)
}

/// Every action must be declared by an owner. The stock's own actions are accepted too where `stock_allowed` (the command line): a
/// binding for one run, over the stock's file.
fn check_declared(
	registry: &Registry,
	keys: &KeyNames,
	origin: &str,
	stock_allowed: bool,
) -> Result<(), SettingsError> {
	let is_stock = |action: &str| registry.stock_keys().iter().any(|decl| decl.action == action);
	for action in keys.keys() {
		if registry.keys().iter().any(|decl| decl.action == action.as_str()) {
			continue;
		}
		if is_stock(action) && stock_allowed {
			continue;
		}
		return Err(if is_stock(action) {
			SettingsError::StockKeyInFile {
				action: action.clone(),
				origin: origin.to_owned(),
			}
		} else {
			SettingsError::UnknownKeyAction {
				action: action.clone(),
				origin: origin.to_owned(),
				known: if stock_allowed {
					registry.all_key_actions_text()
				} else {
					registry.key_actions_text()
				},
			}
		});
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::key_decl::KeyDecl;
	use crate::logic::stock_key_decl::StockKeyDecl;

	const KEYS: &[KeyDecl] = &[
		KeyDecl {
			action: "sneak",
			default_keys: &["C"],
			description: "sneak",
		},
		KeyDecl {
			action: "run",
			default_keys: &["Left Shift"],
			description: "run",
		},
	];

	const STOCK: &[StockKeyDecl] = &[StockKeyDecl {
		action: "crouch",
		binding: "Crouch",
		default_codes: (46, 0),
		description: "crouch",
	}];

	fn registry() -> Registry {
		Registry::new(&[]).expect("empty").with_keys(&[KEYS])
	}

	#[test]
	fn the_command_line_beats_the_file_and_lists_are_split() {
		let keys = load_keys(
			&registry(),
			Some("[keys]\nsneak = \"X\"\nrun = [\"Left Shift\", \"Right Shift\"]\n"),
			&["key.sneak=Z, Left Ctrl", "profile=clean"],
		)
		.expect("keys");
		assert_eq!(keys["sneak"], ["Z", "Left Ctrl"]);
		assert_eq!(keys["run"], ["Left Shift", "Right Shift"]);
	}

	#[test]
	fn an_empty_value_unbinds_the_action() {
		let keys = load_keys(&registry(), None, &["key.run="]).expect("keys");
		assert!(keys["run"].is_empty());
	}

	#[test]
	fn a_stock_action_is_accepted_on_the_command_line_and_refused_in_the_file() {
		let registry = registry().with_stock_keys(&[STOCK]);
		let keys = load_keys(&registry, None, &["key.crouch=X"]).expect("keys");
		assert_eq!(keys["crouch"], ["X"]);
		let text = load_keys(&registry, Some("[keys]\ncrouch = \"X\"\n"), &[""; 0])
			.unwrap_err()
			.to_string();
		assert!(text.contains("keysB42.ini") && text.contains("--set key.crouch"), "{text}");
		let text = load_keys(&registry, None, &["key.jump=Space"]).unwrap_err().to_string();
		assert!(text.contains("crouch, run, sneak"), "{text}");
	}

	#[test]
	fn an_unknown_action_is_refused_and_the_error_lists_the_known_ones() {
		let text = load_keys(&registry(), None, &["key.jump=Space"]).unwrap_err().to_string();
		assert!(text.contains("`jump`") && text.contains("run, sneak"), "{text}");
		let text = load_keys(&registry(), Some("[keys]\njump = \"Space\"\n"), &[""; 0])
			.unwrap_err()
			.to_string();
		assert!(text.contains("settings file"), "{text}");
	}
}
