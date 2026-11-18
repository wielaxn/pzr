//! The command line of the client program (spec `spec/ui/command-line.md` CL51 to CL57, tasks CL1 and CL3), without a window: every stock word
//! of the table has the effect its row says (checked from the table file itself), an unknown word is one line and the start goes on, the
//! holder's word is the bare word `pzr` (`-servername pzr`-style values are never it), `pzr` alone lists the commands, a mistyped command names
//! the nearest, and the commands print their help. The binary is started with `pzr credits`, which leaves before a window opens.

use std::path::PathBuf;
use std::process::{Command, Output};

use pz_client::args::Args;
use pz_client::logic::mode::Mode;

const CLIENT: &str = env!("CARGO_BIN_EXE_pz-client");
const PROGRAM: &str = env!("CARGO_BIN_EXE_pz-client");
/// The program's name in the first column of the ours table.
const KIND: &str = "client";

/// The stock words of the client that have an effect (or, for `-nosteam`, accept it silently) in this build; every other row says
/// `not implemented: <word>`.
const BUILT_WORDS: &[&str] = &[
	"-cachedir=",
	"-nosound",
	"+connect",
	"+password",
	"-nosteam",
	"-debug",
	"-imgui",
	"-imguidebugviewports",
];
/// The words of the stock's `unknown` run that stay unknown to ours (spec CL3, CL57 (3)), and words of ours that stand outside `pzr`.
const UNKNOWN_WORDS: &[&str] = &[
	"-bogus",
	"-h",
	"-?",
	"stray",
	"-NoSteam",
	"-servername=zzz",
	"-port=1",
	"-cachedir",
	"-SEED=1",
	"-seed",
	"-debuglog",
	"-gui=1",
	"--no-vsync",
	"--pzr",
	"--menu",
];

struct Row {
	program: String,
	spelling: String,
	form: String,
	fate: String,
}

fn spec_rows() -> Vec<Row> {
	let path =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../spec/ui/command-line-args.tsv");
	let text =
		std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()));
	let mut lines = text.lines();
	let header: Vec<&str> = lines.next().expect("a header").split('\t').collect();
	let column = |name: &str| header.iter().position(|cell| *cell == name).expect("a column");
	let (program, spelling, form, fate) =
		(column("program"), column("spelling"), column("form"), column("fate"));
	lines
		.map(|line| line.split('\t').collect::<Vec<_>>())
		.map(|cells| Row {
			program: cells[program].to_owned(),
			spelling: cells[spelling].to_owned(),
			form: cells[form].to_owned(),
			fate: cells[fate].to_owned(),
		})
		.collect()
}

/// The words that put a row's argument on a command line with a good value.
fn words_of(row: &Row) -> Vec<String> {
	let scratch = std::env::temp_dir().join(format!("pzr-client-cli-{}", std::process::id()));
	match row.form.as_str() {
		"prefix" if row.spelling == "-cachedir=" => {
			vec![format!("-cachedir={}", scratch.display())]
		}
		"prefix" => vec![format!("{}1", row.spelling)],
		"next word" => vec![row.spelling.clone(), "1".to_owned()],
		_ => vec![row.spelling.clone()],
	}
}

fn run(words: &[String]) -> Output {
	Command::new(CLIENT)
		.args(words)
		.args(["pzr", "credits"])
		.env("PZR_AUDIO", "nosound")
		.output()
		.expect("the client starts")
}

fn stderr_lines(output: &Output) -> Vec<String> {
	String::from_utf8_lossy(&output.stderr).lines().map(str::to_owned).collect()
}

fn strings(words: &[&str]) -> Vec<String> {
	words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn every_stock_word_of_the_client_has_the_effect_of_its_row() {
	let rows: Vec<Row> = spec_rows()
		.into_iter()
		.filter(|row| {
			row.fate.starts_with("stock") && row.program.split('+').any(|p| p == "client")
		})
		.collect();
	assert_eq!(rows.len(), 19);
	for row in rows {
		let words = words_of(&row);
		let output = run(&words);
		assert!(output.status.success(), "{words:?}: a stock word never ends the start");
		let lines = stderr_lines(&output);
		assert!(!lines.iter().any(|text| text.contains("unknown option")), "{words:?}: {lines:?}");
		let says_not_built = lines.contains(&format!("not implemented: {}", words[0]));
		assert_eq!(
			!says_not_built,
			BUILT_WORDS.contains(&row.spelling.as_str()),
			"{words:?}: {lines:?}"
		);
	}
}

#[test]
fn every_unknown_word_is_one_line_in_order_and_the_start_goes_on() {
	let output = run(&strings(UNKNOWN_WORDS));
	assert!(output.status.success(), "an unknown word never ends the start");
	let unknown: Vec<String> = stderr_lines(&output)
		.into_iter()
		.filter(|text| text.starts_with("unknown option"))
		.collect();
	let expected: Vec<String> =
		UNKNOWN_WORDS.iter().map(|word| format!("unknown option \"{word}\"")).collect();
	assert_eq!(unknown, expected);
}

#[test]
fn the_words_of_the_other_program_are_unknown_to_the_client() {
	let output = run(&strings(&["-servername", "x", "-adminpassword", "y"]));
	assert_eq!(
		stderr_lines(&output).iter().filter(|text| text.starts_with("unknown option")).count(),
		4
	);
}

#[test]
fn an_unknown_flag_inside_the_holder_is_an_error() {
	let output =
		Command::new(CLIENT).args(["pzr", "--nonsense"]).output().expect("the client starts");
	assert!(!output.status.success());
}

fn client_output(words: &[&str]) -> Output {
	Command::new(CLIENT)
		.args(words)
		.env("PZR_AUDIO", "nosound")
		.output()
		.expect("the client starts")
}

#[test]
fn pzr_alone_lists_the_commands_and_a_mistyped_command_names_the_nearest() {
	let alone = client_output(&["pzr"]);
	let text = String::from_utf8_lossy(&alone.stderr).into_owned();
	for command in COMMANDS {
		assert!(text.contains(command), "{command} is not listed: {text}");
	}
	let typo = client_output(&["pzr", "plya"]);
	assert!(!typo.status.success());
	assert!(String::from_utf8_lossy(&typo.stderr).contains("a similar subcommand exists: 'play'"));
}

#[test]
fn the_old_holder_flag_and_the_old_menu_flag_are_unknown_words() {
	let output = client_output(&["--pzr", "--menu", "pzr", "credits"]);
	assert!(output.status.success());
	let unknown: Vec<String> = stderr_lines(&output)
		.into_iter()
		.filter(|text| text.starts_with("unknown option"))
		.collect();
	assert_eq!(unknown, ["unknown option \"--pzr\"", "unknown option \"--menu\""]);
}

#[test]
fn stock_words_in_front_of_pzr_still_work() {
	let output = client_output(&["-nosound", "-bogus", "pzr", "credits"]);
	assert!(output.status.success());
	assert!(stderr_lines(&output).contains(&"unknown option \"-bogus\"".to_owned()));
	assert!(!String::from_utf8_lossy(&output.stdout).is_empty(), "the credits are printed");
}

#[test]
fn the_credits_command_prints_the_credit_lines() {
	let output = client_output(&["pzr", "credits"]);
	assert!(output.status.success());
	assert!(String::from_utf8_lossy(&output.stdout).contains("FMOD"));
}

#[test]
fn the_settings_command_lists_both_sections() {
	let cache = std::env::temp_dir().join(format!("pzr-client-cli-list-{}", std::process::id()));
	let cachedir = format!("-cachedir={}", cache.display());
	let output = client_output(&[&cachedir, "pzr", "--install", "/game", "settings", "list"]);
	assert!(output.status.success(), "{:?}", stderr_lines(&output));
	let text = String::from_utf8_lossy(&output.stdout).into_owned();
	assert!(text.contains("Engine settings"), "{text}");
	assert!(text.contains("toggleToRun"), "the stock's options come first");
	let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn every_command_has_help_of_its_own() {
	for command in COMMANDS {
		let output = client_output(&["pzr", command, "--help"]);
		assert!(output.status.success(), "{command}");
		let text = String::from_utf8_lossy(&output.stdout).into_owned();
		assert!(text.contains(&format!("pzr {command}")), "{command}: {text}");
	}
}

/// The commands of the client, as `pzr` alone lists them.
const COMMANDS: &[&str] = &["play", "view", "connect", "credits", "script", "settings", "modules", "repair"];

/// The flags `pzr --help` and the help of each command list (option lines of the long help) and the rows of
/// `spec/ui/command-line-ours.tsv` for this program, with their fates (spec CL54, CL57 (e); `cargo xtask check-cli` makes the same check
/// for the whole repository).
fn listed_flags() -> Vec<String> {
	let mut flags = flags_of(&["pzr", "--help"]);
	for command in COMMANDS {
		flags.extend(flags_of(&["pzr", command, "--help"]));
	}
	flags.extend(flags_of(&["pzr", "settings", "list", "--help"]));
	flags.sort();
	flags.dedup();
	flags
}

fn flags_of(words: &[&str]) -> Vec<String> {
	let output = Command::new(PROGRAM).args(words).output().expect("the program starts");
	String::from_utf8_lossy(&output.stdout)
		.lines()
		.filter(|line| line.starts_with("      --"))
		.filter_map(|line| line.trim().split([' ', '=', '<']).next().map(str::to_owned))
		.collect()
}

fn ours_rows() -> Vec<(String, String)> {
	let path =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../spec/ui/command-line-ours.tsv");
	let text =
		std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()));
	text.lines()
		.skip(1)
		.map(|line| line.split('\t').collect::<Vec<_>>())
		.filter(|cells| cells[0] == KIND)
		.filter_map(|cells| {
			Some((cells[2].split_whitespace().next()?.to_owned(), cells[4].to_owned()))
		})
		.filter(|(flag, _)| flag.starts_with("--"))
		.collect()
}

#[test]
fn the_flags_of_the_holder_are_the_rows_of_the_ours_table_and_no_deleted_flag_is_accepted() {
	let listed = listed_flags();
	let rows = ours_rows();
	for flag in &listed {
		let row = rows.iter().find(|(name, _)| name == flag);
		assert!(row.is_some(), "{flag} is accepted and has no row");
		assert_ne!(
			row.map(|(_, fate)| fate.as_str()),
			Some("delete"),
			"{flag} is deleted by its row"
		);
	}
	for (flag, fate) in rows.iter().filter(|(_, fate)| fate != "delete" && fate != "both layers") {
		assert!(listed.contains(flag), "{flag} ({fate}) has a row and is not accepted");
	}
}

#[test]
fn help_prints_the_stock_table_and_then_the_holders_help() {
	let output = Command::new(CLIENT).arg("--help").output().expect("the client starts");
	assert!(output.status.success());
	let text = String::from_utf8_lossy(&output.stdout).into_owned();
	let stock = text.find("+connect <ip:port>").expect("the stock table");
	let holder = text.find("Commands:").expect("the holder's help");
	assert!(stock < holder, "the stock's table comes first");
	let holder_only =
		Command::new(CLIENT).args(["pzr", "--help"]).output().expect("the client starts");
	let holder_text = String::from_utf8_lossy(&holder_only.stdout).into_owned();
	assert!(holder_text.contains("Commands:") && !holder_text.contains("+connect <ip:port>"));
}

fn parse(words: &[&str]) -> pz_client::args::ClientRun {
	let mut line = vec!["pz-client"];
	line.extend(words);
	line.extend(["pzr", "--install", "/game"]);
	Args::try_parse_from(line).expect("the words parse").into_run().expect("a run")
}

#[test]
fn nosound_cachedir_connect_and_password_have_their_effects() {
	let folder =
		std::env::temp_dir().join(format!("pzr-client-cli-effects-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	let cachedir = format!("-cachedir={}", folder.display());
	let run = parse(&[&cachedir, "-nosound", "+connect", "127.0.0.1:16261", "+password", "secret"]);
	assert!(run.window.settings.iter().any(|pair| pair == "audio.mode=nosound"));
	assert_eq!(run.cache_dir.as_deref(), Some(folder.as_path()));
	assert!(folder.is_dir(), "the cache folder is made");
	assert_eq!(run.mode, Mode::Connect("127.0.0.1:16261".parse().unwrap()));
	assert_eq!(run.password, "secret");
	let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_connect_value_that_is_no_address_is_ignored_and_a_last_connect_has_no_value() {
	assert_eq!(parse(&["+connect", "nonsense"]).mode, Mode::Menu);
	assert_eq!(parse(&["+connect", "1.2.3.4"]).mode, Mode::Menu);
	let run = Args::try_parse_from(["pz-client", "+connect"]).expect("parses");
	assert_eq!(run.into_run().expect("a run").mode, Mode::Menu);
}

#[test]
fn a_stock_connect_and_the_connect_command_agree_on_what_they_start() {
	let stock = parse(&["+connect", "127.0.0.1:16261"]);
	let line = ["pz-client", "pzr", "--install", "/game", "connect", "127.0.0.1:16261"];
	let command = Args::try_parse_from(line).expect("parses").into_run().expect("a run");
	assert_eq!(stock.mode, command.mode);
}

// ----- the zombie count of new games (slice S0.6, D350) -----

fn new_game_zombies_after(words: &[&str]) -> Option<u8> {
	let settings: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
	pz_client::menu::lua_menu::MenuOptions::default()
		.with_command_line_settings(&settings)
		.new_game_zombies
}

#[test]
fn a_new_game_has_no_zombies_unless_the_command_line_names_a_count() {
	assert_eq!(new_game_zombies_after(&[]), Some(6));
	assert_eq!(new_game_zombies_after(&["option.language=EN"]), Some(6));
	assert_eq!(new_game_zombies_after(&["option.sandbox.Zombies=4"]), Some(4));
	assert_eq!(
		new_game_zombies_after(&["option.sandbox.Zombies=2", "option.sandbox.Zombies=3"]),
		Some(3)
	);
	assert_eq!(new_game_zombies_after(&["option.sandbox.Zombies=many"]), Some(6));
}
