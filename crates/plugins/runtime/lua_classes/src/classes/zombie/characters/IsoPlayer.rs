//! The Lua class `zombie.characters.IsoPlayer`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_actors::CharacterSpec;
use pz_actors::ecs::calls::combat::AttackTarget;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::player;
use crate::support::host::{Host, fail};
use crate::support::params::{INT, class, nothing};
use crate::support::target::Target;
use crate::support::world_calls::WorldCalls;

pub const LONG_NAME: &str = "zombie.characters.IsoPlayer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoPlayer", LONG_NAME)
		.parent("IsoGameCharacter")
		.constructor(&[class("IsoCell"), class("SurvivorDesc"), INT, INT, INT], create_player)
		.method("update", &[], "void", |c| {
			let handle = player(c)?;
			c.host.world_mut()?.update_one(handle).map_err(fail)?;
			nothing()
		})
		.method("getWeaponLevel", &[], "int", |c| {
			let world = c.host.world()?;
			let level = world.weapon_level(player(c)?).map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.method("calculateCritChance", &[class("IsoGameCharacter")], "int", |c| {
			let attacker = player(c)?;
			let distance = distance_between(c.host, c.this()?, c.character_arg(0)?);
			let world = c.host.world()?;
			let target = AttackTarget {
				distance_tiles: distance as f32,
			};
			let chance = world.critical_chance(attacker, target).map_err(fail)?;
			Ok(Return::Int(i64::from(chance)))
		})
		.build()
}

/// `IsoPlayer.new(cell, descriptor, x, y, z)`: a new character standing on that square, in a room when the square is.
fn create_player(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let (x, y, z) = (c.int32(2), c.int32(3), c.int32(4));
	let spec = CharacterSpec {
		in_room: c.host.cell().is_in_room(x, y),
		..CharacterSpec::default()
	};
	let mut world = c.host.world_mut()?;
	let handle = world.spawn_character(spec);
	let target = Target::Player(handle);
	c.host.set_position(target, [f64::from(x), f64::from(y), f64::from(z)]);
	Ok(c.host.object(&world, target))
}

fn distance_between(
	host: &Host,
	from: Target,
	to: Target,
) -> f64 {
	let (a, b) = (host.position(from), host.position(to));
	(a[0] - b[0]).hypot(a[1] - b[1])
}
