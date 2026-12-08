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
use crate::support::character_pane_members::character_pane_members;
use crate::support::contextual_action_members::contextual_action_members;
use crate::support::host::{Host, fail};
use pz_actors::body_health::body_state::BodyHealth;
use crate::support::params::{INT, class, nothing};
use crate::support::target::Target;
use crate::support::timed_actions::lifecycle::update_character;
use crate::support::world_calls::WorldCalls;

pub const LONG_NAME: &str = "zombie.characters.IsoPlayer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "IsoPlayer", LONG_NAME).parent("IsoGameCharacter");
	character_pane_members(contextual_action_members(b))
		.constructor(&[class("IsoCell"), class("SurvivorDesc"), INT, INT, INT], create_player)
		.describe(|_, target| match target {
			Target::Player(character) => {
				format!("IsoPlayer{{  Name:null,  ID:{} }}", character.id())
			}
			_ => String::new(),
		})
		.method("update", &[], "void", |c| {
			let handle = player(c)?;
			c.host.world_mut()?.update_one(handle).map_err(fail)?;
			let multiplier = c.host.world()?.raw_multiplier() as f32;
			update_character(c.host, handle, multiplier)?;
			nothing()
		})
		.static_fn("allPlayersDead", &[], "boolean", |c| {
			let Some(character) = c.host.client().local_player.get() else {
				return Ok(Return::Bool(true));
			};
			let body = c.host.world()?.part::<BodyHealth>(character).unwrap_or_default();
			Ok(Return::Bool(body.death.dead))
		})
		.method("getIndex", &[], "int", |c| Ok(Return::Int(local_number(c)?)))
		.method("getPlayerNum", &[], "int", |c| Ok(Return::Int(local_number(c)?)))
		.method("isLocalPlayer", &[], "boolean", |c| {
			Ok(Return::Bool(c.host.client().local_player.get() == Some(player(c)?)))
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

/// The number the local player holds (0 in a single-player game), or -1 for a character that is not a local player.
fn local_number(c: &Ctx<'_, '_>) -> Result<i64, Exception> {
	let is_local = c.host.client().local_player.get() == Some(player(c)?);
	Ok(if is_local {
		LOCAL_PLAYER_NUMBER
	} else {
		NOT_A_LOCAL_PLAYER
	})
}

const LOCAL_PLAYER_NUMBER: i64 = 0;
const NOT_A_LOCAL_PLAYER: i64 = -1;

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
