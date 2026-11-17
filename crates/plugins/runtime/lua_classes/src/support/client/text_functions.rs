//! The global functions that give text: `getText`, `getTextOrNull` and the named lookups of the translation tables (spec/data/translations.md K1 to
//! K5, X1 to X5). They are the same on a client and on a dedicated server: a server that has loaded no tables answers every key with itself.

use pz_data_text::translations::TextArg;
use pz_lua::{Arg, Exception, HOST_OBJECT_KIND, HandleBits, MethodDef, ParamType, Return, Value};

use super::state_class::{Cx, StateClass};
use super::{ClientState, SharedClient};
use crate::support::params::TEXT;

/// How many extra arguments a text call takes after the key (`%1` to `%9`).
const MOST_ARGUMENTS: usize = 9;

/// The text calls with the key and up to [`MOST_ARGUMENTS`] arguments of any kind.
pub(crate) fn with_arguments<F>(
	class: StateClass<ClientState>,
	name: &str,
	first_argument: usize,
	run: F,
) -> StateClass<ClientState>
where
	F: Fn(&Cx<'_, '_, ClientState>) -> Result<Return, Exception> + Clone + 'static,
{
	(0..=MOST_ARGUMENTS).fold(class, |class, count| {
		let mut params = vec![TEXT; first_argument];
		params.extend(std::iter::repeat_n(ParamType::Object, count));
		class.static_fn(name, &params, "String", run.clone())
	})
}

/// X2: the text of one argument as the format sees it.
fn text_argument(
	c: &Cx<'_, '_, ClientState>,
	arg: &Arg,
) -> TextArg {
	match arg {
		Arg::Null | Arg::Array(_) => TextArg::Nil,
		Arg::Bool(flag) => TextArg::Boolean(*flag),
		Arg::Int(n) => TextArg::Number(*n as f64),
		Arg::Float(n) => TextArg::Number(*n),
		Arg::Text(text) => TextArg::Text(text.clone()),
		Arg::Value(value) => value_argument(c, value),
	}
}

fn value_argument(
	c: &Cx<'_, '_, ClientState>,
	value: &Value,
) -> TextArg {
	match value {
		Value::Nil => TextArg::Nil,
		Value::Bool(flag) => TextArg::Boolean(*flag),
		Value::Number(n) => TextArg::Number(*n),
		Value::Str(_) => TextArg::Text(value.as_text().unwrap_or_default()),
		other => TextArg::Other(usual_text(c, other)),
	}
}

/// What Lua's `tostring` makes of a value: the usual text of an object or a table.
fn usual_text(
	c: &Cx<'_, '_, ClientState>,
	value: &Value,
) -> String {
	let Ok(Value::Function(tostring)) = c.lua().globals().get_str("tostring") else {
		return String::new();
	};
	tostring
		.call(std::slice::from_ref(value))
		.ok()
		.and_then(|results| results.into_iter().next())
		.and_then(|text| text.as_text())
		.unwrap_or_default()
}

/// The arguments of a text call from argument `first` on.
pub(crate) fn text_arguments(
	c: &Cx<'_, '_, ClientState>,
	first: usize,
) -> Vec<TextArg> {
	c.call().args.iter().skip(first).map(|arg| text_argument(c, arg)).collect()
}

/// `getText` and `getTextOrNull` (K1, K2, K4) and the named lookups.
pub fn functions(client: &SharedClient) -> Vec<MethodDef> {
	let class = StateClass::<ClientState>::new(client, "TextGlobals", "TextGlobals");
	let class = with_arguments(class, "getText", 1, |c| {
		let key = c.text(0).unwrap_or_default();
		let args = text_arguments(c, 1);
		Ok(c.state.texts.borrow().get_text(key, &args).map_or(Return::Void, Return::Text))
	});
	let class = with_arguments(class, "getTextOrNull", 1, |c| {
		let key = c.text(0).unwrap_or_default();
		let args = text_arguments(c, 1);
		Ok(c.state.texts.borrow().get_text_or_null(key, &args).map_or(Return::Null, Return::Text))
	});
	named_lookups(class).build().statics
}

/// The lookups that work on one table and do not format (K3), as the global functions the Lua calls them by.
fn named_lookups(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.static_fn("getTextMediaEN", &[TEXT], "String", |c| {
			let key = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().media_text_english(key)))
		})
		.static_fn("getItemText", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().display_item_name(name)))
		})
		.static_fn("getRecipeDisplayName", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default();
			Ok(Return::Text(c.state.texts.borrow().translator().recipe_name(name)))
		})
		.static_fn("getItemNameFromFullType", &[TEXT], "String", |c| {
			Ok(item_name_from_full_type(c, c.text(0).unwrap_or_default()))
		})
		.static_fn("getItemDisplayName", &[TEXT], "String", |c| {
			Ok(item_display_name(c, c.text(0).unwrap_or_default()))
		})
}

/// The module an item name without one is looked up in.
const DEFAULT_ITEM_MODULE: &str = "Base";

/// `getItemDisplayName`: the text of an item's type; a name with no item behind it comes back as it was given (measured with a name of no item, and with a
/// type and a short name of an item); a name without a module is looked up in the base module.
pub(crate) fn item_display_name(
	c: &Cx<'_, '_, ClientState>,
	name: &str,
) -> Return {
	let full_type = if name.contains('.') {
		name.to_owned()
	} else {
		format!("{DEFAULT_ITEM_MODULE}.{name}")
	};
	let exists = c.state.items.borrow().position_of(&full_type).is_some();
	if exists {
		item_name_from_full_type(c, &full_type)
	} else {
		Return::Text(name.to_owned())
	}
}

/// K3: the text of an item's full type; the script's own name when the table has none, and the full type when there is no such item. A name with no
/// `.` gives nothing.
pub(crate) fn item_name_from_full_type(
	c: &Cx<'_, '_, ClientState>,
	full_type: &str,
) -> Return {
	let items = c.state.items.borrow();
	let script_name = |full: &str| {
		let position = items.position_of(full)?;
		items.script(position)?.display_name_key().map(str::to_owned)
	};
	match c.state.texts.borrow().translator().item_name_from_full_type(full_type, &script_name) {
		Some(text) => Return::Text(text),
		None => Return::Void,
	}
}

/// A host object of a class, as a Lua value (for the lists of objects).
pub(crate) fn object_value(
	c: &Cx<'_, '_, ClientState>,
	class: &str,
	raw: u64,
) -> Result<Value, Exception> {
	let bits = HandleBits {
		raw,
		kind: HOST_OBJECT_KIND,
	};
	c.lua().make_object(bits, class).map_err(|why| Exception(why.to_string()))
}
