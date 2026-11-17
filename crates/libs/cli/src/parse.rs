//! Reads the stock layer of a command line (spec CL1 to CL8, CL51) and finds where the holder's word `pzr` starts our own commands.

use crate::HOLDER_WORD;
use crate::command_line::{CommandLine, Request};
use crate::stock_args::StockArgs;
use crate::table::find;
use crate::value_rules::{Checked, check_value, resolve_cache_folder};
use crate::word::{Effect, Form, Program, Setting, Word};

/// Reads `words` (the command line without the program's name): the words in front of the first bare word `pzr` that is not the value of a
/// value word are the stock layer of `program`, the rest is handed back for the holder.
pub fn parse(program: Program, words: &[String]) -> CommandLine {
	let mut line = CommandLine::default();
	let mut next = words.iter();
	while let Some(word) = next.next() {
		if word == HOLDER_WORD {
			line.has_holder = true;
			line.holder_words = next.cloned().collect();
			return line;
		}
		if let Err(message) = read_stock_word(program, word, &mut next, &mut line) {
			line.error = Some(message);
			return line;
		}
	}
	line
}

/// One word of the stock layer, with the value it takes from `next`.
fn read_stock_word<'a>(
	program: Program,
	word: &'a str,
	next: &mut std::slice::Iter<'a, String>,
	line: &mut CommandLine,
) -> Result<(), String> {
	if word.is_empty() {
		return Ok(());
	}
	let Some(row) = find(program, word) else {
		read_unrecognised(word, line);
		return Ok(());
	};
	let value = value_of(row, word, next);
	apply(program, row, word, value, line)
}

/// A word no row matches: one of ours for convenience, or an unknown option (spec CL3, CL53).
fn read_unrecognised(word: &str, line: &mut CommandLine) {
	match word {
		"--help" => line.request = Some(Request::Help),
		"--version" => line.request = Some(Request::Version),
		_ => line.notices.push(format!("unknown option \"{word}\"")),
	}
}

/// The value a row's word carries: the rest of the word after a prefix, the next word whatever it is (spec CL4), nothing for the others.
fn value_of<'a>(
	row: &Word,
	word: &'a str,
	next: &mut std::slice::Iter<'a, String>,
) -> Option<&'a str> {
	match row.form {
		Form::Prefix => Some(&word[row.spelling.len()..]),
		Form::NextWord => next.next().map(String::as_str),
		Form::Exact | Form::Contains => None,
	}
}

/// Checks the value as the program does and acts on the row's effect.
fn apply(
	program: Program,
	row: &Word,
	word: &str,
	value: Option<&str>,
	line: &mut CommandLine,
) -> Result<(), String> {
	let checked = match (row.form, value) {
		(Form::NextWord, None) => return missing_value(program, row),
		(_, Some(value)) if program == Program::Server => {
			Some(check_value(row.check, row.spelling, value)?)
		}
		(_, Some(value)) => Some(Checked::Text(value.trim().to_owned())),
		(_, None) => None,
	};
	match row.effect {
		Effect::Applied(setting) => fill(setting, checked, value, &mut line.stock),
		Effect::NotImplemented => line.notices.push(format!("not implemented: {word}")),
		Effect::Silent => {}
	}
	Ok(())
}

/// A next-word argument that is the last word: the server ends with an error, the client ignores it (spec CL4, CL5).
fn missing_value(program: Program, row: &Word) -> Result<(), String> {
	match program {
		Program::Server => Err(format!("expected argument after \"{}\"", row.spelling)),
		Program::Client => Ok(()),
	}
}

fn fill(setting: Setting, checked: Option<Checked>, raw: Option<&str>, stock: &mut StockArgs) {
	match (setting, checked) {
		(Setting::NoSound, _) => stock.no_sound = true,
		(Setting::Debug, _) => stock.debug = true,
		(Setting::CacheFolder, _) => stock.cache_folder = raw.map(resolve_cache_folder),
		(Setting::ServerName, Some(Checked::Text(name))) => stock.server_name = Some(name),
		(Setting::BindAddress, Some(Checked::Address(address))) => {
			stock.bind_address = Some(address)
		}
		(Setting::Port, Some(Checked::Port(port))) => stock.port = Some(port),
		(Setting::ConnectAddress, Some(Checked::Text(address))) => {
			stock.connect_address = Some(address)
		}
		(Setting::Password, Some(Checked::Text(password))) => stock.password = Some(password),
		_ => {}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn read(program: Program, words: &[&str]) -> CommandLine {
		let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
		parse(program, &words)
	}

	#[test]
	fn the_holder_starts_at_the_first_exact_holder_word() {
		let line = read(
			Program::Client,
			&["-nosound", "pzr", "play", "pzr", "-bogus"],
		);
		assert!(line.stock.no_sound && line.has_holder);
		assert_eq!(line.holder_words, ["play", "pzr", "-bogus"]);
		assert!(line.notices.is_empty());
	}

	#[test]
	fn the_value_of_a_value_word_is_never_the_holder_word() {
		let server = read(Program::Server, &["-servername", "pzr", "pzr", "run"]);
		assert_eq!(server.stock.server_name.as_deref(), Some("pzr"));
		assert!(server.has_holder && server.error.is_none());
		assert_eq!(server.holder_words, ["run"]);
		let client = read(Program::Client, &["+connect", "pzr"]);
		assert_eq!(client.stock.connect_address.as_deref(), Some("pzr"));
		assert!(!client.has_holder);
	}

	#[test]
	fn a_value_word_that_ends_the_line_has_no_value_and_the_holder_word_stays_a_value() {
		let server = read(Program::Server, &["-servername"]);
		assert_eq!(
			server.error.as_deref(),
			Some("expected argument after \"-servername\"")
		);
		let client = read(Program::Client, &["+connect"]);
		assert_eq!(client.stock.connect_address, None);
		assert!(client.error.is_none() && client.notices.is_empty());
	}

	#[test]
	fn an_unknown_word_is_one_notice_in_order_and_the_reading_goes_on() {
		let line = read(
			Program::Server,
			&["-bogus", "-h", "stray", "-port", "5", "-NoSteam"],
		);
		assert_eq!(
			line.notices,
			[
				"unknown option \"-bogus\"",
				"unknown option \"-h\"",
				"unknown option \"stray\"",
				"unknown option \"-NoSteam\""
			]
		);
		assert_eq!(line.stock.port, Some(5));
	}

	#[test]
	fn a_value_argument_takes_the_next_word_whatever_it_is() {
		let line = read(Program::Server, &["-servername", "-nosteam"]);
		assert_eq!(line.stock.server_name.as_deref(), Some("-nosteam"));
		assert!(line.error.is_none() && line.notices.is_empty());
		let line = read(Program::Server, &["-port", "-debug"]);
		assert_eq!(
			line.error.as_deref(),
			Some("expected an integer after \"-port\"")
		);
	}

	#[test]
	fn the_later_port_wins() {
		let line = read(Program::Server, &["-port", "17011", "-port", "17013"]);
		assert_eq!(line.stock.port, Some(17013));
	}

	#[test]
	fn the_stock_servers_words_are_unknown_on_the_client_and_the_other_way() {
		let client = read(Program::Client, &["-servername", "x", "-port", "1"]);
		assert_eq!(client.notices.len(), 4, "{:?}", client.notices);
		let server = read(Program::Server, &["+connect", "1.2.3.4:5", "-nosound"]);
		assert_eq!(server.notices.len(), 3, "{:?}", server.notices);
	}

	#[test]
	fn the_space_form_of_a_prefix_word_and_the_equals_form_of_a_next_word_are_unknown() {
		let line = read(
			Program::Server,
			&["-cachedir", "/x", "-servername=zzz", "-seed", "1"],
		);
		assert_eq!(line.notices.len(), 5, "{:?}", line.notices);
		assert_eq!(line.stock.cache_folder, None);
	}

	#[test]
	fn a_word_that_holds_safemode_is_the_safe_mode_switch() {
		let line = read(Program::Client, &["xsafemodex", "-debugtranslation"]);
		assert_eq!(
			line.notices,
			[
				"not implemented: xsafemodex",
				"not implemented: -debugtranslation"
			]
		);
	}

	#[test]
	fn help_and_version_are_requests_in_front_of_the_holder() {
		assert_eq!(
			read(Program::Client, &["--help"]).request,
			Some(Request::Help)
		);
		assert_eq!(
			read(Program::Server, &["--version"]).request,
			Some(Request::Version)
		);
		assert_eq!(read(Program::Server, &["pzr", "--help"]).request, None);
	}

	#[test]
	fn both_programs_take_debug_without_a_line_and_the_imgui_words_turn_debug_mode_on_too() {
		for words in [&["-debug"][..], &["-imgui"], &["-imguidebugviewports"]] {
			let client = read(Program::Client, words);
			assert!(client.notices.is_empty() && client.stock.debug, "{words:?}");
		}
		let server = read(Program::Server, &["-debug"]);
		assert!(server.notices.is_empty() && server.stock.debug);
		assert!(!read(Program::Client, &["-nosound"]).stock.debug);
	}

	#[test]
	fn an_error_stops_the_reading() {
		let line = read(Program::Server, &["-port", "abc", "-bogus"]);
		assert_eq!(
			line.error.as_deref(),
			Some("expected an integer after \"-port\"")
		);
		assert!(line.notices.is_empty());
	}
}
