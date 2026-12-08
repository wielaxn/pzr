//! Text to path (spec mods/pzr-layout.md PM6.21 to PM6.26): the 38 rows of the conversion table of PM6.25 compared as exact strings, a
//! property test that the two spellings agree, and the refusals and tidying rules the table does not reach.

use std::path::PathBuf;

use pz_install_finder::{
	Environment, MemoryFiles, Os, PathAnswer, PathRefusal, RegistryValues, Spelling, convert_text,
	detect_wine_case, linux_to_windows,
};

const PASSWD_ALICE: &str = "alice:x:1000:1000:Alice:/home/alice:/bin/zsh\n";

fn files_with_drives() -> MemoryFiles {
	MemoryFiles::new()
		.with_text("Z:/proc/self/status", "Uid:\t1000\t1000\t1000\t1000\n")
		.with_text("Z:/etc/passwd", PASSWD_ALICE)
		.with_drive('c', "/home/alice/.wine/drive_c")
		.with_drive('d', "/mnt/games")
		.with_drive('z', "/")
}

fn wine_environment(files: &MemoryFiles, prefix: Option<&str>) -> Environment {
	let lookup = |name: &str| prefix.filter(|_| name == "WINEPREFIX").map(str::to_string);
	Environment::under_wine(detect_wine_case(files, Os::Windows, true, &lookup))
}

/// A host whose passwd cannot be read.
fn files_without_passwd() -> MemoryFiles {
	MemoryFiles::new().with_text("Z:/proc/self/status", "Uid:\t1000\t1000\t1000\t1000\n")
}

/// A host that cannot answer about drives (the machine of row 26, whose prefix is not known).
fn files_without_drives() -> MemoryFiles {
	MemoryFiles::new()
		.with_text("Z:/proc/self/status", "Uid:\t1000\t1000\t1000\t1000\n")
		.with_text("Z:/etc/passwd", PASSWD_ALICE)
}

fn linux_environment() -> Environment {
	Environment::native(
		Os::Linux,
		Some(PathBuf::from("/home/alice")),
		RegistryValues::default(),
	)
}

fn native_windows() -> Environment {
	Environment::native(
		Os::Windows,
		Some(PathBuf::from("C:\\Users\\alice")),
		RegistryValues::default(),
	)
}

/// The machines the rows of the table are about.
#[derive(Clone, Copy)]
enum Machine {
	Wine,
	WineNoPrefix,
	WineUserUnreadable,
	NativeWindows,
	Linux,
}

impl Machine {
	fn build(self) -> (MemoryFiles, Environment) {
		match self {
			Self::Wine => {
				let files = files_with_drives();
				let environment = wine_environment(&files, Some("/home/alice/.wine"));
				(files, environment)
			}
			Self::WineNoPrefix => {
				let files = files_without_drives();
				let environment = wine_environment(&files, None);
				(files, environment)
			}
			Self::WineUserUnreadable => {
				let files = files_without_passwd();
				let environment = wine_environment(&files, Some("/home/alice/.wine"));
				(files, environment)
			}
			Self::NativeWindows => (MemoryFiles::new(), native_windows()),
			Self::Linux => (MemoryFiles::new(), linux_environment()),
		}
	}
}

fn expected_spelling(code: &str) -> Spelling {
	if code == "n/a" {
		return Spelling::NotApplicable;
	}
	match code.strip_prefix("not handled: ") {
		Some(reason) => Spelling::NotHandled(reason.to_string()),
		None => Spelling::Known(code.to_string()),
	}
}

/// Checks one row: both columns as the table writes them (`refused: text`, `empty`, `not handled: reason`, `n/a`, or the spelling).
fn check_row(row: usize, machine: Machine, input: &str, windows: &str, host: &str) {
	let (view, environment) = machine.build();
	let answer = convert_text(&view, &environment, input).answer;
	if let Some(reason) = windows.strip_prefix("refused: ") {
		assert_eq!(
			answer,
			PathAnswer::Refused(refusal_with_text(reason)),
			"row {row}: {input:?}"
		);
		return;
	}
	if windows == "empty" {
		assert_eq!(answer, PathAnswer::Empty, "row {row}");
		return;
	}
	let expected = PathAnswer::Path {
		windows: expected_spelling(windows),
		host: expected_spelling(host),
	};
	assert_eq!(answer, expected, "row {row}: {input:?}");
}

/// The refusal whose text is `text`, so a row compares the words the player sees.
fn refusal_with_text(text: &str) -> PathRefusal {
	let all = [
		PathRefusal::NotAFullPath,
		PathRefusal::LinuxPathOnWindows,
		PathRefusal::WindowsPathOnLinux,
		PathRefusal::TildeNameNotHandled,
		PathRefusal::BackslashInLinuxPath,
	];
	if let Some(found) = all.into_iter().find(|refusal| refusal.to_string() == text) {
		return found;
	}
	if let Some(reason) = text.strip_prefix("home unknown: ") {
		return PathRefusal::HomeUnknown(reason.to_string());
	}
	let name = text
		.strip_prefix("not representable in a Windows path: ")
		.unwrap_or_else(|| panic!("a refusal text that is not known: {text}"));
	PathRefusal::NotRepresentable(name.to_string())
}

// ledger: mods.pzr.install.paths.001
#[test]
fn the_38_rows_of_the_conversion_table_give_the_exact_strings() {
	use Machine::{Linux, NativeWindows, Wine, WineNoPrefix, WineUserUnreadable};
	let rows: [(Machine, &str, &str, &str); 38] = [
		(
			Wine,
			"/home/alice/.local/share/Steam",
			"Z:\\home\\alice\\.local\\share\\Steam",
			"/home/alice/.local/share/Steam",
		),
		(
			Wine,
			"/home/alice/.local/share/Steam/",
			"Z:\\home\\alice\\.local\\share\\Steam",
			"/home/alice/.local/share/Steam",
		),
		(Wine, "/", "Z:\\", "/"),
		(Wine, "//", "Z:\\", "/"),
		(Wine, "//home/alice", "Z:\\home\\alice", "/home/alice"),
		(
			Wine,
			"/home//alice///x/",
			"Z:\\home\\alice\\x",
			"/home/alice/x",
		),
		(
			Wine,
			"/home/alice/My Games/PZ",
			"Z:\\home\\alice\\My Games\\PZ",
			"/home/alice/My Games/PZ",
		),
		(
			Wine,
			"   /home/alice/x  ",
			"Z:\\home\\alice\\x",
			"/home/alice/x",
		),
		(
			Wine,
			"\"/home/alice/My Games\"",
			"Z:\\home\\alice\\My Games",
			"/home/alice/My Games",
		),
		(
			Wine,
			"'/home/alice/x'",
			"Z:\\home\\alice\\x",
			"/home/alice/x",
		),
		(
			Wine,
			"/mnt/games/SteamLibrary",
			"Z:\\mnt\\games\\SteamLibrary",
			"/mnt/games/SteamLibrary",
		),
		(
			Wine,
			"/run/media/alice/Games/SteamLibrary",
			"Z:\\run\\media\\alice\\Games\\SteamLibrary",
			"/run/media/alice/Games/SteamLibrary",
		),
		(
			Wine,
			"/home/alice/./x",
			"Z:\\home\\alice\\x",
			"/home/alice/x",
		),
		(
			Wine,
			"/home/alice/../bob",
			"Z:\\home\\alice\\..\\bob",
			"/home/alice/../bob",
		),
		(Wine, "~", "Z:\\home\\alice", "/home/alice"),
		(Wine, "~/", "Z:\\home\\alice", "/home/alice"),
		(
			Wine,
			"~/.local/share/Steam",
			"Z:\\home\\alice\\.local\\share\\Steam",
			"/home/alice/.local/share/Steam",
		),
		(Wine, "~bob/x", "refused: ~name not handled", "none"),
		(
			WineUserUnreadable,
			"~",
			"refused: home unknown: passwd unreadable",
			"none",
		),
		(
			Wine,
			"Z:\\home\\alice\\x",
			"Z:\\home\\alice\\x",
			"/home/alice/x",
		),
		(
			Wine,
			"z:/home/alice/x/",
			"z:\\home\\alice\\x",
			"/home/alice/x",
		),
		(Wine, "Z:\\", "Z:\\", "/"),
		(
			Wine,
			"C:\\Program Files (x86)\\Steam",
			"C:\\Program Files (x86)\\Steam",
			"/home/alice/.wine/drive_c/Program Files (x86)/Steam",
		),
		(
			Wine,
			"C:/Users/bob//x/",
			"C:\\Users\\bob\\x",
			"/home/alice/.wine/drive_c/Users/bob/x",
		),
		(
			Wine,
			"D:\\Games\\PZ",
			"D:\\Games\\PZ",
			"/mnt/games/Games/PZ",
		),
		(
			WineNoPrefix,
			"D:\\Games\\PZ",
			"D:\\Games\\PZ",
			"not handled: the drive mappings cannot be read",
		),
		(
			Wine,
			"E:\\x",
			"E:\\x",
			"not handled: drive E: is not mapped",
		),
		(
			Wine,
			"\\\\server\\share\\x",
			"\\\\server\\share\\x",
			"not handled: network path",
		),
		(Wine, "C:", "refused: not a full path", "none"),
		(Wine, "games/PZ", "refused: not a full path", "none"),
		(
			Wine,
			"/home/alice/Steam\\ Library",
			"refused: a backslash in a Linux path",
			"none",
		),
		(
			Wine,
			"/home/alice/a:b",
			"refused: not representable in a Windows path: a:b",
			"none",
		),
		(
			Wine,
			"/home/alice/what?",
			"refused: not representable in a Windows path: what?",
			"none",
		),
		(Wine, " ", "empty", "empty"),
		(
			NativeWindows,
			"/home/alice/x",
			"refused: a Linux path on Windows",
			"none",
		),
		(
			NativeWindows,
			"C:\\Games\\PZ",
			"C:\\Games\\PZ",
			"not handled: no Wine",
		),
		(Linux, "/home/alice/x/", "n/a", "/home/alice/x"),
		(Linux, "C:\\x", "refused: a Windows path on Linux", "none"),
	];
	for (index, (machine, input, windows, host)) in rows.into_iter().enumerate() {
		check_row(index + 1, machine, input, windows, host);
	}
}

fn answer(machine: Machine, input: &str) -> PathAnswer {
	let (view, environment) = machine.build();
	convert_text(&view, &environment, input).answer
}

fn refused(refusal: PathRefusal) -> PathAnswer {
	PathAnswer::Refused(refusal)
}

fn known(text: &str) -> Spelling {
	Spelling::Known(text.to_string())
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_linux_spelling_converts_back_to_the_same_host_spelling_for_1000_generated_paths() {
	const NAME_CHARS: &[u8] = b"abcXYZ019_-. ()[]+,=@#%&'~";
	let (view, environment) = Machine::Wine.build();
	let mut state: u64 = 0x2545_F491_4F6C_DD1D;
	let mut next = move |bound: usize| {
		state = state
			.wrapping_mul(6364136223846793005)
			.wrapping_add(1442695040888963407);
		((state >> 33) as usize) % bound
	};
	for case in 0..1000 {
		let count = next(6);
		let names: Vec<String> = (0..count)
			.map(|_| match next(12) {
				0 => "..".to_string(),
				1 => ".".to_string(),
				_ => {
					let length = 1 + next(8);
					let mut name: String = (0..length)
						.map(|_| NAME_CHARS[next(NAME_CHARS.len())] as char)
						.collect();
					name.push('x');
					name
				}
			})
			.collect();
		let separator = if next(4) == 0 { "//" } else { "/" };
		let text = format!("/{}", names.join(separator));
		let first = convert_text(&view, &environment, &text).answer;
		let PathAnswer::Path {
			windows: Spelling::Known(windows),
			host,
		} = first
		else {
			panic!("case {case}: {text:?} did not convert: {first:?}");
		};
		let back = convert_text(&view, &environment, &windows).answer;
		let PathAnswer::Path {
			host: back_host, ..
		} = back
		else {
			panic!("case {case}: {windows:?} did not convert back");
		};
		assert_eq!(back_host, host, "case {case}: {text:?} gave {windows:?}");
	}
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_drive_spelling_keeps_names_and_case_and_only_tidies_separators() {
	let result = answer(Machine::Wine, "c:/Users//Bob\\Games/../x\\");
	assert_eq!(
		result,
		PathAnswer::Path {
			windows: known("c:\\Users\\Bob\\Games\\..\\x"),
			host: known("/home/alice/.wine/drive_c/Users/Bob/Games/../x"),
		}
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_drive_letter_with_text_right_behind_the_colon_is_relative() {
	assert_eq!(
		answer(Machine::Wine, "C:games"),
		refused(PathRefusal::NotAFullPath)
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn quote_marks_are_removed_only_as_a_matching_pair_and_the_inside_is_trimmed_again() {
	let paired = answer(Machine::Wine, "  \" /home/alice/x \"  ");
	assert_eq!(paired, answer(Machine::Wine, "/home/alice/x"));
	assert_eq!(
		answer(Machine::Wine, "\"/home/alice/x'"),
		refused(PathRefusal::NotAFullPath)
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn tabs_and_line_ends_around_the_text_are_trimmed() {
	let pasted = answer(Machine::Wine, "\t/home/alice/x\r\n");
	assert_eq!(pasted, answer(Machine::Wine, "/home/alice/x"));
}

// ledger: mods.pzr.install.paths.001
#[test]
fn the_result_carries_the_text_as_the_player_wrote_it() {
	let (view, environment) = Machine::Wine.build();
	let typed = convert_text(&view, &environment, "  '/home/alice/x/'  ");
	assert_eq!(typed.typed, "  '/home/alice/x/'  ");
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_control_character_or_a_pipe_in_a_name_is_not_representable() {
	assert_eq!(
		linux_to_windows("/home/alice/a|b"),
		Err(PathRefusal::NotRepresentable("a|b".to_string()))
	);
	assert_eq!(
		linux_to_windows("/home/alice/a\u{7}b"),
		Err(PathRefusal::NotRepresentable("a\u{7}b".to_string()))
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_linux_home_spelling_uses_the_home_of_the_environment() {
	let result = answer(Machine::Linux, "~/Games/");
	assert_eq!(
		result,
		PathAnswer::Path {
			windows: Spelling::NotApplicable,
			host: known("/home/alice/Games")
		}
	);
	let no_home = Environment::native(Os::Linux, None, RegistryValues::default());
	let unknown = convert_text(&MemoryFiles::new(), &no_home, "~").answer;
	assert_eq!(
		unknown,
		refused(PathRefusal::HomeUnknown("no home folder".to_string()))
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn on_native_windows_a_home_spelling_is_refused_like_a_linux_path() {
	assert_eq!(
		answer(Machine::NativeWindows, "~"),
		refused(PathRefusal::LinuxPathOnWindows)
	);
	assert_eq!(
		answer(Machine::NativeWindows, "~bob"),
		refused(PathRefusal::LinuxPathOnWindows)
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_network_text_on_linux_is_a_windows_path_on_linux() {
	assert_eq!(
		answer(Machine::Linux, "\\\\server\\share"),
		refused(PathRefusal::WindowsPathOnLinux)
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_z_text_whose_host_root_is_not_known_has_no_host_spelling() {
	let result = answer(Machine::WineUserUnreadable, "Z:\\home\\alice\\x");
	let PathAnswer::Path { windows, host } = result else {
		panic!("a Z: text still has its Windows spelling");
	};
	assert_eq!(windows, known("Z:\\home\\alice\\x"));
	assert!(matches!(host, Spelling::NotHandled(reason) if reason.contains("passwd unreadable")));
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_relative_or_dot_text_is_not_a_full_path_on_every_build() {
	for machine in [Machine::Wine, Machine::NativeWindows, Machine::Linux] {
		assert_eq!(answer(machine, "."), refused(PathRefusal::NotAFullPath));
		assert_eq!(answer(machine, "x\\y"), refused(PathRefusal::NotAFullPath));
	}
}
