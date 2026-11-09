//! Finding and reading the model files of an install: a sorted file list below a folder, and a parallel read-and-decode of many files.
//!
//! The readers themselves take bytes; this is the thin layer that the tests, the survey and the asset loading share.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Every file below `root` whose extension is one of `extensions` (compared ignoring case, without the dot), sorted by path so that
/// loading order is repeatable.
pub fn files_below(root: &Path, extensions: &[&str]) -> io::Result<Vec<PathBuf>> {
	let mut found = Vec::new();
	collect(root, extensions, &mut found)?;
	found.sort();
	Ok(found)
}

fn collect(folder: &Path, extensions: &[&str], found: &mut Vec<PathBuf>) -> io::Result<()> {
	for entry in std::fs::read_dir(folder)? {
		let path = entry?.path();
		if path.is_dir() {
			collect(&path, extensions, found)?;
		} else if has_extension(&path, extensions) {
			found.push(path);
		}
	}
	Ok(())
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
	path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
		extensions
			.iter()
			.any(|wanted| wanted.eq_ignore_ascii_case(e))
	})
}

/// Reads every file and runs `decode` on its bytes on `threads` threads; the results are in the order of `paths`. A file that cannot be
/// read gives the I/O error in place of a result.
pub fn decode_files<T: Send>(
	paths: &[PathBuf],
	threads: usize,
	decode: impl Fn(&Path, &[u8]) -> T + Sync,
) -> Vec<io::Result<T>> {
	let next = AtomicUsize::new(0);
	let mut slots: Vec<Option<io::Result<T>>> = (0..paths.len()).map(|_| None).collect();
	let results = std::sync::Mutex::new(&mut slots);
	std::thread::scope(|scope| {
		for _ in 0..threads.max(1) {
			scope.spawn(|| {
				loop {
					let index = next.fetch_add(1, Ordering::Relaxed);
					let Some(path) = paths.get(index) else {
						return;
					};
					let outcome = std::fs::read(path).map(|bytes| decode(path, &bytes));
					results.lock().expect("a decoding thread panicked")[index] = Some(outcome);
				}
			});
		}
	});
	slots
		.into_iter()
		.map(|slot| slot.expect("every slot is filled"))
		.collect()
}
