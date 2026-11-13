//! The stock's table as `--help` prints it (spec CL53): the program's spellings with their values and one line each.

use crate::HOLDER_WORD;
use crate::table::{EXTENSION_WORDS, stock_words};
use crate::word::{Effect, Form, Program, Word};

/// The stock layer's part of `--help` for `program`; the program prints its holder's help after it.
pub fn help_text(program: Program) -> String {
	let mut text = String::from(
		"Stock arguments (as the stock game spells them; the word pzr starts our own commands):\n",
	);
	let extensions = EXTENSION_WORDS
		.iter()
		.filter(|word| word.programs.includes(program));
	for word in stock_words(program).chain(extensions) {
		text.push_str(&help_line(word));
	}
	text.push_str(&format!(
		"\nAn unknown word is written as `unknown option \"<word>\"` and ignored. Our own commands follow the word {HOLDER_WORD} ({HOLDER_WORD} --help lists them).\n"
	));
	text
}

fn help_line(word: &Word) -> String {
	let usage = usage_of(word);
	let note = if word.effect == Effect::NotImplemented {
		" [not implemented yet]"
	} else {
		""
	};
	format!("  {usage:<34} {}{note}\n", word.summary)
}

fn usage_of(word: &Word) -> String {
	match word.form {
		Form::Prefix => format!("{}{}", word.spelling, word.value_hint),
		Form::NextWord => format!("{} {}", word.spelling, word.value_hint),
		Form::Exact => word.spelling.to_owned(),
		Form::Contains => format!("(a word with) {}", word.spelling),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_help_lists_each_spelling_of_the_program_and_none_of_the_other() {
		let client = help_text(Program::Client);
		assert!(client.contains("-cachedir=<path>") && client.contains("+connect <ip:port>"));
		assert!(!client.contains("-servername"));
		let server = help_text(Program::Server);
		assert!(server.contains("-servername <name>") && server.contains("-port <n>"));
		assert!(!server.contains("+connect"));
	}
}
