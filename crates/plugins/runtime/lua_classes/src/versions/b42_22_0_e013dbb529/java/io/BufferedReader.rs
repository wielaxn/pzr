//! The Lua class `java.io.BufferedReader`: a text file read line by line (what `getFileReader` returns). `readLine` gives the next line without
//! its terminator, or nothing at the end of the file. spec/lua-vm/unicode-strings.md U30, U31.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "java.io.BufferedReader";
pub const CLASS_NAME: &str = "BufferedReader";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("readLine", &[], "String", |c| {
			let line = c.state.readers.with(c.call(), |reader| reader.next_line())?;
			Ok(line.map_or(Return::Null, Return::Text))
		})
		.method("close", &[], "void", |c| {
			c.state.readers.with(c.call(), |reader| reader.close())?;
			nothing()
		})
		.build()
}
