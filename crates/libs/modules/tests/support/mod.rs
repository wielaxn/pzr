// Each test file uses a part of this helper; the rest is unused in that file.
#![allow(dead_code)]

//! Fixture data folders for the loader tests: a scratch folder with `modules/<namespace>/` folders made from text.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use pz_modules::{Discovery, Session, SessionInputs, discover};

pub struct DataFolder {
	pub root: PathBuf,
}

impl DataFolder {
	pub fn new(name: &str) -> DataFolder {
		static CALLS: AtomicUsize = AtomicUsize::new(0);
		let call = CALLS.fetch_add(1, Ordering::Relaxed);
		let root =
			std::env::temp_dir().join(format!("pz-modules-{name}-{}-{call}", std::process::id()));
		let _ = std::fs::remove_dir_all(&root);
		std::fs::create_dir_all(root.join("modules")).unwrap();
		DataFolder { root }
	}

	pub fn modules_dir(&self) -> PathBuf {
		self.root.join("modules")
	}

	/// Writes `modules/<namespace>/module.toml` with the standard header and `body` after it, and the given files.
	pub fn module(&self, namespace: &str, body: &str, files: &[(&str, &str)]) -> &DataFolder {
		let header = format!(
			"namespace = \"{namespace}\"\nname = \"{namespace}\"\nversion = \"1.0.0\"\napi = 1\n"
		);
		self.write(
			&format!("modules/{namespace}/module.toml"),
			&format!("{header}{body}"),
		);
		for (path, text) in files {
			self.write(&format!("modules/{namespace}/{path}"), text);
		}
		self
	}

	/// The shim of the vanilla game.
	pub fn shim(&self) -> &DataFolder {
		self.write(
			"modules/vanilla/module.toml",
			"namespace = \"vanilla\"\nname = \"Project Zomboid\"\nversion = \"1\"\napi = 1\nkind = \"vanilla-shim\"\n",
		);
		self
	}

	pub fn write(&self, relative: &str, text: &str) {
		let path = self.root.join(relative);
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, text).unwrap();
	}

	pub fn discovery(&self) -> Discovery {
		discover(&self.modules_dir())
	}

	pub fn session(&self, inputs: &SessionInputs) -> Session {
		Session::build(&self.discovery(), inputs)
	}

	/// Every file below the root with its bytes, to show that a run wrote nothing.
	pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
		let mut files = BTreeMap::new();
		collect(&self.root, &self.root, &mut files);
		files
	}
}

fn collect(root: &Path, folder: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
	for entry in std::fs::read_dir(folder).unwrap().flatten() {
		let path = entry.path();
		if path.is_dir() {
			collect(root, &path, files);
		} else {
			let relative = path
				.strip_prefix(root)
				.unwrap()
				.to_string_lossy()
				.into_owned();
			files.insert(relative, std::fs::read(&path).unwrap());
		}
	}
}

/// Inputs with these modules enabled in this order.
pub fn enabled(list: &[&str]) -> SessionInputs {
	let mut inputs = SessionInputs::default();
	inputs.settings.enabled = list.iter().map(|s| (*s).to_owned()).collect();
	inputs
}
