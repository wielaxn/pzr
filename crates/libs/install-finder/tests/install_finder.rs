//! The Steam finder and verifier on fixture trees (spec mods/pzr-layout.md section 6, ledger mods.pzr.install.001): every row of the
//! table of Steam roots, both layouts of the library list, the app record's keys, the checks against the pin, the cheap restart check
//! and the manual pointer. Every file is made up; the fixtures are tiny text files in the format of Steam's own.

use std::path::{Path, PathBuf};

use pz_install_finder::{
	AppRecord, Change, DiskFiles, Environment, FileView, LibraryListProblem, MemoryFiles, Note, Os,
	PINNED, Pin, RegistryValues, RestartCheck, SearchProblem, StoredRecord, SupportClass,
	SupportRow, SupportTable, UpdateState, Verdict, VerifyContext, find_steam_install,
	read_libraries, restart_check, steam_root_candidates, verify_manual_folder,
	verify_steam_folder,
};
use pz_install_finder::{RecordProblem, existing_steam_roots};

const LIBRARIES_NEW: &str = include_str!("fixtures/libraryfolders_new.vdf");
const LIBRARIES_OLD: &str = include_str!("fixtures/libraryfolders_old.vdf");
const RECORD_INSTALLED: &str = include_str!("fixtures/appmanifest_installed.acf");
const RECORD_UPDATING: &str = include_str!("fixtures/appmanifest_updating.acf");
const RECORD_PENDING: &str = include_str!("fixtures/appmanifest_pending.acf");
const RECORD_PUBLIC: &str = include_str!("fixtures/appmanifest_public.acf");
const RECORD_MINIMAL: &str = include_str!("fixtures/appmanifest_minimal.acf");
const RECORD_OTHER_APP: &str = include_str!("fixtures/appmanifest_other_app.acf");

const HOME: &str = "/home/tester";
const LINUX_STEAM: &str = "/home/tester/.local/share/Steam";
const FAKE_JAR: &[u8] = b"a made-up jar, not game material";
const FAKE_BUILD_ID: &str = "26000001";
const APP_ID: u64 = 108600;
/// The hash of some other jar: sixty-four zeros.
const OTHER_JAR_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn environment(os: Os) -> Environment {
	Environment {
		os,
		home: Some(PathBuf::from(HOME)),
		registry: RegistryValues::default(),
	}
}

fn windows(steam_path: Option<&str>, install_path: Option<&str>) -> Environment {
	Environment {
		os: Os::Windows,
		home: Some(PathBuf::from("C:\\Users\\tester")),
		registry: RegistryValues {
			steam_path: steam_path.map(str::to_string),
			install_path: install_path.map(str::to_string),
		},
	}
}

/// A pin whose jar facts are those of the made-up jar; the build id and version are the real pin's.
fn fake_jar_pin<'a>(jar_sha256: &'a str) -> Pin<'a> {
	Pin {
		jar_size: FAKE_JAR.len() as u64,
		jar_sha256,
		..PINNED
	}
}

fn fake_jar_sha256() -> String {
	pz_core::hash::sha256_hex(FAKE_JAR)
}

/// A Steam root with its `steamapps` folder.
fn with_root(files: MemoryFiles, root: &str) -> MemoryFiles {
	files.with_folder(&format!("{root}/steamapps"))
}

/// The game in a library: the record, and the install (jar and `media`) in the folder the record names, or one level down.
fn with_game(files: MemoryFiles, library: &str, record: &str, nested: bool) -> MemoryFiles {
	let named = format!("{library}/steamapps/common/ProjectZomboid");
	let install = if nested {
		format!("{named}/projectzomboid")
	} else {
		named
	};
	files
		.with_text(
			&format!("{library}/steamapps/appmanifest_108600.acf"),
			record,
		)
		.with_file(&format!("{install}/projectzomboid.jar"), FAKE_JAR, 5000)
		.with_folder(&format!("{install}/media"))
}

fn install_folder(library: &str, nested: bool) -> PathBuf {
	let named = format!("{library}/steamapps/common/ProjectZomboid");
	PathBuf::from(if nested {
		format!("{named}/projectzomboid")
	} else {
		named
	})
}

fn pinned_only_context<'a>(
	view: &'a dyn FileView,
	pin: Pin<'a>,
	table: &'a SupportTable,
) -> VerifyContext<'a> {
	VerifyContext { view, pin, table }
}

// ---- section 6.2: the Steam root, one test per row of the table ----

fn candidate_strings(environment: &Environment) -> Vec<String> {
	steam_root_candidates(environment)
		.iter()
		.map(|path| path.to_string_lossy().into_owned())
		.collect()
}

#[test]
fn linux_candidates_are_the_five_places_in_order() {
	assert_eq!(
		candidate_strings(&environment(Os::Linux)),
		[
			"/home/tester/.local/share/Steam",
			"/home/tester/.steam/steam",
			"/home/tester/.steam/root",
			"/home/tester/.var/app/com.valvesoftware.Steam/.local/share/Steam",
			"/home/tester/snap/steam/common/.local/share/Steam",
		]
	);
}

#[test]
fn each_linux_place_is_found_when_it_is_the_only_one() {
	for place in candidate_strings(&environment(Os::Linux)) {
		let files = with_root(MemoryFiles::new(), &place);
		let roots = existing_steam_roots(&files, &environment(Os::Linux));
		assert_eq!(roots, [PathBuf::from(&place)], "{place}");
	}
}

#[test]
fn macos_candidate_is_application_support_steam() {
	assert_eq!(
		candidate_strings(&environment(Os::MacOs)),
		["/home/tester/Library/Application Support/Steam"]
	);
	let files = with_root(
		MemoryFiles::new(),
		"/home/tester/Library/Application Support/Steam",
	);
	assert_eq!(
		existing_steam_roots(&files, &environment(Os::MacOs)).len(),
		1
	);
}

#[test]
fn windows_candidates_are_the_user_value_then_the_machine_value_then_the_default() {
	let both = windows(Some("D:/Steam"), Some("E:\\Programs\\Steam"));
	assert_eq!(
		candidate_strings(&both),
		[
			"D:\\Steam",
			"E:\\Programs\\Steam",
			"C:\\Program Files (x86)\\Steam"
		]
	);
	assert_eq!(
		candidate_strings(&windows(None, Some("E:\\Programs\\Steam"))),
		["E:\\Programs\\Steam", "C:\\Program Files (x86)\\Steam"]
	);
	assert_eq!(
		candidate_strings(&windows(None, None)),
		["C:\\Program Files (x86)\\Steam"]
	);
}

#[test]
fn windows_root_from_the_registry_is_found_and_the_game_read() {
	let files = with_root(MemoryFiles::new(), "D:\\Steam");
	let files = with_game(files, "D:\\Steam", RECORD_INSTALLED, false);
	let search = find_steam_install(&files, &windows(Some("D:/Steam"), None), APP_ID);
	let install = search.install.expect("the game is found");
	assert_eq!(install.record.build_id, FAKE_BUILD_ID);
	let folder = install.folder.to_string_lossy().replace('\\', "/");
	assert_eq!(folder, "D:/Steam/steamapps/common/ProjectZomboid");
}

#[test]
fn a_machine_with_no_steam_says_so() {
	let search = find_steam_install(&MemoryFiles::new(), &environment(Os::Linux), APP_ID);
	assert!(search.install.is_none());
	assert_eq!(search.problems, [SearchProblem::NoSteamRoot]);
}

#[test]
fn a_link_and_its_target_count_once() {
	let files = with_root(MemoryFiles::new(), LINUX_STEAM)
		.with_link("/home/tester/.steam/steam", LINUX_STEAM)
		.with_link("/home/tester/.steam/root", LINUX_STEAM);
	let files = with_game(files, LINUX_STEAM, RECORD_INSTALLED, true);
	let roots = existing_steam_roots(&files, &environment(Os::Linux));
	assert_eq!(roots, [PathBuf::from(LINUX_STEAM)]);
	let search = find_steam_install(&files, &environment(Os::Linux), APP_ID);
	assert_eq!(search.libraries_checked.len(), 1, "one library, not three");
}

#[test]
fn the_flatpak_root_is_used_when_the_native_one_is_absent() {
	let flatpak = "/home/tester/.var/app/com.valvesoftware.Steam/.local/share/Steam";
	let files = with_game(
		with_root(MemoryFiles::new(), flatpak),
		flatpak,
		RECORD_INSTALLED,
		true,
	);
	let search = find_steam_install(&files, &environment(Os::Linux), APP_ID);
	assert_eq!(
		search.install.expect("found").steam_root,
		PathBuf::from(flatpak)
	);
}

// ---- section 6.3: the libraries, both layouts ----

#[test]
fn the_newer_list_gives_each_path_and_hints_the_library_that_lists_the_game() {
	let files = with_root(MemoryFiles::new(), LINUX_STEAM).with_text(
		&format!("{LINUX_STEAM}/steamapps/libraryfolders.vdf"),
		LIBRARIES_NEW,
	);
	let list = read_libraries(&files, Path::new(LINUX_STEAM), APP_ID);
	assert_eq!(list.problem, None);
	let paths: Vec<String> = list
		.libraries
		.iter()
		.map(|l| l.path.to_string_lossy().into_owned())
		.collect();
	assert_eq!(
		paths,
		["D:\\SteamLibrary", LINUX_STEAM],
		"the library that lists the game comes first; the root is listed once"
	);
	assert!(list.libraries[0].lists_app && !list.libraries[1].lists_app);
}

#[test]
fn the_older_list_gives_plain_path_text_and_skips_the_counters() {
	let files = with_root(MemoryFiles::new(), LINUX_STEAM).with_text(
		&format!("{LINUX_STEAM}/steamapps/libraryfolders.vdf"),
		LIBRARIES_OLD,
	);
	let list = read_libraries(&files, Path::new(LINUX_STEAM), APP_ID);
	let paths: Vec<String> = list
		.libraries
		.iter()
		.map(|l| l.path.to_string_lossy().into_owned())
		.collect();
	assert_eq!(paths, [LINUX_STEAM, "D:\\SteamLibrary", "/mnt/games/steam"]);
}

#[test]
fn a_missing_or_broken_list_leaves_the_root_alone_and_says_why() {
	let files = with_root(MemoryFiles::new(), LINUX_STEAM);
	let missing = read_libraries(&files, Path::new(LINUX_STEAM), APP_ID);
	assert_eq!(missing.libraries.len(), 1);
	assert_eq!(missing.problem, Some(LibraryListProblem::Missing));
	let broken = files.with_text(
		&format!("{LINUX_STEAM}/steamapps/libraryfolders.vdf"),
		"\"libraryfolders\" {",
	);
	let list = read_libraries(&broken, Path::new(LINUX_STEAM), APP_ID);
	assert_eq!(list.libraries.len(), 1);
	assert_eq!(list.problem, Some(LibraryListProblem::Unreadable));
}

#[test]
fn a_second_library_is_searched_and_the_game_found_there() {
	let list = "\"libraryfolders\" { \"0\" { \"path\" \"/home/tester/.local/share/Steam\" } \"1\" { \"path\" \"/mnt/games/steam\" \"apps\" { \"108600\" \"1\" } } }";
	let files = with_root(MemoryFiles::new(), LINUX_STEAM)
		.with_text(&format!("{LINUX_STEAM}/steamapps/libraryfolders.vdf"), list)
		.with_folder("/mnt/games/steam/steamapps");
	let files = with_game(files, "/mnt/games/steam", RECORD_INSTALLED, false);
	let install = find_steam_install(&files, &environment(Os::Linux), APP_ID)
		.install
		.expect("found");
	assert_eq!(install.library, PathBuf::from("/mnt/games/steam"));
	assert_eq!(install.steam_root, PathBuf::from(LINUX_STEAM));
}

#[test]
fn two_libraries_with_one_record_each_pick_the_fully_installed_one() {
	let list = "\"libraryfolders\" { \"0\" { \"path\" \"/home/tester/.local/share/Steam\" } \"1\" { \"path\" \"/mnt/games/steam\" } }";
	let files = with_root(MemoryFiles::new(), LINUX_STEAM)
		.with_text(&format!("{LINUX_STEAM}/steamapps/libraryfolders.vdf"), list)
		.with_folder("/mnt/games/steam/steamapps");
	let files = with_game(files, LINUX_STEAM, RECORD_UPDATING, false);
	let files = with_game(files, "/mnt/games/steam", RECORD_INSTALLED, false);
	let install = find_steam_install(&files, &environment(Os::Linux), APP_ID)
		.install
		.expect("found");
	assert_eq!(
		install.library,
		PathBuf::from("/mnt/games/steam"),
		"the record whose state is 4 wins over the first"
	);
	assert_eq!(install.record.state_flags, Some(4));
}

#[test]
fn two_libraries_with_no_fully_installed_record_pick_the_first() {
	let list = "\"libraryfolders\" { \"0\" { \"path\" \"/home/tester/.local/share/Steam\" } \"1\" { \"path\" \"/mnt/games/steam\" } }";
	let files = with_root(MemoryFiles::new(), LINUX_STEAM)
		.with_text(&format!("{LINUX_STEAM}/steamapps/libraryfolders.vdf"), list)
		.with_folder("/mnt/games/steam/steamapps");
	let files = with_game(files, LINUX_STEAM, RECORD_UPDATING, false);
	let files = with_game(files, "/mnt/games/steam", RECORD_UPDATING, false);
	let install = find_steam_install(&files, &environment(Os::Linux), APP_ID)
		.install
		.expect("found");
	assert_eq!(install.library, PathBuf::from(LINUX_STEAM));
}

// ---- section 6.4: the app record ----

#[test]
fn the_record_gives_its_keys() {
	let record = AppRecord::parse(RECORD_INSTALLED, APP_ID).expect("parses");
	assert_eq!(record.install_dir, "ProjectZomboid");
	assert_eq!(record.build_id, FAKE_BUILD_ID);
	assert_eq!(record.state_flags, Some(4));
	assert_eq!(record.branch, "pre-release");
	assert_eq!(record.update_state(), UpdateState::Settled);
}

#[test]
fn a_record_with_no_beta_key_is_the_public_branch() {
	assert_eq!(
		AppRecord::parse(RECORD_PUBLIC, APP_ID)
			.expect("parses")
			.branch,
		""
	);
}

#[test]
fn a_record_with_missing_keys_still_reads_and_is_not_settled() {
	let record = AppRecord::parse(RECORD_MINIMAL, APP_ID).expect("installdir and appid are enough");
	assert_eq!(record.build_id, "");
	assert_eq!(record.state_flags, None);
	assert_eq!(record.update_state(), UpdateState::UpdatingOrRepairing);
}

#[test]
fn a_record_of_another_app_or_without_its_table_is_refused() {
	assert_eq!(
		AppRecord::parse(RECORD_OTHER_APP, APP_ID),
		Err(RecordProblem::WrongApp)
	);
	assert_eq!(
		AppRecord::parse("\"Other\" { }", APP_ID),
		Err(RecordProblem::NoAppState)
	);
	assert!(matches!(
		AppRecord::parse("\"AppState\" {", APP_ID),
		Err(RecordProblem::NotReadable(_))
	));
}

#[test]
fn state_flags_other_than_four_is_updating_and_a_wanted_build_is_an_update_pending() {
	let updating = AppRecord::parse(RECORD_UPDATING, APP_ID).expect("parses");
	assert_eq!(updating.update_state(), UpdateState::UpdatingOrRepairing);
	let pending = AppRecord::parse(RECORD_PENDING, APP_ID).expect("parses");
	assert_eq!(pending.update_state(), UpdateState::UpdatePending);
}

#[test]
fn a_bad_record_is_a_problem_and_the_search_goes_on() {
	let files = with_game(
		with_root(MemoryFiles::new(), LINUX_STEAM),
		LINUX_STEAM,
		RECORD_OTHER_APP,
		false,
	);
	let search = find_steam_install(&files, &environment(Os::Linux), APP_ID);
	assert!(search.install.is_none());
	assert!(matches!(
		record_problems(&search).as_slice(),
		[SearchProblem::Record {
			problem: RecordProblem::WrongApp,
			..
		}]
	));
}

#[test]
fn the_install_is_one_level_down_on_linux_and_in_the_named_folder_elsewhere() {
	let nested = with_game(
		with_root(MemoryFiles::new(), LINUX_STEAM),
		LINUX_STEAM,
		RECORD_INSTALLED,
		true,
	);
	let found = find_steam_install(&nested, &environment(Os::Linux), APP_ID)
		.install
		.expect("found");
	assert_eq!(found.folder, install_folder(LINUX_STEAM, true));
	let flat = with_game(
		with_root(MemoryFiles::new(), LINUX_STEAM),
		LINUX_STEAM,
		RECORD_INSTALLED,
		false,
	);
	let found = find_steam_install(&flat, &environment(Os::Linux), APP_ID)
		.install
		.expect("found");
	assert_eq!(found.folder, install_folder(LINUX_STEAM, false));
}

#[test]
fn a_record_whose_folder_is_gone_is_found_and_then_missing() {
	let files = with_root(MemoryFiles::new(), LINUX_STEAM).with_text(
		&format!("{LINUX_STEAM}/steamapps/appmanifest_108600.acf"),
		RECORD_INSTALLED,
	);
	let search = find_steam_install(&files, &environment(Os::Linux), APP_ID);
	let install = search.install.clone().expect("the record is found");
	assert!(matches!(
		record_problems(&search).as_slice(),
		[SearchProblem::FolderNotAnInstall { .. }]
	));
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let verification = verify_steam_folder(&context, &install.folder, &install.record, None);
	assert_eq!(verification.verdict, Verdict::Missing);
	assert_eq!(verification.notes, [Note::NoJar, Note::NoMedia]);
}

// ---- section 6.5: the checks ----

/// The problems of the record and the folder, leaving out the missing list of libraries that a small fixture has.
fn record_problems(search: &pz_install_finder::InstallSearch) -> Vec<SearchProblem> {
	let not_the_list =
		|problem: &&SearchProblem| !matches!(problem, SearchProblem::LibraryList { .. });
	search
		.problems
		.iter()
		.filter(not_the_list)
		.cloned()
		.collect()
}

fn found_install(files: &MemoryFiles) -> pz_install_finder::SteamInstall {
	find_steam_install(files, &environment(Os::Linux), APP_ID)
		.install
		.expect("found")
}

fn steam_files(record: &str) -> MemoryFiles {
	with_game(
		with_root(MemoryFiles::new(), LINUX_STEAM),
		LINUX_STEAM,
		record,
		true,
	)
}

#[test]
fn the_pins_build_id_and_jar_size_decide_without_a_hash() {
	let record = RECORD_INSTALLED.replace(FAKE_BUILD_ID, PINNED.build_id);
	let files = steam_files(&record);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let verification = verify_steam_folder(&context, &install.folder, &install.record, None);
	assert_eq!(verification.verdict, Verdict::Pinned);
	assert_eq!(verification.version, PINNED.version);
	assert_eq!(verification.build_id, PINNED.build_id);
	assert_eq!(verification.branch, "pre-release");
	assert_eq!(files.hashes_made(), 0, "the fast path does not hash");
}

#[test]
fn an_unknown_build_is_unknown_with_its_build_id_and_branch() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(OTHER_JAR_SHA256), &table);
	let verification = verify_steam_folder(&context, &install.folder, &install.record, None);
	assert_eq!(verification.verdict, Verdict::Unknown);
	assert_eq!(verification.version, "unknown");
	assert_eq!(verification.build_id, FAKE_BUILD_ID);
	assert_eq!(verification.branch, "pre-release");
	assert!(verification.notes.is_empty());
	assert_eq!(files.hashes_made(), 1);
	assert_eq!(verification.jar.expect("jar facts").sha256, Some(sha));
}

#[test]
fn the_pinned_jar_under_another_build_id_is_not_pinned() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let pin = fake_jar_pin(&sha);
	let table = SupportTable::pinned_only(&pin);
	let verification = verify_steam_folder(
		&pinned_only_context(&files, pin, &table),
		&install.folder,
		&install.record,
		None,
	);
	assert_eq!(verification.verdict, Verdict::Unknown);
	assert_eq!(verification.notes, [Note::JarIsPinnedOtherFilesChanged]);
}

#[test]
fn a_build_id_in_the_table_gives_its_class_and_version() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	for (class, verdict) in [
		(SupportClass::Supported, Verdict::Supported),
		(SupportClass::Partly, Verdict::Partly),
		(SupportClass::Unsupported, Verdict::Unsupported),
	] {
		let table = SupportTable::new(vec![SupportRow {
			version: "42.99".to_string(),
			build_ids: vec![FAKE_BUILD_ID.to_string()],
			jar_sha256: Vec::new(),
			class,
		}]);
		let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
		let verification = verify_steam_folder(&context, &install.folder, &install.record, None);
		assert_eq!(verification.verdict, verdict);
		assert_eq!(verification.version, "42.99");
	}
}

#[test]
fn an_updating_game_is_deferred_not_failed_and_nothing_is_hashed() {
	let files = steam_files(RECORD_UPDATING);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let verification = verify_steam_folder(
		&pinned_only_context(&files, fake_jar_pin(&sha), &table),
		&install.folder,
		&install.record,
		None,
	);
	assert_eq!(verification.verdict, Verdict::Deferred);
	assert_eq!(verification.update, UpdateState::UpdatingOrRepairing);
	assert_eq!(files.hashes_made(), 0);
}

#[test]
fn a_pending_update_still_gets_a_verdict_and_says_so() {
	let files = steam_files(RECORD_PENDING);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(OTHER_JAR_SHA256));
	let verification = verify_steam_folder(
		&pinned_only_context(&files, fake_jar_pin(&sha), &table),
		&install.folder,
		&install.record,
		None,
	);
	assert_eq!(verification.update, UpdateState::UpdatePending);
	assert_eq!(verification.verdict, Verdict::Unknown);
}

#[test]
fn a_stored_hash_is_reused_while_size_and_time_match() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let known = pz_install_finder::KnownJar {
		size_bytes: FAKE_JAR.len() as u64,
		modified_secs: 5000,
		sha256: sha.clone(),
	};
	verify_steam_folder(&context, &install.folder, &install.record, Some(&known));
	assert_eq!(files.hashes_made(), 0);
	let stale = pz_install_finder::KnownJar {
		modified_secs: 1,
		..known
	};
	verify_steam_folder(&context, &install.folder, &install.record, Some(&stale));
	assert_eq!(files.hashes_made(), 1);
}

// ---- the manual pointer: the jar hash path on a small fake jar with an injected pin ----

fn manual_files() -> MemoryFiles {
	MemoryFiles::new()
		.with_file("/games/pz/projectzomboid.jar", FAKE_JAR, 7000)
		.with_folder("/games/pz/media")
}

#[test]
fn a_manual_folder_with_the_pinned_jar_is_pinned_by_its_hash() {
	let files = manual_files();
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let verification = verify_manual_folder(&context, Path::new("/games/pz"), None);
	assert_eq!(verification.verdict, Verdict::Pinned);
	assert_eq!(verification.build_id, "");
	assert!(verification.notes.is_empty());
	assert_eq!(files.hashes_made(), 1);
}

#[test]
fn a_manual_folder_with_another_jar_is_unknown_found_by_hand() {
	let files = manual_files();
	let table = SupportTable::pinned_only(&fake_jar_pin(OTHER_JAR_SHA256));
	let context = pinned_only_context(&files, fake_jar_pin(OTHER_JAR_SHA256), &table);
	let verification = verify_manual_folder(&context, Path::new("/games/pz"), None);
	assert_eq!(verification.verdict, Verdict::Unknown);
	assert_eq!(verification.notes, [Note::FoundByHand]);
}

#[test]
fn a_manual_folder_is_looked_up_by_its_jar_hash_in_the_table() {
	let files = manual_files();
	let sha = fake_jar_sha256();
	let table = SupportTable::new(vec![SupportRow {
		version: "42.30".to_string(),
		build_ids: Vec::new(),
		jar_sha256: vec![sha.clone()],
		class: SupportClass::Partly,
	}]);
	let context = pinned_only_context(&files, fake_jar_pin(OTHER_JAR_SHA256), &table);
	let verification = verify_manual_folder(&context, Path::new("/games/pz"), None);
	assert_eq!(verification.verdict, Verdict::Partly);
	assert_eq!(verification.version, "42.30");
}

#[test]
fn a_folder_without_the_jar_or_media_is_missing() {
	let files = MemoryFiles::new()
		.with_folder("/games/empty")
		.with_folder("/games/half/media");
	let table = SupportTable::default();
	let context = pinned_only_context(&files, PINNED, &table);
	let empty = verify_manual_folder(&context, Path::new("/games/empty"), None);
	assert_eq!(
		(empty.verdict, empty.notes),
		(Verdict::Missing, vec![Note::NoJar, Note::NoMedia])
	);
	let half = verify_manual_folder(&context, Path::new("/games/half"), None);
	assert_eq!(
		(half.verdict, half.notes),
		(Verdict::Missing, vec![Note::NoJar])
	);
}

// ---- section 6.6: the cheap restart check ----

fn stored_from(verification: &pz_install_finder::Verification) -> StoredRecord {
	let jar = verification.jar.clone().expect("jar facts");
	StoredRecord {
		build_id: verification.build_id.clone(),
		jar_size: jar.size_bytes,
		jar_mtime_secs: jar.modified_secs,
		jar_sha256: jar.sha256.expect("hashed"),
		version: verification.version.clone(),
		verdict: verification.verdict,
	}
}

#[test]
fn an_unchanged_install_is_one_record_read_and_one_stat_with_no_hash() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(OTHER_JAR_SHA256));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let first = verify_steam_folder(&context, &install.folder, &install.record, None);
	let stored = stored_from(&first);
	let hashes_before = files.hashes_made();
	let outcome = restart_check(&context, &install.folder, Some(&install.library), &stored);
	assert_eq!(
		outcome,
		RestartCheck::Unchanged {
			verdict: Verdict::Unknown,
			version: "unknown".to_string()
		}
	);
	assert_eq!(files.hashes_made(), hashes_before, "no rehash");
}

#[test]
fn a_new_build_id_runs_the_checks_again_and_hashes_once() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(OTHER_JAR_SHA256));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let mut stored = stored_from(&verify_steam_folder(
		&context,
		&install.folder,
		&install.record,
		None,
	));
	stored.build_id = "25000000".to_string();
	stored.jar_sha256 = "stale".to_string();
	let hashes_before = files.hashes_made();
	let RestartCheck::Changed { changes, fresh } =
		restart_check(&context, &install.folder, Some(&install.library), &stored)
	else {
		panic!("a changed build id must be noticed");
	};
	assert_eq!(
		changes,
		[Change::BuildId {
			stored: "25000000".to_string(),
			now: FAKE_BUILD_ID.to_string()
		}]
	);
	assert_eq!(fresh.build_id, FAKE_BUILD_ID);
	assert_eq!(
		files.hashes_made(),
		hashes_before,
		"size and time match the stored jar, so its stored hash is reused"
	);
}

#[test]
fn a_changed_jar_is_rehashed_and_the_changes_are_named() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(OTHER_JAR_SHA256));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let mut stored = stored_from(&verify_steam_folder(
		&context,
		&install.folder,
		&install.record,
		None,
	));
	stored.jar_size += 1;
	stored.jar_mtime_secs += 1;
	let hashes_before = files.hashes_made();
	let RestartCheck::Changed { changes, .. } =
		restart_check(&context, &install.folder, Some(&install.library), &stored)
	else {
		panic!("a changed jar must be noticed");
	};
	assert_eq!(changes, [Change::JarSize, Change::JarModified]);
	assert_eq!(files.hashes_made(), hashes_before + 1);
}

#[test]
fn an_updating_game_or_a_vanished_record_is_a_change() {
	let files = steam_files(RECORD_INSTALLED);
	let install = found_install(&files);
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let stored = stored_from(&verify_steam_folder(
		&context,
		&install.folder,
		&install.record,
		None,
	));
	let updating = steam_files(RECORD_UPDATING);
	let updating_context = pinned_only_context(&updating, fake_jar_pin(&sha), &table);
	let RestartCheck::Changed { changes, fresh } = restart_check(
		&updating_context,
		&install.folder,
		Some(&install.library),
		&stored,
	) else {
		panic!("updating is a change");
	};
	assert_eq!(changes, [Change::UpdateInProgress]);
	assert_eq!(fresh.verdict, Verdict::Deferred);
	let no_record = MemoryFiles::new()
		.with_file(
			&format!("{}/projectzomboid.jar", install.folder.display()),
			FAKE_JAR,
			5000,
		)
		.with_folder(&format!("{}/media", install.folder.display()));
	let gone_context = pinned_only_context(&no_record, fake_jar_pin(&sha), &table);
	let RestartCheck::Changed { changes, .. } = restart_check(
		&gone_context,
		&install.folder,
		Some(&install.library),
		&stored,
	) else {
		panic!("a missing record is a change");
	};
	assert_eq!(changes, [Change::RecordUnreadable]);
}

#[test]
fn a_manual_pointer_has_no_record_and_is_checked_by_size_and_time_only() {
	let files = manual_files();
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&files, fake_jar_pin(&sha), &table);
	let stored = stored_from(&verify_manual_folder(
		&context,
		Path::new("/games/pz"),
		None,
	));
	let hashes_before = files.hashes_made();
	let outcome = restart_check(&context, Path::new("/games/pz"), None, &stored);
	assert!(matches!(
		outcome,
		RestartCheck::Unchanged {
			verdict: Verdict::Pinned,
			..
		}
	));
	assert_eq!(files.hashes_made(), hashes_before);
	let gone = MemoryFiles::new().with_folder("/games/pz/media");
	let gone_context = pinned_only_context(&gone, fake_jar_pin(&sha), &table);
	let RestartCheck::Changed { changes, fresh } =
		restart_check(&gone_context, Path::new("/games/pz"), None, &stored)
	else {
		panic!("a missing jar is a change");
	};
	assert_eq!(changes, [Change::JarMissing]);
	assert_eq!(fresh.verdict, Verdict::Missing);
}

// ---- the real disk: links, a real jar, the pin table ----

fn scratch_folder(name: &str) -> PathBuf {
	let folder =
		std::env::temp_dir().join(format!("pz-install-finder-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

#[cfg(unix)]
#[test]
fn on_a_real_disk_a_symlink_and_its_target_count_once_and_the_jar_is_hashed() {
	let scratch = scratch_folder("disk");
	let steam = scratch.join(".local/share/Steam");
	std::fs::create_dir_all(steam.join("steamapps/common/ProjectZomboid/projectzomboid/media"))
		.expect("tree");
	std::fs::write(
		steam.join("steamapps/appmanifest_108600.acf"),
		RECORD_INSTALLED,
	)
	.expect("record");
	let jar = steam.join("steamapps/common/ProjectZomboid/projectzomboid/projectzomboid.jar");
	std::fs::write(&jar, FAKE_JAR).expect("jar");
	std::fs::create_dir_all(scratch.join(".steam")).expect("folder");
	std::os::unix::fs::symlink(&steam, scratch.join(".steam/steam")).expect("link");
	std::os::unix::fs::symlink(&steam, scratch.join(".steam/root")).expect("link");
	let environment = Environment {
		os: Os::Linux,
		home: Some(scratch.clone()),
		registry: RegistryValues::default(),
	};
	let search = find_steam_install(&DiskFiles, &environment, APP_ID);
	assert_eq!(search.steam_roots.len(), 1);
	let install = search.install.expect("found");
	let sha = fake_jar_sha256();
	let table = SupportTable::pinned_only(&fake_jar_pin(&sha));
	let context = pinned_only_context(&DiskFiles, fake_jar_pin(&sha), &table);
	let verification = verify_steam_folder(&context, &install.folder, &install.record, None);
	assert_eq!(
		verification.verdict,
		Verdict::Unknown,
		"the build id is not in the table"
	);
	assert_eq!(verification.jar.expect("jar").sha256, Some(sha.clone()));
	let manual = verify_manual_folder(&context, &install.folder, None);
	assert_eq!(manual.verdict, Verdict::Pinned);
	assert!(DiskFiles.real_path(&scratch.join(".steam/steam")).is_some());
	let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn the_working_folder_rule_needs_the_jar_and_media() {
	let scratch = scratch_folder("structure");
	assert!(!pz_install_finder::check_structure(&DiskFiles, &scratch).is_complete());
	std::fs::create_dir_all(scratch.join("media")).expect("media");
	assert!(!pz_install_finder::check_structure(&DiskFiles, &scratch).is_complete());
	std::fs::write(scratch.join("projectzomboid.jar"), b"").expect("jar");
	assert!(pz_install_finder::check_structure(&DiskFiles, &scratch).is_complete());
	let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn the_pin_table_equals_research_lock_json() {
	let lock = std::fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../research-lock.json"),
	)
	.expect("research-lock.json");
	assert!(lock.contains(&format!("\"steam_build_id\": \"{}\"", PINNED.build_id)));
	assert!(lock.contains(&format!(
		"\"game_version_constant\": \"{}\"",
		PINNED.version
	)));
	assert!(lock.contains(&format!("\"sha256\": \"{}\"", PINNED.jar_sha256)));
	assert!(lock.contains(&format!("\"size_bytes\": {}", PINNED.jar_size)));
	assert!(lock.contains(&format!("\"steam_app_id\": {}", PINNED.app_id)));
	assert_eq!(PINNED.app_id, APP_ID);
}

// ---- section 6.1: nothing launches Steam, starts a program or writes ----

#[test]
fn the_source_never_launches_steam_starts_a_program_or_writes_a_file() {
	let source_folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
	let forbidden = [
		"steam://",
		"applaunch",
		"std::process",
		"process::Command",
		"Command::new",
		"fs::write",
		"File::create",
		"OpenOptions",
		"create_dir",
		"remove_file",
		"remove_dir",
		"fs::rename",
		"fs::copy",
	];
	let mut checked = 0;
	for entry in std::fs::read_dir(&source_folder).expect("the source folder") {
		let path = entry.expect("an entry").path();
		let text = std::fs::read_to_string(&path).expect("a source file");
		for word in forbidden {
			assert!(!text.contains(word), "{} contains {word}", path.display());
		}
		checked += 1;
	}
	assert!(
		checked >= 15,
		"the test looked at the source files ({checked})"
	);
}
