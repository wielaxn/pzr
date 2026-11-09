//! The Lua class `zombie.combat.CombatConfig`.
//!
//! `CombatConfig`: the live combat numbers a script can read and retune (spec movement-combat C1).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.combat.CombatConfig";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let key = || ParamType::Class("CombatConfigKey".to_owned());
	ClassBuilder::new(host, "CombatConfig", LONG_NAME)
		.method("get", &[key()], "float", |c| {
			let key = combat_key(c)?;
			let world = c.host.world()?;
			Ok(Return::Float(world.combat_config().get(key) as f32))
		})
		.method("set", &[key(), ParamType::Float], "void", |c| {
			let key = combat_key(c)?;
			c.host.world_mut()?.combat_config_mut().set(key, c.float(1));
			Ok(Return::Void)
		})
		.build()
}

fn combat_key(
	c: &crate::support::builder::Ctx<'_, '_>
) -> Result<pz_actors::combat::CombatKey, pz_lua::Exception> {
	c.enum_value_arg(0)?
		.combat_key()
		.ok_or_else(|| crate::support::host::fail("not a CombatConfigKey"))
}
