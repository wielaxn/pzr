//! The Lua class `org.joml.Vector3f`: a vector of three numbers. The shipped Lua makes scratch vectors while it loads; the arithmetic members
//! belong to the steps that use them, so only the constructors exist.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "org.joml.Vector3f";
const CLASS_NAME: &str = "Vector3f";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let float = ParamType::Float;
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(c.state.vectors.make(CLASS_NAME, [0.0; 3])))
		.constructor(&[float.clone(), float.clone(), float], |c| {
			Ok(c.state.vectors.make(CLASS_NAME, [c.float32(0), c.float32(1), c.float32(2)]))
		})
		.build()
}
