//! The Lua class `zombie.core.Color`.
//!
//! Fluids and free-standing fluid containers (spec items-containers L): `Fluid.Get`, `FluidContainer` and the
//! `Color` its `getColor` returns.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.core.Color";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let part = |name: &'static str, index: usize| {
		move |b: ClassBuilder| {
			b.method(name, &[], "float", move |c| match c.this()? {
				Target::Colour(bits) => Ok(Return::Float(f32::from_bits(bits[index]))),
				_ => Err(fail("not a colour")),
			})
		}
	};
	let b = ClassBuilder::new(host, "Color", LONG_NAME);
	let b = part("getR", 0)(b);
	let b = part("getG", 1)(b);
	part("getB", 2)(b).build()
}
