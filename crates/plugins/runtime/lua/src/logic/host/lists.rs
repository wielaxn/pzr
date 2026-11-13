//! A plain list (`ArrayList`) and a two-number vector (`Vector2`), with the methods the shipped Lua uses while it
//! loads. Every other method of these classes stays a placeholder.

use std::rc::Rc;

use pz_lua::{Arg, Call, ClassDef, Exception, MethodDef, Overload, ParamType, Return, Value};
use pz_lua_classes::support::client::object_store::ObjectStore;

const LIST_CLASS: &str = "ArrayList";
const VECTOR_CLASS: &str = "Vector2";

/// The list and vector classes over their own storage.
pub(super) fn list_classes(lists: &Rc<ObjectStore<Vec<Value>>>) -> Vec<ClassDef> {
	vec![array_list(lists), vector2()]
}

fn value_argument(
	call: &Call<'_>,
	index: usize,
) -> Value {
	match call.args.get(index) {
		Some(Arg::Value(value)) => value.clone(),
		Some(Arg::Text(text)) => Value::text(text),
		Some(Arg::Bool(flag)) => Value::Bool(*flag),
		Some(Arg::Int(n)) => Value::Number(*n as f64),
		Some(Arg::Float(n)) => Value::Number(*n),
		_ => Value::Nil,
	}
}

fn array_list(lists: &Rc<ObjectStore<Vec<Value>>>) -> ClassDef {
	let lists = lists.clone();
	let mut class = ClassDef::new(LIST_CLASS, LIST_CLASS);
	let made = lists.clone();
	let create = move |_: &mut Call<'_>| Ok(made.make(LIST_CLASS, Vec::new()));
	class.constructors.push(Overload::new(&[], "void", create.clone()));
	class.constructors.push(Overload::new(&[ParamType::Int], "void", create));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"size",
		Overload::new(&[], "int", move |call| {
			Ok(Return::Int(l.with(call, |list| list.len())? as i64))
		}),
	));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"isEmpty",
		Overload::new(&[], "boolean", move |call| {
			Ok(Return::Bool(l.with(call, |list| list.is_empty())?))
		}),
	));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"add",
		Overload::new(&[ParamType::Object], "boolean", move |call| {
			let value = value_argument(call, 0);
			l.with(call, |list| list.push(value))?;
			Ok(Return::Bool(true))
		}),
	));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"get",
		Overload::new(&[ParamType::Int], "E", move |call| {
			let at = call.int(0);
			l.with(call, |list| {
				usize::try_from(at)
					.ok()
					.and_then(|i| list.get(i))
					.map(|value| Return::Value(value.clone()))
					.ok_or_else(|| {
						Exception(format!(
							"java.lang.IndexOutOfBoundsException: Index {at} out of bounds for length {}",
							list.len()
						))
					})
			})?
		}),
	));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"clear",
		Overload::new(&[], "void", move |call| {
			l.with(call, |list| list.clear())?;
			Ok(Return::Void)
		}),
	));
	class.methods.push(remove_method(&lists));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"contains",
		Overload::new(&[ParamType::Object], "boolean", move |call| {
			let wanted = value_argument(call, 0);
			let found =
				l.with(call, |list| list.iter().any(|value| call.lua.raw_equal(value, &wanted)))?;
			Ok(Return::Bool(found))
		}),
	));
	class
}

/// `remove(index)` takes the element at the place and answers it; `remove(value)` takes the first element equal to the value and answers whether there was one.
fn remove_method(lists: &Rc<ObjectStore<Vec<Value>>>) -> MethodDef {
	let by_place = lists.clone();
	let at_place = Overload::new(&[ParamType::Int], "E", move |call| {
		let at = call.int(0);
		by_place.with(call, |list| {
			match usize::try_from(at).ok().filter(|&place| place < list.len()) {
				Some(place) => Ok(Return::Value(list.remove(place))),
				None => Err(Exception(format!(
					"java.lang.IndexOutOfBoundsException: Index {at} out of bounds for length {}",
					list.len()
				))),
			}
		})?
	});
	let by_value = lists.clone();
	let of_value = Overload::new(&[ParamType::Object], "boolean", move |call| {
		let wanted = value_argument(call, 0);
		let found = by_value.with(call, |list| {
			let place = list.iter().position(|value| call.lua.raw_equal(value, &wanted));
			place.map(|place| list.remove(place)).is_some()
		})?;
		Ok(Return::Bool(found))
	});
	MethodDef {
		name: "remove".to_string(),
		overloads: vec![at_place, of_value],
	}
}

fn vector2() -> ClassDef {
	let vectors: Rc<ObjectStore<(f32, f32)>> = ObjectStore::new();
	let mut class = ClassDef::new(VECTOR_CLASS, VECTOR_CLASS);
	let made = vectors.clone();
	class
		.constructors
		.push(Overload::new(&[], "void", move |_| Ok(made.make(VECTOR_CLASS, (0.0, 0.0)))));
	let made = vectors.clone();
	class.constructors.push(Overload::new(
		&[ParamType::Float, ParamType::Float],
		"void",
		move |call| Ok(made.make(VECTOR_CLASS, (call.float(0) as f32, call.float(1) as f32))),
	));
	let v = vectors.clone();
	class.methods.push(MethodDef::single(
		"getX",
		Overload::new(&[], "float", move |call| Ok(Return::Float(v.with(call, |xy| xy.0)?))),
	));
	let v = vectors.clone();
	class.methods.push(MethodDef::single(
		"getY",
		Overload::new(&[], "float", move |call| Ok(Return::Float(v.with(call, |xy| xy.1)?))),
	));
	let v = vectors.clone();
	class.methods.push(MethodDef::single(
		"setX",
		Overload::new(&[ParamType::Float], "void", move |call| {
			let x = call.float(0) as f32;
			v.with(call, |xy| xy.0 = x)?;
			Ok(Return::Void)
		}),
	));
	let v = vectors.clone();
	class.methods.push(MethodDef::single(
		"setY",
		Overload::new(&[ParamType::Float], "void", move |call| {
			let y = call.float(0) as f32;
			v.with(call, |xy| xy.1 = y)?;
			Ok(Return::Void)
		}),
	));
	class
}
