//! The description of a Lua-visible class: data the API-surface generator (roadmap 6.2) can fill in, and hand-written
//! stand-ins use in tests.
//!
//! A class has a Lua name (the global table), a long name used in error messages, an optional parent, constructors,
//! instance methods, static functions and constants. A name with several signatures is one [`MethodDef`] with several
//! [`Overload`]s, listed in the order the host's runtime would list them (the numeric order for game classes is an
//! open question, spec/QUESTIONS.md "lua.bridge.overload-order.001").

use std::rc::Rc;

use crate::handle::HandleBits;
use crate::lua::Lua;
use crate::value::Value;

/// A class known to the VM, numbered in registration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClassId(pub u32);

/// The type of one parameter, in the terms the bridge rules use (spec lua.bridge.values.001, V5 to V11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamType {
	Byte,
	Short,
	Int,
	Long,
	/// A 16-bit character code.
	Char,
	Float,
	Double,
	Boolean,
	/// Text.
	Text,
	/// Any value ("Object"): numbers stay doubles, everything else is passed unchanged.
	Object,
	/// A number object (the wrapper of a double).
	Number,
	/// An engine object of the named class or a subclass.
	Class(String),
	/// A Lua function (the original's `LuaClosure` parameter type).
	LuaFunction,
	/// A Lua table (the original's `KahluaTable` parameter type).
	LuaTable,
	/// An array built from a Lua table whose elements 1..#t all fit the element type.
	Array(Box<ParamType>),
}

impl ParamType {
	/// True for the types a number or boolean can fill by value (not reference types).
	pub fn is_primitive(&self) -> bool {
		matches!(
			self,
			ParamType::Byte
				| ParamType::Short
				| ParamType::Int
				| ParamType::Long
				| ParamType::Char
				| ParamType::Float
				| ParamType::Double
				| ParamType::Boolean
		)
	}

	/// True for the numeric primitives.
	pub fn is_numeric_primitive(&self) -> bool {
		self.is_primitive() && *self != ParamType::Boolean
	}

	/// The name printed in "expected argument of type ..." and in the call syntax help.
	pub fn display(&self) -> String {
		match self {
			ParamType::Byte => "byte".into(),
			ParamType::Short => "short".into(),
			ParamType::Int => "int".into(),
			ParamType::Long => "long".into(),
			ParamType::Char => "char".into(),
			ParamType::Float => "float".into(),
			ParamType::Double => "double".into(),
			ParamType::Boolean => "boolean".into(),
			ParamType::Text => "String".into(),
			ParamType::Object => "Object".into(),
			ParamType::Number => "Number".into(),
			ParamType::Class(name) => name.clone(),
			ParamType::LuaFunction => "LuaClosure".into(),
			ParamType::LuaTable => "KahluaTable".into(),
			ParamType::Array(element) => format!("{}[]", element.display()),
		}
	}
}

/// An argument after conversion to its parameter type.
#[derive(Clone, Debug)]
pub enum Arg {
	/// null (nil given to a reference parameter, or to a primitive one: see rule V8).
	Null,
	Bool(bool),
	/// An integer parameter value, already cut and saturated to the parameter's range.
	Int(i64),
	/// A float or double parameter value; a float parameter holds the nearest 32-bit float.
	Float(f64),
	Text(String),
	/// A value passed through unchanged (Object, Number or class-typed parameters).
	Value(Value),
	Array(Vec<Arg>),
}

/// What an engine function returns, in the terms of the bridge's return rules (V1 to V3).
#[derive(Clone, Debug)]
pub enum Return {
	/// No values at all.
	Void,
	/// One nil.
	Null,
	Bool(bool),
	/// Any integer type; rounded to a double (V1).
	Int(i64),
	/// A 32-bit float, widened exactly.
	Float(f32),
	Double(f64),
	Text(String),
	/// An engine object of the named class.
	Object {
		bits: HandleBits,
		class: String,
	},
	/// A Lua value returned as it is.
	Value(Value),
	/// A new plain Lua table, indices from 1 (V3).
	Array(Vec<Return>),
}

/// An exception inside an engine function: the call is logged and returns no values (E3); for a constructor it is a
/// Lua error (E4).
#[derive(Clone, Debug)]
pub struct Exception(pub String);

/// What an implementation sees of a call.
pub struct Call<'a> {
	pub lua: &'a Lua,
	/// The object the method was called on (instance methods). Already checked: it is live and of the right class.
	pub this: Option<HandleBits>,
	pub args: Vec<Arg>,
}

impl Call<'_> {
	/// Integer argument `index` (0 is the first argument after self); 0 when it is not an integer.
	pub fn int(&self, index: usize) -> i64 {
		match self.args.get(index) {
			Some(Arg::Int(n)) => *n,
			_ => 0,
		}
	}

	/// Float or double argument `index`.
	pub fn float(&self, index: usize) -> f64 {
		match self.args.get(index) {
			Some(Arg::Float(n)) => *n,
			Some(Arg::Int(n)) => *n as f64,
			_ => 0.0,
		}
	}

	/// Boolean argument `index`.
	pub fn bool(&self, index: usize) -> bool {
		matches!(self.args.get(index), Some(Arg::Bool(true)))
	}

	/// Text argument `index`, if it is text.
	pub fn text(&self, index: usize) -> Option<&str> {
		match self.args.get(index) {
			Some(Arg::Text(text)) => Some(text),
			_ => None,
		}
	}
}

/// The Rust function behind one signature.
pub type Implementation = Rc<dyn Fn(&mut Call<'_>) -> Result<Return, Exception>>;

/// One parameter of a signature.
#[derive(Clone, Debug)]
pub struct Param {
	pub ty: ParamType,
	/// Name shown in the call syntax help; `argN` when absent.
	pub name: Option<String>,
}

/// One signature of a function and the Rust function that runs for it.
#[derive(Clone)]
pub struct Overload {
	pub params: Vec<Param>,
	/// Return type as the syntax help prints it (`int`, `E`, `void`).
	pub returns: String,
	pub run: Implementation,
	/// True for a placeholder whose parameter list is not known (a name from the API-surface list that has no
	/// signature yet): any number of arguments is accepted and none is converted.
	pub takes_any_arguments: bool,
}

impl Overload {
	/// A signature from parameter types.
	pub fn new(
		params: &[ParamType],
		returns: &str,
		run: impl Fn(&mut Call<'_>) -> Result<Return, Exception> + 'static,
	) -> Overload {
		Overload {
			params: params
				.iter()
				.map(|ty| Param {
					ty: ty.clone(),
					name: None,
				})
				.collect(),
			returns: returns.to_string(),
			run: Rc::new(run),
			takes_any_arguments: false,
		}
	}

	/// A placeholder signature that accepts any arguments and converts none of them (see `takes_any_arguments`).
	pub fn any_arguments(
		returns: &str,
		run: impl Fn(&mut Call<'_>) -> Result<Return, Exception> + 'static,
	) -> Overload {
		Overload {
			takes_any_arguments: true,
			..Overload::new(&[], returns, run)
		}
	}

	/// True when every parameter is an `int` (such signatures are tried after the others of the same length, O).
	pub fn is_all_int(&self) -> bool {
		!self.params.is_empty() && self.params.iter().all(|p| p.ty == ParamType::Int)
	}
}

/// A function name with its signatures.
#[derive(Clone)]
pub struct MethodDef {
	pub name: String,
	pub overloads: Vec<Overload>,
}

impl MethodDef {
	/// A function with one signature.
	pub fn single(name: &str, overload: Overload) -> MethodDef {
		MethodDef {
			name: name.to_string(),
			overloads: vec![overload],
		}
	}
}

/// A static constant that reads as a plain Lua value (double, boolean or text constants, spec V12).
#[derive(Clone, Debug)]
pub enum Constant {
	Number(f64),
	Bool(bool),
	Text(String),
	/// A constant of any other type: an enum value, or a number of a type other than double. It is a Java value
	/// (userdata) that prints as `text` and has the methods of `class` (spec V12, V13). `class` is the registered name
	/// of its class; a class that is not registered (yet) gives a value with no methods.
	JavaValue {
		class: Option<String>,
		text: String,
	},
}

/// Tells how an object prints (`tostring`).
pub type Describe = Rc<dyn Fn(HandleBits) -> String>;

/// A Lua-visible class.
#[derive(Clone)]
pub struct ClassDef {
	/// The global table name (`ArrayList`) and the simple name in messages.
	pub name: String,
	/// The long name in "No implementation found" messages (`java.util.ArrayList`).
	pub long_name: String,
	/// The parent class, already registered; its public methods are inherited (C7, M2).
	pub parent: Option<String>,
	pub constructors: Vec<Overload>,
	pub methods: Vec<MethodDef>,
	pub statics: Vec<MethodDef>,
	pub constants: Vec<(String, Constant)>,
	/// How an object of this class prints; defaults to `<long name>@<hex of the raw handle>`.
	pub describe: Option<Describe>,
	/// Whether objects answer `getClass()` (spec M6). Interfaces and a few special entries do not (spec surface S3).
	pub answers_get_class: bool,
}

impl ClassDef {
	/// A class with no members.
	pub fn new(name: &str, long_name: &str) -> ClassDef {
		ClassDef {
			name: name.to_string(),
			long_name: long_name.to_string(),
			parent: None,
			constructors: Vec::new(),
			methods: Vec::new(),
			statics: Vec::new(),
			constants: Vec::new(),
			describe: None,
			answers_get_class: true,
		}
	}
}

/// One signature of an instance method, as the reflection helpers describe it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodSummary {
	/// The simple name of the class the object belongs to.
	pub class: String,
	pub name: String,
	/// The parameter types as the call syntax help prints them.
	pub parameters: Vec<String>,
	pub returns: String,
}
