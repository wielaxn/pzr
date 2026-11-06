//! `CombatConfig`: the live combat numbers a script can read and retune (spec movement-combat C1).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use super::super::builder::ClassBuilder;
use super::super::host::Host;

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	let key = || ParamType::Class("CombatConfigKey".to_owned());
	vec![
		ClassBuilder::new(host, "CombatConfig", "zombie.combat.CombatConfig")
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
			.build(),
	]
}

fn combat_key(
	c: &super::super::builder::Ctx<'_, '_>,
) -> Result<pz_actors::combat::CombatKey, pz_lua::Exception> {
	c.enum_value_arg(0)?
		.combat_key()
		.ok_or_else(|| super::super::host::fail("not a CombatConfigKey"))
}
