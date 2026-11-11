//! The Lua class `zombie.core.Language`: one language of the translation folder. spec/data/translations.md L4.
//!
//! An object names its language by its position in the client's language list.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.Language";
pub const CLASS_NAME: &str = "Language";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The text a member of the language gives.
fn field(
	c: &Cx<'_, '_, ClientState>,
	read: impl Fn(&pz_data_text::translations::Language) -> Option<String>,
) -> Result<Return, Exception> {
	let texts = c.state.texts.borrow();
	let language = texts
		.language(c.this_raw()? as usize)
		.ok_or_else(|| Exception("the language is not part of this client".to_string()))?;
	Ok(read(language).map_or(Return::Null, Return::Text))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("name", &[], "String", |c| field(c, |l| Some(l.name.clone())))
		.method("text", &[], "String", |c| field(c, |l| Some(l.text.clone())))
		.method("base", &[], "String", |c| field(c, |l| l.base.clone()))
		.method("toString", &[], "String", |c| field(c, |l| Some(l.name.clone())))
		.method("isAzerty", &[], "boolean", |c| {
			let texts = c.state.texts.borrow();
			let language = texts
				.language(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the language is not part of this client".to_string()))?;
			Ok(Return::Bool(language.azerty))
		})
		.build()
}
