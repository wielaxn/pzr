//! The command line of the server program (spec `spec/ui/command-line.md` CL51 to CL57, task CL1): each implemented stock argument has
//! its effect, a bad value ends the start at once, an unknown word is a line and the start goes on, a flag of ours outside `pzr` is
//! an unknown word. Tests that start a world need the local install and say so and pass without it.

use std::io::{BufRead, BufReader};
use std::net::{SocketAddrV4, UdpSocket};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use pz_core::local_config::oracle_install;
use pz_net::replay_content::default_directory;

const SERVER: &str = env!("CARGO_BIN_EXE_pz-server");
const PROGRAM: &str = env!("CARGO_BIN_EXE_pz-server");
/// The program's name in the first column of the ours table.
const KIND: &str = "server";

const LISTEN_TIME: Duration = Duration::from_secs(20);
/// The measured error lines of the stock server (spec CL5), with the arguments that give them. The wording is ours where the spec says so;
/// these are the shapes the stock writes.
const ERROR_CASES: &[(&[&str], &str)] = &[
	(&["-servername"], "expected argument after \"-servername\""),
	(&["-servername", " "], "empty argument given to \"-servername\""),
	(&["-adminusername"], "expected argument after \"-adminusername\""),
	(&["-adminusername", "a.b"], "invalid username given to \"-adminusername\""),
	(&["-adminusername", "a"], "invalid username given to \"-adminusername\""),
	(&["-adminusername", "administrator"], "invalid username given to \"-adminusername\""),
	(&["-adminpassword", ""], "empty argument given to \"-adminpassword\""),
	(&["-port"], "expected argument after \"-port\""),
	(&["-port", "abc"], "expected an integer after \"-port\""),
	(&["-port", ""], "empty argument given to \"-port\""),
	(&["-udpport", "abc"], "expected an integer after \"-udpport\""),
	(&["-ip"], "expected argument after \"-ip\""),
	(&["-ip", "1.2.3"], "expected IP address after \"-ip\", got \"1.2.3\""),
	(&["-ip", "300.1.1.1"], "expected IP address after \"-ip\", got \"300.1.1.1\""),
	(&["-steamvac", "yes"], "expected true or false after \"-steamvac\""),
	(&["-steamvac"], "expected argument after \"-steamvac\""),
];
/// The words of the stock's `unknown` run that stay unknown to ours (spec CL3, CL57 (3)): `--help` is ours by CL53 and `-debug` is our
/// server's extension, so neither is here; today's double-dash flags are unknown outside `pzr`.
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
	"--ticks",
	"--no-vsync",
	"--pzr",
];

fn can_run() -> bool {
	let ready = oracle_install().is_ok() && default_directory().join("manifest.tsv").exists();
	if !ready {
		eprintln!("skipped: no local install or recorded content");
	}
	ready
}

fn scratch(name: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!("pzr-server-cli-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

fn free_port() -> u16 {
	let socket = UdpSocket::bind("127.0.0.1:0").expect("a free port");
	socket.local_addr().expect("an address").port()
}

fn run(args: &[&str]) -> Output {
	Command::new(SERVER).args(args).output().expect("the server starts")
}

fn stderr_lines(output: &Output) -> Vec<String> {
	String::from_utf8_lossy(&output.stderr).lines().map(str::to_owned).collect()
}

/// Starts the server on the stock arguments, reads the address it says it listens on.
fn start_listening(stock: &[&str]) -> (Child, SocketAddrV4) {
	let mut child = Command::new(SERVER)
		.args(stock)
		.stdout(Stdio::piped())
		.stderr(Stdio::null())
		.spawn()
		.expect("the server starts");
	let mut lines = BufReader::new(child.stdout.take().expect("a piped output")).lines();
	let begun = Instant::now();
	while begun.elapsed() < LISTEN_TIME {
		let line = lines.next().expect("the server says where it listens").expect("a line");
		if let Some(address) = line.strip_prefix("listening ") {
			return (child, address.parse().expect("an address"));
		}
	}
	let _ = child.kill();
	let _ = child.wait();
	panic!("the server did not say where it listens");
}

fn stop(mut server: Child) {
	let _ = server.kill();
	let _ = server.wait();
}

#[test]
fn every_bad_value_of_a_stock_argument_ends_the_start_at_once_with_its_line() {
	for (words, line) in ERROR_CASES {
		let output = run(words);
		assert!(!output.status.success(), "{words:?} must end the start with a non-zero status");
		let errors = stderr_lines(&output);
		assert!(errors.iter().any(|text| text.contains(line)), "{words:?}: {errors:?}");
		assert!(!String::from_utf8_lossy(&output.stdout).contains("listening"), "{words:?}");
	}
}

#[test]
fn a_value_argument_takes_the_holder_word_as_its_value() {
	let output = run(&["-port", "pzr", "run", "--ticks", "1"]);
	assert!(!output.status.success());
	assert!(
		stderr_lines(&output)
			.iter()
			.any(|text| text.contains("expected an integer after \"-port\""))
	);
	let last = run(&["-port"]);
	assert!(
		stderr_lines(&last).iter().any(|text| text.contains("expected argument after \"-port\""))
	);
}

#[test]
fn a_server_can_be_named_pzr() {
	let folder = scratch("named-pzr");
	std::fs::create_dir_all(folder.join("Server")).expect("the server folder");
	std::fs::write(folder.join("Server/pzr.ini"), "PVP=false\n").expect("the ini");
	let cachedir = format!("-cachedir={}", folder.display());
	let output = run(&[&cachedir, "-servername", "pzr", "pzr", "settings", "list"]);
	assert!(output.status.success(), "{:?}", stderr_lines(&output));
	let text = String::from_utf8_lossy(&output.stdout).into_owned();
	assert!(text.contains("pzr.ini"), "the file of the server named pzr is read: {text}");
	let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn port_and_ip_name_the_socket() {
	if !can_run() {
		return;
	}
	let port = free_port();
	let (server, address) = start_listening(&["-ip", "127.0.0.1", "-port", &format!(" {port} ")]);
	stop(server);
	assert_eq!(address, SocketAddrV4::new("127.0.0.1".parse().unwrap(), port));
}

#[test]
fn the_later_of_two_ports_wins_and_port_zero_is_a_free_port() {
	if !can_run() {
		return;
	}
	let (first, second) = (free_port(), free_port());
	let (server, address) = start_listening(&[
		"-ip",
		"127.0.0.1",
		"-port",
		&first.to_string(),
		"-port",
		&second.to_string(),
	]);
	stop(server);
	assert_eq!(address.port(), second);
	let (server, address) = start_listening(&["-ip", "127.0.0.1", "-port", "0"]);
	stop(server);
	assert!(address.port() > 1024, "{address}");
}

#[test]
fn without_ip_the_socket_is_on_all_addresses() {
	if !can_run() {
		return;
	}
	let (server, address) = start_listening(&["-port", "0"]);
	stop(server);
	assert!(address.ip().is_unspecified(), "{address}");
}

#[test]
fn cachedir_makes_the_folder_and_nosteam_and_debug_are_accepted_without_a_line() {
	if !can_run() {
		return;
	}
	let folder = scratch("cachedir").join("below");
	let cachedir = format!("-cachedir={}", folder.display());
	let output = run(&[&cachedir, "-nosteam", "-debug", "pzr", "run", "--ticks", "1"]);
	assert!(output.status.success(), "{:?}", stderr_lines(&output));
	assert!(folder.is_dir(), "the cache folder is made");
	assert!(!stderr_lines(&output).iter().any(|text| text.contains("unknown option")));
	assert!(!stderr_lines(&output).iter().any(|text| text.contains("not implemented")));
	let _ = std::fs::remove_dir_all(folder.parent().expect("the scratch folder"));
}

/// The stock words of the server that have an effect (or, for `-nosteam`, are accepted silently) in this build; every other row says
/// `not implemented: <word>`.
const BUILT_WORDS: &[&str] = &["-cachedir=", "-servername", "-ip", "-port", "-nosteam"];

/// A good value for each next-word or prefix argument of the stock's table.
fn good_words(
	spelling: &str,
	form: &str,
	scratch: &std::path::Path,
) -> Vec<String> {
	let value = match spelling {
		"-cachedir=" => return vec![format!("-cachedir={}", scratch.display())],
		"-ip" => "127.0.0.1",
		"-adminusername" => "cliadmin",
		"-steamvac" => "true",
		_ => "1",
	};
	match form {
		"prefix" => vec![format!("{spelling}{value}")],
		"next word" => vec![spelling.to_owned(), value.to_owned()],
		_ => vec![spelling.to_owned()],
	}
}

#[test]
fn every_stock_word_of_the_server_has_the_effect_of_its_row() {
	if !can_run() {
		return;
	}
	let path =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../spec/ui/command-line-args.tsv");
	let text = std::fs::read_to_string(&path).expect("the table");
	let scratch = scratch("table");
	let mut tested = 0;
	for line in text.lines().skip(1) {
		let cells: Vec<&str> = line.split('\t').collect();
		let (program, spelling, form, fate) = (cells[1], cells[2], cells[3], cells[9]);
		if !fate.starts_with("stock") || !program.split('+').any(|name| name == "server") {
			continue;
		}
		let mut words = good_words(spelling, form, &scratch);
		let first = words[0].clone();
		words.extend(["pzr", "run", "--ticks", "1"].map(str::to_owned));
		let words: Vec<&str> = words.iter().map(String::as_str).collect();
		let output = run(&words);
		assert!(output.status.success(), "{words:?}: {:?}", stderr_lines(&output));
		let lines = stderr_lines(&output);
		assert!(!lines.iter().any(|text| text.contains("unknown option")), "{words:?}: {lines:?}");
		let says_not_built = lines.contains(&format!("not implemented: {first}"));
		assert_eq!(!says_not_built, BUILT_WORDS.contains(&spelling), "{words:?}: {lines:?}");
		tested += 1;
	}
	assert_eq!(tested, 21);
	let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn a_stock_word_not_built_yet_says_so_and_the_start_goes_on() {
	if !can_run() {
		return;
	}
	let output = run(&[
		"-udpport",
		"17012",
		"-steamvac",
		"false",
		"-gui",
		"-seed=7",
		"pzr",
		"run",
		"--ticks",
		"1",
	]);
	assert!(output.status.success());
	let lines = stderr_lines(&output);
	for word in ["-udpport", "-steamvac", "-gui", "-seed=7"] {
		assert!(lines.contains(&format!("not implemented: {word}")), "{word}: {lines:?}");
	}
	assert!(!lines.iter().any(|text| text.contains("unknown option")), "{lines:?}");
}

#[test]
fn every_unknown_word_is_one_line_in_order_and_the_start_goes_on() {
	if !can_run() {
		return;
	}
	let mut words: Vec<&str> = UNKNOWN_WORDS.to_vec();
	words.extend(["pzr", "run", "--ticks", "1"]);
	let output = run(&words);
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
fn a_flag_of_ours_outside_the_holder_is_unknown_and_inside_an_unknown_flag_is_an_error() {
	let outside = run(&["--no-vsync", "-port", "abc"]);
	assert!(stderr_lines(&outside).iter().any(|text| text == "unknown option \"--no-vsync\""));
	let inside = run(&["pzr", "run", "--no-vsync"]);
	assert!(!inside.status.success(), "a holder flag the server does not have is an error");
}

/// The commands of the server, as `pzr` alone lists them.
const COMMANDS: &[&str] = &["run", "settings", "modules", "repair"];

#[test]
fn pzr_alone_lists_the_commands_and_a_mistyped_command_names_the_nearest() {
	let alone = run(&["pzr"]);
	let text = String::from_utf8_lossy(&alone.stderr).into_owned();
	for command in COMMANDS {
		assert!(text.contains(command), "{command} is not listed: {text}");
	}
	let typo = run(&["pzr", "runn"]);
	assert!(!typo.status.success());
	assert!(String::from_utf8_lossy(&typo.stderr).contains("a similar subcommand exists: 'run'"));
}

#[test]
fn stock_words_in_front_of_pzr_still_work_and_the_old_holder_flag_is_unknown() {
	let output = run(&["-nosteam", "--pzr", "pzr", "settings", "list"]);
	assert!(output.status.success(), "{:?}", stderr_lines(&output));
	assert!(stderr_lines(&output).contains(&"unknown option \"--pzr\"".to_owned()));
}

#[test]
fn every_command_has_help_of_its_own() {
	for command in COMMANDS {
		let output = run(&["pzr", command, "--help"]);
		assert!(output.status.success(), "{command}");
		let text = String::from_utf8_lossy(&output.stdout).into_owned();
		assert!(text.contains(&format!("pzr {command}")), "{command}: {text}");
	}
}

/// The flags `pzr --help` and the help of each command list (option lines of the long help) and the rows of
/// `spec/ui/command-line-ours.tsv` for this program (spec CL54, CL57 (e); `cargo xtask check-cli` makes the same check for the whole
/// repository).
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
	let output = run(&["--help"]);
	assert!(output.status.success());
	let text = String::from_utf8_lossy(&output.stdout).into_owned();
	let stock = text.find("-servername <name>").expect("the stock table");
	let holder = text.find("Commands:").expect("the holder's help");
	assert!(stock < holder, "the stock's table comes first");
	assert!(String::from_utf8_lossy(&run(&["pzr", "run", "--help"]).stdout).contains("--ticks"));
}
