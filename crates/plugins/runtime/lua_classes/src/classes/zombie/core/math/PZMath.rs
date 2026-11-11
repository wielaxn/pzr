//! The Lua class `zombie.core.math.PZMath`: the plain clamps the interface layouts use. spec/ui/scaling.md S17.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, FLOAT, INT, LONG};

pub const LONG_NAME: &str = "zombie.core.math.PZMath";
pub const CLASS_NAME: &str = "PZMath";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The value limited to the range: the lower end below it, the upper end above it.
fn clamped<T: PartialOrd>(
	value: T,
	low: T,
	high: T,
) -> T {
	if value < low {
		low
	} else if value > high {
		high
	} else {
		value
	}
}

fn clamp_float(c: &Cx<'_, '_, ClientState>) -> Return {
	Return::Float(clamped(c.float32(0), c.float32(1), c.float32(2)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let float: ParamType = FLOAT;
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("clamp", &[DOUBLE, DOUBLE, DOUBLE], "double", |c| {
			Ok(Return::Double(clamped(c.float(0), c.float(1), c.float(2))))
		})
		.static_fn("clamp", &[float.clone(), float.clone(), float.clone()], "float", |c| {
			Ok(clamp_float(c))
		})
		.static_fn("clamp", &[INT, INT, INT], "int", |c| {
			Ok(Return::Int(clamped(c.int(0), c.int(1), c.int(2))))
		})
		.static_fn("clamp", &[LONG, LONG, LONG], "long", |c| {
			Ok(Return::Int(clamped(c.int(0), c.int(1), c.int(2))))
		})
		.static_fn("clampFloat", &[float.clone(), float.clone(), float.clone()], "float", |c| {
			Ok(clamp_float(c))
		})
		.static_fn("clamp_01", &[float], "float", |c| {
			Ok(Return::Float(clamped(c.float32(0), 0.0, 1.0)))
		})
		.build()
}
