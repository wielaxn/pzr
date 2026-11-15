//! The Lua class `zombie.debug.DebugType`: the debug channels (`DebugType.Lua:println(...)`, `DebugType.General:warn(...)`). Every call
//! accepts the arguments the Lua gives it, whatever their number, and returns nothing.

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef, Overload, Return};

use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.debug.DebugType";
const CLASS_NAME: &str = "DebugType";
/// The calls that write to the log; they take any arguments and give nothing back.
const WRITING_CALLS: [&str; 15] = [
	"trace",
	"debugln",
	"debugOnceln",
	"warn",
	"error",
	"noise",
	"print",
	"println",
	"printf",
	"printStackTrace",
	"printException",
	"isName",
	"isEnabled",
	"setLogSeverity",
	"routedWrite",
];

pub fn build(_host: &Rc<Host>) -> ClassDef {
	build_class()
}

/// The class: no state, so no host.
pub fn build_class() -> ClassDef {
	let mut class = ClassDef::new(CLASS_NAME, LONG_NAME);
	// pzr:dev D118 the debug channel calls write nothing to the console log; the stock writes console.txt
	class.methods = WRITING_CALLS
		.into_iter()
		.map(|name| MethodDef::single(name, Overload::any_arguments("void", |_| Ok(Return::Void))))
		.collect();
	class
}
