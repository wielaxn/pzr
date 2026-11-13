//! What the cargo features compile in.

use pz_log::{Level, MAX_COMPILED_LEVEL, PROFILE_ENABLED, compiled_in};

#[test]
fn error_is_always_compiled_in() {
	assert!(compiled_in(Level::Error));
}

#[cfg(feature = "log-off")]
#[test]
fn log_off_keeps_only_error() {
	assert_eq!(MAX_COMPILED_LEVEL, Level::Error);
	assert!(!compiled_in(Level::Warn));
}

#[cfg(all(feature = "log-trace", not(feature = "log-off")))]
#[test]
fn log_trace_keeps_everything() {
	assert_eq!(MAX_COMPILED_LEVEL, Level::Trace);
}

#[cfg(all(
	feature = "log-debug",
	not(feature = "log-trace"),
	not(feature = "log-off")
))]
#[test]
fn log_debug_keeps_debug_but_not_trace() {
	assert_eq!(MAX_COMPILED_LEVEL, Level::Debug);
	assert!(!compiled_in(Level::Trace));
}

#[cfg(not(any(feature = "log-off", feature = "log-debug", feature = "log-trace")))]
#[test]
fn without_a_feature_a_debug_build_keeps_everything_and_a_release_build_info() {
	let expected = if cfg!(debug_assertions) {
		Level::Trace
	} else {
		Level::Info
	};
	assert_eq!(MAX_COMPILED_LEVEL, expected);
}

#[cfg(not(feature = "log-profile"))]
#[test]
fn spans_are_nothing_without_log_profile() {
	const { assert!(!PROFILE_ENABLED) };
}

#[cfg(feature = "log-profile")]
#[test]
fn log_profile_turns_spans_on() {
	const { assert!(PROFILE_ENABLED) };
}
