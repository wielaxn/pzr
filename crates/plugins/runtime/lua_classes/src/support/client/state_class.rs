//! A small way to write a Lua class that runs over one shared state: its methods are closures that get the state and the call.
//! The client's classes (the interface tree, the fonts, the options, the textures) use it; the world's classes use `ClassBuilder`.

use std::rc::Rc;

use pz_lua::{
	Arg, Call, ClassDef, Constant, Exception, HOST_OBJECT_KIND, HandleBits, Lua, MethodDef,
	Overload, ParamType, Return, Table, Value,
};

/// What one call of a class method sees.
pub struct Cx<'a, 'b, S> {
	pub state: &'a S,
	call: &'a Call<'b>,
}

impl<'b, S> Cx<'_, 'b, S> {
	/// The VM the call came from.
	pub fn lua(&self) -> &Lua {
		self.call.lua
	}

	/// The call itself, for the stores that read the object it was made on.
	pub fn call(&self) -> &Call<'b> {
		self.call
	}

	/// The raw name of the object the method was called on.
	pub fn this_raw(&self) -> Result<u64, Exception> {
		self.call
			.this
			.map(|bits| bits.raw)
			.ok_or_else(|| Exception("a method was called without an object".to_string()))
	}

	pub fn int(
		&self,
		index: usize,
	) -> i64 {
		self.call.int(index)
	}

	pub fn float(
		&self,
		index: usize,
	) -> f64 {
		self.call.float(index)
	}

	/// Argument `index` as a 32-bit float.
	pub fn float32(
		&self,
		index: usize,
	) -> f32 {
		self.call.float(index) as f32
	}

	pub fn bool(
		&self,
		index: usize,
	) -> bool {
		self.call.bool(index)
	}

	pub fn text(
		&self,
		index: usize,
	) -> Option<&str> {
		self.call.text(index)
	}

	/// The Lua table given as argument `index`.
	pub fn table(
		&self,
		index: usize,
	) -> Option<Table> {
		match self.call.args.get(index) {
			Some(Arg::Value(Value::Table(table))) => Some(table.clone()),
			_ => None,
		}
	}

	/// The raw name of the engine object given as argument `index`.
	pub fn object_raw(
		&self,
		index: usize,
	) -> Option<u64> {
		match self.call.args.get(index) {
			Some(Arg::Value(Value::Object(object))) => Some(object.bits.raw),
			_ => None,
		}
	}

	/// Argument `index` as the Lua value it came as.
	pub fn value(
		&self,
		index: usize,
	) -> Option<Value> {
		match self.call.args.get(index)? {
			Arg::Value(value) => Some(value.clone()),
			Arg::Text(text) => Some(Value::text(text)),
			Arg::Bool(flag) => Some(Value::Bool(*flag)),
			Arg::Int(n) => Some(Value::Number(*n as f64)),
			Arg::Float(n) => Some(Value::Number(*n)),
			_ => None,
		}
	}

	/// The text a constant object (a font name, an enum value) prints as, as given in argument `index`.
	pub fn constant_text(
		&self,
		index: usize,
	) -> Option<String> {
		let value = self.value(index)?;
		let tostring = self.call.lua.globals().get_str("tostring").ok()?;
		let Value::Function(tostring) = tostring else {
			return None;
		};
		tostring.call(&[value]).ok()?.into_iter().next()?.as_text()
	}
}

/// An object of a host class: the raw name it was made under.
pub fn object(
	class: &str,
	raw: u64,
) -> Return {
	Return::Object {
		bits: HandleBits {
			raw,
			kind: HOST_OBJECT_KIND,
		},
		class: class.to_string(),
	}
}

/// Builds the description of one class over a shared state.
pub struct StateClass<S> {
	state: Rc<S>,
	def: ClassDef,
}

impl<S: 'static> StateClass<S> {
	pub fn new(
		state: &Rc<S>,
		name: &str,
		long_name: &str,
	) -> StateClass<S> {
		StateClass {
			state: state.clone(),
			def: ClassDef::new(name, long_name),
		}
	}

	fn overload<F>(
		&self,
		params: &[ParamType],
		returns: &str,
		run: F,
	) -> Overload
	where
		F: Fn(&Cx<'_, '_, S>) -> Result<Return, Exception> + 'static,
	{
		let state = self.state.clone();
		Overload::new(params, returns, move |call| {
			run(&Cx {
				state: &state,
				call: &*call,
			})
		})
	}

	/// An instance method; another call with the same name adds an overload.
	pub fn method<F>(
		mut self,
		name: &str,
		params: &[ParamType],
		returns: &str,
		run: F,
	) -> StateClass<S>
	where
		F: Fn(&Cx<'_, '_, S>) -> Result<Return, Exception> + 'static,
	{
		let overload = self.overload(params, returns, run);
		add_overload(&mut self.def.methods, name, overload);
		self
	}

	/// A function of the class table.
	pub fn static_fn<F>(
		mut self,
		name: &str,
		params: &[ParamType],
		returns: &str,
		run: F,
	) -> StateClass<S>
	where
		F: Fn(&Cx<'_, '_, S>) -> Result<Return, Exception> + 'static,
	{
		let overload = self.overload(params, returns, run);
		add_overload(&mut self.def.statics, name, overload);
		self
	}

	/// A constructor signature (`Class.new(...)`).
	pub fn constructor<F>(
		mut self,
		params: &[ParamType],
		run: F,
	) -> StateClass<S>
	where
		F: Fn(&Cx<'_, '_, S>) -> Result<Return, Exception> + 'static,
	{
		let overload = self.overload(params, "void", run);
		self.def.constructors.push(overload);
		self
	}

	/// The class is a kind of the earlier registered class `name` (its objects are accepted where that class is asked for).
	pub fn parent(
		mut self,
		name: &str,
	) -> StateClass<S> {
		self.def.parent = Some(name.to_string());
		self
	}

	/// A plain constant of the class table.
	pub fn constant(
		mut self,
		name: &str,
		value: Constant,
	) -> StateClass<S> {
		self.def.constants.push((name.to_string(), value));
		self
	}

	/// How an object of the class prints (`tostring`), read from the state by the object's raw name.
	pub fn describe<F>(
		mut self,
		print: F,
	) -> StateClass<S>
	where
		F: Fn(&S, u64) -> String + 'static,
	{
		let state = self.state.clone();
		self.def.describe = Some(Rc::new(move |bits| print(&state, bits.raw)));
		self
	}

	pub fn build(self) -> ClassDef {
		self.def
	}
}

fn add_overload(
	methods: &mut Vec<MethodDef>,
	name: &str,
	overload: Overload,
) {
	match methods.iter_mut().find(|m| m.name == name) {
		Some(method) => method.overloads.push(overload),
		None => methods.push(MethodDef::single(name, overload)),
	}
}

/// The result of a method that returns nothing.
pub fn nothing() -> Result<Return, Exception> {
	Ok(Return::Void)
}
