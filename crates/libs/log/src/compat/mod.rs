//! The compat set: the stock's console and log files in the stock's line shapes (spec LG2 to LG4, LG10 to LG13, LG17 to LG21, LG33).

mod file_names;
mod levels;
mod limited_file;
mod line;
mod printout;
mod rotation;
mod sink;
mod size_limit;

pub use file_names::{LogFileNames, safe_file_name};
pub use levels::CompatLevels;
pub use limited_file::LimitedFile;
pub use line::{LineParts, caller_text, console_line, debug_log_line};
pub use printout::configuration_printout;
pub use rotation::rotate_logs;
pub use sink::{CompatSink, StockEvent};
pub use size_limit::{MAX_CONSOLE_LIMIT_KB, MIN_CONSOLE_LIMIT_KB, console_limit_kb};
