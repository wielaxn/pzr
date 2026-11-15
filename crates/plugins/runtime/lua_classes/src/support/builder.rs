//! A small way to write a Lua class of the sim API: its methods are closures over the host, and a call hands them a
//! [`Ctx`] that reads the arguments as the simulation's own types.

use std::rc::Rc;

use pz_actors::moodles::MoodleType;
use pz_actors::perks::Perk;
use pz_actors::stats::Stat;
use pz_entities::hecs::Entity;
use pz_items::inventory::ItemId;
use pz_lua::{Arg, Call, ClassDef, Exception, MethodDef, Overload, ParamType, Return, Value};

use super::enums::EnumValue;
use super::host::{Host, fail};
use super::item_description::{item_text, world_item_text};
use super::target::Target;

/// What one call of a class method sees.
pub struct Ctx<'a, 'b> {
	pub host: &'a Host,
	call: &'a Call<'b>,
}

impl Ctx<'_, '_> {
	/// The VM the call came from, for results that are Lua tables.
	pub fn lua(&self) -> &pz_lua::Lua {
		self.call.lua
	}

	/// The call itself.
	pub fn call(&self) -> &Call<'_> {
		self.call
	}

	/// The raw name and kind of the object the method was called on.
	pub fn this_bits(&self) -> Option<pz_lua::HandleBits> {
		self.call.this
	}

	/// The object the method was called on.
	pub fn this(&self) -> Result<Target, Exception> {
		let bits = self.call.this.ok_or_else(|| fail("a method called without an object"))?;
		self.host.target_of(bits).ok_or_else(|| fail("the object is not part of this world"))
	}

	/// The character the method was called on, or the character whose view it was called on.
	pub fn this_character(&self) -> Result<Entity, Exception> {
		self.this()?
			.character()
			.ok_or_else(|| fail("the object is not a character or a view of one"))
	}

	/// Argument `index` as the target of an object; `None` for nil.
	pub fn target_arg(
		&self,
		index: usize,
	) -> Result<Option<Target>, Exception> {
		match self.call.args.get(index) {
			Some(Arg::Value(Value::Object(object))) => self
				.host
				.target_of(object.bits)
				.map(Some)
				.ok_or_else(|| fail("the argument is not part of this world")),
			Some(Arg::Null) => Ok(None),
			_ => Err(fail(format!("argument {} is not an object", index + 1))),
		}
	}

	/// The raw name of an object of a host class (not of the world) given as argument `index`.
	pub fn host_object_raw(
		&self,
		index: usize,
	) -> Option<u64> {
		match self.call.args.get(index) {
			Some(Arg::Value(Value::Object(object))) => Some(object.bits.raw),
			_ => None,
		}
	}

	/// Argument `index` as the Lua value it came as; none when it is missing or nil.
	pub fn value_arg(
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

	pub fn item_arg(
		&self,
		index: usize,
	) -> Result<ItemId, Exception> {
		match self.target_arg(index)? {
			Some(Target::Item(item)) => Ok(item),
			_ => Err(fail(format!("argument {} is not an item", index + 1))),
		}
	}

	/// The character argument; any character object, including a zombie, names no entity here.
	pub fn character_arg(
		&self,
		index: usize,
	) -> Result<Target, Exception> {
		match self.target_arg(index)? {
			Some(target @ (Target::Player(_) | Target::Zombie(_))) => Ok(target),
			_ => Err(fail(format!("argument {} is not a character", index + 1))),
		}
	}

	fn enum_arg(
		&self,
		index: usize,
	) -> Result<EnumValue, Exception> {
		match self.target_arg(index)? {
			Some(Target::Enum(value)) => Ok(value),
			_ => Err(fail(format!("argument {} is not an enum value", index + 1))),
		}
	}

	pub fn stat_arg(
		&self,
		index: usize,
	) -> Result<Stat, Exception> {
		self.enum_arg(index)?.stat().ok_or_else(|| fail("not a CharacterStat"))
	}

	pub fn moodle_arg(
		&self,
		index: usize,
	) -> Result<MoodleType, Exception> {
		self.enum_arg(index)?.moodle().ok_or_else(|| fail("not a MoodleType"))
	}

	pub fn perk_arg(
		&self,
		index: usize,
	) -> Result<Perk, Exception> {
		self.enum_arg(index)?.perk().ok_or_else(|| fail("not a Perk"))
	}

	pub fn enum_value_arg(
		&self,
		index: usize,
	) -> Result<EnumValue, Exception> {
		self.enum_arg(index)
	}

	pub fn int(
		&self,
		index: usize,
	) -> i64 {
		self.call.int(index)
	}

	pub fn int32(
		&self,
		index: usize,
	) -> i32 {
		self.call.int(index) as i32
	}

	pub fn float(
		&self,
		index: usize,
	) -> f64 {
		self.call.float(index)
	}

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
	) -> Result<&str, Exception> {
		self.call.text(index).ok_or_else(|| fail(format!("argument {} is not text", index + 1)))
	}
}

/// Builds the description of one class.
pub struct ClassBuilder {
	host: Rc<Host>,
	def: ClassDef,
}

impl ClassBuilder {
	pub fn new(
		host: &Rc<Host>,
		name: &str,
		long_name: &str,
	) -> ClassBuilder {
		ClassBuilder {
			host: host.clone(),
			def: ClassDef::new(name, long_name),
		}
	}

	/// The class inherits the methods of an earlier class.
	pub fn parent(
		mut self,
		name: &str,
	) -> ClassBuilder {
		self.def.parent = Some(name.to_owned());
		self
	}

	fn overload<F>(
		&self,
		params: &[ParamType],
		returns: &str,
		run: F,
	) -> Overload
	where
		F: Fn(&Ctx<'_, '_>) -> Result<Return, Exception> + 'static,
	{
		let host = self.host.clone();
		Overload::new(params, returns, move |call| {
			run(&Ctx {
				host: &host,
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
	) -> ClassBuilder
	where
		F: Fn(&Ctx<'_, '_>) -> Result<Return, Exception> + 'static,
	{
		let overload = self.overload(params, returns, run);
		add_overload(&mut self.def.methods, name, overload);
		self
	}

	/// A static function of the class table.
	pub fn static_fn<F>(
		mut self,
		name: &str,
		params: &[ParamType],
		returns: &str,
		run: F,
	) -> ClassBuilder
	where
		F: Fn(&Ctx<'_, '_>) -> Result<Return, Exception> + 'static,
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
	) -> ClassBuilder
	where
		F: Fn(&Ctx<'_, '_>) -> Result<Return, Exception> + 'static,
	{
		let overload = self.overload(params, "void", run);
		self.def.constructors.push(overload);
		self
	}

	/// How an object of the class prints.
	pub fn describe(
		mut self,
		describe: impl Fn(&Host, Target) -> String + 'static,
	) -> ClassBuilder {
		let host = self.host.clone();
		self.def.describe = Some(Rc::new(move |bits| match host.target_of(bits) {
			Some(target) => describe(&host, target),
			None => format!("stale object {:x}", bits.raw),
		}));
		self
	}

	/// An item of the class prints as its full type, a colon, the class and a number.
	pub fn describe_as_item(self) -> ClassBuilder {
		let long_name = self.def.long_name.clone();
		self.describe(move |host, target| item_text(host, target, &long_name))
	}

	/// A world item object of the class prints as the item's name, two fixed words, the class and a number.
	pub fn describe_as_world_item(self) -> ClassBuilder {
		let long_name = self.def.long_name.clone();
		self.describe(move |host, target| world_item_text(host, target, &long_name))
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

/// A result that is an object of the world, or nil.
pub fn object_or_nil(
	host: &Host,
	target: Option<Target>,
) -> Result<Return, Exception> {
	match target {
		Some(target) => {
			let world = host.world()?;
			Ok(host.object(&world, target))
		}
		None => Ok(Return::Null),
	}
}
