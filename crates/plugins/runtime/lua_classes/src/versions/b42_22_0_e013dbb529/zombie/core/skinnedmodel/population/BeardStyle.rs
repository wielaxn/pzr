//! The Lua class `zombie.core.skinnedmodel.population.BeardStyle`: one beard style of the install's list (spec/data/hair-voice.md B1, B2).

use std::rc::Rc;

use pz_data_appearance::beard::BeardStyle;
use pz_lua::{ClassDef, Exception, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.BeardStyle";
const CLASS_NAME: &str = "BeardStyle";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getName", &[], "String", |c| read(c, |style| Return::Text(style.name.clone())))
		.method("getLevel", &[], "int", |c| read(c, |style| Return::Int(i64::from(style.level))))
		.method("isValid", &[], "boolean", |c| read(c, |style| Return::Bool(style.is_valid())))
		.method("getTrimChoices", &[], "ArrayList", |c| {
			let choices = read(c, |style| style.trim_choices.clone())?;
			let values = choices.iter().map(|choice| Value::text(choice)).collect();
			Ok(c.state.lists.make("ArrayList", values))
		})
		.build()
}

/// Reads the style the method was called on.
fn read<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&BeardStyle) -> R,
) -> Result<R, Exception> {
	let at = c.state.beard_style_objects.with(c.call(), |at| *at)?;
	let book = c.state.hair_styles.borrow();
	let style = book
		.beard(at)
		.ok_or_else(|| Exception("the beard style is not in this client".to_string()))?;
	Ok(read(style))
}
