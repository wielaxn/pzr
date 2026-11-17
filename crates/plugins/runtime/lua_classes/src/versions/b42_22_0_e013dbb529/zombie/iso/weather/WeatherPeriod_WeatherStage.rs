//! The Lua class `zombie.iso.weather.WeatherPeriod$WeatherStage`: one stage of a weather period (spec weather, Lua-visible API).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, this_object};
use crate::support::climate_weather::{period_in, read_period};
use crate::support::host::{Host, fail};

pub const LONG_NAME: &str = "zombie.iso.weather.WeatherPeriod$WeatherStage";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "WeatherStage", LONG_NAME)
		.method("getStageID", &[], "int", |c| {
			Ok(Return::Int(i64::from(stage_of(c, |stage, _| stage.kind.id())?)))
		})
		.method("getStageStart", &[], "double", |c| {
			Ok(Return::Double(stage_of(c, |stage, _| stage.start_age)?))
		})
		.method("getStageEnd", &[], "double", |c| {
			Ok(Return::Double(stage_of(c, |stage, _| stage.end_age())?))
		})
		.method("getStageDuration", &[], "double", |c| {
			Ok(Return::Double(stage_of(c, |stage, _| stage.length_hours)?))
		})
		.method("getLinearT", &[], "double", |c| {
			Ok(Return::Double(stage_of(c, |stage, age| stage.linear_progress(age))?))
		})
		.method("getParabolicT", &[], "double", |c| {
			Ok(Return::Double(stage_of(c, |stage, age| stage.parabolic_progress(age))?))
		})
		.method("getStageCurrentStrength", &[], "float", |c| {
			let (index, current) = place_and_strength(c)?;
			let running = read_period(c, |period, _| period.current_stage_index())?;
			Ok(Return::Float(if running == Some(index) {
				current
			} else {
				0.0
			}))
		})
		.method("getModID", &[], "int", |_| Ok(Return::Int(-1)))
		.method("getHasStartedCloud", &[], "boolean", |_| Ok(Return::Bool(false)))
		.build()
}

fn place_and_strength(c: &Ctx<'_, '_>) -> Result<(usize, f32), Exception> {
	let ClimateObject::Stage(_, index) = this_object(c)? else {
		return Err(fail("the object is not a weather stage"));
	};
	let strength = read_period(c, |period, _| period.current_strength())?;
	Ok((usize::from(index), strength))
}

/// Reads the stage the call was made on, with the world age.
fn stage_of<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&pz_climate::weather_period::weather_stage::WeatherStage, f64) -> R,
) -> Result<R, Exception> {
	let ClimateObject::Stage(source, index) = this_object(c)? else {
		return Err(fail("the object is not a weather stage"));
	};
	let age = c.host.world()?.clock().age_hours();
	crate::support::climate_objects::with_climate(c.host, |manager| {
		period_in(manager, source)
			.and_then(|period| period.stages().get(usize::from(index)))
			.map(|stage| read(stage, age))
	})?
	.ok_or_else(|| fail("the stage is not in the period any more"))
}
