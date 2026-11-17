//! The Lua class `zombie.entity.components.fluids.FluidContainer`.
//!
//! Fluids and free-standing fluid containers (spec items-containers L): `Fluid.Get`, `FluidContainer` and the
//! `Color` its `getColor` returns.

use std::rc::Rc;

use pz_items::FluidTankId;
use pz_items::fluids::FluidId;
use pz_lua::{ClassDef, Exception, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::colour_objects::{COLOR_CLASS, make_colour};
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, class};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.entity.components.fluids.FluidContainer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "FluidContainer", LONG_NAME);
	let b = tank_statics(b);
	let b = tank_reads(b);
	tank_changes(b).build()
}

/// Runs `act` on the fluid container the call was made on: a free-standing one or the one an item has of its own. Some reads settle pending
/// amounts, so the container is borrowed for change.
fn with_container<R>(
	c: &Ctx<'_, '_>,
	act: impl FnOnce(&mut pz_items::fluids::FluidContainer, &pz_items::fluids::FluidBook) -> R,
) -> Result<R, Exception> {
	let target = c.this()?;
	let mut world = c.host.world_mut()?;
	let data = world.item_data().map_err(fail)?;
	match target {
		Target::Tank(tank) => Ok(act(world.fluid_tanks_mut().get_mut(tank), &data.fluids)),
		Target::ItemFluids(item) => {
			let mut items = world.items_mut();
			let container = items
				.item_mut(item)
				.fluid_container_mut()
				.ok_or_else(|| fail("the item has no fluid container"))?;
			Ok(act(container, &data.fluids))
		}
		_ => Err(fail("not a fluid container")),
	}
}

fn tank_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<FluidTankId, Exception> {
	match c.target_arg(index)? {
		Some(Target::Tank(tank)) => Ok(tank),
		_ => Err(fail(format!("argument {} is not a fluid container", index + 1))),
	}
}

fn fluid_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<FluidId, Exception> {
	match c.target_arg(index)? {
		Some(Target::Fluid(id)) => Ok(id),
		_ => Err(fail(format!("argument {} is not a fluid", index + 1))),
	}
}

fn tank_statics(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("CreateContainer", &[], "FluidContainer", |c| {
		let mut world = c.host.world_mut()?;
		let tank = world.new_fluid_tank();
		Ok(c.host.object(&world, Target::Tank(tank)))
	})
	.static_fn("CanTransfer", &[class("FluidContainer"), class("FluidContainer")], "boolean", |c| {
		let (source, target) = (tank_arg(c, 0)?, tank_arg(c, 1)?);
		let mut world = c.host.world_mut()?;
		let data = world.item_data().map_err(fail)?;
		let can = world.fluid_tanks_mut().can_transfer(&data.fluids, source, target);
		Ok(Return::Bool(can))
	})
	.static_fn(
		"Transfer",
		&[class("FluidContainer"), class("FluidContainer"), FLOAT],
		"void",
		|c| {
			let (source, target) = (tank_arg(c, 0)?, tank_arg(c, 1)?);
			let mut world = c.host.world_mut()?;
			let data = world.item_data().map_err(fail)?;
			world.fluid_tanks_mut().transfer(&data.fluids, source, target, c.float32(2));
			Ok(Return::Void)
		},
	)
}

/// A read of the container.
fn tank_read(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&mut pz_items::fluids::FluidContainer, &pz_items::fluids::FluidBook) -> Return,
) -> Result<Return, Exception> {
	with_container(c, read)
}

/// The getters of the object `getProperties` hands out, with the position of the value they read among the data's property keys (fluids.md F6)
/// and the divisor that turns the data's hundredths into the scale the engine answers in (1 for the values that are not in hundredths).
const PROPERTY_GETTERS: [(&str, usize, f32); 13] = [
	("getFatigueChange", 0, HUNDREDTHS),
	("getHungerChange", 1, HUNDREDTHS),
	("getStressChange", 2, HUNDREDTHS),
	("getThirstChange", 3, HUNDREDTHS),
	("getUnhappyChange", 4, 1.0),
	("getCalories", 5, 1.0),
	("getCarbohydrates", 6, 1.0),
	("getLipids", 7, 1.0),
	("getProteins", 8, 1.0),
	("getAlcohol", 9, 1.0),
	("getFluReduction", 10, 1.0),
	("getPainReduction", 11, 1.0),
	("getEnduranceChange", 12, HUNDREDTHS),
];
const HUNDREDTHS: f32 = 100.0;
/// The position of the food sickness value among the data's property keys.
const FOOD_SICKNESS: usize = 13;

// pzr:dev D409 `getProperties` hands out a plain table of getters holding the values as they were when it was asked, not a live view of the container
/// `getProperties`: the per-litre values of the content as one mixture, as an object with the getters of the engine's properties class.
fn properties_of_content(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let mixture = with_container(c, |container, book| container.mixture_properties(book))?;
	let table = c.lua().create_table();
	let getter =
		|value: f32| c.lua().create_function(move |_, _| Ok(vec![Value::Number(f64::from(value))]));
	for (name, at, divisor) in PROPERTY_GETTERS {
		table
			.set_str(name, &Value::Function(getter(mixture[at] / divisor)))
			.map_err(|e| fail(e.to_string()))?;
	}
	table
		.set_str("getFoodSicknessChange", &Value::Function(getter(mixture[FOOD_SICKNESS])))
		.map_err(|e| fail(e.to_string()))?;
	table.set_str("getPoison", &Value::Function(getter(0.0))).map_err(|e| fail(e.to_string()))?;
	Ok(Return::Value(Value::Table(table)))
}

/// The kinds of fluid that make a water source (a drink from a tap or a pour onto the ground): clean and tainted water.
const WATER_FLUIDS: [&str; 2] = ["Water", "TaintedWater"];

/// Whether the item's own container may be emptied by the player: its script says it is open (`Opened`, default true); a free-standing container may.
fn can_player_empty(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let Target::ItemFluids(item) = c.this()? else {
		return Ok(true);
	};
	let world = c.host.world()?;
	Ok(world.items().item(item).facts().fluid_container().is_none_or(|facts| facts.opened))
}

/// Whether the container holds something and all of it is water.
fn is_water_only(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	with_container(c, |container, book| {
		let kinds = container.entries();
		!kinds.is_empty() && kinds.iter().all(|entry| WATER_FLUIDS.contains(&book.info(entry.fluid).name.as_str()))
	})
}

fn tank_reads(b: ClassBuilder) -> ClassBuilder {
	// pzr:dev D749 no fluid container is part of a moveable that spans several squares: the question answers no
	b.method("isMultiTileMoveable", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("canPlayerEmpty", &[], "boolean", |c| Ok(Return::Bool(can_player_empty(c)?)))
		.method("isWaterOnlySource", &[], "boolean", |c| Ok(Return::Bool(is_water_only(c)?)))
		.method("getProperties", &[], "FluidProperties", properties_of_content)
		// pzr:dev D410 a fluid container has no drink sound of its own: the custom drink sound reads as none (the audio pass)
		.method("getCustomDrinkSound", &[], "String", |_| Ok(Return::Null))
		.method("getFilledRatio", &[], "float", |c| {
			tank_read(c, |t, _| {
				let capacity = t.capacity();
				Return::Float(if capacity > 0.0 {
					t.amount() / capacity
				} else {
					0.0
				})
			})
		})
		.method("getAmount", &[], "float", |c| tank_read(c, |t, _| Return::Float(t.amount())))
		.method("getFreeCapacity", &[], "float", |c| {
			tank_read(c, |t, _| Return::Float(t.free_capacity()))
		})
		.method("getCapacity", &[], "float", |c| tank_read(c, |t, _| Return::Float(t.capacity())))
		.method("isFull", &[], "boolean", |c| tank_read(c, |t, _| Return::Bool(t.is_full())))
		.method("isEmpty", &[], "boolean", |c| tank_read(c, |t, _| Return::Bool(t.is_empty())))
		.method("isMixture", &[], "boolean", |c| tank_read(c, |t, _| Return::Bool(t.is_mixture())))
		.method("getPrimaryFluidAmount", &[], "float", |c| {
			tank_read(c, |t, _| Return::Float(t.primary_fluid().map_or(0.0, |entry| entry.amount)))
		})
		.method("getPrimaryFluid", &[], "Fluid", |c| {
			let primary = with_container(c, |t, _| t.primary_fluid().map(|entry| entry.fluid))?;
			let world = c.host.world()?;
			Ok(primary.map_or(Return::Null, |fluid| c.host.object(&world, Target::Fluid(fluid))))
		})
		.method("getColor", &[], "Color", |c| {
			let [r, g, b] = with_container(c, |t, _| t.colour())?;
			Ok(make_colour(c.host.client(), COLOR_CLASS, [r, g, b, 1.0]))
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
