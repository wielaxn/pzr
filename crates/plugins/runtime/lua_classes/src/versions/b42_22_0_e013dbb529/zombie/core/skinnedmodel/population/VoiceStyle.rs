//! The Lua class `zombie.core.skinnedmodel.population.VoiceStyle`: one voice style of the install's list (spec/data/hair-voice.md V1, V2).

use std::rc::Rc;

use pz_data_appearance::voice::VoiceStyle;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.VoiceStyle";
pub const CLASS_NAME: &str = "VoiceStyle";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getName", &[], "String", |c| read(c, |style| Return::Text(style.name.clone())))
		.method("getPrefix", &[], "String", |c| read(c, |style| Return::Text(style.prefix.clone())))
		.method("getVoiceType", &[], "int", |c| {
			read(c, |style| Return::Int(i64::from(style.voice_type)))
		})
		.method("getBodyTypeDefault", &[], "int", |c| {
			read(c, |style| Return::Int(i64::from(style.body_type_default)))
		})
		.method("isValid", &[], "boolean", |c| read(c, |style| Return::Bool(style.is_valid())))
		.build()
}

/// Reads the style the method was called on.
fn read<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&VoiceStyle) -> R,
) -> Result<R, Exception> {
	let at = c.state.voice_style_objects.with(c.call(), |at| *at)?;
	let book = c.state.hair_styles.borrow();
	let style = book
		.voice(at)
		.ok_or_else(|| Exception("the voice style is not in this client".to_string()))?;
	Ok(read(style))
}
