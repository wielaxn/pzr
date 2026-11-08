//! Field formats shared by several packets (spec E2 and E4): the boolean byte, string maps, roles, world-object
//! references and the Lua table forms.

mod flag;
mod lua_table;
mod object_ref;
mod role;
mod state_table;
mod string_map;

pub use flag::Flag;
pub use lua_table::{LuaTable, TableForm, TableValue};
pub use object_ref::{ObjectRef, TileRef};
pub use role::Role;
pub use state_table::{StateTable, StateValue};
pub use string_map::StringMap;
