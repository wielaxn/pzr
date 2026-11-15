//! The Lua class `zombie.core.skinnedmodel.population.HairStyle`: one hair style of the install's list (spec/data/hair-voice.md H1 to H3).

use std::rc::Rc;

use pz_data_appearance::hair::HairStyle;
use pz_lua::{ClassDef, Exception, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.HairStyle";
const CLASS_NAME: &str = "HairStyle";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getName", &[], "String", |c| read(c, |style| Return::Text(style.name.clone())))
		.method("getLevel", &[], "int", |c| read(c, |style| Return::Int(i64::from(style.level))))
		.method("isValid", &[], "boolean", |c| read(c, |style| Return::Bool(style.is_valid())))
		.method("isAttachedHair", &[], "boolean", |c| {
			read(c, |style| Return::Bool(style.attached_hair))
		})
		.method("isGrowReference", &[], "boolean", |c| {
			read(c, |style| Return::Bool(style.grow_reference))
		})
		.method("isNoChoose", &[], "boolean", |c| read(c, |style| Return::Bool(style.no_choose)))
		.method("getAlternate", &[TEXT], "String", |c| {
			let category = c.text(0).unwrap_or_default().to_owned();
			read(c, |style| Return::Text(style.alternate(&category).to_owned()))
		})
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
	read: impl FnOnce(&HairStyle) -> R,
) -> Result<R, Exception> {
	let at = c.state.hair_style_objects.with(c.call(), |at| *at)?;
	let book = c.state.hair_styles.borrow();
	let style = book
		.style(at)
		.ok_or_else(|| Exception("the hair style is not in this client".to_string()))?;
	Ok(read(style))
}
