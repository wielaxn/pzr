//! The plain option accessors of `Core` (spec/ui/options.md O3, O5): a getter answers the value of its option in the type the Lua class
//! declares, a setter changes the option for good, and a value the option refuses is logged and changes nothing (rejected, not clamped).
//! No setter writes the file; only `saveOptions` does (O5).

use pz_data::text_number::double_text;
use pz_data_options::client::{ClientKind, ClientOptions};
use pz_lua::{Exception, ParamType, Return, Value};

use super::ClientState;
use super::option_accessors::PLAIN_ACCESSORS;
use super::state_class::{Cx, StateClass, nothing};
use crate::support::params::{BOOLEAN, DOUBLE, FLOAT, INT, TEXT};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// The accessors whose Lua type is a 32-bit float; the other accessors of a decimal option are doubles.
const FLOAT_ACCESSORS: [&str; 8] = [
	"getOptionChatFadeTime",
	"setOptionChatFadeTime",
	"getOptionMaxChatOpaque",
	"setOptionMaxChatOpaque",
	"getOptionMinChatOpaque",
	"setOptionMinChatOpaque",
	"getOptionPrecipitationSpeedMultiplier",
	"setOptionPrecipitationSpeedMultiplier",
];

/// The options whose change tells the Lua through an event, with the event (O3): the argument is the new value.
const CHANGE_EVENTS: [(&str, &str); 2] = [
	("controllerButtonStyle", "OptionControllerButtonStyleChanged"),
	("gamepadBindingPreset", "OptionGamepadBindingPresetChanged"),
];

/// The labels of the controller button styles 1 to 3, as the file names of the install's controller icons spell them (`media/ui/controller/XBOX_*.png`,
/// `PS4_*`, `STEAMDECK_*`); the specs name the codes but not the label text (spec/QUESTIONS.md ui.core.buttonstyle.001).
pub const BUTTON_STYLE_LABELS: [&str; 3] = ["XBOX", "PS4", "STEAMDECK"];

/// Adds every plain getter and setter of the spec's table to `Core`.
pub fn with_option_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let defs = ClientOptions::new();
	PLAIN_ACCESSORS.iter().fold(class, |class, accessors| {
		let Some(def) = defs.defs().iter().find(|def| def.name == accessors.key) else {
			return class;
		};
		let class = accessors
			.getters
			.iter()
			.fold(class, |class, name| add_getter(class, name, accessors.key, &def.kind));
		accessors
			.setters
			.iter()
			.fold(class, |class, name| add_setter(class, name, accessors.key, &def.kind))
	})
}

fn add_getter(
	class: StateClass<ClientState>,
	name: &'static str,
	key: &'static str,
	kind: &ClientKind,
) -> StateClass<ClientState> {
	let float = FLOAT_ACCESSORS.contains(&name);
	match kind {
		ClientKind::Boolean => class.method(name, &[], "boolean", move |c| {
			Ok(Return::Bool(c.state.options.borrow().flag(key)))
		}),
		ClientKind::Integer {
			..
		} => class.method(name, &[], "int", move |c| {
			Ok(Return::Int(c.state.options.borrow().whole(key)))
		}),
		ClientKind::Double {
			..
		} if float => class.method(name, &[], "float", move |c| {
			Ok(Return::Float(c.state.options.borrow().decimal(key) as f32))
		}),
		ClientKind::Double {
			..
		} => class.method(name, &[], "double", move |c| {
			Ok(Return::Double(c.state.options.borrow().decimal(key)))
		}),
		ClientKind::Text {
			..
		}
		| ClientKind::ZoomLevels => class.method(name, &[], "String", move |c| {
			Ok(Return::Text(c.state.options.borrow().value(key).to_owned()))
		}),
		_ => class,
	}
}

fn add_setter(
	class: StateClass<ClientState>,
	name: &'static str,
	key: &'static str,
	kind: &ClientKind,
) -> StateClass<ClientState> {
	let float = FLOAT_ACCESSORS.contains(&name);
	match kind {
		ClientKind::Boolean => class.method(name, &[BOOLEAN], "void", move |c| {
			change_option(c, key, &c.bool(0).to_string())
		}),
		ClientKind::Integer {
			..
		} => class
			.method(name, &[INT], "void", move |c| change_option(c, key, &c.int(0).to_string())),
		ClientKind::Double {
			..
		} => class.method(name, &[decimal_parameter(float)], "void", move |c| {
			change_option(c, key, &double_text(c.float(0)))
		}),
		ClientKind::Text {
			..
		}
		| ClientKind::ZoomLevels => class.method(name, &[TEXT], "void", move |c| {
			change_option(c, key, c.text(0).unwrap_or_default())
		}),
		_ => class,
	}
}

fn decimal_parameter(float: bool) -> ParamType {
	if float {
		FLOAT
	} else {
		DOUBLE
	}
}

/// Changes an option from a Lua call: the change is kept in memory (O5), a refusal is logged, and an option that has an event fires it when its
/// value changed (O3).
pub fn change_option(
	c: &Context<'_, '_>,
	key: &str,
	text: &str,
) -> Result<Return, Exception> {
	let changed = c.state.options.borrow_mut().change(key, text);
	match changed {
		Err(line) => c.state.log_line(line),
		Ok(was_changed) => {
			if was_changed {
				follow_change(c, key);
				announce_change(c, key);
			}
			let value = c.state.options.borrow().value(key).to_owned();
			c.state.tell_option_followers(key, &value);
		}
	}
	nothing()
}

/// What a changed option does at once besides holding its value: the language the text tables follow (the tables themselves are read again by
/// `Translator.loadFiles`, spec/ui/translations.md L6).
fn follow_change(
	c: &Context<'_, '_>,
	key: &str,
) {
	if key == "language" {
		let language = c.state.options.borrow().value(key).to_owned();
		c.state.texts.borrow_mut().set_option(&language);
	}
}

/// Fires the event of an option that has one.
fn announce_change(
	c: &Context<'_, '_>,
	key: &str,
) {
	let Some((_, event)) = CHANGE_EVENTS.iter().find(|(name, _)| *name == key) else {
		return;
	};
	let argument = match key {
		"controllerButtonStyle" => button_style_label(c.state.options.borrow().whole(key)),
		_ => c.state.options.borrow().value(key).to_owned(),
	};
	if let Ok(Value::Function(trigger)) = c.lua().globals().get_str("triggerEvent") {
		// an error in a listener is the event registry's to report; the setter goes on
		let _ = trigger.call(&[Value::text(event), Value::text(&argument)]);
	}
}

/// The label of a button style code (1 to 3); empty outside.
pub fn button_style_label(style: i64) -> String {
	let at = usize::try_from(style - 1).ok();
	at.and_then(|at| BUTTON_STYLE_LABELS.get(at)).copied().unwrap_or_default().to_owned()
}
