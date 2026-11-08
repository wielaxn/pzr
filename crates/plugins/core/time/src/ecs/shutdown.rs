//! The signals a long-running program answers: SIGINT and SIGTERM end the run, SIGUSR1 asks for a save.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use signal_hook::consts::{SIGINT, SIGTERM, SIGUSR1};
use signal_hook::flag;

/// The flags the signals raise. A run loop reads the stop flag between ticks; the save flag is handed to the save plugin.
#[derive(Clone)]
pub struct Signals {
	stop: Arc<AtomicBool>,
	save: Arc<AtomicBool>,
}

impl Signals {
	/// Registers the handlers (safe code: the library only sets the flags).
	pub fn install() -> io::Result<Signals> {
		let signals = Signals::unregistered();
		flag::register(SIGINT, signals.stop.clone())?;
		flag::register(SIGTERM, signals.stop.clone())?;
		flag::register(SIGUSR1, signals.save.clone())?;
		Ok(signals)
	}

	/// Flags no signal raises, for a run that is not a process of its own (tests, an in-process server).
	pub fn unregistered() -> Signals {
		Signals {
			stop: Arc::new(AtomicBool::new(false)),
			save: Arc::new(AtomicBool::new(false)),
		}
	}

	/// Whether the run should end.
	pub fn stop_requested(&self) -> bool {
		self.stop.load(Ordering::Relaxed)
	}

	/// The flag SIGUSR1 raises, for the save plugin.
	pub fn save_flag(&self) -> Arc<AtomicBool> {
		self.save.clone()
	}
}
