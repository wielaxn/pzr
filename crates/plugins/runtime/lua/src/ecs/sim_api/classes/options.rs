//! `SandboxOptions` and `ServerOptions` with their option objects (spec oracle-capabilities O10): a script reads and
//! writes the value through the option object, and the rules read what it says.

use crate::ecs::sim_api::world_calls::WorldCalls;
use std::rc::Rc;

use pz_actors::SimOptions;
use pz_lua::{ClassDef, Exception, ParamType, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::{Host, fail};
use super::super::options::{OptionKind, OptionSet, OptionValue};
use super::super::target::Target;

/// Which of the two option sets an object belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Set {
	Sandbox,
	Server,
}

/// The class of the sandbox option object of this kind.
pub fn sandbox_option_class(kind: OptionKind) -> &'static str {
	match kind {
		OptionKind::Boolean => "BooleanSandboxOption",
		OptionKind::Choice => "EnumSandboxOption",
		OptionKind::Whole => "IntegerSandboxOption",
		OptionKind::Decimal => "DoubleSandboxOption",
		OptionKind::Text => "StringSandboxOption",
	}
}

/// The class of the server option object of this kind (a choice is a whole number there).
pub fn server_option_class(kind: OptionKind) -> &'static str {
	match kind {
		OptionKind::Boolean => "BooleanServerOption",
		OptionKind::Choice | OptionKind::Whole => "IntegerServerOption",
		OptionKind::Decimal => "DoubleServerOption",
		OptionKind::Text => "StringServerOption",
	}
}

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	let mut classes = vec![option_set(host, Set::Sandbox), option_set(host, Set::Server)];
	for kind in ALL_KINDS {
		classes.push(option_class(host, Set::Sandbox, kind));
		if kind != OptionKind::Choice {
			classes.push(option_class(host, Set::Server, kind));
		}
	}
	classes
}

const ALL_KINDS: [OptionKind; 5] = [
	OptionKind::Boolean,
	OptionKind::Choice,
	OptionKind::Whole,
	OptionKind::Decimal,
	OptionKind::Text,
];

fn option_set(
	host: &Rc<Host>,
	set: Set,
) -> ClassDef {
	let (name, long_name) = match set {
		Set::Sandbox => ("SandboxOptions", "zombie.SandboxOptions"),
		Set::Server => ("ServerOptions", "zombie.network.ServerOptions"),
	};
	let sets = ClassBuilder::new(host, name, long_name).method(
		"getOptionByName",
		&[ParamType::Text],
		"Object",
		move |c| {
			let name = c.text(0)?;
			let at = with_set(c, set, |options| options.find(name));
			let target = at.map(|at| match set {
				Set::Sandbox => Target::SandboxOption(at as u32),
				Set::Server => Target::ServerOption(at as u32),
			});
			super::super::builder::object_or_nil(c.host, target)
		},
	);
	match set {
		Set::Sandbox => start_settings(sets).build(),
		Set::Server => sets.build(),
	}
}

/// K1: `applySettings` puts the start options (the start fields and the day length) into the game clock. The date and
/// the time of day follow at the clock's `init`.
fn start_settings(b: ClassBuilder) -> ClassBuilder {
	b.method("applySettings", &[], "void", |c| {
		let options = c.host.options();
		c.host.world_mut()?.clock_mut().apply_start_options(&*options);
		Ok(Return::Void)
	})
}

/// The option the call was made on.
fn this_option(c: &Ctx<'_, '_>) -> Result<(Set, usize), Exception> {
	match c.this()? {
		Target::SandboxOption(at) => Ok((Set::Sandbox, at as usize)),
		Target::ServerOption(at) => Ok((Set::Server, at as usize)),
		_ => Err(fail("not an option")),
	}
}

fn option_class(
	host: &Rc<Host>,
	set: Set,
	kind: OptionKind,
) -> ClassDef {
	let name = match set {
		Set::Sandbox => sandbox_option_class(kind),
		Set::Server => server_option_class(kind),
	};
	let long_name = match set {
		Set::Sandbox => format!("zombie.SandboxOptions${name}"),
		Set::Server => format!("zombie.network.ServerOptions${name}"),
	};
	let value_type = match kind {
		OptionKind::Boolean => ParamType::Boolean,
		OptionKind::Choice | OptionKind::Whole => ParamType::Int,
		OptionKind::Decimal => ParamType::Double,
		OptionKind::Text => ParamType::Text,
	};
	ClassBuilder::new(host, name, &long_name)
		.method("getName", &[], "String", |c| {
			let (set, at) = this_option(c)?;
			Ok(Return::Text(with_set(c, set, |s| s.spec(at).name.clone())))
		})
		.method("getValue", &[], "Object", move |c| {
			let (set, at) = this_option(c)?;
			Ok(value_return(with_set(c, set, |s| s.value(at).clone()), kind))
		})
		.method("getDefaultValue", &[], "Object", move |c| {
			let (set, at) = this_option(c)?;
			Ok(value_return(with_set(c, set, |s| s.spec(at).default.clone()), kind))
		})
		.method("setValue", &[value_type], "void", move |c| {
			let (set, at) = this_option(c)?;
			let value = written_value(c, kind)?;
			match set {
				Set::Sandbox => c.host.options_mut().sandbox.set_value(at, value),
				Set::Server => c.host.options_mut().server.set_value(at, value),
			}
			rebuild_rule_options(c.host)?;
			Ok(Return::Void)
		})
		.build()
}

fn with_set<T>(
	c: &Ctx<'_, '_>,
	set: Set,
	read: impl Fn(&OptionSet) -> T,
) -> T {
	let options = c.host.options();
	match set {
		Set::Sandbox => read(&options.sandbox),
		Set::Server => read(&options.server),
	}
}

/// The value a script wrote, as the option stores it.
fn written_value(
	c: &Ctx<'_, '_>,
	kind: OptionKind,
) -> Result<OptionValue, Exception> {
	Ok(match kind {
		OptionKind::Boolean => OptionValue::Flag(c.bool(0)),
		OptionKind::Choice | OptionKind::Whole => OptionValue::Number(c.int(0) as f64),
		OptionKind::Decimal => OptionValue::Number(c.float(0)),
		OptionKind::Text => OptionValue::Text(c.text(0)?.to_owned()),
	})
}

fn value_return(
	value: OptionValue,
	kind: OptionKind,
) -> Return {
	match (value, kind) {
		(OptionValue::Flag(flag), _) => Return::Bool(flag),
		(OptionValue::Number(n), OptionKind::Decimal) => Return::Double(n),
		(OptionValue::Number(n), _) => Return::Int(n as i64),
		(OptionValue::Text(text), _) => Return::Text(text),
	}
}

/// Makes the rules read the option values as they are now.
fn rebuild_rule_options(host: &Host) -> Result<(), Exception> {
	let options = SimOptions::from_source(&*host.options());
	*host.world_mut()?.options_mut() = options;
	Ok(())
}
