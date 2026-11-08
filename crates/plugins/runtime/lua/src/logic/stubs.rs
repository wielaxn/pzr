//! Placeholders for names of the API list that have no implementation yet.
//!
//! A placeholder keeps the name visible to Lua (so `pairs` over a method table, `type(f)` and mod hooks see what the
//! original shows) and, when called, logs that it is not implemented and returns no values. Where the list knows the
//! parameter types of a method, the placeholder takes exactly those, so argument errors read as the original's.

use pz_lua::{Exception, MethodDef, Overload, ParamType};

use crate::logic::surface::SignatureEntry;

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
	let text = not_implemented_text(label);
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
			let params: Vec<ParamType> = sig.params.iter().map(|p| param_type(p)).collect();
			let text = text.clone();
			Overload::new(&params, &sig.returns, move |_| Err(Exception(text.clone())))
		})
		.collect();
	MethodDef {
		name: name.to_string(),
		overloads,
	}
}

/// A constructor that takes any arguments (constructor shapes are not listed).
pub fn placeholder_constructor(label: &str) -> Overload {
	let text = not_implemented_text(label);
	Overload::any_arguments("Object", move |_| Err(Exception(text.clone())))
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
