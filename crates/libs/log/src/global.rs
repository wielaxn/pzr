//! The installed logger: the one process-wide slot the macros reach. A process installs one logger at start; tests swap it.

use std::fmt;
use std::sync::{Arc, RwLock};

use crate::call_site::CallSite;
use crate::generation;
use crate::logger::Logger;
use crate::set_mask::SetMask;

static LOGGER: RwLock<Option<Arc<Logger>>> = RwLock::new(None);

/// Installs the logger every call site writes through, replacing a previous one, and starts a new generation so that every site asks
/// again. Returns the logger so the caller can keep a handle for its settings.
pub fn install(logger: Logger) -> Arc<Logger> {
	let logger = Arc::new(logger);
	*LOGGER.write().unwrap_or_else(|e| e.into_inner()) = Some(logger.clone());
	generation::advance();
	logger
}

/// Removes the logger: every call site is off.
pub fn uninstall() {
	*LOGGER.write().unwrap_or_else(|e| e.into_inner()) = None;
	generation::advance();
}

/// The installed logger, if any.
pub fn installed() -> Option<Arc<Logger>> {
	LOGGER.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The answer a call site caches: which outputs of the installed logger want it. Nothing installed means none.
pub(crate) fn decide(site: &CallSite) -> SetMask {
	match LOGGER.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
		Some(logger) => logger.decide(site),
		None => SetMask::NONE,
	}
}

/// What the macros call when a site is on.
#[doc(hidden)]
pub fn dispatch(site: &CallSite, mask: SetMask, args: fmt::Arguments<'_>) {
	if let Some(logger) = LOGGER.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
		logger.log_site(site, mask, args);
	}
}
