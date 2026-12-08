//! The finder under Wine and Proton on fixture machines (spec mods/pzr-layout.md section 6.1, PM6.11 to PM6.20): the machines F1 to F9
//! of the queue task, the detection, the reads the finder makes, and the promise that the source names only two host files.
//! Every file is made up; a machine is a `MemoryFiles` whose host is seen through the drive `Z:`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use pz_install_finder::{
	DriveFolder, Environment, FileStat, FileView, HostUserFailure, MemoryFiles, Os, PINNED, Pin,
	RegistryValues, SearchProblem, SupportTable, Verdict, VerifyContext, WineCase,
	detect_wine_case, find_steam_install, read_host_user, report, steam_root_candidates,
	verify_steam_folder,
};

const RECORD: &str = include_str!("fixtures/appmanifest_installed.acf");
const FAKE_JAR: &[u8] = b"a made-up jar, not game material";
const FAKE_BUILD_ID: &str = "26000001";
const APP_ID: u64 = 108600;
const PASSWD_ALICE: &str =
	"root:x:0:0:root:/root:/bin/bash\nalice:x:1000:1000:Alice:/home/alice:/bin/zsh\n";
const PASSWD_BOB: &str =
	"root:x:0:0:root:/root:/bin/bash\nbob:x:1001:1001:Bob:/home/bob:/bin/bash\n";
const ALICE_STEAM: &str = "Z:/home/alice/.local/share/Steam";
const BOB_STEAM: &str = "Z:/home/bob/.local/share/Steam";

type Variables<'a> = &'a [(&'a str, &'a str)];

fn status_text(uid: u64) -> String {
	format!(
		"Name:\twine64-preloader\nUmask:\t0022\nState:\tS (sleeping)\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\nGid:\t{uid}\t{uid}\t{uid}\t{uid}\n"
	)
}

/// A host that shows its status and user files and a root drive.
fn host_files(uid: u64, passwd: &str) -> MemoryFiles {
	MemoryFiles::new()
		.with_text("Z:/proc/self/status", &status_text(uid))
		.with_text("Z:/etc/passwd", passwd)
		.with_drive('z', "/")
}

fn lookup<'a>(pairs: Variables<'a>) -> impl Fn(&str) -> Option<String> + 'a {
	move |name| {
		pairs
			.iter()
			.find(|(key, _)| *key == name)
			.map(|(_, value)| (*value).to_string())
	}
}

fn machine(files: &MemoryFiles, pairs: Variables) -> Environment {
	Environment::under_wine(detect_wine_case(files, Os::Windows, true, &lookup(pairs)))
}

fn alice_machine(files: &MemoryFiles) -> Environment {
	machine(files, &[("WINEPREFIX", "/home/alice/.wine")])
}

fn with_steam_root(files: MemoryFiles, root: &str) -> MemoryFiles {
	files.with_folder(&format!("{root}/steamapps"))
}

fn with_game(files: MemoryFiles, library: &str, record: &str) -> MemoryFiles {
	let install = format!("{library}/steamapps/common/ProjectZomboid/projectzomboid");
	files
		.with_text(
			&format!("{library}/steamapps/appmanifest_108600.acf"),
			record,
		)
		.with_file(&format!("{install}/projectzomboid.jar"), FAKE_JAR, 5000)
		.with_folder(&format!("{install}/media"))
}

fn pinned_record() -> String {
	RECORD.replace(FAKE_BUILD_ID, PINNED.build_id)
}

fn fake_jar_pin<'a>(sha256: &'a str) -> Pin<'a> {
	Pin {
		jar_size: FAKE_JAR.len() as u64,
		jar_sha256: sha256,
		..PINNED
	}
}

fn windows_text(path: &Path) -> String {
	path.to_string_lossy().replace('/', "\\")
}

fn candidate_texts(environment: &Environment) -> Vec<String> {
	steam_root_candidates(environment)
		.iter()
		.map(|path| windows_text(path))
		.collect()
}

fn alice_with_game() -> MemoryFiles {
	with_game(
		with_steam_root(host_files(1000, PASSWD_ALICE), ALICE_STEAM),
		ALICE_STEAM,
		&pinned_record(),
	)
}

// ---- F1: a plain Wine prefix ----

// ledger: mods.pzr.install.wine.001
#[test]
fn f1_a_plain_wine_prefix_finds_the_pinned_game_in_the_host_steam_folder() {
	let files = alice_with_game();
	let environment = alice_machine(&files);
	assert_eq!(environment.wine.word(), "wine");
	let search = find_steam_install(&files, &environment, APP_ID);
	let install = search.install.expect("found");
	assert_eq!(
		windows_text(&install.folder),
		"Z:\\home\\alice\\.local\\share\\Steam\\steamapps\\common\\ProjectZomboid\\projectzomboid"
	);
	let sha = pz_core::hash::sha256_hex(FAKE_JAR);
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = VerifyContext {
		view: &files,
		pin: fake_jar_pin(&sha),
		table: &table,
	};
	let verdict = verify_steam_folder(&context, &install.folder, &install.record, None);
	assert_eq!(verdict.verdict, Verdict::Pinned);
}

#[test]
fn f1_the_host_user_is_the_one_of_the_status_file_not_the_windows_profile() {
	let files = alice_with_game().with_folder("C:/users/alice");
	let environment = alice_machine(&files);
	let user = environment.wine.host_user().expect("read");
	assert_eq!(
		(user.id, user.name.as_str(), user.home.as_str()),
		(1000, "alice", "/home/alice")
	);
	assert_eq!(environment.home, Some(PathBuf::from("Z:\\home\\alice")));
	assert_eq!(environment.registry, RegistryValues::default());
	assert_eq!(
		environment.wine.host().expect("host").prefix.as_deref(),
		Some("/home/alice/.wine")
	);
}

// ---- F2: a Proton prefix ----

fn bob_proton(files: &MemoryFiles) -> Environment {
	machine(
		files,
		&[
			(
				"STEAM_COMPAT_DATA_PATH",
				"/home/bob/.local/share/Steam/steamapps/compatdata/108600",
			),
			("SteamAppId", "108600"),
			("STEAM_COMPAT_CLIENT_INSTALL_PATH", "/home/bob/.steam/steam"),
			(
				"WINEPREFIX",
				"/home/bob/.local/share/Steam/steamapps/compatdata/108600/pfx",
			),
			("USERNAME", "steamuser"),
		],
	)
}

fn bob_files() -> MemoryFiles {
	let files = with_game(
		with_steam_root(host_files(1001, PASSWD_BOB), BOB_STEAM),
		BOB_STEAM,
		&pinned_record(),
	);
	files
		.with_link("Z:/home/bob/.steam/steam", BOB_STEAM)
		.with_link("Z:/home/bob/.steam/root", BOB_STEAM)
		.with_folder("C:/users/steamuser")
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn f2_proton_puts_its_own_root_first_and_the_same_folder_counts_once() {
	let files = bob_files();
	let environment = bob_proton(&files);
	assert_eq!(environment.wine.word(), "proton");
	let search = find_steam_install(&files, &environment, APP_ID);
	assert_eq!(
		search.steam_roots.len(),
		1,
		"the link, the target and the native name are one root"
	);
	assert_eq!(
		windows_text(&search.steam_roots[0]),
		"Z:\\home\\bob\\.steam\\steam"
	);
	assert_eq!(
		candidate_texts(&environment)[0],
		"Z:\\home\\bob\\.steam\\steam"
	);
	assert!(search.install.is_some());
}

#[test]
fn f2_the_windows_user_name_of_the_prefix_appears_in_no_path_or_message() {
	let files = bob_files();
	let environment = bob_proton(&files);
	let search = find_steam_install(&files, &environment, APP_ID);
	let text = format!(
		"{}\n{}\n{search:?}\n{:?}",
		report::describe(&search, None),
		report::describe_machine(&environment),
		environment.home
	);
	assert!(!text.contains("steamuser"), "{text}");
	assert!(text.contains("bob"));
	let variables = environment.wine.proton().expect("proton");
	assert_eq!(variables.app_id.as_deref(), Some("108600"));
}

// ---- F3 and F4: Flatpak and Snap Steam ----

fn only_this_root(root: &str) -> (MemoryFiles, Environment) {
	let files = with_game(
		with_steam_root(host_files(1000, PASSWD_ALICE), root),
		root,
		RECORD,
	);
	let environment = alice_machine(&files);
	(files, environment)
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn f3_a_flatpak_steam_alone_is_found_through_z() {
	let root = "Z:/home/alice/.var/app/com.valvesoftware.Steam/.local/share/Steam";
	let (files, environment) = only_this_root(root);
	let search = find_steam_install(&files, &environment, APP_ID);
	assert_eq!(search.steam_roots.len(), 1);
	assert_eq!(
		windows_text(&search.install.expect("found").steam_root),
		"Z:\\home\\alice\\.var\\app\\com.valvesoftware.Steam\\.local\\share\\Steam"
	);
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn f4_a_snap_steam_alone_is_found_through_z() {
	let (files, environment) = only_this_root("Z:/home/alice/snap/steam/common/.local/share/Steam");
	let search = find_steam_install(&files, &environment, APP_ID);
	assert_eq!(
		windows_text(&search.install.expect("found").steam_root),
		"Z:\\home\\alice\\snap\\steam\\common\\.local\\share\\Steam"
	);
}

// ---- F5 and F6: a host file that cannot be read ----

fn without(files: MemoryFiles, steam_root: &str) -> MemoryFiles {
	with_game(with_steam_root(files, steam_root), steam_root, RECORD)
}

// ledger: mods.pzr.install.wine.001
#[test]
fn f5_an_unreadable_passwd_gives_no_home_no_roots_and_names_the_read() {
	let files = without(
		MemoryFiles::new().with_text("Z:/proc/self/status", &status_text(1000)),
		ALICE_STEAM,
	);
	let environment = alice_machine(&files);
	let user = &environment.wine.host().expect("host").user;
	assert_eq!(user, &Err(HostUserFailure::PasswdUnreadable));
	assert_eq!(environment.home, None);
	let search = find_steam_install(&files, &environment, APP_ID);
	assert!(search.steam_roots.is_empty());
	assert_eq!(search.problems, [SearchProblem::NoSteamRoot]);
	assert!(
		report::describe_machine(&environment)
			.contains("could not read the host user: `/etc/passwd` is not readable")
	);
}

// ledger: mods.pzr.install.wine.001
#[test]
fn f6_an_unreadable_status_file_gives_no_home_and_no_roots() {
	let files = without(
		MemoryFiles::new().with_text("Z:/etc/passwd", PASSWD_ALICE),
		ALICE_STEAM,
	);
	let environment = alice_machine(&files);
	assert_eq!(
		environment.wine.host().expect("host").user,
		Err(HostUserFailure::StatusUnreadable)
	);
	assert_eq!(environment.home, None);
	assert!(
		find_steam_install(&files, &environment, APP_ID)
			.steam_roots
			.is_empty()
	);
	assert!(report::describe_machine(&environment).contains("`/proc/self/status` is not readable"));
}

// ---- F7: a second library on another drive ----

const LIBRARY: &str = "Z:/mnt/games/SteamLibrary";
const LIST_NEW: &str = "\"libraryfolders\" { \"0\" { \"path\" \"/home/alice/.local/share/Steam\" } \"1\" { \"path\" \"/mnt/games/SteamLibrary\" \"apps\" { \"108600\" \"1\" } } }";
const LIST_OLD: &str = "\"LibraryFolders\" { \"TimeNextStatsReport\" \"1700000000\" \"ContentStatsID\" \"1\" \"1\" \"/mnt/games/SteamLibrary\" }";

fn library_machine(list: &str, library_present: bool) -> MemoryFiles {
	let files = with_steam_root(host_files(1000, PASSWD_ALICE), ALICE_STEAM)
		.with_text(&format!("{ALICE_STEAM}/steamapps/libraryfolders.vdf"), list);
	if library_present {
		return with_game(
			files.with_folder(&format!("{LIBRARY}/steamapps")),
			LIBRARY,
			RECORD,
		);
	}
	files
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn f7_a_library_on_another_drive_is_found_in_the_newer_list_layout() {
	let files = library_machine(LIST_NEW, true);
	let install = find_steam_install(&files, &alice_machine(&files), APP_ID)
		.install
		.expect("found");
	assert_eq!(
		windows_text(&install.library),
		"Z:\\mnt\\games\\SteamLibrary"
	);
	assert_eq!(
		windows_text(&install.steam_root),
		"Z:\\home\\alice\\.local\\share\\Steam"
	);
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn f7_a_library_on_another_drive_is_found_in_the_older_list_layout() {
	let files = library_machine(LIST_OLD, true);
	let install = find_steam_install(&files, &alice_machine(&files), APP_ID)
		.install
		.expect("found");
	assert_eq!(
		windows_text(&install.library),
		"Z:\\mnt\\games\\SteamLibrary"
	);
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn f7_an_unreadable_library_is_a_problem_and_the_search_goes_on() {
	let files = library_machine(LIST_NEW, false);
	let search = find_steam_install(&files, &alice_machine(&files), APP_ID);
	assert!(search.install.is_none());
	let unreadable = search.problems.iter().find_map(|problem| match problem {
		SearchProblem::LibraryUnreadable { library } => Some(windows_text(library)),
		_ => None,
	});
	assert_eq!(unreadable.as_deref(), Some("Z:\\mnt\\games\\SteamLibrary"));
	assert!(report::describe(&search, None).contains("is unreadable"));
	assert_eq!(
		search.libraries_checked.len(),
		2,
		"the root was searched as well"
	);
}

#[test]
fn f7_the_roots_own_entry_in_the_list_is_not_a_second_library() {
	let files = library_machine(LIST_NEW, true);
	let search = find_steam_install(&files, &alice_machine(&files), APP_ID);
	assert_eq!(search.libraries_checked.len(), 2);
}

// ---- F8: the other failures and tolerances ----

fn user_of(status: &str, passwd: &str) -> Result<(u64, String, String), HostUserFailure> {
	let files = MemoryFiles::new()
		.with_text("Z:/proc/self/status", status)
		.with_text("Z:/etc/passwd", passwd);
	read_host_user(&files).map(|user| (user.id, user.name, user.home))
}

// ledger: mods.pzr.install.wine.001
#[test]
fn f8_a_status_file_with_no_uid_line_is_named() {
	let failure = user_of("Name:\tx\nGid:\t1\t1\t1\t1\n", PASSWD_ALICE);
	assert_eq!(failure, Err(HostUserFailure::NoUidLine));
}

#[test]
fn f8_a_uid_line_with_no_number_or_another_key_spelling_is_no_uid_line() {
	assert_eq!(
		user_of("Uid:\nuid:\t1000\n", PASSWD_ALICE),
		Err(HostUserFailure::NoUidLine)
	);
}

#[test]
fn f8_a_uid_that_is_not_in_passwd_is_named() {
	assert_eq!(
		user_of(&status_text(4242), PASSWD_ALICE),
		Err(HostUserFailure::UidNotInPasswd)
	);
}

#[test]
fn f8_an_empty_home_is_home_missing() {
	let passwd = "alice:x:1000:1000:Alice::/bin/zsh\n";
	assert_eq!(
		user_of(&status_text(1000), passwd),
		Err(HostUserFailure::HomeMissing)
	);
}

#[test]
fn f8_a_relative_home_is_home_missing() {
	let passwd = "alice:x:1000:1000:Alice:home/alice:/bin/zsh\n";
	assert_eq!(
		user_of(&status_text(1000), passwd),
		Err(HostUserFailure::HomeMissing)
	);
}

#[test]
fn f8_comment_blank_and_short_lines_before_the_match_are_skipped() {
	let passwd = "# the users\n\nshort:x:1000\nalice:x:1000:1000:Alice:/home/alice:/bin/zsh\n";
	let user = user_of(&status_text(1000), passwd).expect("read");
	assert_eq!(user, (1000, "alice".to_string(), "/home/alice".to_string()));
}

#[test]
fn f8_two_lines_with_one_uid_the_first_wins() {
	let passwd =
		"first:x:1000:1000::/home/first:/bin/sh\nsecond:x:1000:1000::/home/second:/bin/sh\n";
	assert_eq!(
		user_of(&status_text(1000), passwd).expect("read").1,
		"first"
	);
}

#[test]
fn f8_a_status_file_with_crlf_lines_is_read() {
	let status = "Name:\tx\r\nUid:\t1000\t1000\t1000\t1000\r\n";
	let passwd = "alice:x:1000:1000::/home/alice:/bin/sh\r\n";
	assert_eq!(user_of(status, passwd).expect("read").2, "/home/alice");
}

#[test]
fn f8_uid_zero_is_root_with_the_root_home() {
	let user = user_of(&status_text(0), PASSWD_ALICE).expect("read");
	assert_eq!(user, (0, "root".to_string(), "/root".to_string()));
}

// ---- F9: Z: is not the host root ----

// ledger: mods.pzr.install.wine.001
#[test]
fn f9_a_z_drive_that_is_not_the_host_root_is_named_and_gives_no_roots() {
	let files = without(
		MemoryFiles::new()
			.with_text("Z:/proc/self/status", &status_text(1000))
			.with_text("Z:/etc/passwd", PASSWD_ALICE)
			.with_drive('z', "/srv/root"),
		ALICE_STEAM,
	);
	let environment = alice_machine(&files);
	assert_eq!(
		environment.wine.host().expect("host").user,
		Err(HostUserFailure::ZIsNotHostRoot)
	);
	assert_eq!(environment.home, None);
	assert!(
		find_steam_install(&files, &environment, APP_ID)
			.steam_roots
			.is_empty()
	);
	assert!(report::describe_machine(&environment).contains("could not read the host user"));
}

// ---- detection ----

fn case_of(os: Os, exports: bool, pairs: Variables) -> WineCase {
	detect_wine_case(&host_files(1000, PASSWD_ALICE), os, exports, &lookup(pairs))
}

const PROTON_VARIABLES: Variables<'static> = &[
	("STEAM_COMPAT_DATA_PATH", "/home/alice/compat"),
	("SteamAppId", "108600"),
	(
		"STEAM_COMPAT_CLIENT_INSTALL_PATH",
		"/home/alice/.steam/steam",
	),
];

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_wine_without_the_proton_variables_is_wine() {
	assert_eq!(
		case_of(Os::Windows, true, &[("WINEPREFIX", "/home/alice/.wine")]).word(),
		"wine"
	);
}

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_wine_with_the_proton_variables_is_proton_and_keeps_them() {
	let case = case_of(Os::Windows, true, PROTON_VARIABLES);
	let variables = case.proton().expect("proton");
	assert_eq!(variables.data_path, "/home/alice/compat");
	assert_eq!(
		variables.client_install_path.as_deref(),
		Some("/home/alice/.steam/steam")
	);
}

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_an_empty_proton_data_path_is_wine_only() {
	let case = case_of(
		Os::Windows,
		true,
		&[("STEAM_COMPAT_DATA_PATH", ""), ("SteamAppId", "108600")],
	);
	assert_eq!(case.word(), "wine");
}

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_the_proton_variables_without_the_wine_export_are_no_wine() {
	assert_eq!(
		case_of(Os::Windows, false, PROTON_VARIABLES),
		WineCase::None
	);
}

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_the_linux_and_macos_builds_are_never_wine() {
	assert_eq!(case_of(Os::Linux, true, PROTON_VARIABLES), WineCase::None);
	assert_eq!(case_of(Os::MacOs, true, PROTON_VARIABLES), WineCase::None);
}

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_a_windows_build_with_no_wine_keeps_the_registry_rules() {
	let registry = RegistryValues {
		steam_path: Some("c:/program files (x86)/steam".to_string()),
		install_path: None,
	};
	let environment =
		Environment::native(Os::Windows, Some(PathBuf::from("C:\\Users\\t")), registry);
	assert_eq!(
		candidate_texts(&environment),
		[
			"c:\\program files (x86)\\steam",
			"C:\\Program Files (x86)\\Steam"
		]
	);
	assert_eq!(environment.wine, WineCase::None);
}

// ledger: mods.pzr.install.wine.001
#[test]
fn detection_under_wine_the_registry_and_the_default_windows_folder_are_not_candidates() {
	let files = alice_with_game();
	let environment = alice_machine(&files);
	let candidates = candidate_texts(&environment);
	assert_eq!(candidates.len(), 5);
	assert!(
		candidates
			.iter()
			.all(|path| path.starts_with("Z:\\home\\alice\\"))
	);
	assert_eq!(candidates[0], "Z:\\home\\alice\\.local\\share\\Steam");
}

#[test]
fn detection_the_linux_candidate_list_is_the_same_with_the_wine_case_present_in_the_value() {
	let linux = Environment::native(
		Os::Linux,
		Some(PathBuf::from("/home/alice")),
		RegistryValues::default(),
	);
	assert_eq!(steam_root_candidates(&linux).len(), 5);
	assert_eq!(linux.wine, WineCase::None);
}

// ---- the reads ----

/// A disk that records every path it is asked about and every drive it is asked for.
struct Recorder<'a> {
	inner: &'a MemoryFiles,
	paths: RefCell<Vec<String>>,
	drives: RefCell<Vec<char>>,
}

impl<'a> Recorder<'a> {
	fn new(inner: &'a MemoryFiles) -> Self {
		Self {
			inner,
			paths: RefCell::default(),
			drives: RefCell::default(),
		}
	}

	fn note(&self, path: &Path) {
		self.paths
			.borrow_mut()
			.push(path.to_string_lossy().replace('\\', "/"));
	}
}

impl FileView for Recorder<'_> {
	fn is_dir(&self, path: &Path) -> bool {
		self.note(path);
		self.inner.is_dir(path)
	}
	fn is_file(&self, path: &Path) -> bool {
		self.note(path);
		self.inner.is_file(path)
	}
	fn read_text(&self, path: &Path) -> Option<String> {
		self.note(path);
		self.inner.read_text(path)
	}
	fn stat(&self, path: &Path) -> Option<FileStat> {
		self.note(path);
		self.inner.stat(path)
	}
	fn real_path(&self, path: &Path) -> Option<PathBuf> {
		self.note(path);
		self.inner.real_path(path)
	}
	fn sha256_hex(&self, path: &Path) -> Option<String> {
		self.note(path);
		self.inner.sha256_hex(path)
	}
	fn drive_folder(&self, letter: char) -> DriveFolder {
		self.drives.borrow_mut().push(letter);
		self.inner.drive_folder(letter)
	}
}

fn paths_outside_the_allowed(recorder: &Recorder, allowed_prefixes: &[String]) -> Vec<String> {
	recorder
		.paths
		.borrow()
		.iter()
		.filter(|path| {
			let host_file = *path == "Z:/proc/self/status" || *path == "Z:/etc/passwd";
			let under_steam = allowed_prefixes
				.iter()
				.any(|prefix| path.starts_with(prefix.as_str()));
			!host_file && !under_steam
		})
		.cloned()
		.collect()
}

fn read_everything<'a>(
	files: &'a MemoryFiles,
	pairs: Variables<'_>,
) -> (Recorder<'a>, Vec<String>) {
	let recorder = Recorder::new(files);
	let environment = Environment::under_wine(detect_wine_case(
		&recorder,
		Os::Windows,
		true,
		&lookup(pairs),
	));
	let search = find_steam_install(&recorder, &environment, APP_ID);
	let mut allowed: Vec<String> = candidate_texts(&environment)
		.iter()
		.map(|path| path.replace('\\', "/"))
		.collect();
	allowed.extend(
		search
			.libraries_checked
			.iter()
			.map(|path| path.to_string_lossy().replace('\\', "/")),
	);
	if let Some(install) = &search.install {
		let sha = pz_core::hash::sha256_hex(FAKE_JAR);
		let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
		let context = VerifyContext {
			view: &recorder,
			pin: fake_jar_pin(&sha),
			table: &table,
		};
		verify_steam_folder(&context, &install.folder, &install.record, None);
	}
	(recorder, allowed)
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn the_reads_on_a_plain_wine_machine_are_the_two_host_files_and_steam_folders() {
	let files = library_machine(LIST_NEW, true);
	let (recorder, allowed) = read_everything(&files, &[("WINEPREFIX", "/home/alice/.wine")]);
	assert_eq!(
		paths_outside_the_allowed(&recorder, &allowed),
		Vec::<String>::new()
	);
	assert!(
		recorder
			.paths
			.borrow()
			.iter()
			.any(|path| path == "Z:/etc/passwd")
	);
	assert_eq!(
		*recorder.drives.borrow(),
		['z'],
		"only the root drive is asked about"
	);
}

// ledger: mods.pzr.install.wine.001, mods.pzr.install.wine.002
#[test]
fn the_reads_on_a_proton_machine_are_the_two_host_files_and_steam_folders() {
	let files = bob_files();
	let pairs: Variables = &[
		("STEAM_COMPAT_DATA_PATH", "/home/bob/compat"),
		("STEAM_COMPAT_CLIENT_INSTALL_PATH", "/home/bob/.steam/steam"),
	];
	let (recorder, allowed) = read_everything(&files, pairs);
	assert_eq!(
		paths_outside_the_allowed(&recorder, &allowed),
		Vec::<String>::new()
	);
}

// ledger: mods.pzr.install.paths.001
#[test]
fn a_conversion_reads_no_file_and_asks_only_for_the_drive_it_needs() {
	let files = alice_with_game().with_drive('d', "/mnt/games");
	let environment = alice_machine(&files);
	let recorder = Recorder::new(&files);
	pz_install_finder::convert_text(&recorder, &environment, "D:\\Games\\PZ");
	pz_install_finder::convert_text(&recorder, &environment, "/home/alice/x");
	assert!(recorder.paths.borrow().is_empty());
	assert_eq!(*recorder.drives.borrow(), ['d']);
}

// ---- the report ----

#[test]
fn the_report_of_a_machine_with_no_wine_is_one_line() {
	let environment = Environment::native(Os::Linux, None, RegistryValues::default());
	assert_eq!(report::describe_machine(&environment), "wine: none");
}

#[test]
fn the_report_names_the_host_user_and_both_spellings_of_the_folder() {
	let files = alice_with_game();
	let environment = alice_machine(&files);
	let text = report::describe_machine(&environment);
	assert!(
		text.contains("host user: alice (uid 1000), home /home/alice"),
		"{text}"
	);
	let search = find_steam_install(&files, &environment, APP_ID);
	let folder = search.install.expect("found").folder;
	let both = report::describe_spellings(&files, &environment, "install folder", &folder);
	assert!(both.contains("(windows spelling): Z:\\home\\alice\\.local\\share\\Steam\\steamapps\\common\\ProjectZomboid\\projectzomboid"), "{both}");
	assert!(
		both.contains(
			"(host spelling): /home/alice/.local/share/Steam/steamapps/common/ProjectZomboid/projectzomboid"
		),
		"{both}"
	);
}

// ---- the source names only two host files ----

// ledger: mods.pzr.install.wine.001
#[test]
fn the_only_absolute_host_files_in_the_source_are_the_status_and_passwd_files() {
	let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
	let allowed = ["/proc/self/status", "/etc/passwd"];
	for entry in std::fs::read_dir(&source).expect("the source folder") {
		let path = entry.expect("an entry").path();
		let text = std::fs::read_to_string(&path).expect("a source file");
		for start in ["/etc/", "/proc/"] {
			for (at, _) in text.match_indices(start) {
				let rest = &text[at..];
				assert!(
					allowed.iter().any(|name| rest.starts_with(name)),
					"{} names a host path other than the two: {}",
					path.display(),
					&rest[..rest.len().min(30)]
				);
			}
		}
	}
}
