//! The Lua VM binding: a patched LuaJIT (JIT on by default) behind a safe interface.
//!
//! Knows nothing about game domains. The pieces:
//!
//! - [`Lua`]: create a VM, load and run chunks, call functions, register Rust functions. Errors come back as
//!   [`LuaError`] with the Lua traceback.
//! - [`Value`]: numbers, strings and booleans are copied; tables, functions and objects are registry references.
//! - Handles: engine objects reach Lua as userdata holding [`HandleBits`]. Before a method runs the host's
//!   [`HandleResolver`] checks the handle is live; a stale handle raises a Lua error and never reads another entity.
//! - The bridge ([`ClassDef`] and friends): classes described as data (by the API-surface generator or by hand),
//!   installed with [`Lua::register_class`], following spec/lua-bridge/lua-java-bridge.md.
//!
//! The only `unsafe` code is in the private `vm` module, which wraps the LuaJIT C API.

mod bridge;
mod engine_script;
mod error;
mod failure_report;
mod handle;
mod lua;
pub mod units;
mod value;
mod vm;

pub use bridge::{
	Arg, Call, ClassDef, ClassId, Constant, Describe, ERROR_SUFFIX, Exception, Implementation,
	MethodDef, MethodSummary, Overload, Param, ParamType, Return,
};
pub use engine_script::{ENGINE_SCRIPT_MARKER, engine_script};
pub use error::LuaError;
pub use failure_report::{ENGINE_CHUNK_NAME, RUNTIME_EXCEPTION_CLASS, SCRIPT_EXCEPTION_CLASS};
pub use handle::{
	CONSTANT_KIND, EveryHandleLive, HOST_OBJECT_KIND, HandleBits, HandleResolver, HandleStatus,
};
pub use lua::{LogEntry, LogKind, Lua, LuaOptions};
pub use value::{Function, Object, Ref, Table, Value};
