//! A plain list (`ArrayList`) and a two-number vector (`Vector2`), with the methods the shipped Lua uses while it
//! loads. Every other method of these classes stays a placeholder.

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{
	Arg, Call, ClassDef, Exception, HOST_OBJECT_KIND, HandleBits, MethodDef, Overload, ParamType,
	Return, Value,
};

const LIST_CLASS: &str = "ArrayList";
const VECTOR_CLASS: &str = "Vector2";

/// The list and vector classes over their own storage.
pub(super) fn list_classes() -> Vec<ClassDef> {
	vec![array_list(), vector2()]
}

fn new_object(class: &str, raw: usize) -> Return {
	Return::Object {
		bits: HandleBits {
			raw: raw as u64,
			kind: HOST_OBJECT_KIND,
		},
		class: class.to_string(),
	}
}

/// Storage of one class: slot `n` belongs to the object with raw name `n`.
struct Store<T>(RefCell<Vec<T>>);

impl<T> Store<T> {
	fn new() -> Rc<Store<T>> {
		Rc::new(Store(RefCell::new(Vec::new())))
	}

	/// Adds a slot and returns the object for it.
	fn make(&self, class: &str, slot: T) -> Return {
		let mut all = self.0.borrow_mut();
		all.push(slot);
		new_object(class, all.len() - 1)
	}

	/// Runs `f` on the slot of the object the method was called on. An object this API did not make (a constant that
	/// is a list, say) has no slot, and the call fails as an exception.
	fn with<R>(&self, call: &Call<'_>, f: impl FnOnce(&mut T) -> R) -> Result<R, Exception> {
		let mut all = self.0.borrow_mut();
		let slot = call
			.this
			.filter(|bits| bits.kind == HOST_OBJECT_KIND)
			.and_then(|bits| all.get_mut(bits.raw as usize));
		slot.map(f)
			.ok_or_else(|| Exception("the object is not one this API made".to_string()))
	}
}

fn value_argument(call: &Call<'_>, index: usize) -> Value {
	match call.args.get(index) {
		Some(Arg::Value(value)) => value.clone(),
		Some(Arg::Text(text)) => Value::text(text),
		Some(Arg::Bool(flag)) => Value::Bool(*flag),
		Some(Arg::Int(n)) => Value::Number(*n as f64),
		Some(Arg::Float(n)) => Value::Number(*n),
		_ => Value::Nil,
	}
}

fn array_list() -> ClassDef {
	let lists: Rc<Store<Vec<Value>>> = Store::new();
	let mut class = ClassDef::new(LIST_CLASS, LIST_CLASS);
	let made = lists.clone();
	let create = move |_: &mut Call<'_>| Ok(made.make(LIST_CLASS, Vec::new()));
	class
		.constructors
		.push(Overload::new(&[], "void", create.clone()));
	class
		.constructors
		.push(Overload::new(&[ParamType::Int], "void", create));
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
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"contains",
		Overload::new(&[ParamType::Object], "boolean", move |call| {
			let wanted = value_argument(call, 0);
			let found = l.with(call, |list| {
				list.iter().any(|value| call.lua.raw_equal(value, &wanted))
			})?;
			Ok(Return::Bool(found))
		}),
	));
	class
}

fn vector2() -> ClassDef {
	let vectors: Rc<Store<(f32, f32)>> = Store::new();
	let mut class = ClassDef::new(VECTOR_CLASS, VECTOR_CLASS);
	let made = vectors.clone();
	class
		.constructors
		.push(Overload::new(&[], "void", move |_| {
			Ok(made.make(VECTOR_CLASS, (0.0, 0.0)))
		}));
	let made = vectors.clone();
	class.constructors.push(Overload::new(
		&[ParamType::Float, ParamType::Float],
		"void",
		move |call| Ok(made.make(VECTOR_CLASS, (call.float(0) as f32, call.float(1) as f32))),
	));
	let v = vectors.clone();
	class.methods.push(MethodDef::single(
		"getX",
		Overload::new(&[], "float", move |call| {
			Ok(Return::Float(v.with(call, |xy| xy.0)?))
		}),
	));
	let v = vectors.clone();
	class.methods.push(MethodDef::single(
		"getY",
		Overload::new(&[], "float", move |call| {
			Ok(Return::Float(v.with(call, |xy| xy.1)?))
		}),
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
