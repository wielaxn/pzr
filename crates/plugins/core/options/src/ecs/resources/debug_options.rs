//! The registry of the debug options (spec/ui/debug-mode.md DB30 to DB36, DB91): boolean options in a fixed order with dotted names, each with a default and a
//! debug-only flag. The value read of a debug-only option is its default when the process is not in debug mode, whatever was stored (DB31).

use std::collections::HashMap;

use crate::logic::debug_option_files::{ini_text, list_xml, parse_ini, parse_list_xml};
use crate::logic::debug_option_table::stock_options;
use crate::types::debug_option::DebugOption;

/// The debug options of one process.
#[derive(Clone, Debug)]
pub struct DebugOptions {
	options: Vec<DebugOption>,
	by_name: HashMap<String, usize>,
	debug_mode: bool,
}

impl DebugOptions {
	/// The stock's 344 options at their defaults; `debug_mode` is the process's flag, fixed for the run (DB4).
	pub fn stock(debug_mode: bool) -> DebugOptions {
		let options = stock_options();
		let by_name = options
			.iter()
			.enumerate()
			.map(|(place, option)| (option.name.clone(), place))
			.collect();
		DebugOptions {
			options,
			by_name,
			debug_mode,
		}
	}

	/// Whether the process is in debug mode.
	pub fn debug_mode(&self) -> bool {
		self.debug_mode
	}

	/// Sets the process's mode. It is fixed for a run (DB4): the start sets it once, before the Lua reads anything.
	pub fn set_debug_mode(
		&mut self,
		debug_mode: bool,
	) {
		self.debug_mode = debug_mode;
	}

	/// How many options the registry holds.
	pub fn count(&self) -> usize {
		self.options.len()
	}

	/// The option at a place (0 is the first); none out of range.
	pub fn option(
		&self,
		place: usize,
	) -> Option<&DebugOption> {
		self.options.get(place)
	}

	/// The place of the option with this full name.
	pub fn place_of(
		&self,
		name: &str,
	) -> Option<usize> {
		self.by_name.get(name).copied()
	}

	/// The value an option reads now: its default when it is debug-only and the process is not in debug mode, else what was stored.
	pub fn value(
		&self,
		place: usize,
	) -> bool {
		let option = &self.options[place];
		if option.debug_only && !self.debug_mode {
			option.default
		} else {
			option.value
		}
	}

	/// `getBoolean(name)`: the value of the option, false for a name the registry does not hold.
	pub fn get_boolean(
		&self,
		name: &str,
	) -> bool {
		self.place_of(name).is_some_and(|place| self.value(place))
	}

	/// Stores a value. Whether it changed what the option reads.
	pub fn set_value(
		&mut self,
		place: usize,
		value: bool,
	) -> bool {
		let before = self.value(place);
		self.options[place].value = value;
		self.value(place) != before
	}

	/// `setBoolean(name, value)`: nothing happens for an unknown name. The place of the option when its read value changed.
	pub fn set_boolean(
		&mut self,
		name: &str,
		value: bool,
	) -> Option<usize> {
		let place = self.place_of(name)?;
		self.set_value(place, value).then_some(place)
	}

	/// Puts the stored value back to the default.
	pub fn reset_to_default(
		&mut self,
		place: usize,
	) {
		let default = self.options[place].default;
		self.options[place].value = default;
	}

	/// Makes the value stored now the default.
	pub fn set_default_to_current(
		&mut self,
		place: usize,
	) {
		let value = self.options[place].value;
		self.options[place].default = value;
	}

	/// An option of ours, appended after the stock's (DB91): debug-only, at the default `false`. Does nothing when the name is taken.
	pub fn add_extra(
		&mut self,
		name: &str,
	) {
		if self.by_name.contains_key(name) {
			return;
		}
		self.by_name.insert(name.to_owned(), self.options.len());
		self.options.push(DebugOption {
			name: name.to_owned(),
			default: false,
			debug_only: true,
			value: false,
		});
	}

	/// The text of `debug-options.ini` (DB33).
	pub fn ini_text(&self) -> String {
		ini_text(&self.options)
	}

	/// Sets every option the ini text names; unknown names are ignored. A missing file means the text is empty and nothing changes.
	pub fn load_ini(
		&mut self,
		text: &str,
	) {
		for (name, value) in parse_ini(text) {
			if let Some(place) = self.place_of(&name) {
				self.options[place].value = value;
			}
		}
	}

	/// The text of `messaging/DebugOptions_list.xml`: every option with the value it reads (DB34).
	pub fn list_xml(&self) -> String {
		let pairs: Vec<(String, bool)> = (0..self.count())
			.map(|place| (self.options[place].name.clone(), self.value(place)))
			.collect();
		list_xml(&pairs)
	}

	/// Sets every option a trigger file names (DB34) and gives the places that changed what they read.
	pub fn apply_trigger_xml(
		&mut self,
		text: &str,
	) -> Vec<usize> {
		parse_list_xml(text)
			.into_iter()
			.filter_map(|(name, value)| self.set_boolean(&name, value))
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn without_debug_mode_263_options_read_their_default_and_81_keep_what_was_stored() {
		let mut registry = DebugOptions::stock(false);
		let mut kept = 0;
		for place in 0..registry.count() {
			let opposite = !registry.option(place).unwrap().default;
			registry.set_value(place, opposite);
			if registry.value(place) == opposite {
				kept += 1;
			}
		}
		assert_eq!((kept, registry.count() - kept), (81, 263));
	}

	#[test]
	fn in_debug_mode_every_option_keeps_what_was_stored() {
		let mut registry = DebugOptions::stock(true);
		for place in 0..registry.count() {
			let opposite = !registry.option(place).unwrap().default;
			registry.set_value(place, opposite);
			assert_eq!(registry.value(place), opposite);
		}
	}

	#[test]
	fn an_unknown_name_reads_false_and_a_set_of_it_does_nothing() {
		let mut registry = DebugOptions::stock(true);
		assert!(!registry.get_boolean("No.Such.Option"));
		assert_eq!(registry.set_boolean("No.Such.Option", true), None);
		assert_eq!(registry.count(), 344);
	}

	#[test]
	fn the_default_state_writes_the_stocks_file_shapes_and_the_file_reads_back() {
		let registry = DebugOptions::stock(false);
		let ini = registry.ini_text();
		assert_eq!(ini.matches('\n').count(), 1031);
		assert_eq!(ini.len(), 15986);
		let mut changed = DebugOptions::stock(true);
		changed.set_boolean("Terrain.RenderTiles.Cutaway", false);
		let mut again = DebugOptions::stock(true);
		again.load_ini(&changed.ini_text());
		assert!(!again.get_boolean("Terrain.RenderTiles.Cutaway"));
		// The stock's list of the measured run is one byte longer: that run had stored `false` in the one option of the nav group named in the table whose default is `true`.
		assert_eq!(registry.list_xml().len(), 38115);
	}

	#[test]
	fn an_extra_option_is_appended_once_debug_only_and_off() {
		let mut registry = DebugOptions::stock(true);
		registry.add_extra("Pzr.Overlay.SquareFlags");
		registry.add_extra("Pzr.Overlay.SquareFlags");
		assert_eq!(registry.count(), 345);
		assert!(!registry.get_boolean("Pzr.Overlay.SquareFlags"));
		let outside = DebugOptions::stock(false);
		assert_eq!(outside.count(), 344);
	}

	#[test]
	fn a_trigger_file_sets_the_options_it_names_and_reports_the_ones_that_changed() {
		let mut registry = DebugOptions::stock(true);
		let changed = registry.apply_trigger_xml(
			"<debugOptionsXml><options><name>Terrain.RenderTiles.Cutaway</name><value>false</value></options>\
			 <options><name>Nothing.Here</name><value>true</value></options></debugOptionsXml>",
		);
		assert_eq!(changed.len(), 1);
		assert!(!registry.get_boolean("Terrain.RenderTiles.Cutaway"));
	}
}
