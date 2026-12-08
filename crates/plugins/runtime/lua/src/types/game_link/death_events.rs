//! The Lua events of the local player's wounds and death, and the death call that makes its body (spec player-danger DG11, DG14; player-death
//! PE3 to PE7).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_health::general_losses::DamageEvent;
use pz_actors::death::reanimation::{Infection, reanimation_time_of_body};
use pz_actors::ecs::calls::death::make_player_body;
use pz_actors::extra_stats::{ExtraStat, ExtraStats};
use pz_actors::placement::Position;
use pz_actors::{PlayerBodies, PlayerBodyFacts, SimOptions};
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_lua::Value;
use pz_lua_classes::support::experience_events::object_of;
use pz_lua_classes::support::target::{Square, Target};
use pz_stages::WorldSeedNumber;

use super::LinkParts;
use crate::ecs::lua_thread::trigger;
use crate::ecs::resources::lua_events::LuaEventErrors;

const ON_CHARACTER_DEATH: &str = "OnCharacterDeath";
const ON_PLAYER_DEATH: &str = "OnPlayerDeath";
const ON_PLAYER_GET_DAMAGE: &str = "OnPlayerGetDamage";
const ON_DEAD_BODY_SPAWN: &str = "OnDeadBodySpawn";
/// The stream of the draws of a death call, so that they do not equal another system's draws.
const DEATH_STREAM_SALT: u64 = 0xDEAD_B0D1;

impl LinkParts {
	fn local_player_value(
		&self,
		character: Entity,
	) -> Option<&Value> {
		if self.client.local_player.get() != Some(character) {
			return None;
		}
		self.player.as_ref()
	}

	/// PE3 (3), (7): the kill call of the local player: `OnCharacterDeath`, then the hands are emptied onto the floor, then `OnPlayerDeath`.
	pub(crate) fn fire_killed(
		&self,
		character: Entity,
		errors: &mut LuaEventErrors,
	) {
		let Some(player) = self.local_player_value(character) else {
			return;
		};
		let arguments = [player.clone()];
		errors.record_firing(ON_CHARACTER_DEATH, trigger(ON_CHARACTER_DEATH, &arguments));
		self.drop_hand_items(character);
		errors.record_firing(ON_PLAYER_DEATH, trigger(ON_PLAYER_DEATH, &arguments));
	}

	/// DG11: `OnPlayerGetDamage(player, cause, amount)` for what the local player's body lost in an update.
	pub(crate) fn fire_damage(
		&self,
		character: Entity,
		loss: DamageEvent,
		errors: &mut LuaEventErrors,
	) {
		let Some(player) = self.local_player_value(character) else {
			return;
		};
		let arguments =
			[player.clone(), Value::text(loss.cause.text()), Value::Number(loss.points)];
		errors.record_firing(ON_PLAYER_GET_DAMAGE, trigger(ON_PLAYER_GET_DAMAGE, &arguments));
	}

	/// PE5, PE6, PE7: the death call of a dead character that lies on the floor: its body is made once, with the whole inventory and the
	/// reanimation time the options give; `OnDeadBodySpawn` fires with it.
	pub(crate) fn run_death_call(
		&self,
		character: Entity,
		errors: &mut LuaEventErrors,
	) {
		let Some(body) = self.make_body(character) else {
			return;
		};
		let Ok(value) = object_of(&self.host, &self.lua, Target::DeadBody(body)) else {
			return;
		};
		errors.record_firing(ON_DEAD_BODY_SPAWN, trigger(ON_DEAD_BODY_SPAWN, &[value]));
	}

	fn make_body(
		&self,
		character: Entity,
	) -> Option<pz_items::inventory::BodyId> {
		let mut world = self.host.world_mut().ok()?;
		let due = world.part::<BodyHealth>(character).ok()?.death.body_is_due();
		if !due {
			return None;
		}
		let inventory = world.part::<pz_actors::Inventory>(character).ok()?;
		let at = world.part::<Position>(character).ok()?;
		let extra = world.part::<ExtraStats>(character).ok()?;
		let danger = world.runner.resources.read::<SimOptions>()?.danger;
		let seed = world.runner.resources.read::<WorldSeedNumber>().map_or(0, |seed| seed.0);
		let age = world
			.runner
			.resources
			.read::<pz_climate::WorldClock>()
			.map_or(0.0, |clock| clock.age_hours());
		let mut rng = WorldRng::for_stream(seed ^ DEATH_STREAM_SALT, character.to_bits().get());
		let infection = Infection {
			zombie_infection: extra.get(ExtraStat::ZombieInfection),
			fake_infection: false,
		};
		let reanimate =
			reanimation_time_of_body(danger.transmission, infection, danger.reanimate, &mut rng);
		let female = self.client.survivor.borrow().female;
		let body = make_player_body(&mut world.items_mut(), inventory, at, female);
		world.runner.resources.write::<PlayerBodies>()?.record(
			body.id,
			PlayerBodyFacts {
				death_time_hours: age,
				reanimate_time_hours: reanimate,
			},
		);
		world
			.change_part(character, |health: &mut BodyHealth| health.death.death_done = true)
			.ok()?;
		let (x, y, z) = at.square();
		self.host.container_places().record(
			body.container,
			Some(Target::DeadBody(body.id)),
			Some(Square {
				x,
				y,
				z,
			}),
		);
		Some(body.id)
	}
}
