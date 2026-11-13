//! The command-line table check (spec `spec/ui/command-line.md` CL54, tasks CL2 and CL3): the commands and options that `pzr --help` of a
//! program and the help of each of its commands list, and the rows of `spec/ui/command-line-ours.tsv` for that program, are the same set. A
//! command or option with no row, a row of one that is not there, and a `delete` row whose option is still accepted are violations. The old
//! spellings the table says were replaced must not stand in the repository's callers.

use std::collections::BTreeSet;

/// The fates of the table that name an option or command still accepted (`holder`, `holder-temporary`) and the one that must be gone.
const ACCEPTED_FATES: &[&str] = &["holder", "holder-temporary"];
const DELETE_FATE: &str = "delete";
/// The two words clap writes itself in every help text; the table has them as one row for both layers.
const GENERATED_FLAGS: &[&str] = &["--help", "--version"];
/// The deepest indent of an option line in clap's help; deeper lines continue a description.
const OPTION_INDENT_LIMIT: usize = 6;
/// The indent of a command line in clap's help.
const COMMAND_INDENT: usize = 2;
/// The command cell of an option that every command takes.
pub const GLOBAL: &str = "(global)";
/// The place of the options every command takes, as the accepted set names it.
const EVERYWHERE: &str = "*";
/// The name clap gives to its own help command.
const HELP_COMMAND: &str = "help";
/// Replaced spellings that other tools' own parsers also use for other things (`--size` of a screenshot tool, `--menu` of the interface
/// tree comparison), so a text that holds them is ours only when the line also names one of our programs; the tests that start the real
/// binaries catch a caller that still passes them.
const SHARED_SPELLINGS: &[&str] = &["--size", "--connect", "--credits", "--menu"];
/// A line that starts an example program of the package (`cargo run -p pz-client --example probe`) or a Python tool (`jitter.py --size`)
/// names a program that has a parser of its own, not our command line.
const OTHER_PARSER_MARKERS: &[&str] = &["--example", ".py"];
/// What a line names when it starts or describes one of our programs.
const OUR_PROGRAMS: &[&str] = &["pz-client", "pz-server", "-nosound", "pzr"];

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	pub program: String,
	/// The command path of the row (`play`, `settings list`), `*` for an option every command takes, empty for the start with no command and
	/// the generated rows.
	pub command: String,
	/// The long option of an option row, empty for a command row.
	pub option: String,
	pub replaces: String,
	pub fate: String,
}

/// The rows of the table (the generated `--help` and `--version` row is left out: clap writes those words itself).
pub fn rows(table: &str) -> Vec<Row> {
	let mut lines = table.lines();
	let header: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
	let column = |name: &str| header.iter().position(|cell| *cell == name);
	let (Some(program), Some(command), Some(option), Some(replaces), Some(fate)) = (
		column("program"),
		column("command"),
		column("option"),
		column("replaces"),
		column("fate"),
	) else {
		return Vec::new();
	};
	lines
		.filter_map(|line| {
			let cells: Vec<&str> = line.split('\t').collect();
			let cell = |at: usize| cells.get(at).copied().unwrap_or_default();
			let option = cell(option).split_whitespace().next().unwrap_or_default();
			let row = Row {
				program: cell(program).to_owned(),
				command: command_path(cell(command)),
				option: option.to_owned(),
				replaces: cell(replaces).to_owned(),
				fate: cell(fate).to_owned(),
			};
			(!GENERATED_FLAGS.contains(&option)).then_some(row)
		})
		.collect()
}

/// The words of a command cell that name the command: `view SCENE` is `view`, `settings list` is itself, `(global)` is `*`, `(none)` and
/// the other bracketed cells name no command.
fn command_path(cell: &str) -> String {
	if cell == GLOBAL {
		return EVERYWHERE.to_owned();
	}
	cell.split_whitespace()
		.take_while(|word| word.chars().next().is_some_and(|c| c.is_ascii_lowercase()))
		.collect::<Vec<_>>()
		.join(" ")
}

/// What a program accepts: its commands and its options by command.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Accepted {
	/// The command paths, `settings list` for a command of a command.
	pub commands: BTreeSet<String>,
	/// `(command path or *, option)`.
	pub options: BTreeSet<(String, String)>,
}

/// The commands a clap help text lists (the lines of its `Commands:` section), without clap's own `help`.
pub fn help_commands(help: &str) -> Vec<String> {
	let mut in_section = false;
	let mut commands = Vec::new();
	for line in help.lines() {
		if line.trim_end().ends_with(':') && !line.starts_with(' ') {
			in_section = line == "Commands:";
			continue;
		}
		let indent = line.len() - line.trim_start().len();
		if in_section && indent == COMMAND_INDENT {
			if let Some(name) = line.split_whitespace().next() {
				if name != HELP_COMMAND {
					commands.push(name.to_owned());
				}
			}
		}
	}
	commands
}

/// The long options a clap help text lists, in order.
pub fn help_flags(help: &str) -> Vec<String> {
	help.lines().filter_map(option_flag).filter(|flag| !GENERATED_FLAGS.contains(&flag.as_str())).collect()
}

fn option_flag(line: &str) -> Option<String> {
	let indent = line.len() - line.trim_start().len();
	if indent == 0 || indent > OPTION_INDENT_LIMIT {
		return None;
	}
	let text = line.trim_start();
	let text = match text.split_once(", ") {
		Some((short, rest)) if short.len() == 2 && short.starts_with('-') => rest,
		_ => text,
	};
	let flag = text.split(|c: char| c.is_whitespace() || c == '=' || c == '<').next()?;
	let name = flag.strip_prefix("--")?;
	let is_name = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
	is_name.then(|| flag.to_owned())
}

/// Reads what a program accepts. `help_of` answers the help text of a command path (empty for the top).
pub fn explore(help_of: &mut dyn FnMut(&[String]) -> Result<String, String>) -> Result<Accepted, String> {
	let top = help_of(&[])?;
	let global: BTreeSet<String> = help_flags(&top).into_iter().collect();
	let mut accepted = Accepted::default();
	accepted.options.extend(global.iter().map(|flag| (EVERYWHERE.to_owned(), flag.clone())));
	for command in help_commands(&top) {
		explore_command(&[command], &global, help_of, &mut accepted)?;
	}
	Ok(accepted)
}

fn explore_command(
	path: &[String],
	global: &BTreeSet<String>,
	help_of: &mut dyn FnMut(&[String]) -> Result<String, String>,
	accepted: &mut Accepted,
) -> Result<(), String> {
	let help = help_of(path)?;
	let name = path.join(" ");
	accepted.commands.insert(name.clone());
	for flag in help_flags(&help).into_iter().filter(|flag| !global.contains(flag)) {
		accepted.options.insert((name.clone(), flag));
	}
	for command in help_commands(&help) {
		let mut inner = path.to_vec();
		inner.push(command);
		explore_command(&inner, global, help_of, accepted)?;
	}
	Ok(())
}

/// The problems of one program: `accepted` is what its helps list, `rows` the table's rows for it.
pub fn check_program(
	program: &str,
	accepted: &Accepted,
	rows: &[Row],
) -> Vec<String> {
	let rows: Vec<&Row> = rows.iter().filter(|row| row.program == program).collect();
	let mut problems = Vec::new();
	for command in &accepted.commands {
		let has_row = rows.iter().any(|row| row.option.is_empty() && row.command == *command);
		if !has_row {
			problems.push(format!("{program} {command}: a command, and the table has no row for it"));
		}
	}
	for (command, flag) in &accepted.options {
		match rows.iter().find(|row| row.option == *flag && (row.command == *command || row.fate == DELETE_FATE)) {
			None => problems.push(format!("{program} {command} {flag}: accepted, and the table has no row for it")),
			Some(row) if row.fate == DELETE_FATE => {
				problems.push(format!("{program} {command} {flag}: the table says delete, and it is still accepted"))
			}
			Some(_) => {}
		}
	}
	for row in rows.iter().filter(|row| ACCEPTED_FATES.contains(&row.fate.as_str()) && !row.command.is_empty()) {
		let present = if row.option.is_empty() {
			accepted.commands.contains(&row.command)
		} else {
			accepted.options.contains(&(row.command.clone(), row.option.clone()))
		};
		if !present {
			let what = if row.option.is_empty() { "command" } else { row.option.as_str() };
			problems.push(format!("{program} {} {what}: the table says {}, and it is not accepted", row.command, row.fate));
		}
	}
	problems
}

/// The replaced spellings the table names that nothing accepts any more.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct OldSpellings {
	/// Spellings no other tool uses: any line that holds one is out of date.
	pub own: Vec<String>,
	/// Spellings other tools' own parsers also use (`--size`, `--menu`): a line is out of date only when it also names one of our programs.
	pub shared: Vec<String>,
}

/// The replaced spellings the table names (`--pzr`, `--single-player`, ...) that nothing accepts any more, sorted into the ones that are
/// ours alone and the ones that other tools spell for their own use.
pub fn old_spellings(rows: &[Row], accepted: &[Accepted]) -> OldSpellings {
	let still_accepted = |flag: &str| accepted.iter().any(|a| a.options.iter().any(|(_, name)| name == flag));
	let mut spellings = OldSpellings::default();
	for row in rows {
		let Some(first) = row.replaces.split_whitespace().next() else {
			continue;
		};
		if !first.starts_with("--") || still_accepted(first) {
			continue;
		}
		let list = if SHARED_SPELLINGS.contains(&first) { &mut spellings.shared } else { &mut spellings.own };
		if !list.iter().any(|known| known == first) {
			list.push(first.to_owned());
		}
	}
	spellings.own.sort();
	spellings.shared.sort();
	spellings
}

/// The lines of a text that hold an old spelling as a whole word (not as the start of a longer option name), as `path:line: text`.
pub fn stale_lines(
	path: &str,
	text: &str,
	spellings: &OldSpellings,
) -> Vec<String> {
	let mut found = Vec::new();
	for (number, line) in text.lines().enumerate() {
		let names_our_program = OUR_PROGRAMS.iter().any(|name| line.contains(name)) && !OTHER_PARSER_MARKERS.iter().any(|marker| line.contains(marker));
		let shared = spellings.shared.iter().filter(|_| names_our_program);
		let hit = spellings.own.iter().chain(shared).find(|spelling| holds_word(line, spelling));
		if let Some(spelling) = hit {
			found.push(format!("{path}:{}: the old spelling {spelling} (see spec/ui/command-line-ours.tsv)", number + 1));
		}
	}
	found
}

fn holds_word(line: &str, spelling: &str) -> bool {
	line.match_indices(spelling).any(|(at, _)| {
		let after = line[at + spelling.len()..].chars().next();
		let continues = after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
		!continues
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	const TABLE: &str = "program\tcommand\toption\treplaces\tfate\tstock_equivalent\tretire_condition\n\
client\t(holder)\t\t--pzr\tholder\t\tstays\n\
client\t(none)\t\t--menu\tnone\t\tthe normal start\n\
client\tplay\t\t--single-player\tholder\t\tstays\n\
client\tview SCENE\t\t--scene\tholder\t\tstays\n\
client\t(global)\t--no-vsync\t\tholder\t\tstays\n\
client\tview SCENE\t--shot NAME\t\tholder\t\tstays\n\
client\tplay\t--scene NAME\t\tholder\t\tstays\n\
client\tsettings list\t\t--list-settings\tholder\t\tstays\n\
client\t(deleted)\t--no-sound\t\tdelete\t-nosound\tgone\n\
client\t(generated)\t--help and --version\t\tboth layers\t\t\n\
server\trun\t\t\tholder\t\tstays\n\
server\trun\t--ticks N\t\tholder\t\tstays\n";

	const TOP: &str = "Usage: pz-client pzr [OPTIONS] [COMMAND]\n\nCommands:\n  play      Play\n  view      View\n  settings  Settings\n  help      Print this message\n\nOptions:\n      --no-vsync  No sync\n  -h, --help      Print help\n  -V, --version   Print version\n";
	const PLAY: &str = "Play\n\nUsage: pz-client pzr play [OPTIONS]\n\nOptions:\n      --scene <NAME>  A scene\n      --no-vsync      No sync\n  -h, --help          Print help\n";
	const VIEW: &str = "View\n\nUsage: pz-client pzr view [OPTIONS] [SCENE]\n\nOptions:\n      --shot <NAME>  A shot\n      --no-vsync     No sync\n  -h, --help         Print help\n";
	const SETTINGS: &str = "Settings\n\nUsage: pz-client pzr settings <COMMAND>\n\nCommands:\n  list  List\n  help  Print\n\nOptions:\n      --no-vsync  No sync\n  -h, --help      Print help\n";
	const LIST: &str = "List\n\nUsage: pz-client pzr settings list\n\nOptions:\n      --no-vsync  No sync\n  -h, --help      Print help\n";

	fn accepted_of(texts: &[(&str, &str)]) -> Accepted {
		let mut help_of = |path: &[String]| {
			let key = path.join(" ");
			texts
				.iter()
				.find(|(name, _)| *name == key)
				.map(|(_, text)| (*text).to_owned())
				.ok_or(format!("no help for {key}"))
		};
		explore(&mut help_of).expect("a tree")
	}

	fn tree() -> Accepted {
		accepted_of(&[("", TOP), ("play", PLAY), ("view", VIEW), ("settings", SETTINGS), ("settings list", LIST)])
	}

	#[test]
	fn the_commands_and_options_of_the_helps_are_found_by_command() {
		let accepted = tree();
		let commands: Vec<&str> = accepted.commands.iter().map(String::as_str).collect();
		assert_eq!(commands, ["play", "settings", "settings list", "view"]);
		let own = |c: &str, f: &str| accepted.options.contains(&(c.to_owned(), f.to_owned()));
		assert!(own("*", "--no-vsync") && own("play", "--scene") && own("view", "--shot"));
		assert!(!own("play", "--no-vsync"), "a global option belongs to no command");
	}

	#[test]
	fn the_rows_name_commands_and_options_but_not_the_generated_words() {
		let rows = rows(TABLE);
		let named: Vec<(&str, &str)> = rows.iter().filter(|r| r.program == "client").map(|r| (r.command.as_str(), r.option.as_str())).collect();
		assert_eq!(
			named,
			[
				("", ""),
				("", ""),
				("play", ""),
				("view", ""),
				("*", "--no-vsync"),
				("view", "--shot"),
				("play", "--scene"),
				("settings list", ""),
				("", "--no-sound"),
			]
		);
	}

	#[test]
	fn a_matching_table_and_tree_have_no_problem() {
		let mut table = TABLE.to_owned();
		table.push_str("client\tsettings\t\t\tholder\t\tstays\n");
		assert_eq!(check_program("client", &tree(), &rows(&table)), Vec::<String>::new());
	}

	#[test]
	fn an_option_added_without_a_row_fails() {
		let mut accepted = tree();
		accepted.options.insert(("play".to_owned(), "--new-thing".to_owned()));
		let problems = check_program("client", &accepted, &rows(TABLE));
		assert!(problems.iter().any(|p| p.contains("--new-thing") && p.contains("no row")), "{problems:?}");
	}

	#[test]
	fn a_command_added_without_a_row_fails_and_a_row_of_a_missing_command_fails() {
		let mut accepted = tree();
		accepted.commands.insert("capture".to_owned());
		let problems = check_program("client", &accepted, &rows(TABLE));
		assert!(problems.iter().any(|p| p.contains("capture") && p.contains("no row")), "{problems:?}");
		accepted.commands.remove("play");
		let problems = check_program("client", &accepted, &rows(TABLE));
		assert!(problems.iter().any(|p| p.contains("play") && p.contains("not accepted")), "{problems:?}");
	}

	#[test]
	fn an_option_that_stands_in_the_wrong_command_fails() {
		let mut accepted = tree();
		accepted.options.remove(&("view".to_owned(), "--shot".to_owned()));
		accepted.options.insert(("play".to_owned(), "--shot".to_owned()));
		let problems = check_program("client", &accepted, &rows(TABLE));
		assert!(problems.iter().any(|p| p.contains("play --shot") && p.contains("no row")), "{problems:?}");
		assert!(problems.iter().any(|p| p.contains("--shot") && p.contains("not accepted")), "{problems:?}");
	}

	#[test]
	fn a_delete_row_that_is_still_accepted_fails() {
		let mut accepted = tree();
		accepted.options.insert((String::new(), "--no-sound".to_owned()));
		let problems = check_program("client", &accepted, &rows(TABLE));
		assert!(problems.iter().any(|p| p.contains("still accepted")), "{problems:?}");
	}

	#[test]
	fn the_other_programs_rows_are_not_this_programs() {
		let accepted = accepted_of(&[("", "Commands:\n  run  Run\n\nOptions:\n  -h, --help  Help\n"), ("run", "Run\n\nOptions:\n      --ticks <N>  Ticks\n  -h, --help  Help\n")]);
		assert_eq!(check_program("server", &accepted, &rows(TABLE)), Vec::<String>::new());
	}

	#[test]
	fn the_old_spellings_are_the_replaced_ones_nothing_accepts_and_no_other_tool_shares() {
		let rows = rows(TABLE);
		let spellings = old_spellings(&rows, &[tree()]);
		assert_eq!(spellings.own, ["--list-settings", "--pzr", "--single-player"]);
		assert_eq!(spellings.shared, ["--menu"]);
		let text = "a --pzr b\nok --pzr-extra\n--single-player\nnothing here\n--menu of a tool\npz-client --menu\n";
		let found = stale_lines("tools/x.py", text, &spellings);
		assert_eq!(found.len(), 3, "{found:?}");
		assert!(found[0].starts_with("tools/x.py:1:") && found[1].starts_with("tools/x.py:3:") && found[2].starts_with("tools/x.py:6:"));
	}
}
