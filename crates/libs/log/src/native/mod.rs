//! The native set: our own text and JSON lines with the call's source facts, off by default (extension D241).

mod event;
mod filter;
mod json_escape;
mod json_line;
mod sink;
mod text_line;

// pzr:ext D241 the native log set (own files, source facts, JSON lines) exists beside the stock's files; off unless asked
pub use event::NativeEvent;
pub use filter::{LevelFilter, SourceFilter};
pub use json_escape::escape_json;
pub use json_line::{json_header, json_line};
pub use sink::NativeSink;
pub use text_line::{text_header, text_line};

/// The version of the native formats. It sits in the header of every native file and changes when a field of a line changes.
pub const NATIVE_FORMAT_VERSION: u32 = 1;
