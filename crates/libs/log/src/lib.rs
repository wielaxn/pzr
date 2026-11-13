//! The logging facade of the engine (docs/plans/logging.md; spec `spec/ui/logging.md`).
//!
//! One call, `pz_log::info!(categories::NET, "...")`, carries a native category and a level. Two sets can write it:
//!
//! - the **compat set** (on by default): the stock's `console.txt` and `Logs/` files in the stock's shapes, for the calls whose category
//!   has a stock category;
//! - the **native set** (off by default, extension D241): our own text or JSON-lines file with the call's source facts.
//!
//! **Cost.** Each call site is a `static` that caches which outputs want it, together with the filters' generation number. A disabled
//! call is two relaxed loads and a compare; nothing is formatted or evaluated. The filters run once per call site after each change.
//! `debug` and `trace` are compiled out of release builds (features `log-debug`, `log-trace`, `log-off`).
//!
//! **The five facts of a call site** (category, module path, file and line, function, type and trait) are all known when the code is
//! compiled: the first three come from the compiler's macros, the last three from the path the compiler prints for a function declared
//! inside the call (`type_name_of_val`), read once, when a filter or a sink first needs them.
//!
//! The installed logger is one process-wide slot (`install`), the single place the crate keeps state; the frame and tick counters are
//! the other two.

mod call_site;
pub mod categories;
mod category;
pub mod clock;
mod compat;
mod compiled_level;
mod config;
mod const_str;
mod context;
mod generation;
mod global;
mod identity;
mod level;
mod logger;
mod macros;
mod native;
mod redact;
mod report_links;
mod ring;
mod role;
mod set_mask;
mod source;
mod source_facts;
mod span_guard;
mod stock_category;
mod stock_level;
mod stock_table;
mod thousands;

pub use call_site::CallSite;
pub use category::Category;
pub use compat::{
	CompatLevels, CompatSink, LimitedFile, LineParts, LogFileNames, MAX_CONSOLE_LIMIT_KB,
	MIN_CONSOLE_LIMIT_KB, StockEvent, caller_text, configuration_printout, console_limit_kb,
	console_line, debug_log_line, rotate_logs, safe_file_name,
};
pub use compiled_level::{MAX_COMPILED_LEVEL, PROFILE_ENABLED, compiled_in};
pub use config::{
	CompatConfig, DEFAULT_RING_LINES, LOG_FILE_LIMIT_KB, LogConfig, NativeConfig, NativeMode,
	RingConfig, SourceDetail,
};
pub use context::{frame, set_frame, set_tick, tick};
pub use generation::{advance as advance_generation, current as current_generation};
pub use global::{dispatch, install, installed, uninstall};
pub use identity::Identity;
pub use level::Level;
pub use logger::Logger;
pub use native::{
	LevelFilter, NATIVE_FORMAT_VERSION, NativeEvent, NativeSink, SourceFilter, escape_json,
	json_header, json_line, text_header, text_line,
};
pub use redact::{REDACTED, Redactor};
pub use report_links::{DISCORD_LINK, ISSUES_LINK};
pub use ring::RingBuffer;
pub use role::{CLIENT_CONSOLE_LIMIT_KB, Role, SERVER_CONSOLE_LIMIT_KB};
pub use set_mask::SetMask;
pub use source::Source;
pub use source_facts::{MARKER_FN, SourceFacts};
pub use span_guard::SpanGuard;
pub use stock_category::{STOCK_CATEGORY_COUNT, StockCategory};
pub use stock_level::{PRINTOUT_ORDER, StockLevel};
pub use thousands::with_thousands;
