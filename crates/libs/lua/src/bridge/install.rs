//! Putting classes into the VM: the class global table (`ArrayList.new`, statics, constants, `.class`), the method
//! table every instance reads through, the `__classmetatables` entry mods hook, and the objects themselves.
//!
//! Method tables are ordinary mutable Lua tables, one per class, each holding its own copy of the inherited methods
//! (spec M2, M3): a mod replacing `__classmetatables[C.class].__index.m` changes `m` for instances of exactly `C`.

use std::rc::Rc;

use super::def::{ClassDef, ClassId, Constant, MethodDef, MethodSummary, Overload, Return};
use super::dispatch::{CallKind, CallNative};
use super::table::ClassEntry;
use crate::error::LuaError;
use crate::failure_report::EXCEPTION_INSTANCE_NAME;
use crate::handle::{CONSTANT_KIND, HandleBits};
use crate::lua::Lua;
use crate::value::{Function, Table, Value};
use crate::vm::{CLASS_MAGIC, HANDLE_MAGIC, Native, Payload};

const CLASS_METATABLES: &str = "__classmetatables";
/// Registry key of the text function (patch 0047 reads the same name).
const OBJECT_TEXT_KEY: &std::ffi::CStr = c"pzr_object_text";
/// What a userdata this crate did not make prints as.
const FOREIGN_USERDATA_TEXT: &str = "userdata";
/// The class of constants with no registered class. The name is not a valid Lua name, so no script can reach it.
const PLAIN_VALUE_CLASS: &str = "<java value>";
const PLAIN_VALUE_LONG_NAME: &str = "java.lang.Object";

/// Pushes the `Class.class` value of a registered class.
pub(crate) fn push_class_value(lua: &Lua, class: ClassId) {
	let reference = lua.inner.classes.borrow().entry(class).class_value;
	lua.raw().push_ref(reference);
}

/// Pushes the userdata for an object. The same handle and class always give the same userdata while Lua holds it,
/// so `==` and table keys work (spec V4).
pub(crate) fn push_object(lua: &Lua, bits: HandleBits, class: ClassId) {
	let raw = lua.raw();
	let key = object_key(bits, class);
	raw.push_ref(lua.inner.object_cache.get());
	let cache = raw.top();
	raw.push_bytes(&key);
	raw.raw_get(cache);
	if raw.type_of(-1) == crate::vm::LuaType::Userdata {
		raw.remove(cache);
		return;
	}
	raw.pop(1);
	raw.push_payload(Payload {
		magic: HANDLE_MAGIC,
		raw: bits.raw,
		class: class.0,
		kind: bits.kind,
	});
	let metatable = lua.inner.classes.borrow().entry(class).metatable;
	raw.push_ref(metatable);
	raw.set_metatable(-2);
	raw.push_bytes(&key);
	raw.push_value(-2);
	raw.raw_set(cache);
	raw.remove(cache);
}

fn object_key(bits: HandleBits, class: ClassId) -> [u8; 13] {
	let mut key = [0u8; 13];
	key[..8].copy_from_slice(&bits.raw.to_le_bytes());
	key[8] = bits.kind;
	key[9..].copy_from_slice(&class.0.to_le_bytes());
	key
}

impl Lua {
	/// Adds `instanceof(object, "ClassName")` (spec M7). Called by [`Lua::new`].
	pub(crate) fn install_instanceof(&self) -> Result<(), LuaError> {
		let function = self.create_function(|lua, args| {
			let name = args.get(1).and_then(Value::as_text).unwrap_or_default();
			let answer = match args.first() {
				Some(Value::Object(object)) => lua
					.inner
					.classes
					.borrow()
					.is_instance_of(object.class, &name),
				Some(Value::Number(_)) => matches!(name.as_str(), "Double" | "Number" | "Object"),
				Some(Value::Bool(_)) => matches!(name.as_str(), "Boolean" | "Object"),
				Some(value @ Value::Other(_)) => {
					name == EXCEPTION_INSTANCE_NAME && lua.is_exception_object(value)
				}
				_ => false,
			};
			Ok(vec![Value::Bool(answer)])
		});
		self.globals()
			.set_str("instanceof", &Value::Function(function))
	}

	/// Registers the host function the VM calls for the text of an engine object or class value that has no
	/// `__tostring` of its own (patch 0047; spec bridge M1, M5, M6). Called by [`Lua::new`].
	pub(crate) fn install_object_text(&self) -> Result<(), LuaError> {
		let to_text = self.create_function(|lua, args| {
			let text = match args.first() {
				Some(Value::Object(object)) => lua
					.inner
					.classes
					.borrow()
					.describe(object.class, object.bits),
				Some(Value::Class(class)) => lua.inner.classes.borrow().class_value_text(*class),
				_ => String::from(FOREIGN_USERDATA_TEXT),
			};
			Ok(vec![Value::text(&text)])
		});
		self.push(&Value::Function(to_text));
		self.raw().set_registry_field(OBJECT_TEXT_KEY);
		Ok(())
	}

	/// Registers a class: installs its global table, its method table and its `__classmetatables` entry.
	pub fn register_class(&self, def: ClassDef) -> Result<ClassId, LuaError> {
		let (id, metatable) = self.build_class(&def)?;
		self.publish_class_hook(id, &metatable)?;
		self.publish_class_table(id, &def)?;
		Ok(id)
	}

	/// Makes the class and its metatable without publishing either (no global, no `__classmetatables` entry).
	fn build_class(&self, def: &ClassDef) -> Result<(ClassId, Table), LuaError> {
		let parent = self.parent_of(def)?;
		let id = self.inner.classes.borrow().next_id();
		let methods = self.merged_methods(def, parent, id);
		let class_value = self.make_class_value(id);
		let method_table = self.create_table();
		for method in &methods {
			let function = self.call_function_for(CallKind::Instance, Some(id), method.clone());
			method_table.set_str(&method.name, &Value::Function(function))?;
		}
		let metatable = self.create_table();
		metatable.set_str("__index", &Value::Table(method_table))?;
		let metatable_ref = self.ref_key(&Value::Table(metatable.clone()));
		self.inner.classes.borrow_mut().add(ClassEntry {
			name: def.name.clone(),
			long_name: def.long_name.clone(),
			parent,
			describe: def.describe.clone(),
			methods,
			class_value,
			metatable: metatable_ref,
		});
		Ok((id, metatable))
	}

	/// A Java value for a constant (spec V12, V13): a userdata that prints as `text` and has the methods of the
	/// registered class `class`, or no methods when there is none. The same call twice gives two different values.
	pub fn java_value(&self, class: Option<&str>, text: &str) -> Result<Value, LuaError> {
		let id = match class.and_then(|name| self.class_id(name)) {
			Some(id) => id,
			None => self.plain_value_class()?,
		};
		let raw_name = self.inner.classes.borrow_mut().add_constant_text(text);
		let bits = HandleBits {
			raw: raw_name,
			kind: CONSTANT_KIND,
		};
		push_object(self, bits, id);
		let value = self.read(-1);
		self.raw().pop(1);
		Ok(value)
	}

	/// The Java enum constant of `class` named `text`: as [`Lua::java_value`], but one constant is one object, so reading it twice gives values that
	/// compare equal and are the same table key.
	pub fn java_enum_value(&self, class: &str, text: &str) -> Result<Value, LuaError> {
		let id = match self.class_id(class) {
			Some(id) => id,
			None => self.plain_value_class()?,
		};
		let raw_name = self.inner.classes.borrow_mut().intern_constant_text(class, text);
		let bits = HandleBits {
			raw: raw_name,
			kind: CONSTANT_KIND,
		};
		push_object(self, bits, id);
		let value = self.read(-1);
		self.raw().pop(1);
		Ok(value)
	}

	/// The class of constants whose own class is unknown or not registered: no methods, never published.
	fn plain_value_class(&self) -> Result<ClassId, LuaError> {
		if let Some(id) = self.class_id(PLAIN_VALUE_CLASS) {
			return Ok(id);
		}
		let mut def = ClassDef::new(PLAIN_VALUE_CLASS, PLAIN_VALUE_LONG_NAME);
		def.answers_get_class = false;
		Ok(self.build_class(&def)?.0)
	}

	/// Registers a function that is a plain Lua global (`getPlayer`, `isServer`; spec C2).
	pub fn register_global_function(&self, method: MethodDef) -> Result<(), LuaError> {
		let name = method.name.clone();
		let function = self.call_function_for(CallKind::Static, None, Rc::new(method));
		self.globals().set_str(&name, &Value::Function(function))
	}

	fn parent_of(&self, def: &ClassDef) -> Result<Option<ClassId>, LuaError> {
		let Some(parent) = &def.parent else {
			return Ok(None);
		};
		match self.inner.classes.borrow().id_of(parent) {
			Some(id) => Ok(Some(id)),
			None => Err(LuaError::host(format!(
				"class {} names the unregistered parent {parent}",
				def.name
			))),
		}
	}

	/// The parent's methods with the class's own on top (a method of the same name replaces the parent's).
	fn merged_methods(
		&self,
		def: &ClassDef,
		parent: Option<ClassId>,
		id: ClassId,
	) -> Vec<Rc<MethodDef>> {
		let mut methods: Vec<Rc<MethodDef>> = match parent {
			Some(parent_id) => self.inner.classes.borrow().entry(parent_id).methods.clone(),
			None => Vec::new(),
		};
		// Every object answers `getClass()` with its own class value (spec M6).
		let get_class = MethodDef::single(
			"getClass",
			Overload::new(&[], "Class", move |_| Ok(Return::Value(Value::Class(id)))),
		);
		let own_class_answer = def.answers_get_class.then_some(&get_class);
		for own in own_class_answer.into_iter().chain(&def.methods) {
			let own = Rc::new(own.clone());
			match methods.iter().position(|m| m.name == own.name) {
				Some(at) => methods[at] = own,
				None => methods.push(own),
			}
		}
		methods
	}

	fn make_class_value(&self, id: ClassId) -> i32 {
		let raw = self.raw();
		raw.push_payload(Payload {
			magic: CLASS_MAGIC,
			raw: 0,
			class: id.0,
			kind: 0,
		});
		raw.make_ref()
	}

	/// `__classmetatables[Class.class] = metatable`, creating `__classmetatables` on first use.
	fn publish_class_hook(&self, id: ClassId, metatable: &Table) -> Result<(), LuaError> {
		let globals = self.globals();
		let hooks = match globals.get_str(CLASS_METATABLES)? {
			Value::Table(table) => table,
			_ => {
				let table = self.create_table();
				globals.set_str(CLASS_METATABLES, &Value::Table(table.clone()))?;
				table
			}
		};
		hooks.set(&Value::Class(id), &Value::Table(metatable.clone()))
	}

	/// The global table named like the class: `class`, `new`, statics and constants.
	fn publish_class_table(&self, id: ClassId, def: &ClassDef) -> Result<(), LuaError> {
		let table = self.create_table();
		table.set_str("class", &Value::Class(id))?;
		if !def.constructors.is_empty() {
			let constructors = MethodDef {
				name: "new".to_string(),
				overloads: def.constructors.clone(),
			};
			let function =
				self.call_function_for(CallKind::Constructor, Some(id), Rc::new(constructors));
			table.set_str("new", &Value::Function(function))?;
		}
		for method in &def.statics {
			let function =
				self.call_function_for(CallKind::Static, Some(id), Rc::new(method.clone()));
			table.set_str(&method.name, &Value::Function(function))?;
		}
		for (name, constant) in &def.constants {
			table.set_str(name, &self.constant_value(constant)?)?;
		}
		self.globals().set_str(&def.name, &Value::Table(table))
	}

	fn call_function_for(
		&self,
		kind: CallKind,
		class: Option<ClassId>,
		method: Rc<MethodDef>,
	) -> Function {
		let native = CallNative {
			lua: self.weak(),
			kind,
			class,
			method,
		};
		self.native_function(native)
	}

	fn native_function(&self, native: impl Native + 'static) -> Function {
		self.raw().push_native(Box::new(native));
		Function(self.pop_ref())
	}

	/// Keeps a value alive in the registry and returns the reference number (never released: classes live as long
	/// as the VM).
	fn ref_key(&self, value: &Value) -> i32 {
		self.push(value);
		self.raw().make_ref()
	}

	/// The class registered under `name`.
	pub fn class_id(&self, name: &str) -> Option<ClassId> {
		self.inner.classes.borrow().id_of(name)
	}

	/// The simple name of the class an object belongs to.
	pub fn class_name_of(&self, object: &crate::value::Object) -> String {
		self.inner.classes.borrow().name(object.class).to_string()
	}

	/// The instance methods of the class an object belongs to, inherited ones included, one entry for each signature, as the reflection helpers of
	/// debug mode list them (spec/ui/debug-mode.md DB81, DB95).
	pub fn class_methods_of(&self, object: &crate::value::Object) -> Vec<MethodSummary> {
		let classes = self.inner.classes.borrow();
		let entry = classes.entry(object.class);
		let class = entry.name.clone();
		entry
			.methods
			.iter()
			.flat_map(|method| {
				method.overloads.iter().map(|overload| MethodSummary {
					class: class.clone(),
					name: method.name.clone(),
					parameters: overload.params.iter().map(|param| param.ty.display()).collect(),
					returns: overload.returns.clone(),
				})
			})
			.collect()
	}

	/// The values 1..#t of a table (raw access); empty for other values.
	pub(crate) fn array_items(&self, table: &Value) -> Vec<Value> {
		let Value::Table(_) = table else {
			return Vec::new();
		};
		let raw = self.raw();
		self.push(table);
		let at = raw.top();
		let count = raw.raw_length(at);
		let mut items = Vec::with_capacity(count);
		for position in 1..=count {
			raw.raw_get_index(at, position as i32);
			items.push(self.read(-1));
			raw.pop(1);
		}
		raw.pop(1);
		items
	}
}

impl Lua {
	fn constant_value(&self, constant: &Constant) -> Result<Value, LuaError> {
		Ok(match constant {
			Constant::Number(n) => Value::Number(*n),
			Constant::Bool(b) => Value::Bool(*b),
			Constant::Text(text) => Value::text(text),
			// one constant is one object: the value a method hands out for it (`java_enum_value`) is this one
			Constant::JavaValue { class: Some(class), text } => self.java_enum_value(class, text)?,
			Constant::JavaValue { class: None, text } => self.java_value(None, text)?,
		})
	}
}
