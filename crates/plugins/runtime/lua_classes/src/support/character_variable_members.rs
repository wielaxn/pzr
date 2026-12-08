//! What the Lua says to a character about its animation variables, its action group events and its body while an action runs (spec timed-actions
//! TA11, TA14, TA19).

use pz_actors::{ActionBody, AlreadyReadPages, ReportedActionEvents, ScriptVariable};
use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::character_variables::{change_variables, variable_flag, variable_text};
use crate::support::client::class_constants::identifier_of;
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT, nothing};

/// Adds the variable, event and body members to `IsoGameCharacter`.
pub fn character_variable_members(b: ClassBuilder) -> ClassBuilder {
	let b = variables(b);
	let b = body_members(b);
	reading_members(b)
}

/// The two spellings the Lua uses for setting a variable: `setVariable` and `SetVariable` do the same.
const SET_NAMES: [&str; 2] = ["setVariable", "SetVariable"];

fn variables(b: ClassBuilder) -> ClassBuilder {
	let b = SET_NAMES.into_iter().fold(b, |b, name| {
		b.method(name, &[TEXT, TEXT], "void", |c| {
			let (name, value) = (c.text(0)?.to_owned(), c.text(1)?.to_owned());
			change_variables(c.host, player(c)?, |variables| {
				variables.set_followed(&name, ScriptVariable::Text(value))
			})?;
			nothing()
		})
		.method(name, &[TEXT, BOOLEAN], "void", |c| {
			let (name, value) = (c.text(0)?.to_owned(), c.bool(1));
			change_variables(c.host, player(c)?, |variables| {
				variables.set_followed(&name, ScriptVariable::Flag(value))
			})?;
			nothing()
		})
		.method(name, &[TEXT, FLOAT], "void", |c| {
			let (name, value) = (c.text(0)?.to_owned(), c.float32(1));
			change_variables(c.host, player(c)?, |variables| {
				variables.set_followed(&name, ScriptVariable::Number(value))
			})?;
			nothing()
		})
	});
	b
	.method("clearVariable", &[TEXT], "void", |c| {
		let name = c.text(0)?.to_owned();
		change_variables(c.host, player(c)?, |variables| variables.clear_followed(&name))?;
		nothing()
	})
	.method("getVariableString", &[TEXT], "String", |c| {
		Ok(Return::Text(variable_text(c.host, player(c)?, c.text(0)?)?))
	})
	.method("getVariableBoolean", &[TEXT], "boolean", |c| {
		Ok(Return::Bool(variable_flag(c.host, player(c)?, c.text(0)?)?))
	})
	.method("reportEvent", &[TEXT], "void", |c| {
		let name = c.text(0)?.to_owned();
		report_event(c.host, player(c)?, &name)?;
		nothing()
	})
}

/// `reportEvent`: the name goes to the character's action group (TA14).
fn report_event(
	host: &Host,
	character: pz_entities::hecs::Entity,
	name: &str,
) -> Result<(), Exception> {
	let mut world = host.world_mut()?;
	if world.part::<ReportedActionEvents>(character).is_err() {
		world.insert_part(character, ReportedActionEvents::default()).map_err(fail)?;
	}
	world
		.change_part(character, |events: &mut ReportedActionEvents| events.report(name))
		.map_err(fail)
}

fn body_members(b: ClassBuilder) -> ClassBuilder {
	b.method("setReading", &[BOOLEAN], "void", |c| {
		let reading = c.bool(0);
		change_body(c, |body| body.reading = reading)?;
		nothing()
	})
	.method("isReading", &[], "boolean", |c| {
		let body: ActionBody = c.host.world()?.part(player(c)?).unwrap_or_default();
		Ok(Return::Bool(body.reading))
	})
	.method("setMetabolicTarget", &[ParamType::Object], "void", |c| {
		let value = c.value_arg(0).ok_or_else(|| fail("argument 1 is not a Metabolics value"))?;
		let name =
			identifier_of(c.lua(), &value).ok_or_else(|| fail("the argument has no name"))?;
		change_body(c, |body| body.metabolic_target = Some(name))?;
		nothing()
	})
}

fn change_body(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut ActionBody),
) -> Result<(), Exception> {
	let character = player(c)?;
	let mut world = c.host.world_mut()?;
	if world.part::<ActionBody>(character).is_err() {
		world.insert_part(character, ActionBody::default()).map_err(fail)?;
	}
	world.change_part(character, change).map_err(fail)
}

/// How far the character got in each book.
fn reading_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getAlreadyReadPages", &[TEXT], "int", |c| {
		let read: AlreadyReadPages = c.host.world()?.part(player(c)?).unwrap_or_default();
		Ok(Return::Int(i64::from(read.pages(c.text(0)?))))
	})
	.method("setAlreadyReadPages", &[TEXT, INT], "void", |c| {
		let character = player(c)?;
		let (title, pages) = (c.text(0)?.to_owned(), c.int32(1));
		let mut world = c.host.world_mut()?;
		if world.part::<AlreadyReadPages>(character).is_err() {
			world.insert_part(character, AlreadyReadPages::default()).map_err(fail)?;
		}
		world
			.change_part(character, |read: &mut AlreadyReadPages| read.set_pages(&title, pages))
			.map_err(fail)?;
		nothing()
	})
}
