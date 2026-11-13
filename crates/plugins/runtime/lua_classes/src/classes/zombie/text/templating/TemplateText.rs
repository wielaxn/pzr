//! The Lua class `zombie.text.templating.TemplateText`: the text templates the story Lua fills. `RegisterKey(key, replacements)` keeps the list or the
//! replacer that fills a template key (spec/sim/live-start.md LS31).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return, Value};

use crate::support::client::map_data_registry::RegistrationKind;
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.text.templating.TemplateText";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, "TemplateText", LONG_NAME)
		.static_fn("RegisterKey", &[TEXT, ParamType::LuaTable], "void", |c| {
			if let Some(replacements) = c.table(1) {
				let key = c.text(0).unwrap_or_default().to_owned();
				let kind = RegistrationKind::TemplateKey;
				c.state.map_data.borrow_mut().add(kind, &key, Value::Table(replacements));
			}
			Ok(Return::Void)
		})
		.build()
}
