//! The safe handle on a Lua VM: create, load and run chunks, call functions, register Rust functions.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::bridge::{ClassTable, push_class_value, push_object};
use crate::error::LuaError;
use crate::handle::{EveryHandleLive, HandleResolver};
use crate::value::{Function, Object, Ref, Table, Value};
use crate::vm::{CallFailure, FailureKind, LuaType, Native, Outcome, OwnedState, Raw};

/// How a VM is set up.
#[derive(Clone, Copy, Debug)]
pub struct LuaOptions {
	/// Run hot loops as machine code. Ignored (always off) when the crate is built without the `jit` feature.
	pub jit: bool,
}

impl Default for LuaOptions {
	fn default() -> Self {
		LuaOptions {
			jit: cfg!(feature = "jit"),
		}
	}
}

/// What a log entry is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
	/// A call was rejected and raised a Lua error (spec lua.bridge.errors.001, E1).
	BridgeError,
	/// An engine function failed and the call returned no values (E3).
	Exception,
}

/// One entry for the engine log: what failed and the Lua stack at the time (E5).
#[derive(Clone, Debug)]
pub struct LogEntry {
	pub kind: LogKind,
	pub message: String,
	pub lua_stack: String,
}

type Logger = Rc<dyn Fn(&LogEntry)>;

/// Shared state of one VM. Values keep it alive; the VM closes when the last value and the [`Lua`] are gone.
pub(crate) struct Inner {
	pub(crate) state: OwnedState,
	resolver: RefCell<Rc<dyn HandleResolver>>,
	logger: RefCell<Option<Logger>>,
	pub(crate) classes: RefCell<ClassTable>,
	/// Registry references of the two Lua helpers that index with metamethods (get, set).
	helpers: Cell<(i32, i32)>,
	/// Registry reference of the weak table that makes one userdata per object (identity, spec V4).
	pub(crate) object_cache: Cell<i32>,
	/// Registry reference of the weak table whose keys are the exception objects `pcall` hands out.
	pub(crate) exception_objects: Cell<i32>,
	/// Name of the engine function that raised last, read by the failure rules.
	pub(crate) failed_native: RefCell<Option<String>>,
}

impl Inner {
	pub(crate) fn raw(&self) -> Raw<'_> {
		self.state.raw()
	}
}

/// A Lua VM. Cloning gives another handle on the same VM. Not `Send`: the VM belongs to the simulation thread.
#[derive(Clone)]
pub struct Lua {
	pub(crate) inner: Rc<Inner>,
}

const INDEX_HELPERS: &str = "return function(t, k) return t[k] end, function(t, k, v) t[k] = v end";
const CACHE_SETUP: &str = "return setmetatable({}, { __mode = 'v' })";

impl Lua {
	/// A VM with the standard libraries, the JIT set as the options say.
	pub fn new(options: LuaOptions) -> Result<Lua, LuaError> {
		let state = OwnedState::new().ok_or(LuaError::Memory)?;
		let inner = Rc::new(Inner {
			state,
			resolver: RefCell::new(Rc::new(EveryHandleLive)),
			logger: RefCell::new(None),
			classes: RefCell::new(ClassTable::default()),
			helpers: Cell::new((0, 0)),
			object_cache: Cell::new(0),
			exception_objects: Cell::new(0),
			failed_native: RefCell::new(None),
		});
		let lua = Lua { inner };
		lua.raw().set_jit(options.jit && cfg!(feature = "jit"));
		lua.install_helpers()?;
		lua.install_instanceof()?;
		lua.install_object_text()?;
		lua.install_failure_reports()?;
		Ok(lua)
	}

	/// Ends the VM now, whatever still holds a value of it. A native function that keeps a value of its own VM (through state it captured) is held
	/// by that VM and holds the VM in turn, so the VM would never close by itself; the owner of a VM that is done calls this. Every handle on the VM is
	/// dead afterwards: dropping one is harmless, using one panics.
	pub fn close(&self) {
		self.inner.state.close();
		self.release_rust_side();
	}

	/// Lets go of what the VM's own bookkeeping holds: the class table's functions and the hooks capture engine state, and that state holds values of
	/// this VM, so they are the other half of the cycle.
	fn release_rust_side(&self) {
		let classes = std::mem::take(&mut *self.inner.classes.borrow_mut());
		let resolver = self.inner.resolver.replace(Rc::new(EveryHandleLive));
		let logger = self.inner.logger.take();
		drop((classes, resolver, logger));
	}

	pub(crate) fn from_inner(inner: Rc<Inner>) -> Lua {
		Lua { inner }
	}

	pub(crate) fn raw(&self) -> Raw<'_> {
		self.inner.raw()
	}

	pub(crate) fn weak(&self) -> Weak<Inner> {
		Rc::downgrade(&self.inner)
	}

	fn install_helpers(&self) -> Result<(), LuaError> {
		let raw = self.raw();
		let results = self.eval(INDEX_HELPERS, "=helpers")?;
		for value in &results {
			self.push(value);
		}
		let set = raw.make_ref();
		let get = raw.make_ref();
		self.inner.helpers.set((get, set));
		let cache = self.eval(CACHE_SETUP, "=objects")?;
		self.push(&cache[0]);
		self.inner.object_cache.set(raw.make_ref());
		Ok(())
	}

	/// Replaces the check that tells whether a handle still names a live object.
	pub fn set_handle_resolver(&self, resolver: Rc<dyn HandleResolver>) {
		*self.inner.resolver.borrow_mut() = resolver;
	}

	pub(crate) fn resolver(&self) -> Rc<dyn HandleResolver> {
		self.inner.resolver.borrow().clone()
	}

	/// Where the bridge reports rejected calls and swallowed engine failures.
	pub fn set_logger(&self, logger: impl Fn(&LogEntry) + 'static) {
		*self.inner.logger.borrow_mut() = Some(Rc::new(logger));
	}

	pub(crate) fn log(&self, kind: LogKind, message: &str) {
		let logger = self.inner.logger.borrow().clone();
		if let Some(logger) = logger {
			logger(&LogEntry {
				kind,
				message: message.to_string(),
				lua_stack: self.raw().traceback(),
			});
		}
	}

	/// Compiles a chunk into a function. `name` is the chunk name in messages (`@file.lua` or `=label`).
	pub fn load(&self, source: &str, name: &str) -> Result<Function, LuaError> {
		self.load_bytes(&crate::units::encode_text(source), name)
	}

	/// Compiles the content of a Lua file: the bytes are read as UTF-8 with U+FFFD for malformed parts, and a byte
	/// order mark stays a character, so a file that starts with one does not load (rules U26 and U30).
	pub fn load_file_bytes(&self, file_bytes: &[u8], name: &str) -> Result<Function, LuaError> {
		self.load_bytes(&crate::units::encode_file(file_bytes), name)
	}

	/// Compiles a chunk given as VM bytes (units of one to three bytes, see [`crate::units`]).
	pub fn load_bytes(&self, source: &[u8], name: &str) -> Result<Function, LuaError> {
		let raw = self.raw();
		raw.load(source, name).map_err(|message| LuaError::Syntax {
			chunk: name.to_string(),
			message,
		})?;
		Ok(Function(self.pop_ref()))
	}

	/// Runs a chunk and drops its results.
	pub fn exec(&self, source: &str, name: &str) -> Result<(), LuaError> {
		self.load(source, name)?.call(&[]).map(|_| ())
	}

	/// Runs a chunk and returns what it returns.
	pub fn eval(&self, source: &str, name: &str) -> Result<Vec<Value>, LuaError> {
		self.load(source, name)?.call(&[])
	}

	/// The global table.
	pub fn globals(&self) -> Table {
		self.raw().push_globals();
		Table(self.pop_ref())
	}

	/// A new empty table.
	pub fn create_table(&self) -> Table {
		self.raw().new_table();
		Table(self.pop_ref())
	}

	/// A Lua function that runs `f`. The closure must not capture [`Value`]s of this VM (they would keep it alive
	/// forever). An `Err` becomes a Lua error; a panic becomes a Lua error with the panic text.
	pub fn create_function<F>(&self, f: F) -> Function
	where
		F: Fn(&Lua, Vec<Value>) -> Result<Vec<Value>, LuaError> + 'static,
	{
		let native = ClosureNative {
			lua: self.weak(),
			f: Box::new(f),
		};
		self.raw().push_native(Box::new(native));
		Function(self.pop_ref())
	}

	/// Runs a full garbage collection.
	pub fn collect_garbage(&self) {
		self.raw().collect_garbage();
	}

	/// Memory the VM holds, in kilobytes.
	pub fn memory_kilobytes(&self) -> usize {
		self.raw().memory_kilobytes()
	}

	/// An engine object as a Lua value: one userdata per object and class, so the same object is `==` to itself and
	/// works as a table key. Fails when no class has that name.
	pub fn make_object(
		&self,
		bits: crate::HandleBits,
		class_name: &str,
	) -> Result<Value, LuaError> {
		let class = self
			.inner
			.classes
			.borrow()
			.id_of(class_name)
			.ok_or_else(|| LuaError::host(format!("no class named {class_name}")))?;
		push_object(self, bits, class);
		Ok(self.pop_value())
	}

	/// `table[key]` with metamethods, for any indexable value.
	pub fn index_get(&self, target: &Value, key: &Value) -> Result<Value, LuaError> {
		let (get, _) = self.inner.helpers.get();
		let results = self.call_ref(get, &[target.clone(), key.clone()])?;
		Ok(results.into_iter().next().unwrap_or(Value::Nil))
	}

	/// `target[key] = value` with metamethods.
	pub fn index_set(&self, target: &Value, key: &Value, value: &Value) -> Result<(), LuaError> {
		let (_, set) = self.inner.helpers.get();
		self.call_ref(set, &[target.clone(), key.clone(), value.clone()])
			.map(|_| ())
	}

	fn call_ref(&self, reference: i32, args: &[Value]) -> Result<Vec<Value>, LuaError> {
		let raw = self.raw();
		raw.push_ref(reference);
		self.call_on_stack(args)
	}

	pub(crate) fn call_function(
		&self,
		function: &Function,
		args: &[Value],
	) -> Result<Vec<Value>, LuaError> {
		self.raw().push_ref(function.0.key());
		self.call_on_stack(args)
	}

	/// Calls the function on top of the stack with `args`; leaves the stack as it was below the function.
	fn call_on_stack(&self, args: &[Value]) -> Result<Vec<Value>, LuaError> {
		let raw = self.raw();
		let base = raw.top() - 1;
		for arg in args {
			self.push(arg);
		}
		match raw.pcall(args.len() as i32, None) {
			Ok(()) => {
				let results = (base + 1..=raw.top()).map(|i| self.read(i)).collect();
				raw.set_top(base);
				Ok(results)
			}
			Err(failure) => {
				let error = self.error_from_failure(failure);
				raw.set_top(base);
				Err(error)
			}
		}
	}

	fn error_from_failure(&self, failure: CallFailure) -> LuaError {
		match failure.kind {
			FailureKind::Memory => LuaError::Memory,
			FailureKind::Handler => LuaError::ErrorHandler,
			FailureKind::Halted => LuaError::Halted,
			FailureKind::Runtime => {
				let value = self.read(-1);
				let message = match &value {
					Value::Str(bytes) => crate::units::decode_text(bytes),
					Value::Number(n) => n.to_string(),
					other => format!("(error object is a {} value)", describe_type(other)),
				};
				LuaError::Runtime {
					message,
					value,
					traceback: failure.traceback,
				}
			}
		}
	}

	/// Pops the top value of the stack into a registry reference.
	pub(crate) fn pop_ref(&self) -> Ref {
		let key = self.raw().make_ref();
		Ref::new(self.inner.clone(), key)
	}

	/// Pops the top value of the stack.
	pub(crate) fn pop_value(&self) -> Value {
		let value = self.read(-1);
		self.raw().pop(1);
		value
	}

	/// Pushes a Rust-side value onto the stack.
	pub(crate) fn push(&self, value: &Value) {
		let raw = self.raw();
		match value {
			Value::Nil => raw.push_nil(),
			Value::Bool(b) => raw.push_bool(*b),
			Value::Number(n) => raw.push_number(*n),
			Value::Str(bytes) => raw.push_bytes(bytes),
			Value::Table(table) => raw.push_ref(table.0.key()),
			Value::Function(function) => raw.push_ref(function.0.key()),
			Value::Object(object) => raw.push_ref(object.reference.key()),
			Value::Class(class) => push_class_value(self, *class),
			Value::Other(reference) => raw.push_ref(reference.key()),
		}
	}

	/// Reads the stack value at `index` as a [`Value`] (tables, functions and userdata become references).
	pub(crate) fn read(&self, index: i32) -> Value {
		let raw = self.raw();
		match raw.type_of(index) {
			LuaType::None | LuaType::Nil => Value::Nil,
			LuaType::Boolean => Value::Bool(raw.bool_at(index)),
			LuaType::Number => Value::Number(raw.number_at(index).unwrap_or(f64::NAN)),
			LuaType::String => Value::Str(raw.bytes_at(index).unwrap_or_default()),
			LuaType::Table => Value::Table(Table(self.reference_to(index))),
			LuaType::Function => Value::Function(Function(self.reference_to(index))),
			LuaType::Userdata => self.read_userdata(index),
			LuaType::LightUserdata | LuaType::Thread => Value::Other(self.reference_to(index)),
		}
	}

	fn read_userdata(&self, index: i32) -> Value {
		let payload = self.raw().payload(index);
		let reference = self.reference_to(index);
		match payload {
			Some(p) if p.magic == crate::vm::HANDLE_MAGIC => Value::Object(Object {
				reference,
				bits: crate::HandleBits {
					raw: p.raw,
					kind: p.kind,
				},
				class: crate::bridge::ClassId(p.class),
			}),
			Some(p) => Value::Class(crate::bridge::ClassId(p.class)),
			None => Value::Other(reference),
		}
	}

	fn reference_to(&self, index: i32) -> Ref {
		self.raw().push_value(index);
		self.pop_ref()
	}

	/// True when two values are the same VM value (`rawequal`).
	pub fn raw_equal(&self, a: &Value, b: &Value) -> bool {
		let raw = self.raw();
		self.push(a);
		self.push(b);
		let equal = raw.raw_equal(-2, -1);
		raw.pop(2);
		equal
	}
}

/// The Lua type name of a value, for messages.
pub(crate) fn describe_type(value: &Value) -> &'static str {
	match value {
		Value::Nil => "nil",
		Value::Bool(_) => "boolean",
		Value::Number(_) => "number",
		Value::Str(_) => "string",
		Value::Table(_) => "table",
		Value::Function(_) => "function",
		Value::Object(_) | Value::Class(_) | Value::Other(_) => "userdata",
	}
}

type ClosureFn = dyn Fn(&Lua, Vec<Value>) -> Result<Vec<Value>, LuaError>;

/// A Rust closure called from Lua.
struct ClosureNative {
	lua: Weak<Inner>,
	f: Box<ClosureFn>,
}

impl Native for ClosureNative {
	fn call(&self, raw: Raw<'_>) -> Outcome {
		let Some(inner) = self.lua.upgrade() else {
			raw.push_bytes(b"the Lua state is closed");
			return Outcome::Raise;
		};
		let lua = Lua::from_inner(inner);
		let _running = lua.inner.state.follow(raw);
		let args: Vec<Value> = (1..=raw.top()).map(|i| lua.read(i)).collect();
		match (self.f)(&lua, args) {
			Ok(results) => {
				for value in &results {
					lua.push(value);
				}
				Outcome::Return(results.len() as i32)
			}
			Err(LuaError::Halted) => Outcome::Halt,
			Err(error) => {
				lua.push(&error_value(&error));
				Outcome::Raise
			}
		}
	}
}

/// The Lua value an error is raised as.
pub(crate) fn error_value(error: &LuaError) -> Value {
	match error {
		LuaError::Runtime { value, .. } => value.clone(),
		other => Value::text(other.message()),
	}
}
