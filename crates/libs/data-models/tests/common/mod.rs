#![allow(dead_code)] // each test file uses some of the helpers

//! Helpers for the tests that read the stock install: they skip with a message when `.local` or the install is missing.

use std::path::{Path, PathBuf};

use pz_data_models::XFile;
use pz_data_models::x_text::{read_clip_file, read_model_file};

/// The `media` folder of the install named in `.local/config.toml`, or `None` (with a message) when it is not there.
pub fn media_folder() -> Option<PathBuf> {
	let media = match pz_core::local_config::oracle_install() {
		Ok(install) => install.join("media"),
		Err(reason) => {
			eprintln!("skipped: no install configured ({reason})");
			return None;
		}
	};
	if !media.join("anims_X").is_dir() {
		eprintln!("skipped: {} has no anims_X folder", media.display());
		return None;
	}
	Some(media)
}

/// A stock file by its path below `media` (the extension is tried in both cases).
pub fn stock_file(media: &Path, relative_without_extension: &str, folder: &str) -> Vec<u8> {
	for extension in ["x", "X"] {
		let path = media
			.join(folder)
			.join(format!("{relative_without_extension}.{extension}"));
		if let Ok(bytes) = std::fs::read(&path) {
			return bytes;
		}
	}
	panic!("{relative_without_extension} is not in {folder}");
}

/// A stock clip file read.
pub fn stock_clip_file(media: &Path, relative_without_extension: &str) -> XFile {
	read_clip_file(&stock_file(media, relative_without_extension, "anims_X"))
		.expect("a stock clip file reads")
}

/// A stock model file read.
pub fn stock_model_file(media: &Path, relative_without_extension: &str) -> XFile {
	read_model_file(&stock_file(media, relative_without_extension, "models_X"))
		.expect("a stock model file reads")
}

/// How many threads the whole-install tests use.
pub fn threads() -> usize {
	std::thread::available_parallelism().map_or(4, |n| n.get())
}
