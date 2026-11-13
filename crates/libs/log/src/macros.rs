//! The call macros: `error!`, `warn!`, `info!`, `debug!` and `trace!` take a category and a format.
//!
//! `pz_log::info!(categories::NET, "connected to {}", address)`. When the site is off nothing is formatted and nothing is evaluated.

/// The one expansion behind the five level macros.
#[doc(hidden)]
#[macro_export]
macro_rules! __pz_log_at {
    ($level:expr, $category:expr, $($arg:tt)+) => {{
        if $crate::compiled_in($level) {
            fn __pz_here() {}
            fn __pz_marker_path() -> &'static str {
                ::core::any::type_name_of_val(&__pz_here)
            }
            static SITE: $crate::CallSite = $crate::CallSite::new($crate::Source::new(
                $category,
                $level,
                ::core::module_path!(),
                ::core::file!(),
                ::core::line!(),
                __pz_marker_path,
            ));
            let mask = SITE.wanted_by();
            if !mask.is_empty() {
                $crate::dispatch(&SITE, mask, ::core::format_args!($($arg)+));
            }
        }
    }};
}

/// A failure.
#[macro_export]
macro_rules! error {
    ($category:expr, $($arg:tt)+) => { $crate::__pz_log_at!($crate::Level::Error, $category, $($arg)+) };
}

/// Something wrong that the program survives.
#[macro_export]
macro_rules! warn {
    ($category:expr, $($arg:tt)+) => { $crate::__pz_log_at!($crate::Level::Warn, $category, $($arg)+) };
}

/// What happened, in ordinary running (the stock's General).
#[macro_export]
macro_rules! info {
    ($category:expr, $($arg:tt)+) => { $crate::__pz_log_at!($crate::Level::Info, $category, $($arg)+) };
}

/// Detail for a person looking into an area; compiled out of release builds unless `log-debug`.
#[macro_export]
macro_rules! debug {
    ($category:expr, $($arg:tt)+) => { $crate::__pz_log_at!($crate::Level::Debug, $category, $($arg)+) };
}

/// Per-update detail; compiled out of release builds unless `log-trace`.
#[macro_export]
macro_rules! trace {
    ($category:expr, $($arg:tt)+) => { $crate::__pz_log_at!($crate::Level::Trace, $category, $($arg)+) };
}

/// A timing span: `let _span = pz_log::span!(categories::SCHED_SYSTEM, "zombie_senses");` writes the time spent at `trace` when it ends.
/// With no `log-profile` feature it is nothing.
#[macro_export]
macro_rules! span {
	($category:expr, $name:expr) => {{
		fn __pz_here() {}
		fn __pz_marker_path() -> &'static str {
			::core::any::type_name_of_val(&__pz_here)
		}
		static SITE: $crate::CallSite = $crate::CallSite::new($crate::Source::new(
			$category,
			$crate::Level::Trace,
			::core::module_path!(),
			::core::file!(),
			::core::line!(),
			__pz_marker_path,
		));
		$crate::SpanGuard::enter(&SITE, $name)
	}};
}
