//! The Lua class `zombie.Lua.LuaManager$GlobalObject$LuaFileWriter`: a file in the user's Lua folder opened for writing (`getFileWriter`).
//! `write` adds text, `writeln` adds text and a line end, `close` ends it. spec/ui/options.md O15.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.Lua.LuaManager$GlobalObject$LuaFileWriter";
const CLASS_NAME: &str = "LuaFileWriter";
/// The line end `writeln` writes.
const LINE_END: &str = "\r\n";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("write", &[TEXT], "void", |c| {
			let text = c.text(0).unwrap_or_default().to_string();
			c.state.writers.with(c.call(), |writer| writer.write(&text))?;
			nothing()
		})
		.method("writeln", &[TEXT], "void", |c| {
			let text = format!("{}{LINE_END}", c.text(0).unwrap_or_default());
			c.state.writers.with(c.call(), |writer| writer.write(&text))?;
			nothing()
		})
		.method("close", &[], "void", |c| {
			c.state.writers.with(c.call(), |writer| writer.close())?;
			nothing()
		})
		.build()
}
