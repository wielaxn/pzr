//! The failure rules as Lua text, compiled in from `crates/lua/lua/failure_report.lua`.
//!
//! Arguments of the chunk: the host function that takes the name of the engine function that failed last, the class
//! name of VM and bridge errors, and the class name of `error` and `assert` errors. It returns the weak table that
//! holds the text of every exception object (its keys are the exception objects).
//!
//! The three kinds of failure a handler tells apart by looking at the innermost frame at the moment of the error:
//! - raised by `error` or `assert`: the error value is kept as it is;
//! - raised by the function `pcall` was aimed at, when that is an engine function (`pcall(error, "x")`,
//!   `pcall(list.get, list, "1")`): the message becomes `<class> <text> in <function>`;
//! - anything else (a VM error, or an engine function called from Lua code): the text gets the class suffix.

use crate::engine_script::engine_script;

pub(super) const SOURCE: &str = engine_script(include_str!("../../lua/failure_report.lua"));
