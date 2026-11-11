//! The Lua class `zombie.core.skinnedmodel.visual.HumanVisual`: how a human character looks (skin, hair, beard, body hair). So far one shared
//! default look is handed out for every description: the first skin, no hair, no beard, no body hair, black hair colour. The character
//! creation step makes the look real.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::colour_objects::{IMMUTABLE_COLOR_CLASS, make_colour};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.visual.HumanVisual";
pub const CLASS_NAME: &str = "HumanVisual";
/// The default hair colour: black.
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
/// The body hair index of a look without body hair.
const NO_BODY_HAIR: i64 = -1;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getSkinTextureIndex", &[], "int", |_| Ok(Return::Int(0)))
		.method("getHairModel", &[], "String", |_| Ok(Return::Text(String::new())))
		.method("getBeardModel", &[], "String", |_| Ok(Return::Text(String::new())))
		.method("getBodyHairIndex", &[], "int", |_| Ok(Return::Int(NO_BODY_HAIR)))
		.method("hasBodyVisualFromItemType", &[TEXT], "boolean", |_| Ok(Return::Bool(false)))
		.method("getHairColor", &[], IMMUTABLE_COLOR_CLASS, |c| {
			Ok(make_colour(c.state, IMMUTABLE_COLOR_CLASS, BLACK))
		})
		.build()
}
