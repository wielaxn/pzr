//! Placeholders for names of the API list that have no implementation yet.
//!
//! A placeholder keeps the name visible to Lua (so `pairs` over a method table, `type(f)` and mod hooks see what the
//! original shows) and, when called, logs that it is not implemented and returns no values. Where the list knows the
//! parameter types of a method, the placeholder takes exactly those, so argument errors read as the original's.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use pz_lua::{Exception, MethodDef, Overload, ParamType, Return};

use crate::logic::not_yet_names::{declared_type, not_yet_name};
use crate::logic::surface::SignatureEntry;

/// What an unimplemented name does when Lua calls it.
#[derive(Clone, Default)]
// pzr:dev D120 a name of a later interface step answers with the neutral value of its type (zero, false, empty text, empty list) and a note, instead of the stock answer
pub enum PlaceholderStyle {
	/// Raises an error that says the name is not implemented (the dedicated server).
	#[default]
	Failing,
	/// Notes the call in the log and answers with the neutral value of its declared type, so the Lua that called it goes on (the client,
	/// for the names of the interface steps that are not built yet).
	NotYet(NotYetLog),
}

/// How often each not-yet name was called. The host reads it after the boot.
#[derive(Clone, Default)]
pub struct NotYetLog {
	calls: Rc<RefCell<BTreeMap<String, usize>>>,
	/// What the program was doing when each label was first called (a file, an event), as the host last set it.
	first_context: Rc<RefCell<BTreeMap<String, String>>>,
	context: Rc<RefCell<String>>,
	/// Makes the empty list a not-yet name answers with when it returns a list; none: such a name answers with nothing.
	empty_list: Option<Rc<dyn Fn() -> Return>>,
}

/// The declared return types that are lists.
const LIST_TYPES: [&str; 3] = ["ArrayList", "List", "Vector"];

impl NotYetLog {
	/// A log whose list-returning names answer with the list `empty_list` makes.
	pub fn with_empty_list(empty_list: impl Fn() -> Return + 'static) -> NotYetLog {
		NotYetLog {
			empty_list: Some(Rc::new(empty_list)),
			..NotYetLog::default()
		}
	}

	/// The neutral value for a declared return type.
	fn neutral(
		&self,
		returns: &str,
	) -> Return {
		match (&self.empty_list, LIST_TYPES.contains(&returns)) {
			(Some(empty_list), true) => empty_list(),
			_ => neutral_return(returns),
		}
	}

	/// Says what the program is doing now; the first call of each label keeps it.
	pub fn set_context(
		&self,
		context: &str,
	) {
		*self.context.borrow_mut() = context.to_string();
	}

	/// What the program was doing when the label was first called.
	pub fn first_contexts(&self) -> BTreeMap<String, String> {
		self.first_context.borrow().clone()
	}

	/// Notes a call; true for the first call of the label.
	pub fn note(
		&self,
		label: &str,
	) -> bool {
		let mut calls = self.calls.borrow_mut();
		let count = calls.entry(label.to_string()).or_default();
		*count += 1;
		let first = *count == 1;
		if first {
			let context = self.context.borrow().clone();
			self.first_context.borrow_mut().insert(label.to_string(), context);
		}
		first
	}

	/// The calls so far: label to count.
	pub fn calls(&self) -> BTreeMap<String, usize> {
		self.calls.borrow().clone()
	}
}

/// The value a not-yet name answers with, by the return type the list gives it: zero, false, empty text, or nothing for an object. (A
/// list is empty: [`NotYetLog::neutral`]; so are an array and a table.)
fn neutral_return(returns: &str) -> Return {
	match returns {
		"void" => Return::Void,
		"boolean" | "Boolean" => Return::Bool(false),
		"byte" | "short" | "int" | "long" | "char" | "Integer" | "Long" | "Short" | "Byte" => {
			Return::Int(0)
		}
		"float" | "Float" => Return::Float(0.0),
		"double" | "Double" | "Number" => Return::Double(0.0),
		"String" => Return::Text(String::new()),
		"KahluaTable" => Return::Array(Vec::new()),
		array if array.ends_with("[]") => Return::Array(Vec::new()),
		_ => Return::Null,
	}
}

/// The text logged when a placeholder runs.
fn not_implemented_text(label: &str) -> String {
	format!("{label} is not implemented yet")
}

/// A function with the given signatures, or one that takes any arguments when none is known.
pub fn placeholder_method(
	label: &str,
	name: &str,
	signatures: &[&SignatureEntry],
) -> MethodDef {
	placeholder_method_in(&PlaceholderStyle::Failing, label, name, signatures)
}

/// As [`placeholder_method`], behaving as the style says.
pub fn placeholder_method_in(
	style: &PlaceholderStyle,
	label: &str,
	name: &str,
	signatures: &[&SignatureEntry],
) -> MethodDef {
	placeholder_with(style, label, name, signatures, standalone_param_type)
}

/// As [`placeholder_method_in`], for the signatures a hand-written method of the same name does not cover: their parameter types are the
/// strict ones, so the placeholder never takes a call the hand-written overloads answer.
pub fn kept_placeholder_in(
	style: &PlaceholderStyle,
	label: &str,
	name: &str,
	signatures: &[&SignatureEntry],
) -> MethodDef {
	placeholder_with(style, label, name, signatures, param_type)
}

fn placeholder_with(
	style: &PlaceholderStyle,
	label: &str,
	name: &str,
	signatures: &[&SignatureEntry],
	param: fn(&str) -> ParamType,
) -> MethodDef {
	let text = not_implemented_text(label);
	if let PlaceholderStyle::NotYet(log) = style {
		return not_yet_method(log, label, name, signatures, param);
	}
	if signatures.is_empty() {
		return MethodDef::single(
			name,
			Overload::any_arguments("Object", move |_| Err(Exception(text.clone()))),
		);
	}
	let mut ordered: Vec<&SignatureEntry> = signatures.to_vec();
	ordered.sort_by(|a, b| a.params.cmp(&b.params));
	let overloads = ordered
		.into_iter()
		.map(|sig| {
			let params: Vec<ParamType> = sig.params.iter().map(|p| param(p)).collect();
			let text = text.clone();
			Overload::new(&params, &sig.returns, move |_| Err(Exception(text.clone())))
		})
		.collect();
	MethodDef {
		name: name.to_string(),
		overloads,
	}
}

/// A function that notes its call and answers with the neutral value of the signature that matched.
fn not_yet_method(
	log: &NotYetLog,
	label: &str,
	name: &str,
	signatures: &[&SignatureEntry],
	param: fn(&str) -> ParamType,
) -> MethodDef {
	let answer = |returns: String| {
		let (log, label) = (log.clone(), label.to_string());
		move |_: &mut pz_lua::Call<'_>| {
			log.note(&label);
			Ok(log.neutral(&returns))
		}
	};
	if signatures.is_empty() {
		let returns = not_yet_name(label).map_or("Object", |name| declared_type(name.answers));
		return MethodDef::single(name, Overload::any_arguments(returns, answer(returns.into())));
	}
	let mut ordered: Vec<&SignatureEntry> = signatures.to_vec();
	ordered.sort_by(|a, b| a.params.cmp(&b.params));
	let overloads = ordered
		.into_iter()
		.map(|sig| {
			let params: Vec<ParamType> = sig.params.iter().map(|p| param(p)).collect();
			Overload::new(&params, &sig.returns, answer(sig.returns.clone()))
		})
		.collect();
	MethodDef {
		name: name.to_string(),
		overloads,
	}
}

/// A constructor that takes any arguments (constructor shapes are not listed). It raises in every style: an object made up out of nothing
/// would do more harm than the error.
pub fn placeholder_constructor(label: &str) -> Overload {
	let text = not_implemented_text(label);
	Overload::any_arguments("Object", move |_| Err(Exception(text.clone())))
}

/// The parameter type of a placeholder that stands alone (no hand-written method of its name): a boxed number takes any number and a boxed
/// boolean any value, as in the original's Lua bridge. A placeholder kept beside a hand-written method keeps the strict type of
/// [`param_type`], so it never takes a call the hand-written overloads answer.
fn standalone_param_type(name: &str) -> ParamType {
	match name {
		"Double" | "Float" | "Long" | "Integer" | "Short" | "Byte" => ParamType::Number,
		"Boolean" => ParamType::Object,
		other => param_type(other),
	}
}

/// The bridge's parameter type for the simple type name a signature gives.
pub fn param_type(name: &str) -> ParamType {
	if let Some(element) = name.strip_suffix("[]") {
		return ParamType::Array(Box::new(param_type(element)));
	}
	match name {
		"byte" => ParamType::Byte,
		"short" => ParamType::Short,
		"int" => ParamType::Int,
		"long" => ParamType::Long,
		"char" => ParamType::Char,
		"float" => ParamType::Float,
		"double" => ParamType::Double,
		"boolean" => ParamType::Boolean,
		"String" => ParamType::Text,
		"Object" => ParamType::Object,
		"Number" => ParamType::Number,
		"LuaClosure" => ParamType::LuaFunction,
		"KahluaTable" | "KahluaTableImpl" => ParamType::LuaTable,
		other => ParamType::Class(other.to_string()),
	}
}
