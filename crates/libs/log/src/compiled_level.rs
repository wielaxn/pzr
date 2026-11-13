//! What is compiled in (docs/plans/logging.md, "What we want" item 2): a level above the limit leaves no code at the call site.

use crate::level::Level;

/// The most verbose level the build keeps. `log-off` keeps `error`; `log-trace` everything; `log-debug` up to `debug`; with no
/// feature a release build keeps `info` and a debug build everything.
pub const MAX_COMPILED_LEVEL: Level = if cfg!(feature = "log-off") {
	Level::Error
} else if cfg!(feature = "log-trace") {
	Level::Trace
} else if cfg!(feature = "log-debug") {
	Level::Debug
} else if cfg!(debug_assertions) {
	Level::Trace
} else {
	Level::Info
};

/// True when calls at this level are in the build; the macros test it with a constant, so a call that is out is removed.
pub const fn compiled_in(level: Level) -> bool {
	level.passes(MAX_COMPILED_LEVEL)
}

/// True when the `log-profile` timing spans are in the build.
pub const PROFILE_ENABLED: bool = cfg!(feature = "log-profile");
