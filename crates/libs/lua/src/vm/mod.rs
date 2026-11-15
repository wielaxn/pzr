//! The only module of this crate that calls the LuaJIT C API (`unsafe`). Everything above it is safe Rust.
//!
//! What makes it sound:
//! - A [`Raw`] is only made from an [`OwnedState`] (which keeps the state alive for the borrow) or inside a native
//!   function the VM is running (the state is alive for that call), so its pointer is always a live state.
//! - Every stack index a method takes is checked against the current top before it reaches C, so no call can read
//!   or write outside the stack. Pseudo-indices are never accepted from callers.
//! - Methods only call C functions that cannot raise a Lua error on the values they are given: no metamethod is
//!   ever triggered here (raw access only; `lua_tolstring` only on strings), and pushes first reserve stack space.
//!   Operations that can run Lua code (indexing with metamethods, calling) go through [`Raw::pcall`], which
//!   catches every error before control returns to Rust. Out-of-memory inside the VM is not caught and ends the
//!   process, as in any embedding without a custom allocator.
//! - Rust code the VM calls ([`Native`]) runs under `catch_unwind`; a panic becomes a Lua error. The error is raised
//!   by `lua_error` as the last act of the trampoline, with no value that needs dropping still alive, so the VM's
//!   unwinding never passes a Rust destructor.
//! - Userdata that owns a Rust value drops it from `__gc`, once, and the value never refers back to the state.

#![allow(unsafe_code)]

mod ffi;

use std::any::Any;
use std::cell::Cell;
use std::ffi::c_int;
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{self, NonNull};

use ffi::*;

/// Registry key where the traceback of the last failed `pcall` is parked.
const TRACEBACK_KEY: &std::ffi::CStr = c"pzr.traceback";
/// Registry key of the metatable shared by userdata that owns a Rust value.
const NATIVE_METATABLE_KEY: &std::ffi::CStr = c"pzr.native";
/// Stack slots reserved before a push.
const PUSH_RESERVE: c_int = 1;

/// The kind of a Lua value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuaType {
	None,
	Nil,
	Boolean,
	LightUserdata,
	Number,
	String,
	Table,
	Function,
	Userdata,
	Thread,
}

/// How a protected call failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
	/// A runtime error (`error`, a failed operation, an error raised by a native function).
	Runtime,
	/// The VM ran out of memory.
	Memory,
	/// The error handler itself failed.
	Handler,
	/// The script was stopped (a halt): the error value is a marker, not a Lua value.
	Halted,
}

/// A failed protected call: the error value is on top of the stack.
pub struct CallFailure {
	pub kind: FailureKind,
	/// The Lua stack where the error was raised, as text.
	pub traceback: String,
}

/// Magic numbers that mark the payload of the userdata this crate creates.
pub const HANDLE_MAGIC: u64 = 0x70_7a72_6c75_6100;
pub const CLASS_MAGIC: u64 = 0x70_7a72_6c75_6101;

/// The plain data of an engine object or class value seen from Lua (the contents of a userdata).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payload {
	pub magic: u64,
	pub raw: u64,
	pub class: u32,
	pub kind: u8,
}

/// What a native function returns to the VM.
pub enum Outcome {
	/// Return the top `n` values of the stack.
	Return(i32),
	/// Raise the value on top of the stack as a Lua error.
	Raise,
	/// Stop the script: no protected call in it catches this.
	Halt,
}

/// A Rust function the VM can call. It reads its arguments from the stack and pushes its results.
pub trait Native {
	fn call(&self, raw: Raw<'_>) -> Outcome;
}

/// Where a state is on its way out: a closed state is freed, so its pointer must never be used again.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Life {
	Open,
	/// `lua_close` is running (the finalizers still use the state).
	Closing,
	Closed,
}

/// A Lua state the crate owns. Closing it runs every pending `__gc`.
pub struct OwnedState {
	state: NonNull<lua_State>,
	life: Cell<Life>,
	/// The coroutine a native function is running on, while one is. Natives called inside a coroutine work on that
	/// coroutine's stack, not on the main one.
	active: Cell<Option<NonNull<lua_State>>>,
}

/// Keeps [`OwnedState::raw`] pointed at the state a native function runs on; restores the previous one on drop.
pub struct ActiveState<'a> {
	owner: &'a OwnedState,
	previous: Option<NonNull<lua_State>>,
}

impl Drop for ActiveState<'_> {
	fn drop(&mut self) {
		self.owner.active.set(self.previous);
	}
}

impl OwnedState {
	/// A new state with the standard libraries open, or `None` when the VM cannot allocate one.
	pub fn new() -> Option<OwnedState> {
		// SAFETY: creates a fresh state; the pointer is checked for null before use.
		let state = NonNull::new(unsafe { luaL_newstate() })?;
		// SAFETY: `state` is live; opening the libraries is the documented first step.
		unsafe { luaL_openlibs(state.as_ptr()) };
		Some(OwnedState {
			state,
			life: Cell::new(Life::Open),
			active: Cell::new(None),
		})
	}

	/// A view of the state a native function is running on (the main state when none is), for as long as `self` lives.
	pub fn raw(&self) -> Raw<'_> {
		assert!(self.life.get() != Life::Closed, "the Lua VM is closed");
		let state = self.active.get().unwrap_or(self.state);
		Raw {
			state: state.as_ptr(),
			life: PhantomData,
		}
	}

	/// Makes [`OwnedState::raw`] follow `running` (the state a native function was called on) until the guard drops.
	/// The guard must not outlive the native call: after it the state may be gone.
	pub fn follow<'a>(&'a self, running: Raw<'_>) -> ActiveState<'a> {
		let previous = self.active.replace(NonNull::new(running.state));
		ActiveState {
			owner: self,
			previous,
		}
	}
}

impl OwnedState {
	/// Whether the state has been freed: nothing may be released into it any more.
	pub fn is_closed(&self) -> bool {
		self.life.get() == Life::Closed
	}

	/// Closes the state now: runs every pending `__gc` and frees it. A second call, or one from a finalizer, does nothing.
	pub fn close(&self) {
		if self.life.get() != Life::Open {
			return;
		}
		self.life.set(Life::Closing);
		// SAFETY: the state is live and was open until now, so nothing has closed it; `Raw` views cannot outlive `self`, and
		// once `life` says closed `raw` refuses to make one.
		unsafe { lua_close(self.state.as_ptr()) };
		self.life.set(Life::Closed);
	}
}

impl Drop for OwnedState {
	fn drop(&mut self) {
		self.close();
	}
}

/// A view of a live Lua state. Cheap to copy; not `Send`.
#[derive(Clone, Copy)]
pub struct Raw<'a> {
	state: *mut lua_State,
	life: PhantomData<&'a ()>,
}

impl<'a> Raw<'a> {
	/// The number of values on the stack.
	pub fn top(&self) -> i32 {
		// SAFETY: `state` is live (type invariant).
		unsafe { lua_gettop(self.state) }
	}

	/// Checks an index against the stack and returns it as an absolute position (1 is the bottom).
	fn absolute(&self, index: i32) -> i32 {
		let top = self.top();
		let absolute = if index < 0 { top + index + 1 } else { index };
		assert!(
			(1..=top).contains(&absolute),
			"Lua stack index {index} out of range (top is {top})"
		);
		absolute
	}

	fn reserve(&self, extra: i32) {
		// SAFETY: `state` is live.
		let ok = unsafe { lua_checkstack(self.state, extra) };
		assert!(ok != 0, "Lua stack overflow");
	}

	/// Removes values until `top` values remain; `top` must not be larger than the current top.
	pub fn set_top(&self, top: i32) {
		assert!(
			(0..=self.top()).contains(&top),
			"cannot grow the stack with set_top"
		);
		// SAFETY: the new top is within the current stack.
		unsafe { lua_settop(self.state, top) };
	}

	/// Removes the top `count` values.
	pub fn pop(&self, count: i32) {
		self.set_top(self.top() - count);
	}

	/// Removes the value at `index`, moving the ones above it down.
	pub fn remove(&self, index: i32) {
		let index = self.absolute(index);
		// SAFETY: `index` is a valid stack position.
		unsafe { lua_remove(self.state, index) };
	}

	/// Moves the top value to `index`, shifting the ones above it up.
	pub fn insert(&self, index: i32) {
		let index = self.absolute(index);
		// SAFETY: `index` is a valid stack position.
		unsafe { lua_insert(self.state, index) };
	}

	/// The kind of the value at `index`.
	pub fn type_of(&self, index: i32) -> LuaType {
		let index = self.absolute(index);
		// SAFETY: `index` is a valid stack position.
		match unsafe { lua_type(self.state, index) } {
			LUA_TNIL => LuaType::Nil,
			LUA_TBOOLEAN => LuaType::Boolean,
			LUA_TLIGHTUSERDATA => LuaType::LightUserdata,
			LUA_TNUMBER => LuaType::Number,
			LUA_TSTRING => LuaType::String,
			LUA_TTABLE => LuaType::Table,
			LUA_TFUNCTION => LuaType::Function,
			LUA_TUSERDATA => LuaType::Userdata,
			LUA_TNONE => LuaType::None,
			_ => LuaType::Thread,
		}
	}

	pub fn push_nil(&self) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: space reserved.
		unsafe { lua_pushnil(self.state) };
	}

	pub fn push_bool(&self, value: bool) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: space reserved.
		unsafe { lua_pushboolean(self.state, c_int::from(value)) };
	}

	pub fn push_number(&self, value: f64) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: space reserved.
		unsafe { lua_pushnumber(self.state, value) };
	}

	/// Pushes a string (any bytes).
	pub fn push_bytes(&self, bytes: &[u8]) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: the pointer and length describe `bytes`; Lua copies them.
		unsafe { lua_pushlstring(self.state, bytes.as_ptr().cast(), bytes.len()) };
	}

	/// Pushes a copy of the value at `index`.
	pub fn push_value(&self, index: i32) {
		let index = self.absolute(index);
		self.reserve(PUSH_RESERVE);
		// SAFETY: valid index, space reserved.
		unsafe { lua_pushvalue(self.state, index) };
	}

	pub fn push_globals(&self) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: pseudo-index chosen here, not by the caller; space reserved.
		unsafe { lua_pushvalue(self.state, LUA_GLOBALSINDEX) };
	}

	pub fn bool_at(&self, index: i32) -> bool {
		let index = self.absolute(index);
		// SAFETY: valid index.
		unsafe { lua_toboolean(self.state, index) != 0 }
	}

	/// The number at `index`; `None` if the value is not a number (strings are not converted).
	pub fn number_at(&self, index: i32) -> Option<f64> {
		if self.type_of(index) != LuaType::Number {
			return None;
		}
		let index = self.absolute(index);
		// SAFETY: valid index holding a number.
		Some(unsafe { lua_tonumber(self.state, index) })
	}

	/// A copy of the string at `index`; `None` if the value is not a string (numbers are not converted).
	pub fn bytes_at(&self, index: i32) -> Option<Vec<u8>> {
		if self.type_of(index) != LuaType::String {
			return None;
		}
		let index = self.absolute(index);
		let mut length = 0usize;
		// SAFETY: the value is a string, so no conversion happens; the pointer is valid for `length` bytes
		// until the value leaves the stack, and it is copied before that.
		let bytes = unsafe {
			let data = lua_tolstring(self.state, index, &mut length);
			std::slice::from_raw_parts(data.cast::<u8>(), length).to_vec()
		};
		Some(bytes)
	}

	pub fn raw_equal(&self, a: i32, b: i32) -> bool {
		let (a, b) = (self.absolute(a), self.absolute(b));
		// SAFETY: valid indices.
		unsafe { lua_rawequal(self.state, a, b) != 0 }
	}

	/// Pushes a new empty table.
	pub fn new_table(&self) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: space reserved.
		unsafe { lua_createtable(self.state, 0, 0) };
	}

	fn expect_table(&self, index: i32) -> i32 {
		assert!(
			self.type_of(index) == LuaType::Table,
			"value is not a table"
		);
		self.absolute(index)
	}

	/// Pops a key and pushes `table[key]` (no metamethods).
	pub fn raw_get(&self, table: i32) {
		let table = self.expect_table(table);
		assert!(
			self.top() >= 1 && table < self.top(),
			"raw_get needs a key above the table"
		);
		// SAFETY: the table is valid and a key is on top.
		unsafe { lua_rawget(self.state, table) };
	}

	/// Pops a value and a key (value on top) and sets `table[key] = value` (no metamethods).
	pub fn raw_set(&self, table: i32) {
		let table = self.expect_table(table);
		assert!(
			self.top() >= 2 && table < self.top() - 1,
			"raw_set needs a key and a value above the table"
		);
		// SAFETY: the table is valid; key and value are on top.
		unsafe { lua_rawset(self.state, table) };
	}

	/// Pushes `table[position]` (no metamethods).
	pub fn raw_get_index(&self, table: i32, position: i32) {
		let table = self.expect_table(table);
		self.reserve(PUSH_RESERVE);
		// SAFETY: valid table, space reserved.
		unsafe { lua_rawgeti(self.state, table, position) };
	}

	/// Pops a value and sets `table[position] = value` (no metamethods).
	pub fn raw_set_index(&self, table: i32, position: i32) {
		let table = self.expect_table(table);
		assert!(
			self.top() >= 1 && table < self.top(),
			"raw_set_index needs a value above the table"
		);
		// SAFETY: valid table, value on top.
		unsafe { lua_rawseti(self.state, table, position) };
	}

	/// The length of the table's array part, or of the string.
	pub fn raw_length(&self, index: i32) -> usize {
		let index = self.absolute(index);
		// SAFETY: valid index; for tables and strings this reads the length without metamethods.
		unsafe { lua_objlen(self.state, index) }
	}

	/// Pops a table and makes it the metatable of the value at `index`. (`index` is counted before the pop.)
	pub fn set_metatable(&self, index: i32) {
		let index = self.absolute(index);
		assert!(
			self.type_of(-1) == LuaType::Table && index < self.top(),
			"a table must be on top"
		);
		// SAFETY: valid index below a table on top.
		unsafe { lua_setmetatable(self.state, index) };
	}

	/// Pops the top value into the registry and returns its reference number.
	pub fn make_ref(&self) -> i32 {
		self.absolute(-1);
		// SAFETY: a value is on top.
		unsafe { luaL_ref(self.state, LUA_REGISTRYINDEX) }
	}

	/// Releases a reference made by [`Raw::make_ref`].
	pub fn drop_ref(&self, reference: i32) {
		// SAFETY: `luaL_unref` accepts any number it handed out; the caller drops each reference once.
		unsafe { luaL_unref(self.state, LUA_REGISTRYINDEX, reference) };
	}

	/// Pushes the value a reference stands for.
	pub fn push_ref(&self, reference: i32) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: the registry is always a table; space reserved.
		unsafe { lua_rawgeti(self.state, LUA_REGISTRYINDEX, reference) };
	}

	/// Pushes the registry entry stored under `key`, or nil.
	pub fn push_registry_field(&self, key: &std::ffi::CStr) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: the registry has no metatable, so this cannot run Lua code.
		unsafe { lua_getfield(self.state, LUA_REGISTRYINDEX, key.as_ptr()) };
	}

	/// Pops the top value into the registry entry `key`.
	pub fn set_registry_field(&self, key: &std::ffi::CStr) {
		self.absolute(-1);
		// SAFETY: as above; a value is on top.
		unsafe { lua_setfield(self.state, LUA_REGISTRYINDEX, key.as_ptr()) };
	}

	/// Compiles a chunk and pushes it as a function. On a syntax error returns the message.
	pub fn load(&self, source: &[u8], chunk_name: &str) -> Result<(), String> {
		self.reserve(PUSH_RESERVE);
		let name = std::ffi::CString::new(chunk_name.replace('\0', "?")).unwrap_or_default();
		// SAFETY: pointers describe live buffers; on failure the message is pushed instead of a function.
		let status = unsafe {
			luaL_loadbuffer(
				self.state,
				source.as_ptr().cast(),
				source.len(),
				name.as_ptr(),
			)
		};
		if status == LUA_OK {
			return Ok(());
		}
		let message = self.bytes_at(-1).unwrap_or_default();
		self.pop(1);
		Err(crate::units::decode_text(&message))
	}

	/// Calls the function below its `args` arguments in protected mode, leaving `results` values (`None`: all of
	/// them). On failure the error value is on top of the stack and the failure says where it came from.
	pub fn pcall(&self, args: i32, results: Option<i32>) -> Result<(), CallFailure> {
		assert!(
			args >= 0 && self.top() > args,
			"pcall needs a function and its arguments"
		);
		let base = self.top() - args;
		self.reserve(PUSH_RESERVE);
		// SAFETY: the handler is a function with no upvalues; it is inserted below the function being called.
		unsafe { lua_pushcclosure(self.state, traceback_handler, 0) };
		self.insert(base);
		let wanted = results.unwrap_or(LUA_MULTRET);
		// SAFETY: function and arguments are on the stack above the handler at `base`.
		let status = unsafe { lua_pcall(self.state, args, wanted, base) };
		self.remove(base);
		if status == LUA_OK {
			return Ok(());
		}
		let traceback = self.take_traceback();
		// SAFETY: the error value is on top of the stack.
		let halted = unsafe { lua_ishalt(self.state, -1) } != 0;
		let kind = match status {
			_ if halted => FailureKind::Halted,
			4 => FailureKind::Memory,
			5 => FailureKind::Handler,
			_ => FailureKind::Runtime,
		};
		Err(CallFailure { kind, traceback })
	}

	fn take_traceback(&self) -> String {
		self.push_registry_field(TRACEBACK_KEY);
		let text = self.bytes_at(-1).unwrap_or_default();
		self.pop(1);
		self.push_nil();
		self.set_registry_field(TRACEBACK_KEY);
		crate::units::decode_text(&text)
	}

	/// The current call stack as text.
	pub fn traceback(&self) -> String {
		self.reserve(PUSH_RESERVE);
		// SAFETY: pushes one string.
		unsafe { luaL_traceback(self.state, self.state, ptr::null(), 0) };
		let text = self.bytes_at(-1).unwrap_or_default();
		self.pop(1);
		crate::units::decode_text(&text)
	}

	/// Pushes a userdata holding `payload`.
	pub fn push_payload(&self, payload: Payload) {
		self.reserve(PUSH_RESERVE);
		// SAFETY: the block is `size_of::<Payload>()` bytes and suitably aligned (Lua aligns userdata to 8 bytes
		// at least on the supported 64-bit targets; `Payload` needs 8).
		unsafe {
			let block = lua_newuserdata(self.state, size_of::<Payload>()).cast::<Payload>();
			assert!(block.is_aligned(), "userdata block is not aligned");
			block.write(payload);
		}
	}

	/// The payload of the userdata at `index`, when it is one this crate made.
	pub fn payload(&self, index: i32) -> Option<Payload> {
		if self.type_of(index) != LuaType::Userdata {
			return None;
		}
		let index = self.absolute(index);
		// SAFETY: the value is a userdata; the size is checked before the block is read as a `Payload`, and the
		// magic number is checked before the contents are trusted.
		let payload = unsafe {
			if lua_objlen(self.state, index) != size_of::<Payload>() {
				return None;
			}
			let block = lua_touserdata(self.state, index).cast::<Payload>();
			if !block.is_aligned() {
				return None;
			}
			block.read()
		};
		matches!(payload.magic, HANDLE_MAGIC | CLASS_MAGIC).then_some(payload)
	}

	/// Pushes a function that runs `native` when called from Lua. The Rust value lives in a userdata the function
	/// keeps alive and drops when the function is collected.
	pub fn push_native(&self, native: Box<dyn Native>) {
		self.reserve(2 * PUSH_RESERVE);
		self.ensure_native_metatable();
		// SAFETY: the block holds one `Box<dyn Native>`, written before Lua can see it; the metatable's `__gc`
		// drops it exactly once. The closure's upvalue 1 is that userdata.
		unsafe {
			let block =
				lua_newuserdata(self.state, size_of::<Box<dyn Native>>()).cast::<Box<dyn Native>>();
			assert!(block.is_aligned(), "userdata block is not aligned");
			block.write(native);
		}
		self.push_registry_field(NATIVE_METATABLE_KEY);
		self.set_metatable(-2);
		// SAFETY: one upvalue (the userdata) is on top.
		unsafe { lua_pushcclosure(self.state, native_trampoline, 1) };
	}

	fn ensure_native_metatable(&self) {
		self.push_registry_field(NATIVE_METATABLE_KEY);
		let exists = self.type_of(-1) == LuaType::Table;
		self.pop(1);
		if exists {
			return;
		}
		self.new_table();
		// SAFETY: a C function with no upvalues.
		unsafe { lua_pushcclosure(self.state, drop_native, 0) };
		let gc = c"__gc";
		// SAFETY: the table is below the function; `__gc` is a plain key.
		unsafe { lua_setfield(self.state, -2, gc.as_ptr()) };
		self.set_registry_field(NATIVE_METATABLE_KEY);
	}

	/// Runs a full garbage collection.
	pub fn collect_garbage(&self) {
		// SAFETY: plain collector control.
		unsafe { lua_gc(self.state, LUA_GCCOLLECT, 0) };
	}

	/// Memory in use by the VM, in kilobytes.
	pub fn memory_kilobytes(&self) -> usize {
		// SAFETY: plain collector query.
		unsafe { lua_gc(self.state, LUA_GCCOUNT, 0) }.max(0) as usize
	}

	/// Switches the tracing JIT on or off. A build without the `jit` feature has no JIT and ignores this.
	pub fn set_jit(&self, on: bool) {
		let mode = LUAJIT_MODE_ENGINE | if on { LUAJIT_MODE_ON } else { LUAJIT_MODE_OFF };
		// SAFETY: engine-wide mode change on a live state.
		unsafe { luaJIT_setmode(self.state, 0, mode) };
	}
}

/// Error handler of every protected call: parks the stack traceback in the registry and returns the error value
/// unchanged, so errors that are not strings survive.
unsafe extern "C-unwind" fn traceback_handler(state: *mut lua_State) -> c_int {
	// SAFETY: the VM calls the handler with the error value on the stack; the calls below only push a string and
	// move it into the registry (no metatable).
	unsafe {
		if lua_checkstack(state, 2) != 0 {
			luaL_traceback(state, state, ptr::null(), 1);
			lua_setfield(state, LUA_REGISTRYINDEX, TRACEBACK_KEY.as_ptr());
		}
	}
	1
}

/// Entry point of every [`Native`] function.
unsafe extern "C-unwind" fn native_trampoline(state: *mut lua_State) -> c_int {
	let raw = Raw {
		state,
		life: PhantomData,
	};
	// SAFETY: upvalue 1 is the userdata made by `push_native`, which holds a live `Box<dyn Native>`.
	let native: &dyn Native = unsafe {
		let block = lua_touserdata(state, lua_upvalueindex(1)).cast::<Box<dyn Native>>();
		&**block
	};
	let outcome = catch_unwind(AssertUnwindSafe(|| native.call(raw)));
	match outcome {
		Ok(Outcome::Return(count)) => count,
		Ok(Outcome::Raise) => raise(state),
		// SAFETY: nothing with a destructor is alive here; the VM unwinds to the host's call.
		Ok(Outcome::Halt) => unsafe { lua_halt(state) },
		Err(payload) => {
			push_panic_message(raw, payload);
			raise(state)
		}
	}
}

fn push_panic_message(raw: Raw<'_>, payload: Box<dyn Any + Send>) {
	let text = match payload.downcast_ref::<&str>() {
		Some(text) => (*text).to_string(),
		None => match payload.downcast_ref::<String>() {
			Some(text) => text.clone(),
			None => "unknown panic".to_string(),
		},
	};
	drop(payload);
	raw.push_bytes(format!("native function panicked: {text}").as_bytes());
}

/// Raises the value on top of the stack. Nothing with a destructor is alive in the caller when this runs.
fn raise(state: *mut lua_State) -> c_int {
	// SAFETY: an error value is on top; the VM unwinds to the nearest protected call.
	unsafe { lua_error(state) }
}

/// `__gc` of the userdata that owns a [`Native`].
unsafe extern "C-unwind" fn drop_native(state: *mut lua_State) -> c_int {
	// SAFETY: argument 1 is the userdata holding the box; the collector calls `__gc` once per object.
	unsafe {
		let block = lua_touserdata(state, 1).cast::<Box<dyn Native>>();
		if !block.is_null() {
			let _ = catch_unwind(AssertUnwindSafe(|| ptr::drop_in_place(block)));
		}
	}
	0
}
