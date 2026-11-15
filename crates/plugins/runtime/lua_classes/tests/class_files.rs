//! The layout rule of the class crate: one file per class, in folders after the package of the class, every file listed in the registry.
//!
//! The base class folder (`src/versions/<BASE_FOLDER>`, named after the pinned build) and `registry::CLASS_FILES` must agree: each listed class has
//! exactly the file its long name gives (`zombie.characters.IsoPlayer` is `zombie/characters/IsoPlayer.rs`, a nested class `Outer$Inner` is `Outer_Inner.rs`), every file
//! of the folder is listed, and a file declares one class (one `LONG_NAME`, one `build`). The long name a file declares is the one
//! its description carries when it is built.

mod sim_lua;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua_classes::registry::{CLASS_FILES, GLOBALS_FILES, all_classes};
use pz_lua_classes::sim_api::Host;
use pz_lua_classes::versions::BASE_FOLDER;
use sim_lua::Inputs;

const GLOBALS_FOLDER: &str = "globals";

fn class_root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("versions").join(BASE_FOLDER)
}

/// The file a class lives in, relative to the class root.
fn file_of(long_name: &str) -> String {
	long_name.replace('$', "_").replace('.', "/") + ".rs"
}

/// Every `.rs` file below `dir` that is not a `mod.rs`, relative to the class root, with `/` separators.
fn class_files_below(
	dir: &Path,
	root: &Path,
	found: &mut BTreeSet<String>,
) {
	for entry in fs::read_dir(dir).expect("the class folder reads") {
		let path = entry.expect("an entry reads").path();
		if path.is_dir() {
			class_files_below(&path, root, found);
		} else if path.extension().is_some_and(|e| e == "rs")
			&& path.file_name().is_some_and(|n| n != "mod.rs")
		{
			let relative = path.strip_prefix(root).expect("below the root");
			found.insert(relative.to_string_lossy().replace('\\', "/"));
		}
	}
}

#[test]
fn the_class_folder_and_the_registry_list_the_same_files() {
	let root = class_root();
	let mut on_disk = BTreeSet::new();
	class_files_below(&root, &root, &mut on_disk);
	let mut listed: BTreeSet<String> = CLASS_FILES.iter().map(|f| file_of(f.long_name)).collect();
	assert_eq!(listed.len(), CLASS_FILES.len(), "two registry entries name one file");
	for holder in GLOBALS_FILES {
		listed.insert(format!("{GLOBALS_FOLDER}/{}.rs", holder.name));
	}
	let unlisted: Vec<_> = on_disk.difference(&listed).collect();
	let missing: Vec<_> = listed.difference(&on_disk).collect();
	assert!(
		unlisted.is_empty(),
		"files of the class folder that the registry does not list: {unlisted:?}"
	);
	assert!(missing.is_empty(), "registry entries without their file: {missing:?}");
}

#[test]
fn a_class_file_declares_one_class() {
	let root = class_root();
	let mut on_disk = BTreeSet::new();
	class_files_below(&root, &root, &mut on_disk);
	for relative in on_disk.iter().filter(|f| !f.starts_with(GLOBALS_FOLDER)) {
		let text = fs::read_to_string(root.join(relative)).expect("a class file reads");
		let declared: Vec<_> =
			text.lines().filter(|l| l.starts_with("pub const LONG_NAME")).collect();
		let builders = text.lines().filter(|l| l.starts_with("pub fn build(")).count();
		assert_eq!(declared.len(), 1, "{relative} declares {} long names", declared.len());
		assert_eq!(builders, 1, "{relative} has {builders} build functions");
		let long_name = declared[0].split('"').nth(1).expect("the long name is quoted");
		assert_eq!(file_of(long_name), *relative, "{relative} declares {long_name}");
	}
}

#[test]
fn a_built_class_carries_the_long_name_its_file_declares() {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let host = Host::new(world, Inputs::without_items().sim_inputs((0, 0)));
	let built = all_classes(&host);
	assert_eq!(built.len(), CLASS_FILES.len());
	for (file, class) in CLASS_FILES.iter().zip(&built) {
		assert_eq!(class.long_name, file.long_name, "the class of {}", file_of(file.long_name));
	}
}
