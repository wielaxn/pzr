//! The Lua class `java.lang.reflect.Field`: a field of an engine object as the debug reflection helpers list it (spec/ui/debug-mode.md DB13, DB81, DB95). Our
//! objects expose no fields, so no object of the class is made; the class table exists so that `type(Field)` is `table` in debug mode, as the stock's.

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef, Overload, Return};

use crate::support::host::Host;

pub const LONG_NAME: &str = "java.lang.reflect.Field";
const CLASS_NAME: &str = "Field";

pub fn build(_host: &Rc<Host>) -> ClassDef {
	let mut class = ClassDef::new(CLASS_NAME, LONG_NAME);
	class.methods =
		vec![MethodDef::single("getName", Overload::new(&[], "String", |_| Ok(Return::Null)))];
	class
}
