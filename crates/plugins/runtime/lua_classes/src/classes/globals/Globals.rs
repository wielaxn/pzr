//! The global functions of `Globals`.
//!
//! The global functions of the sim API: item making, the random functions, and the accessors of the clock, options,
//! combat configuration and cell.
//!
//! The random functions are ordinary Lua globals: a script that assigns its own function to the name is obeyed by every
//! Lua caller that looks the name up at call time (spec oracle-capabilities O1).

use std::rc::Rc;

use pz_lua::{MethodDef, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, INT};
use crate::support::target::Target;

/// The global functions, as the methods of one throwaway class.
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let b = ClassBuilder::new(host, "Globals", "Globals");
	let b = accessors(b);
	random(items(b)).build().statics
}

fn items(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("instanceItem", &[ParamType::Text], "InventoryItem", |c| {
		let mut world = c.host.world_mut()?;
		let item = world.instance_item(c.text(0)?).map_err(fail)?;
		Ok(c.host.object(&world, Target::Item(item)))
	})
}

/// `ZombRand(n)` is a whole number from 0 up to n, `ZombRand(a, b)` and `ZombRandBetween(a, b)` from a up to b
/// (neither end beyond), `ZombRandFloat(a, b)` a decimal from a up to b.
fn random(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("ZombRand", &[INT], "int", |c| Ok(Return::Int(whole_below(c.host, 0, c.int(0)))))
		.static_fn("ZombRand", &[INT, INT], "int", |c| {
			Ok(Return::Int(whole_below(c.host, c.int(0), c.int(1))))
		})
		.static_fn("ZombRandBetween", &[INT, INT], "int", |c| {
			Ok(Return::Int(whole_below(c.host, c.int(0), c.int(1))))
		})
		.static_fn("ZombRandFloat", &[FLOAT, FLOAT], "float", |c| {
			let (low, high) = (c.float(0), c.float(1));
			Ok(Return::Float((low + (high - low) * c.host.next_fraction()) as f32))
		})
}

fn whole_below(
	host: &Host,
	low: i64,
	high: i64,
) -> i64 {
	if high <= low {
		return low;
	}
	low + (host.next_fraction() * (high - low) as f64) as i64
}

fn accessors(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("getGameTime", &[], "GameTime", |c| object(c.host, Target::GameTime))
		.static_fn("getSandboxOptions", &[], "SandboxOptions", |c| {
			object(c.host, Target::SandboxOptions)
		})
		.static_fn("getServerOptions", &[], "ServerOptions", |c| {
			object(c.host, Target::ServerOptions)
		})
		.static_fn("getCombatConfig", &[], "CombatConfig", |c| object(c.host, Target::CombatConfig))
		.static_fn("getCell", &[], "IsoCell", |c| object(c.host, Target::Cell))
		.static_fn("getWorld", &[], "IsoWorld", |c| object(c.host, Target::World))
}

fn object(
	host: &Host,
	target: Target,
) -> Result<Return, pz_lua::Exception> {
	let world = host.world()?;
	Ok(host.object(&world, target))
}
