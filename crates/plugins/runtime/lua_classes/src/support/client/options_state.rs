//! The client options the interface Lua reads and writes through `getCore()` (spec/ui/options.md O1 to O9): the values of the stock's
//! `options.ini`, the rules a change must meet, the options that live only in memory and the pointer the options screen keeps to the
//! file.

use std::collections::HashMap;
use std::path::Path;

use pz_data::text_number::double_text;
use pz_data_options::client::{ClientKind, ClientOptionDef};
use pz_lua::Value;
use pz_options::{ClientOptionsStore, OptionsError};

/// The performance options that are read at the start and compared with the live values to say "restart needed" (O4).
const REMEMBERED_AT_LOAD: [&str; 3] = ["perfSkybox", "perfPuddles", "bPerfReflections"];

/// The options the client holds.
pub struct OptionsState {
	store: ClientOptionsStore,
	/// The values of the three performance options at the start (O4): `getPerfSkyboxOnLoad` and the other two read them.
	at_load: HashMap<&'static str, String>,
	/// `setOptionOnStartup` and `getOptionOnStartup`: a per-process map the option screens fill (O9).
	on_startup: HashMap<String, Value>,
	/// Whether mods are loaded at the next load (`getOptionModsEnabled`, O9); not in the file.
	mods_enabled: bool,
	/// The options the Lua can list (`getOptionCount`, `getOptionByIndex`), in the order of their declaration (O9).
	listed: Vec<ClientOptionDef>,
	/// How many changes of a value the options have had; the program that runs the game reads it to follow the options while they change.
	revision: u64,
}

impl Default for OptionsState {
	fn default() -> Self {
		OptionsState::over(ClientOptionsStore::defaults())
	}
}

impl OptionsState {
	/// The options of a run, as the start read them.
	pub fn over(store: ClientOptionsStore) -> OptionsState {
		let at_load = REMEMBERED_AT_LOAD
			.iter()
			.map(|name| (*name, store.value(name).unwrap_or_default().to_owned()))
			.collect();
		let mut listed: Vec<&ClientOptionDef> =
			store.options().defs().iter().filter(|def| def.list_index.is_some()).collect();
		listed.sort_by_key(|def| def.list_index);
		let listed = listed.into_iter().cloned().collect();
		OptionsState {
			store,
			at_load,
			on_startup: HashMap::new(),
			mods_enabled: true,
			listed,
			revision: 0,
		}
	}

	/// The count of changes of a value so far: it differs between two looks when an option changed in between.
	pub fn revision(&self) -> u64 {
		self.revision
	}

	/// Makes these options the next ones after those of `revision`: every value may differ, so the count of changes moves on past it.
	pub fn continue_after(
		&mut self,
		revision: u64,
	) {
		self.revision = revision + 1;
	}

	/// How many options the Lua can list.
	pub fn listed_count(&self) -> usize {
		self.listed.len()
	}

	/// The i-th option of the list, from 0.
	pub fn listed(
		&self,
		index: usize,
	) -> Option<&ClientOptionDef> {
		self.listed.get(index)
	}

	/// The store behind the options, for the file.
	pub fn store(&self) -> &ClientOptionsStore {
		&self.store
	}

	/// The current value text of an option, empty for a name that is not an option.
	pub fn value(
		&self,
		name: &str,
	) -> &str {
		self.store.value(name).unwrap_or_default()
	}

	/// A yes or no option.
	pub fn flag(
		&self,
		name: &str,
	) -> bool {
		self.value(name) == "true"
	}

	/// A whole-number option.
	pub fn whole(
		&self,
		name: &str,
	) -> i64 {
		self.value(name).parse().unwrap_or(0)
	}

	/// A decimal option.
	pub fn decimal(
		&self,
		name: &str,
	) -> f64 {
		self.value(name).parse().unwrap_or(0.0)
	}

	/// The value an option had when the client started (the three performance options).
	pub fn at_load(
		&self,
		name: &str,
	) -> &str {
		self.at_load.get(name).map_or("", String::as_str)
	}

	/// The definition of an option.
	pub fn def(
		&self,
		name: &str,
	) -> Option<&ClientOptionDef> {
		self.store.options().defs().iter().find(|def| def.name == name)
	}

	/// Changes an option for good and says whether its value changed. A value the option refuses changes nothing: the answer is the line
	/// the stock logs (O3: a value out of range is rejected, not clamped).
	pub fn change(
		&mut self,
		name: &str,
		text: &str,
	) -> Result<bool, String> {
		let before = self.value(name).to_owned();
		match self.store.set(name, text) {
			Ok(()) => {
				let changed = self.value(name) != before;
				self.revision += u64::from(changed);
				Ok(changed)
			}
			Err(OptionsError::Rejected {
				..
			}) => Err(self.rejection(name, text)),
			Err(other) => Err(other.to_string()),
		}
	}

	/// The log line for a value the option refuses (O3).
	fn rejection(
		&self,
		name: &str,
		text: &str,
	) -> String {
		let Some(def) = self.def(name) else {
			return format!("ERROR: unknown option \"{name}\"");
		};
		match &def.kind {
			ClientKind::Boolean => {
				format!("ERROR BooleanConfigOption.parse() \"{name}\" string={text}\"")
			}
			ClientKind::Integer {
				min,
				max,
			} => range_message("IntegerConfigOption", name, text, (*min as f64, *max as f64), true),
			ClientKind::Double {
				min,
				max,
			} => range_message("DoubleConfigOption", name, text, (*min, *max), false),
			ClientKind::Text {
				..
			} => format!(
				"ERROR: StringConfigOption.setValueFromObject() \"{name}\" value \"{text}\" is unknown"
			),
			_ => format!("ERROR: ConfigOption \"{name}\" refused \"{text}\""),
		}
	}

	/// `setOptionOnStartup(name, value)`.
	pub fn set_on_startup(
		&mut self,
		name: &str,
		value: Value,
	) {
		self.on_startup.insert(name.to_owned(), value);
	}

	/// `getOptionOnStartup(name)`: nothing for a name no screen stored.
	pub fn on_startup(
		&self,
		name: &str,
	) -> Option<&Value> {
		self.on_startup.get(name)
	}

	pub fn mods_enabled(&self) -> bool {
		self.mods_enabled
	}

	pub fn set_mods_enabled(
		&mut self,
		enabled: bool,
	) {
		self.mods_enabled = enabled;
	}

	/// The file the options are written to, if any.
	pub fn path(&self) -> Option<&Path> {
		self.store.path()
	}

	/// Writes the file: every option with its current value (O5). Nothing is written without a file path.
	pub fn save(&mut self) -> Result<bool, OptionsError> {
		self.store.save()
	}

	/// Whether the options came from an existing file (`isDefaultOptions` is the opposite, O9).
	pub fn read_from_file(&self) -> bool {
		self.store.read_from_file()
	}
}

/// The stock's line for a number outside its range: it names the smaller or the larger limit.
fn range_message(
	class: &str,
	name: &str,
	text: &str,
	(min, max): (f64, f64),
	whole: bool,
) -> String {
	let value = text.trim().parse::<f64>().unwrap_or(f64::NAN);
	let shown = number_text(text, value);
	let limit = |limit: f64| {
		if whole {
			format!("{limit:.0}")
		} else {
			double_text(limit)
		}
	};
	if value < min {
		format!("ERROR: {class}.setValue() \"{name}\" {shown} is less than min={}", limit(min))
	} else if value > max {
		format!("ERROR: {class}.setValue() \"{name}\" {shown} is greater than max={}", limit(max))
	} else {
		format!("ERROR: {class}.setValue() \"{name}\" {shown} is not a number")
	}
}

/// The number the way the log writes it: a whole number without a fraction.
fn number_text(
	text: &str,
	value: f64,
) -> String {
	if text.contains('.') || value.fract() != 0.0 {
		double_text(value)
	} else {
		format!("{value:.0}")
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_value_out_of_range_is_rejected_with_the_stocks_line_and_the_old_value_stays() {
		let mut options = OptionsState::default();
		assert_eq!(
			options.change("bloodDecals", "11"),
			Err("ERROR: IntegerConfigOption.setValue() \"bloodDecals\" 11 is greater than max=10"
				.to_owned())
		);
		assert_eq!(
			options.change("bloodDecals", "-1"),
			Err("ERROR: IntegerConfigOption.setValue() \"bloodDecals\" -1 is less than min=0"
				.to_owned())
		);
		assert_eq!(options.whole("bloodDecals"), 10);
		assert_eq!(options.change("bloodDecals", "5"), Ok(true));
		assert_eq!(options.change("bloodDecals", "5"), Ok(false), "the same value is no change");
		assert_eq!(options.whole("bloodDecals"), 5);
	}

	#[test]
	fn a_word_outside_the_list_is_rejected_and_the_list_words_are_case_sensitive() {
		let mut options = OptionsState::default();
		assert!(options.change("tooltipFont", "Huge").is_err());
		assert!(options.change("tooltipFont", "small").is_err());
		assert_eq!(options.change("tooltipFont", "Large"), Ok(true));
		assert_eq!(options.value("tooltipFont"), "Large");
	}

	#[test]
	fn the_performance_options_keep_the_values_the_start_read() {
		let mut options = OptionsState::default();
		options.change("perfSkybox", "2").expect("a level");
		assert_eq!(options.value("perfSkybox"), "2");
		assert_eq!(options.at_load("perfSkybox"), "1");
	}
}
