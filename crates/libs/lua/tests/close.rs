//! Closing a VM that a function of its own keeps a value of: the cycle (the VM holds the function, the function holds a value of the VM) must not keep the
//! VM, and what the function captured, for the rest of the process.

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{Lua, LuaOptions, Table, Value};

/// Tells when its owner is dropped.
struct Canary(Rc<RefCell<bool>>);

impl Drop for Canary {
	fn drop(&mut self) {
		*self.0.borrow_mut() = true;
	}
}

/// A function in the VM that holds a table of the same VM and a canary.
fn install_cycle(lua: &Lua) -> Rc<RefCell<bool>> {
	let dropped = Rc::new(RefCell::new(false));
	let canary = Canary(dropped.clone());
	let held: Table = lua.create_table();
	let function = lua.create_function(move |_, _| {
		let _ = (&canary, &held);
		Ok(Vec::new())
	});
	lua.globals().set_str("HOLDER", &Value::Function(function)).expect("set the global");
	dropped
}

#[test]
fn a_vm_whose_function_holds_a_value_of_it_is_freed_by_close() {
	let lua = Lua::new(LuaOptions::default()).expect("a VM");
	let dropped = install_cycle(&lua);
	lua.close();
	assert!(*dropped.borrow(), "the function and what it captured are dropped");
}

#[test]
fn handles_that_outlive_a_closed_vm_drop_quietly() {
	let lua = Lua::new(LuaOptions::default()).expect("a VM");
	let table = lua.create_table();
	lua.close();
	drop(table);
	lua.close();
}
