//! The Lua-Java bridge rules over engine objects: class descriptions, argument conversion, overload choice, error
//! behaviour and the installed class tables. Spec: spec/lua-bridge/lua-java-bridge.md.

mod convert;
mod def;
mod dispatch;
mod install;
mod table;

pub use def::{
	Arg, Call, ClassDef, ClassId, Constant, Describe, Exception, Implementation, MethodDef,
	MethodSummary, Overload, Param, ParamType, Return,
};
pub use dispatch::ERROR_SUFFIX;
pub(crate) use install::{push_class_value, push_object};
pub(crate) use table::ClassTable;
