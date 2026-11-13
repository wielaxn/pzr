//! The native sink: a text or JSON-lines file of our own under the cache folder.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use super::event::NativeEvent;
use super::filter::{LevelFilter, SourceFilter};
use super::json_line::{json_header, json_line};
use super::text_line::{text_header, text_line};
use crate::call_site::CallSite;
use crate::clock::Clock;
use crate::compat::LimitedFile;
use crate::config::{NativeConfig, NativeMode, SourceDetail};
use crate::identity::Identity;

/// The folder of the native files, under the cache folder.
const NATIVE_FOLDER: &str = "pzr-logs";
/// The native files are never emptied.
const NO_LIMIT: u64 = u64::MAX;

/// Writes the native set in one file. Off (`NativeMode::Off`) it has no file and wants nothing.
#[derive(Debug)]
pub struct NativeSink {
	mode: NativeMode,
	detail: SourceDetail,
	filter: RwLock<Box<dyn SourceFilter>>,
	file: Option<Mutex<LimitedFile>>,
	path: Option<PathBuf>,
	write_errors: AtomicU64,
}

impl NativeSink {
	/// Opens `<cache>/pzr-logs/<stamp>_native.txt` (or `.jsonl`) and writes its header; with the mode off, opens nothing.
	pub fn open(
		config: &NativeConfig,
		cache_dir: &Path,
		identity: &Identity,
		clock: &Arc<dyn Clock>,
	) -> io::Result<NativeSink> {
		let filter: Box<dyn SourceFilter> = Box::new(LevelFilter(config.level));
		let mut sink = NativeSink {
			mode: config.mode,
			detail: config.source_detail,
			filter: RwLock::new(filter),
			file: None,
			path: None,
			write_errors: AtomicU64::new(0),
		};
		if config.mode != NativeMode::Off {
			sink.open_file(cache_dir, identity, clock)?;
		}
		Ok(sink)
	}

	fn open_file(
		&mut self,
		cache_dir: &Path,
		identity: &Identity,
		clock: &Arc<dyn Clock>,
	) -> io::Result<()> {
		let dir = cache_dir.join(NATIVE_FOLDER);
		std::fs::create_dir_all(&dir)?;
		let now = clock.now();
		let extension = if self.mode == NativeMode::Json {
			"jsonl"
		} else {
			"txt"
		};
		let path = dir.join(format!(
			"{}_native.{extension}",
			now.file_stamp_with_seconds()
		));
		let mut file = LimitedFile::create(&path, NO_LIMIT, false)?;
		let started = now.banner_date();
		match self.mode {
			NativeMode::Json => file.write_line(&json_header(identity, &started))?,
			_ => text_header(identity, &started)
				.iter()
				.try_for_each(|line| file.write_line(line))?,
		}
		self.file = Some(Mutex::new(file));
		self.path = Some(path);
		Ok(())
	}

	/// The file written, when the set is on.
	pub fn path(&self) -> Option<&Path> {
		self.path.as_deref()
	}

	/// The mode the set runs in.
	pub fn mode(&self) -> NativeMode {
		self.mode
	}

	/// Replaces the filter. The caller advances the generation (`Logger` does).
	pub fn set_filter(&self, filter: Box<dyn SourceFilter>) {
		*self.filter.write().unwrap_or_else(|e| e.into_inner()) = filter;
	}

	/// True when the set is on and its filter lets this site through. Called once per site and generation.
	pub fn wants(&self, site: &CallSite) -> bool {
		self.mode != NativeMode::Off
			&& self
				.filter
				.read()
				.unwrap_or_else(|e| e.into_inner())
				.allows(site)
	}

	/// Writes the event as a text line or a JSON line, by mode.
	pub fn write(&self, event: &NativeEvent<'_>) {
		let Some(file) = &self.file else { return };
		let line = match self.mode {
			NativeMode::Json => json_line(event),
			_ => text_line(event, self.detail),
		};
		let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
		if file.write_line(&line).is_err() {
			self.write_errors.fetch_add(1, Ordering::Relaxed);
		}
	}

	/// How many writes failed.
	pub fn write_errors(&self) -> u64 {
		self.write_errors.load(Ordering::Relaxed)
	}
}
