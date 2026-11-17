//! The Lua class `zombie.debug.DebugOptions`: the registry of the debug options (spec/ui/debug-mode.md DB30 to DB34). It is one object; its options are
//! objects of `BooleanDebugOption` whose raw name is the place in the registry. The file `debug-options.ini` is in the cache folder.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::debug_state::INI_FILE;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT, TEXT};

pub const LONG_NAME: &str = "zombie.debug.DebugOptions";
const CLASS_NAME: &str = "DebugOptions";
/// What `getName` answers.
const REGISTRY_NAME: &str = "DebugOptions";
/// The class of the option objects.
const OPTION_CLASS: &str = "BooleanDebugOption";
/// The three options that slow the game down, each by its factor, and stacked by multiplication (DB35).
const SLOW_MOTION: [(&str, f32); 3] = [
	("GameTime.Speed.Half", 0.5),
	("GameTime.Speed.Quarter", 0.25),
	("GameTime.Speed.Eighth", 0.125),
];

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The cache folder's file of the stored values, when the client has a cache folder.
fn ini_path(state: &ClientState) -> Option<std::path::PathBuf> {
	state.cache_dir.borrow().as_ref().map(|folder| folder.join(INI_FILE))
}

fn save(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	if let Some(path) = ini_path(c.state) {
		let text = c.state.debug.options.borrow().ini_text();
		let _ = std::fs::write(path, text);
	}
	nothing()
}

fn load(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let text =
		ini_path(c.state).and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
	c.state.debug.options.borrow_mut().load_ini(&text);
	nothing()
}

fn slow_motion(state: &ClientState) -> f32 {
	let options = state.debug.options.borrow();
	SLOW_MOTION
		.iter()
		.filter(|(name, _)| options.get_boolean(name))
		.map(|(_, factor)| factor)
		.product()
}

pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getOptionCount", &[], "int", |c| {
			Ok(Return::Int(c.state.debug.options.borrow().count() as i64))
		})
		// an index out of range gives no value at all (DB32)
		.method("getOptionByIndex", &[INT], "BooleanDebugOption", |c| {
			let place = usize::try_from(c.int(0)).ok();
			let known =
				place.filter(|place| c.state.debug.options.borrow().option(*place).is_some());
			Ok(known.map_or(Return::Void, |place| object(OPTION_CLASS, place as u64)))
		})
		.method("getOptionByName", &[TEXT], "BooleanDebugOption", |c| {
			let place = c.state.debug.options.borrow().place_of(c.text(0).unwrap_or_default());
			Ok(place.map_or(Return::Null, |place| object(OPTION_CLASS, place as u64)))
		})
		.method("getBoolean", &[TEXT], "boolean", |c| {
			Ok(Return::Bool(
				c.state.debug.options.borrow().get_boolean(c.text(0).unwrap_or_default()),
			))
		})
		.method("setBoolean", &[TEXT, BOOLEAN], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			let place = c.state.debug.options.borrow_mut().set_boolean(&name, c.bool(1));
			if let Some(place) = place {
				// pzr:dev D1063 the change callback is called with the new value; the stock's argument is not measured
				if let Some(pz_lua::Value::Function(callback)) =
					c.state.debug.change_callbacks.borrow().get(&place).cloned()
				{
					let _ = callback.call(&[pz_lua::Value::Bool(c.bool(1))]);
				}
			}
			nothing()
		})
		.method("save", &[], "void", save)
		.method("load", &[], "void", load)
		.method("getName", &[], "String", |_| Ok(Return::Text(REGISTRY_NAME.to_owned())))
		// pzr:dev D1062 the multiplier is a number; the stock's answer prints as a userdata
		.method("getSlowMotionMultiplier", &[], "float", |c| {
			Ok(Return::Float(slow_motion(c.state)))
		})
		.build()
}
