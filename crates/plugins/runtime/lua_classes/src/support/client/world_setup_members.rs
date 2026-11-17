//! The members of `IsoWorld` the new-game screens fill in before a game starts (spec/ui/boot-and-flow.md B10, spec/sim/player-creation.md): the game mode, the
//! world's name, the map, the sandbox preset, the survivor description with its traits, and the start place.

use pz_lua::{ParamType, Return, Value};

use super::world_setup::WorldSetup;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::params::{INT, TEXT, class as class_param};

/// Adds the members to `IsoWorld`.
pub fn with_world_setup_members(class: ClassBuilder) -> ClassBuilder {
	let class = with_text_members(class);
	let class = with_position_members(class);
	with_description_members(class)
}

fn setup_of<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&mut WorldSetup) -> R,
) -> R {
	read(&mut c.host.client().setup.borrow_mut())
}

/// What `tostring` gives for argument `index`: the name of a game mode object.
fn printed_argument(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<String, pz_lua::Exception> {
	let refuse = || pz_lua::Exception("the argument is not a game mode".to_string());
	let value = c.value_arg(index).ok_or_else(refuse)?;
	let Ok(Value::Function(tostring)) = c.lua().globals().get_str("tostring") else {
		return Err(refuse());
	};
	let printed = tostring.call(&[value]).map_err(|why| pz_lua::Exception(why.to_string()))?;
	printed.first().and_then(Value::as_text).ok_or_else(refuse)
}

/// The game mode object of a mode name.
pub fn game_mode_value(
	lua: &pz_lua::Lua,
	name: &str,
) -> Result<Return, pz_lua::Exception> {
	let value =
		lua.java_enum_value("GameMode", name).map_err(|why| pz_lua::Exception(why.to_string()))?;
	Ok(Return::Value(value))
}

fn text_or_nil(text: Option<String>) -> Return {
	text.map_or(Return::Null, Return::Text)
}

fn with_text_members(class: ClassBuilder) -> ClassBuilder {
	class
		.method("setGameMode", &[TEXT], "void", |c| {
			let mode = c.text(0)?.to_owned();
			setup_of(c, |setup| setup.game_mode = Some(mode));
			Ok(Return::Void)
		})
		.method("setGameMode", &[class_param("GameMode")], "void", |c| {
			let mode = printed_argument(c, 0)?;
			setup_of(c, |setup| setup.game_mode = Some(mode));
			Ok(Return::Void)
		})
		.method("getGameMode", &[], "GameMode", |c| {
			let mode = setup_of(c, |setup| setup.game_mode_text().to_owned());
			game_mode_value(c.lua(), &mode)
		})
		.method("setWorld", &[TEXT], "void", |c| {
			let name = c.text(0)?.to_owned();
			setup_of(c, |setup| setup.world_name = Some(name));
			Ok(Return::Void)
		})
		.method("getWorld", &[], "String", |c| {
			Ok(Return::Text(setup_of(c, |s| s.world_name.clone().unwrap_or_default())))
		})
		.method("setMap", &[TEXT], "void", |c| {
			let map = c.text(0)?.to_owned();
			setup_of(c, |setup| setup.map = Some(map));
			Ok(Return::Void)
		})
		.method("getMap", &[], "String", |c| {
			Ok(Return::Text(setup_of(c, |s| s.map_setting().to_owned())))
		})
		.method("setPreset", &[TEXT], "void", |c| {
			let preset = c.text(0)?.to_owned();
			setup_of(c, |setup| setup.preset = Some(preset));
			Ok(Return::Void)
		})
		.method("getPreset", &[], "String", |c| Ok(text_or_nil(setup_of(c, |s| s.preset.clone()))))
		.method("setSpawnRegion", &[TEXT], "void", |c| {
			let region = c.text(0)?.to_owned();
			setup_of(c, |setup| setup.spawn_region = Some(region));
			Ok(Return::Void)
		})
		.method("getSpawnRegion", &[], "String", |c| {
			Ok(text_or_nil(setup_of(c, |s| s.spawn_region.clone())))
		})
}

/// The start place: three whole numbers, and the cell of the spawn.
fn with_position_members(class: ClassBuilder) -> ClassBuilder {
	let mut class = class;
	for (axis, name) in ["X", "Y", "Z"].into_iter().enumerate() {
		class = class
			.method(&format!("setLuaPos{name}"), &[INT], "void", move |c| {
				let value = c.float32(0);
				setup_of(c, |setup| setup.position[axis] = value);
				Ok(Return::Void)
			})
			.method(&format!("getLuaPos{name}"), &[], "int", move |c| {
				Ok(Return::Int(setup_of(c, |setup| setup.position[axis]) as i64))
			});
	}
	for (axis, name) in ["X", "Y"].into_iter().enumerate() {
		class = class
			.method(&format!("setLuaSpawnCell{name}"), &[INT], "void", move |c| {
				let value = c.int32(0);
				setup_of(c, |setup| setup.spawn_cell[axis] = value);
				Ok(Return::Void)
			})
			.method(&format!("getLuaSpawnCell{name}"), &[], "int", move |c| {
				Ok(Return::Int(i64::from(setup_of(c, |setup| setup.spawn_cell[axis]))))
			});
	}
	class
}

/// The survivor description and the chosen traits, kept as the Lua objects they were given as.
fn with_description_members(class: ClassBuilder) -> ClassBuilder {
	class
		.method("setLuaPlayerDesc", &[ParamType::Object], "void", |c| {
			let description = c.value_arg(0);
			setup_of(c, |setup| setup.player_description = description);
			Ok(Return::Void)
		})
		.method("getLuaPlayerDesc", &[], "SurvivorDesc", |c| {
			Ok(setup_of(c, |s| s.player_description.clone()).map_or(Return::Null, Return::Value))
		})
		.method("addLuaTrait", &[ParamType::Object], "void", |c| {
			if let Some(value) = c.value_arg(0) {
				setup_of(c, |setup| setup.traits.push(value));
			}
			Ok(Return::Void)
		})
		.method("getLuaTraits", &[], "List", |c| {
			let traits: Vec<Value> = setup_of(c, |setup| setup.traits.clone());
			Ok(c.host.client().lists.make("ArrayList", traits))
		})
}
