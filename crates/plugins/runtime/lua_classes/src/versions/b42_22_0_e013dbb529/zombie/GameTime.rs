//! The Lua class `zombie.GameTime`.
//!
//! `GameTime`: the clock and the update multiplier a script can read and write (spec oracle-capabilities O8, O9).

use std::rc::Rc;

use pz_core::CalendarDate;
use pz_lua::{ClassDef, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::death_screen_members::death_screen_members;
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, INT};
use crate::support::target::Target;
use crate::support::world_calls::WorldCalls;

pub const LONG_NAME: &str = "zombie.GameTime";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "GameTime", LONG_NAME);
	let b = multiplier(b);
	death_screen_members(with_month_length(with_mod_data(start_fields(date(clock(b)))))).build()
}

/// `GameTime.getInstance()` is the one clock; its `getModData()` is a table kept with the world (spec/sim/live-start.md LS34).
fn with_mod_data(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("getInstance", &[], "GameTime", |c| {
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::GameTime))
	})
	.method("getModData", &[], "KahluaTable", |c| {
		let mut kept = c.host.client().game_time_mod_data.borrow_mut();
		let table = kept.get_or_insert_with(|| c.lua().create_table());
		Ok(Return::Value(pz_lua::Value::Table(table.clone())))
	})
}

/// O8: the day-length factor of every rate is this many minutes divided by the minutes of a day.
const DAY_LENGTH_REFERENCE_MINUTES: f32 = 30.0;

/// The frame multipliers outside a game follow the time of the last frame: 48 a second for the clock's multiplier (0.8 at 60 frames a second) and
/// 30 a second for the thirty-per-second one (0.5), measured at the stock's main menu (oracle run `u3clock-20261111T064856Z-c64233`, probe
/// `U3_menu_clock.lua`).
const MENU_MULTIPLIER_PER_SECOND: f64 = 48.0;
const THIRTY_FPS_MULTIPLIER_PER_SECOND: f64 = 30.0;
/// The multiplier of the speed that counts in real time, which the menu has (measured, same run).
const MENU_TRUE_MULTIPLIER: f32 = 1.0;
/// The frame time before the second update: one frame of the default frame rate of 60 (spec/ui/boot-and-flow.md B20).
const FIRST_FRAME_SECONDS: f64 = 1.0 / 60.0;

/// The time of the last frame in seconds, when the client runs interface frames (the menu); none in a world driven by the simulation alone.
fn frame_seconds(c: &Ctx<'_, '_>) -> Option<f64> {
	let client = c.host.client();
	client.last_update_ms.get()?;
	Some(client.frame_seconds.get().unwrap_or(FIRST_FRAME_SECONDS))
}

/// A frame multiplier that follows the frame time: `per_second` times the seconds of the last frame.
// pzr:dev D187 the clock's frame multipliers answer from the interface frame time at the menu and 0 elsewhere; the stock follows its frame time in a game too
fn frame_multiplier(
	c: &Ctx<'_, '_>,
	per_second: f64,
) -> Return {
	Return::Float(frame_seconds(c).map_or(0.0, |seconds| (per_second * seconds) as f32))
}

/// The frame multipliers of the menu (spec/ui/boot-and-flow.md B20: the game's update runs once a frame).
fn frame_multipliers(b: ClassBuilder) -> ClassBuilder {
	b.method("getMultiplierInMenu", &[], "float", |c| {
		Ok(frame_multiplier(c, MENU_MULTIPLIER_PER_SECOND))
	})
	.method("getThirtyFPSMultiplier", &[], "float", |c| {
		Ok(frame_multiplier(c, THIRTY_FPS_MULTIPLIER_PER_SECOND))
	})
	.method("getThirtyFPSMultiplierInMenu", &[], "float", |c| {
		Ok(frame_multiplier(c, THIRTY_FPS_MULTIPLIER_PER_SECOND))
	})
	.method("getTrueMultiplier", &[], "float", |_| Ok(Return::Float(MENU_TRUE_MULTIPLIER)))
	.method("getRealworldSecondsSinceLastUpdate", &[], "float", |c| {
		Ok(Return::Float(frame_seconds(c).unwrap_or(0.0) as f32))
	})
}

/// The raw multiplier of an update is the factor a script set times the multiplier the world works out. The world
/// is told the product, so the rules and the clock read it; a factor of 1 leaves the world to work it out itself. At the menu there is no world
/// update: the multiplier follows the frame time.
fn multiplier(b: ClassBuilder) -> ClassBuilder {
	frame_multipliers(b)
		.method("getMultiplier", &[], "float", |c| {
			if let Some(seconds) = frame_seconds(c) {
				let frame = (MENU_MULTIPLIER_PER_SECOND * seconds) as f32;
				return Ok(Return::Float(frame * c.host.multiplier_factor()));
			}
			let world = c.host.world()?;
			Ok(Return::Float(world.raw_multiplier() as f32))
		})
		.method("setMultiplier", &[FLOAT], "void", |c| {
			let factor = c.float32(0);
			let mut world = c.host.world_mut()?;
			world.fix_raw_multiplier(None);
			// The game holds the multiplier and the factor as 32-bit floats and multiplies them as such.
			let worked_out = world.raw_multiplier() as f32;
			c.host.set_multiplier_factor(factor);
			if factor != 1.0 {
				world.fix_raw_multiplier(Some(f64::from(factor * worked_out)));
			}
			Ok(Return::Void)
		})
}

fn clock(b: ClassBuilder) -> ClassBuilder {
	b.method("setNightsSurvived", &[INT], "void", |c| {
		let mut world = c.host.world_mut()?;
		let hour = world.clock().hour_of_day();
		world.set_clock_time(c.int32(0), hour);
		Ok(Return::Void)
	})
	.method("getNightsSurvived", &[], "int", |c| {
		let world = c.host.world()?;
		Ok(Return::Int(i64::from(world.clock().nights_survived())))
	})
	.method("setTimeOfDay", &[FLOAT], "void", |c| {
		let mut world = c.host.world_mut()?;
		let nights = world.clock().nights_survived();
		world.set_clock_time(nights, c.float(0));
		Ok(Return::Void)
	})
	.method("getTimeOfDay", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.clock().hour_of_day() as f32))
	})
	.method("getWorldAgeHours", &[], "double", |c| {
		let world = c.host.world()?;
		// The age is a 32-bit float widened to a double (the recorded reads are float steps).
		Ok(Return::Double(f64::from(world.clock().age_hours() as f32)))
	})
	.method("setMinutesPerDay", &[FLOAT], "void", |c| {
		c.host.world_mut()?.set_day_length_minutes(c.float(0)).map_err(fail)?;
		Ok(Return::Void)
	})
	.method("getMinutesPerDay", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.clock().minutes_per_day() as f32))
	})
	.method("getDeltaMinutesPerDay", &[], "float", |c| {
		let world = c.host.world()?;
		let minutes = world.clock().minutes_per_day() as f32;
		Ok(Return::Float(DAY_LENGTH_REFERENCE_MINUTES / minutes))
	})
}

/// One part of the date, with the getter and setter a script calls it by (K1, K3: the month and the day counted from 0).
fn date_part(
	b: ClassBuilder,
	name: &'static str,
	read: fn(CalendarDate) -> i32,
	write: fn(&mut CalendarDate, i32),
) -> ClassBuilder {
	b.method(&format!("get{name}"), &[], "int", move |c| {
		let world = c.host.world()?;
		Ok(Return::Int(i64::from(read(world.clock().date()))))
	})
	.method(&format!("set{name}"), &[INT], "void", move |c| {
		let mut world = c.host.world_mut()?;
		let mut date = world.clock().date();
		write(&mut date, c.int32(0));
		world.clock_mut().set_date(date);
		Ok(Return::Void)
	})
}

/// The date, the whole hour, the calendar object and the single update a script can run (K1 to K6).
fn date(b: ClassBuilder) -> ClassBuilder {
	let b = date_part(b, "Year", |d| d.year, |d, v| d.year = v);
	let b = date_part(b, "Month", |d| d.month, |d, v| d.month = v);
	let b = date_part(b, "Day", |d| d.day, |d, v| d.day = v);
	b.method("getDayPlusOne", &[], "int", |c| {
		let world = c.host.world()?;
		Ok(Return::Int(i64::from(world.clock().date().day + 1)))
	})
	.method("getHour", &[], "int", |c| {
		let world = c.host.world()?;
		Ok(Return::Int(i64::from(world.clock().whole_hour())))
	})
	.method("getCalender", &[], "PZCalendar", |c| {
		let world = c.host.world()?;
		let date = world.clock().date();
		Ok(c.host.object(&world, Target::Calendar(date)))
	})
	// The argument says whether the character is sleeping; the clock moves the same.
	.method("update", &[BOOLEAN], "void", |c| {
		c.host.world_mut()?.update_clock();
		Ok(Return::Void)
	})
}

/// K1: the start fields (year, month and day index, hour) and `init`, which moves the date and the time of day to them.
fn start_fields(b: ClassBuilder) -> ClassBuilder {
	let b = start_part(b, "Year", |d| d.year, |d, v| d.year = v);
	let b = start_part(b, "Month", |d| d.month, |d, v| d.month = v);
	let b = start_part(b, "Day", |d| d.day, |d, v| d.day = v);
	b.method("getStartTimeOfDay", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.clock().start().hour))
	})
	.method("setStartTimeOfDay", &[FLOAT], "void", |c| {
		let mut world = c.host.world_mut()?;
		let mut start = world.clock().start();
		start.hour = c.float32(0);
		world.clock_mut().set_start(start);
		Ok(Return::Void)
	})
	.method("init", &[], "void", |c| {
		c.host.world_mut()?.clock_mut().restart();
		Ok(Return::Void)
	})
}

fn start_part(
	b: ClassBuilder,
	name: &'static str,
	read: fn(CalendarDate) -> i32,
	write: fn(&mut CalendarDate, i32),
) -> ClassBuilder {
	b.method(&format!("getStart{name}"), &[], "int", move |c| {
		let world = c.host.world()?;
		Ok(Return::Int(i64::from(read(world.clock().start().date))))
	})
	.method(&format!("setStart{name}"), &[INT], "void", move |c| {
		let mut world = c.host.world_mut()?;
		let mut start = world.clock().start();
		write(&mut start.date, c.int32(0));
		world.clock_mut().set_start(start);
		Ok(Return::Void)
	})
}

/// The months of a year: `daysInMonth` takes a month from 0 to this number less one.
const MONTHS_IN_YEAR: i32 = 12;

/// `daysInMonth(year, month)`: the days of a month, the month counted from 0; a month outside 0 to 11 is an error (measured on the stock client, 1993 and 1996).
fn with_month_length(b: ClassBuilder) -> ClassBuilder {
	b.method("daysInMonth", &[INT, INT], "int", |c| {
		let month = c.int32(1);
		if !(0..MONTHS_IN_YEAR).contains(&month) {
			return Err(fail(format!("the month {month} is not between 0 and 11")));
		}
		let days = CalendarDate { year: c.int32(0), month, day: 0 }.days_in_month();
		Ok(Return::Int(i64::from(days)))
	})
}
