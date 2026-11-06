//! Fluids and free-standing fluid containers (spec items-containers L): `Fluid.Get`, `FluidContainer` and the
//! `Color` its `getColor` returns.

use std::rc::Rc;

use pz_items::fluids::FluidId;
use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_sim::FluidTankId;

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::{Host, fail};
use super::super::target::Target;

const FLOAT: ParamType = ParamType::Float;

fn class(name: &str) -> ParamType {
	ParamType::Class(name.to_owned())
}

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![fluid(host), tank(host), colour(host)]
}

fn fluid(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Fluid", "zombie.entity.components.fluids.Fluid")
		.static_fn("Get", &[ParamType::Text], "Fluid", |c| {
			let world = c.host.world()?;
			let data = world.item_data().map_err(fail)?;
			let name = c.text(0)?;
			let id = data
				.fluids
				.find(name)
				.ok_or_else(|| fail(format!("no fluid {name}")))?;
			Ok(c.host.object(&world, Target::Fluid(id)))
		})
		.describe(|host, target| match (target, host.world()) {
			(Target::Fluid(id), Ok(world)) => world
				.item_data()
				.map(|data| data.fluids.info(id).name.clone())
				.unwrap_or_default(),
			_ => String::new(),
		})
		.build()
}

fn colour(host: &Rc<Host>) -> ClassDef {
	let part = |name: &'static str, index: usize| {
		move |b: ClassBuilder| {
			b.method(name, &[], "float", move |c| match c.this()? {
				Target::Colour(bits) => Ok(Return::Float(f32::from_bits(bits[index]))),
				_ => Err(fail("not a colour")),
			})
		}
	};
	let b = ClassBuilder::new(host, "Color", "zombie.core.Color");
	let b = part("getR", 0)(b);
	let b = part("getG", 1)(b);
	part("getB", 2)(b).build()
}

fn this_tank(c: &Ctx<'_, '_>) -> Result<FluidTankId, Exception> {
	match c.this()? {
		Target::Tank(tank) => Ok(tank),
		_ => Err(fail("not a fluid container")),
	}
}

fn tank_arg(c: &Ctx<'_, '_>, index: usize) -> Result<FluidTankId, Exception> {
	match c.target_arg(index)? {
		Some(Target::Tank(tank)) => Ok(tank),
		_ => Err(fail(format!(
			"argument {} is not a fluid container",
			index + 1
		))),
	}
}

fn fluid_arg(c: &Ctx<'_, '_>, index: usize) -> Result<FluidId, Exception> {
	match c.target_arg(index)? {
		Some(Target::Fluid(id)) => Ok(id),
		_ => Err(fail(format!("argument {} is not a fluid", index + 1))),
	}
}

fn tank(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(
		host,
		"FluidContainer",
		"zombie.entity.components.fluids.FluidContainer",
	);
	let b = tank_statics(b);
	let b = tank_reads(b);
	tank_changes(b).build()
}

fn tank_statics(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("CreateContainer", &[], "FluidContainer", |c| {
		let mut world = c.host.world_mut()?;
		let tank = world.new_fluid_tank();
		Ok(c.host.object(&world, Target::Tank(tank)))
	})
	.static_fn(
		"CanTransfer",
		&[class("FluidContainer"), class("FluidContainer")],
		"boolean",
		|c| {
			let (source, target) = (tank_arg(c, 0)?, tank_arg(c, 1)?);
			let mut world = c.host.world_mut()?;
			let data = world.item_data().map_err(fail)?;
			let can = world
				.fluid_tanks_mut()
				.can_transfer(&data.fluids, source, target);
			Ok(Return::Bool(can))
		},
	)
	.static_fn(
		"Transfer",
		&[class("FluidContainer"), class("FluidContainer"), FLOAT],
		"void",
		|c| {
			let (source, target) = (tank_arg(c, 0)?, tank_arg(c, 1)?);
			let mut world = c.host.world_mut()?;
			let data = world.item_data().map_err(fail)?;
			world
				.fluid_tanks_mut()
				.transfer(&data.fluids, source, target, c.float32(2));
			Ok(Return::Void)
		},
	)
}

/// A read of the tank (some reads settle pending amounts, so the tank is borrowed for change).
fn tank_read(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&mut pz_items::fluids::FluidContainer, &pz_items::fluids::FluidBook) -> Return,
) -> Result<Return, Exception> {
	let tank = this_tank(c)?;
	let mut world = c.host.world_mut()?;
	let data = world.item_data().map_err(fail)?;
	Ok(read(world.fluid_tanks_mut().get_mut(tank), &data.fluids))
}

fn tank_reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getAmount", &[], "float", |c| {
		tank_read(c, |t, _| Return::Float(t.amount()))
	})
	.method("getFreeCapacity", &[], "float", |c| {
		tank_read(c, |t, _| Return::Float(t.free_capacity()))
	})
	.method("getCapacity", &[], "float", |c| {
		tank_read(c, |t, _| Return::Float(t.capacity()))
	})
	.method("isFull", &[], "boolean", |c| {
		tank_read(c, |t, _| Return::Bool(t.is_full()))
	})
	.method("isEmpty", &[], "boolean", |c| {
		tank_read(c, |t, _| Return::Bool(t.is_empty()))
	})
	.method("isMixture", &[], "boolean", |c| {
		tank_read(c, |t, _| Return::Bool(t.is_mixture()))
	})
	.method("getPrimaryFluidAmount", &[], "float", |c| {
		tank_read(c, |t, _| {
			Return::Float(t.primary_fluid().map_or(0.0, |entry| entry.amount))
		})
	})
	.method("getPrimaryFluid", &[], "Fluid", |c| {
		let tank = this_tank(c)?;
		let mut world = c.host.world_mut()?;
		let primary = world.fluid_tanks_mut().get_mut(tank).primary_fluid();
		Ok(match primary {
			Some(entry) => c.host.object(&world, Target::Fluid(entry.fluid)),
			None => Return::Null,
		})
	})
	.method("getColor", &[], "Color", |c| {
		let tank = this_tank(c)?;
		let mut world = c.host.world_mut()?;
		let [r, g, b] = world.fluid_tanks_mut().get_mut(tank).colour();
		let target = Target::Colour([r.to_bits(), g.to_bits(), b.to_bits()]);
		Ok(c.host.object(&world, target))
	})
	.method("canAddFluid", &[class("Fluid")], "boolean", |c| {
		let fluid = fluid_arg(c, 0)?;
		tank_read(c, |t, book| Return::Bool(t.can_add_fluid(book, fluid)))
	})
	.method("contains", &[class("Fluid")], "boolean", |c| {
		let fluid = fluid_arg(c, 0)?;
		tank_read(c, |t, _| Return::Bool(t.contains(fluid)))
	})
	.method("getSpecificFluidAmount", &[class("Fluid")], "float", |c| {
		let fluid = fluid_arg(c, 0)?;
		tank_read(c, |t, _| Return::Float(t.specific_fluid_amount(fluid)))
	})
	.method("getRatioForFluid", &[class("Fluid")], "float", |c| {
		let fluid = fluid_arg(c, 0)?;
		tank_read(c, |t, _| Return::Float(t.ratio_for_fluid(fluid)))
	})
}

fn tank_changes(b: ClassBuilder) -> ClassBuilder {
	b.method("setCapacity", &[FLOAT], "void", |c| {
		tank_read(c, |t, _| {
			t.set_capacity(c.float32(0));
			Return::Void
		})
	})
	.method("addFluid", &[class("Fluid"), FLOAT], "void", |c| {
		let fluid = fluid_arg(c, 0)?;
		tank_read(c, |t, book| {
			t.add_fluid(book, fluid, c.float32(1));
			Return::Void
		})
	})
	.method("removeFluid", &[FLOAT], "void", |c| {
		tank_read(c, |t, _| {
			t.remove_fluid(c.float32(0));
			Return::Void
		})
	})
}
