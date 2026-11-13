//! A call site asks the filter once per generation, not once per message.

#![cfg(not(feature = "log-off"))]

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pz_log::{
	CallSite, Level, Logger, NativeMode, SourceFilter, advance_generation, categories, install,
};
use support::*;

/// A filter that counts how often it is asked and which sites it let through.
#[derive(Debug)]
struct CountingFilter {
	asked: Arc<AtomicUsize>,
	allow_lines_from: u32,
}

impl SourceFilter for CountingFilter {
	fn allows(&self, site: &CallSite) -> bool {
		self.asked.fetch_add(1, Ordering::Relaxed);
		site.source().line >= self.allow_lines_from
	}
}

fn site_one() {
	pz_log::info!(categories::NAV_PATH, "one");
}

fn site_two() {
	pz_log::info!(categories::NAV_PATH, "two");
}

#[test]
fn one_answer_per_site_and_generation() {
	let _turn = serial();
	let dir = scratch("cache");
	let mut config = config(pz_log::Role::Client, dir.clone());
	config.native.mode = NativeMode::Text;
	config.native.level = Level::Trace;
	let logger = install(Logger::start(config).unwrap());

	let asked = Arc::new(AtomicUsize::new(0));
	logger.set_native_filter(Box::new(CountingFilter {
		asked: asked.clone(),
		allow_lines_from: 0,
	}));

	for _ in 0..1000 {
		site_one();
		site_two();
	}
	assert_eq!(
		asked.load(Ordering::Relaxed),
		2,
		"two sites, one question each, not one per message"
	);

	// a change of the filter starts a new generation: each site asks again exactly once
	logger.set_native_filter(Box::new(CountingFilter {
		asked: asked.clone(),
		allow_lines_from: u32::MAX,
	}));
	asked.store(0, Ordering::Relaxed);
	for _ in 0..1000 {
		site_one();
		site_two();
	}
	assert_eq!(asked.load(Ordering::Relaxed), 2);

	// the new answer is in force: nothing is written after the header and the first 2000 lines
	let text = read(logger.native().path().unwrap());
	assert_eq!(text.lines().filter(|l| l.starts_with('[')).count(), 2000);

	// an advance with nothing changed costs one more question per site, and no more
	asked.store(0, Ordering::Relaxed);
	advance_generation();
	for _ in 0..10 {
		site_one();
		site_two();
	}
	assert_eq!(asked.load(Ordering::Relaxed), 2);
}
