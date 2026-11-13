//! Storage for the objects of one host class: slot `n` belongs to the object with raw name `n`. A constant of the class (a static list field
//! of another class, say) has no slot until it is used; it gets an empty one then, so a list that is a class field is a real list.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use pz_lua::{CONSTANT_KIND, Call, Exception, HOST_OBJECT_KIND, HandleBits, Lua, Return};

/// Makes the value a live object holds now, from the state it is a view of.
pub type LiveSource<T> = Rc<dyn Fn(&Lua) -> T>;

/// The objects of one class and the values they hold.
pub struct ObjectStore<T> {
	slots: RefCell<Vec<T>>,
	constants: RefCell<HashMap<u64, T>>,
	/// The objects that are views of other state (the child list of an element): their value is made again whenever they are used.
	live: RefCell<HashMap<u64, LiveSource<T>>>,
}

impl<T: Default> ObjectStore<T> {
	pub fn new() -> Rc<ObjectStore<T>> {
		Rc::new(ObjectStore {
			slots: RefCell::new(Vec::new()),
			constants: RefCell::new(HashMap::new()),
			live: RefCell::new(HashMap::new()),
		})
	}

	/// Adds a slot that is a view: each use of the object first remakes its value with `source`.
	pub fn make_live(
		&self,
		class: &str,
		initial: T,
		source: LiveSource<T>,
	) -> Return {
		let made = self.make(class, initial);
		if let Return::Object {
			bits,
			..
		} = &made
		{
			self.live.borrow_mut().insert(bits.raw, source);
		}
		made
	}

	/// Remakes the value of the object with raw name `raw` when it is a view.
	fn refresh(
		&self,
		lua: &Lua,
		raw: u64,
	) {
		let source = self.live.borrow().get(&raw).cloned();
		if let Some(source) = source {
			let fresh = source(lua);
			if let Some(slot) = self.slots.borrow_mut().get_mut(raw as usize) {
				*slot = fresh;
			}
		}
	}

	/// Adds a slot and returns the object for it.
	pub fn make(
		&self,
		class: &str,
		slot: T,
	) -> Return {
		let mut all = self.slots.borrow_mut();
		all.push(slot);
		Return::Object {
			bits: HandleBits {
				raw: (all.len() - 1) as u64,
				kind: HOST_OBJECT_KIND,
			},
			class: class.to_string(),
		}
	}

	/// Runs `f` on the slot of the object with raw name `raw`, when this store made it.
	pub fn with_raw<R>(
		&self,
		lua: &Lua,
		raw: u64,
		f: impl FnOnce(&mut T) -> R,
	) -> Option<R> {
		self.refresh(lua, raw);
		self.slots.borrow_mut().get_mut(raw as usize).map(f)
	}

	/// Reads the slot of the object with raw name `raw`, when this store made it and it is not a view (no VM is needed).
	pub fn peek<R>(
		&self,
		raw: u64,
		f: impl FnOnce(&T) -> R,
	) -> Option<R> {
		self.slots.borrow().get(raw as usize).map(f)
	}

	/// Runs `f` on the slot of the object the method was called on. An object this store did not make has no slot, and the call fails as an
	/// exception.
	pub fn with<R>(
		&self,
		call: &Call<'_>,
		f: impl FnOnce(&mut T) -> R,
	) -> Result<R, Exception> {
		let not_ours = || Exception("the object is not one this API made".to_string());
		let bits = call.this.ok_or_else(not_ours)?;
		if bits.kind == CONSTANT_KIND {
			let mut constants = self.constants.borrow_mut();
			return Ok(f(constants.entry(bits.raw).or_default()));
		}
		self.refresh(call.lua, bits.raw);
		let mut all = self.slots.borrow_mut();
		let slot = Some(bits)
			.filter(|bits| bits.kind == HOST_OBJECT_KIND)
			.and_then(|bits| all.get_mut(bits.raw as usize));
		slot.map(f).ok_or_else(not_ours)
	}
}
