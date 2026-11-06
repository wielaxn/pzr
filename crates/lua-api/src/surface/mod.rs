//! The list of names the Lua-visible API consists of: classes with their method names, class tables with their
//! members, global functions, events, and (where known) parameter lists.
//!
//! The list is data read at run time (`text` module). It holds names and shapes only; what a name does is the spec of
//! its area ([lua](../../../docs/design/lua.md), "Where the API list lives").

mod text;

use std::fmt;

/// A Lua-visible class: its method table as `__classmetatables` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassEntry {
	/// The qualified name, as the class value prints it.
	pub long_name: String,
	/// The Lua type of the metatable's `__index` (`table` for all but one class).
	pub index_type: String,
	/// The keys of the metatable, `__index` first among them.
	pub meta_keys: Vec<String>,
	/// The global names whose class table belongs to this class (none for classes reached only through values).
	pub global_names: Vec<String>,
	/// Instance method names, inherited ones included.
	pub methods: Vec<String>,
}

/// What a class table member is, in the terms the harness compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MemberKind {
	Function,
	Number,
	Text,
	Boolean,
	/// A plain table.
	Table,
	/// A nested class table.
	ClassTable,
	/// Any other userdata: the class value, enum constants.
	Userdata,
	/// A numeric constant that is a Java value (integer types).
	UserdataInt,
	/// A numeric constant that is a Java value (decimal types).
	UserdataDecimal,
}

impl MemberKind {
	/// True for a member that is a Java value: an enum or other object, or a number of a type other than double.
	pub fn is_java_value(self) -> bool {
		matches!(
			self,
			MemberKind::Userdata | MemberKind::UserdataInt | MemberKind::UserdataDecimal
		)
	}

	/// The word the harness files use.
	pub fn word(self) -> &'static str {
		match self {
			MemberKind::Function => "function",
			MemberKind::Number => "number",
			MemberKind::Text => "string",
			MemberKind::Boolean => "boolean",
			MemberKind::Table => "table",
			MemberKind::ClassTable => "classtable",
			MemberKind::Userdata => "userdata",
			MemberKind::UserdataInt => "userdata-int",
			MemberKind::UserdataDecimal => "userdata-decimal",
		}
	}

	/// The kind with the given harness word.
	pub fn from_word(word: &str) -> Option<MemberKind> {
		[
			MemberKind::Function,
			MemberKind::Number,
			MemberKind::Text,
			MemberKind::Boolean,
			MemberKind::Table,
			MemberKind::ClassTable,
			MemberKind::Userdata,
			MemberKind::UserdataInt,
			MemberKind::UserdataDecimal,
		]
		.into_iter()
		.find(|kind| kind.word() == word)
	}
}

/// One member of a class table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
	pub name: String,
	pub kind: MemberKind,
}

/// A class table: the global table of static members, or a nested one reached through its outer class table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassTableEntry {
	/// The global name, or `Outer.Inner` for a nested table.
	pub path: String,
	/// The qualified name of the class the table belongs to.
	pub class: String,
	pub members: Vec<Member>,
}

impl ClassTableEntry {
	/// True for a table reached through an outer class table.
	pub fn is_nested(&self) -> bool {
		self.path.contains('.')
	}
}

/// Where a global function comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FunctionOrigin {
	/// An engine function with one signature.
	Engine,
	/// An engine function with several signatures.
	EngineOverloaded,
	/// Defined by the shipped Lua; the boot provides it, the engine must not.
	ShippedLua,
	/// Belongs to the VM's own library (`library:<name>` in the files).
	Library(String),
}

impl FunctionOrigin {
	/// The text the harness files use.
	pub fn word(&self) -> String {
		match self {
			FunctionOrigin::Engine => "java".to_string(),
			FunctionOrigin::EngineOverloaded => "java-overloaded".to_string(),
			FunctionOrigin::ShippedLua => "lua".to_string(),
			FunctionOrigin::Library(name) => format!("library:{name}"),
		}
	}

	fn from_word(word: &str) -> Option<FunctionOrigin> {
		match word {
			"java" => Some(FunctionOrigin::Engine),
			"java-overloaded" => Some(FunctionOrigin::EngineOverloaded),
			"lua" => Some(FunctionOrigin::ShippedLua),
			_ => word
				.strip_prefix("library:")
				.map(|name| FunctionOrigin::Library(name.to_string())),
		}
	}
}

/// A global function name and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalFunctionEntry {
	pub name: String,
	pub origin: FunctionOrigin,
}

/// One public method signature of a class, as far as it is known (declared by the exact class only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureEntry {
	/// The qualified name of the declaring class.
	pub class: String,
	pub is_static: bool,
	/// The simple name of the return type.
	pub returns: String,
	pub name: String,
	/// Simple names of the parameter types, arrays with a `[]` suffix.
	pub params: Vec<String>,
}

/// The value of one Java-value constant of a class table (spec bridge V12, V13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstantEntry {
	/// The path of the class table (`Outer` or `Outer.Inner`).
	pub path: String,
	pub member: String,
	/// The qualified name of the value's class; empty when the golden could not tell.
	pub class: String,
	/// What the value prints as.
	pub text: String,
}

/// A table the engine makes (a package table such as `java.util`, or `Hook`): its members and their kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeEntry {
	pub path: String,
	pub members: Vec<Member>,
}

/// An event that fires before the server start event, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiredEvent {
	pub position: usize,
	pub name: String,
	/// The Lua types of its arguments.
	pub arg_types: Vec<String>,
}

/// Everything the engine knows about the shape of the Lua-visible API.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SurfaceList {
	pub classes: Vec<ClassEntry>,
	pub class_tables: Vec<ClassTableEntry>,
	pub global_functions: Vec<GlobalFunctionEntry>,
	pub events: Vec<String>,
	/// Dotted Lua function names that data scripts name in `On...` fields.
	pub callbacks: Vec<String>,
	pub signatures: Vec<SignatureEntry>,
	pub constants: Vec<ConstantEntry>,
	pub shapes: Vec<ShapeEntry>,
	/// The events that fire during the server start, in the order they fire.
	pub start_events: Vec<FiredEvent>,
}

/// A line of a surface file that could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceError {
	/// 1-based line number (0 for a problem with the whole file).
	pub line: usize,
	pub message: String,
}

impl fmt::Display for SurfaceError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "surface file, line {}: {}", self.line, self.message)
	}
}

impl std::error::Error for SurfaceError {}
