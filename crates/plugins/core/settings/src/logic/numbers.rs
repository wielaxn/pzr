//! Numbers: the settings that are a quantity and not a yes or no (a fade's length in seconds). They sit beside the switches, never
//! inside them: the settings file's `[numbers]` table and the command-line pairs `number.<name>=<value>` (the name is a lowercase word
//! list joined by hyphens, the value a finite number). The program that owns a number says its name, its default and its range; this
//! code only carries the values, last source wins: settings file, then command line.

use std::collections::BTreeMap;

use crate::logic::error::SettingsError;
use crate::logic::file::parse_settings_file;
use crate::logic::layer::{COMMAND_LINE_ORIGIN, FILE_ORIGIN};
use crate::logic::namespace::is_well_formed_word;
use crate::logic::registry::Registry;

/// The prefix of a number on the command line.
pub const NUMBER_KEY_PREFIX: &str = "number.";

/// The numbers the command-line pairs set. A pair that is not a `number.` pair is the switches' business and is left alone.
pub fn parse_number_overrides<S: AsRef<str>>(
	pairs: &[S]
) -> Result<BTreeMap<String, f64>, SettingsError> {
	let mut numbers = BTreeMap::new();
	for pair in pairs {
		let text = pair.as_ref();
		let Some((key, value)) = text.split_once('=') else {
			continue;
		};
		let Some(name) = key.trim().strip_prefix(NUMBER_KEY_PREFIX) else {
			continue;
		};
		let bad = |reason: &str| SettingsError::BadOverride {
			text: text.to_owned(),
			reason: reason.to_owned(),
		};
		if !is_well_formed_word(name) {
			return Err(bad("a number's name is lowercase words joined by hyphens"));
		}
		let number: f64 = value.trim().parse().map_err(|_| bad("the value must be a number"))?;
		if !number.is_finite() {
			return Err(bad("the value must be a finite number"));
		}
		numbers.insert(name.to_owned(), number);
	}
	Ok(numbers)
}

/// The numbers of the whole chain: the `[numbers]` table of the settings file text (if any), then the `number.*` command-line pairs.
pub fn load_numbers<S: AsRef<str>>(
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<BTreeMap<String, f64>, SettingsError> {
	let mut numbers = match file_text {
		Some(text) => parse_settings_file(text)?.numbers,
		None => BTreeMap::new(),
	};
	numbers.extend(parse_number_overrides(command_line)?);
	Ok(numbers)
}

/// The numbers of the whole chain, checked against the declared numbers: a name nobody declares is an error that lists the declared
/// ones; a number that is not given keeps the starting value its owner declared.
pub fn load_declared_numbers<S: AsRef<str>>(
	registry: &Registry,
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<BTreeMap<String, f64>, SettingsError> {
	let from_file = match file_text {
		Some(text) => parse_settings_file(text)?.numbers,
		None => BTreeMap::new(),
	};
	let from_command_line = parse_number_overrides(command_line)?;
	check_declared(registry, &from_file, FILE_ORIGIN)?;
	check_declared(registry, &from_command_line, COMMAND_LINE_ORIGIN)?;
	let mut numbers: BTreeMap<String, f64> =
		registry.numbers().iter().map(|decl| (decl.name.to_owned(), decl.default)).collect();
	numbers.extend(from_file);
	numbers.extend(from_command_line);
	Ok(numbers)
}

fn check_declared(
	registry: &Registry,
	numbers: &BTreeMap<String, f64>,
	origin: &str,
) -> Result<(), SettingsError> {
	let undeclared =
		numbers.keys().find(|name| !registry.numbers().iter().any(|d| d.name == name.as_str()));
	match undeclared {
		Some(name) => Err(SettingsError::UnknownNumber {
			name: name.clone(),
			origin: origin.to_owned(),
			known: registry.number_names_text(),
		}),
		None => Ok(()),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_command_line_beats_the_file_and_other_pairs_are_left_alone() {
		let numbers = load_numbers(
			Some("[numbers]\ntree-fade-out-seconds = 0.4\ntree-fade-in-seconds = 0.6\n"),
			&["profile=clean", "number.tree-fade-out-seconds=0.25"],
		)
		.unwrap();
		assert_eq!(numbers["tree-fade-out-seconds"], 0.25);
		assert_eq!(numbers["tree-fade-in-seconds"], 0.6);
		assert_eq!(numbers.len(), 2);
	}

	#[test]
	fn declared_numbers_start_at_their_default_and_an_unknown_name_lists_the_known_ones() {
		use crate::logic::number_decl::NumberDecl;
		const FADE: &[NumberDecl] = &[NumberDecl {
			name: "tree-fade-out-seconds",
			default: 0.25,
			range: (0.05, 5.0),
			description: "fade",
		}];
		let registry = Registry::new(&[]).expect("empty").with_numbers(&[FADE]);
		let none: [&str; 0] = [];
		assert_eq!(
			load_declared_numbers(&registry, None, &none).unwrap()["tree-fade-out-seconds"],
			0.25
		);
		let set =
			load_declared_numbers(&registry, None, &["number.tree-fade-out-seconds=1"]).unwrap();
		assert_eq!(set["tree-fade-out-seconds"], 1.0);
		let text = load_declared_numbers(&registry, None, &["number.tree-fade=1"])
			.unwrap_err()
			.to_string();
		assert!(text.contains("`tree-fade`") && text.contains("tree-fade-out-seconds"), "{text}");
		let text = load_declared_numbers(&registry, Some("[numbers]\nnope = 1\n"), &none)
			.unwrap_err()
			.to_string();
		assert!(text.contains("settings file"), "{text}");
	}

	#[test]
	fn a_bad_number_is_an_error() {
		for bad in ["number.x=fast", "number.X y=1", "number.x=inf", "number.x="] {
			assert!(parse_number_overrides(&[bad]).is_err(), "{bad:?}");
		}
	}
}
