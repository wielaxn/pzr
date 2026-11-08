//! What Lua code sees when a protected call fails (spec/lua-bridge/lua-java-bridge.md, E9): `pcall` returns four
//! values (`false`, the error value, a traceback text and an exception object), `coroutine.resume` returns three, and
//! `error` remembers the level it was given. The rules are written in Lua (`crates/lua/lua/failure_report.lua`,
//! compiled in by `rules.rs`) so that the success path stays a call the JIT can record; this module installs them and
//! gives them the two facts only the host knows: the name of the engine function that just failed, and which userdata
//! are exception objects.
//!
//! Called by [`Lua::new`] before any other Lua runs, while `debug`, `xpcall` and `newproxy` still exist: the rules
//! keep their own copies, so the boot shim can remove those names from the globals afterwards.

mod rules;

use crate::error::LuaError;
use crate::lua::Lua;
use crate::value::Value;

/// Class name printed for errors the VM or the bridge raises.
pub const RUNTIME_EXCEPTION_CLASS: &str = "java.lang.RuntimeException";
/// Class name printed for errors raised with `error` and `assert`.
pub const SCRIPT_EXCEPTION_CLASS: &str = "se.krka.kahlua.vm.KahluaException";
/// Name the rules chunk goes by. Functions from it are engine functions in the original, so lists of "functions
/// written in Lua" skip chunks with this name.
pub const ENGINE_CHUNK_NAME: &str = "=pzr-engine";
/// The only simple class name `instanceof` accepts for an exception object.
pub(crate) const EXCEPTION_INSTANCE_NAME: &str = "Exception";

impl Lua {
	/// Replaces `pcall`, `error` and `coroutine.resume` with the versions that report failures the way the original
	/// does. Called by [`Lua::new`].
	pub(crate) fn install_failure_reports(&self) -> Result<(), LuaError> {
		let take_native_name = self.create_function(|lua, _| {
			let name = lua.inner.failed_native.borrow_mut().take();
			Ok(name.map(|name| Value::text(&name)).into_iter().collect())
		});
		let results = self.load(rules::SOURCE, ENGINE_CHUNK_NAME)?.call(&[
			Value::Function(take_native_name),
			Value::text(RUNTIME_EXCEPTION_CLASS),
			Value::text(SCRIPT_EXCEPTION_CLASS),
		])?;
		let objects = results.first().ok_or_else(|| {
			LuaError::host("the failure rules did not return the exception table")
		})?;
		self.push(objects);
		self.inner.exception_objects.set(self.raw().make_ref());
		Ok(())
	}

	/// Remembers the name of the engine function that is about to raise, so a `pcall` aimed straight at it can
	/// name it in its message.
	pub(crate) fn note_failing_native(&self, name: &str) {
		*self.inner.failed_native.borrow_mut() = Some(name.to_string());
	}

	/// True when `value` is an exception object made by a failed `pcall`.
	pub(crate) fn is_exception_object(&self, value: &Value) -> bool {
		let raw = self.raw();
		raw.push_ref(self.inner.exception_objects.get());
		let objects = raw.top();
		self.push(value);
		raw.raw_get(objects);
		let found = raw.type_of(-1) != crate::vm::LuaType::Nil;
		raw.pop(2);
		found
	}
}
