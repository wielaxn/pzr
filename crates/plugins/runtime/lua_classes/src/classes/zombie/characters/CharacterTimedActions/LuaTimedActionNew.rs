//! The Lua class `zombie.characters.CharacterTimedActions.LuaTimedActionNew`: the engine action the shipped base action makes of its Lua table
//! (spec/sim/timed-actions.md TA1, TA8 to TA10, TA17). The engine owes the clock, the flags and the order of the callbacks; the Lua object does the
//! game work.

use std::rc::Rc;

use pz_actors::{ActionId, EngineAction};
use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};
use crate::support::target::Target;
use crate::support::timed_actions::settings::read_settings;

pub const LONG_NAME: &str = "zombie.characters.CharacterTimedActions.LuaTimedActionNew";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "LuaTimedActionNew", LONG_NAME)
		.constructor(&[ParamType::LuaTable, class("IsoGameCharacter")], make_action);
	let b = clock(b);
	let b = flags(b);
	b.method("getTable", &[], "KahluaTable", |c| {
		let table = c.host.timed_actions().table(this_action(c)?);
		Ok(Return::Value(table.map_or(Value::Nil, Value::Table)))
	})
	.build()
}

/// `LuaTimedActionNew.new(table, character)`: the table is read once (TA1).
fn make_action(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let Some(Value::Table(table)) = c.value_arg(0) else {
		return Err(fail("argument 1 is not a table"));
	};
	c.character_arg(1)?;
	let settings = read_settings(&table);
	let id = c.host.timed_actions_mut().add(table, settings);
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::TimedAction(id)))
}

fn this_action(c: &Ctx<'_, '_>) -> Result<ActionId, Exception> {
	match c.this()? {
		Target::TimedAction(id) => Ok(id),
		_ => Err(fail("the object is not a timed action")),
	}
}

/// Runs `read` over the engine action the call was made on.
fn read<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&EngineAction) -> R,
) -> Result<R, Exception> {
	let id = this_action(c)?;
	Ok(read(c.host.timed_actions().action(id)))
}

/// Runs `change` on the engine action the call was made on.
fn change(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut EngineAction),
) -> Result<Return, Exception> {
	let id = this_action(c)?;
	change(c.host.timed_actions_mut().action_mut(id));
	nothing()
}

/// The times and the job delta (TA8, TA17).
fn clock(b: ClassBuilder) -> ClassBuilder {
	b.method("getTime", &[], "int", |c| Ok(Return::Int(i64::from(read(c, |a| a.max_time())?))))
		.method("setTime", &[INT], "void", |c| {
			let time = c.float(0);
			change(c, |a| a.set_max_time(time))
		})
		.method("getCurrentTime", &[], "float", |c| {
			Ok(Return::Float(read(c, |a| a.current_time())?))
		})
		.method("setCurrentTime", &[FLOAT], "void", |c| {
			let time = c.float32(0);
			change(c, |a| a.set_current_time(time))
		})
		.method("getJobDelta", &[], "float", |c| Ok(Return::Float(read(c, |a| a.job_delta())?)))
		.method("setJobDelta", &[FLOAT], "void", |c| {
			let delta = c.float32(0);
			change(c, |a| a.set_job_delta(delta))
		})
		.method("resetJobDelta", &[], "void", |c| change(c, EngineAction::reset_job_delta))
		.method("reset", &[], "void", |c| change(c, EngineAction::reset))
		.method("isStarted", &[], "boolean", |c| Ok(Return::Bool(read(c, |a| a.is_started())?)))
		.method("hasStalled", &[], "boolean", |c| Ok(Return::Bool(read(c, |a| a.has_stalled())?)))
}

/// The flags the Lua sets and reads (TA8 to TA10, TA15).
fn flags(b: ClassBuilder) -> ClassBuilder {
	b.method("forceComplete", &[], "void", |c| change(c, |a| a.force_complete = true))
		.method("forceStop", &[], "void", |c| change(c, |a| a.force_stop = true))
		.method("isForceComplete", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |a| a.force_complete)?))
		})
		.method("setLoopedAction", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.looped = on)
		})
		.method("setWaitForFinished", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.wait_for_finished = on)
		})
		.method("setUseProgressBar", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.use_progress_bar = on)
		})
		.method("setPathfinding", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.pathfinding = on)
		})
		.method("isPathfinding", &[], "boolean", |c| Ok(Return::Bool(read(c, |a| a.pathfinding)?)))
		.method("setAllowedWhileDraggingCorpses", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.allowed_while_dragging_corpses = on)
		})
		.method("isAllowedWhileDraggingCorpses", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |a| a.allowed_while_dragging_corpses)?))
		})
		.method("setBlockMovementEtc", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.block_movement_etc = on)
		})
		.method("setOverrideAnimation", &[BOOLEAN], "void", |c| {
			let on = c.bool(0);
			change(c, |a| a.override_animation = on)
		})
}
