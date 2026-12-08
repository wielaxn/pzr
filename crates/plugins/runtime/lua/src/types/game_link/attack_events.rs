//! The Lua events of the local player's attack: the swing, each hit and what came of it (spec player-combat PA16, PA25; weapon-melee WM4, WM16, WM18, WM19).

use pz_actors::combat::hit_on_zombie::ZombieHitPart;
use pz_actors::perks::Perk;
use pz_actors::{AttackReport, StopCall, StruckObject, ZombieClothes};
use pz_entities::hecs::Entity;
use pz_items::environment::EmptySuffix;
use pz_items::inventory::{Hand, ItemId};
use pz_items::weapon::WeaponScript;
use pz_lua::Value;
use pz_lua_classes::support::client::flow_requests::NORMAL_SPEED;
use pz_lua_classes::support::enums::{EnumClass, EnumValue};
use pz_lua_classes::support::experience_events::{EventCall, add_experience, object_of};
use pz_lua_classes::support::map_object_value::map_object_value;
use pz_world::SquarePos;
use pz_lua_classes::support::target::Target;
use pz_lua_classes::support::timed_actions::lifecycle::stop_call;

use super::LinkParts;
use crate::ecs::lua_thread::trigger;
use crate::ecs::resources::lua_events::LuaEventErrors;

const ON_WEAPON_SWING: &str = "OnWeaponSwing";
const ON_WEAPON_SWING_HIT_POINT: &str = "OnWeaponSwingHitPoint";
const ON_ATTACK_FINISHED: &str = "OnPlayerAttackFinished";
const ON_HIT_ZOMBIE: &str = "OnHitZombie";
const ON_WEAPON_HIT_CHARACTER: &str = "OnWeaponHitCharacter";
const ON_PLAYER_GET_DAMAGE: &str = "OnPlayerGetDamage";
const ON_ZOMBIE_DEAD: &str = "OnZombieDead";
const ON_WEAPON_HIT_XP: &str = "OnWeaponHitXp";
const ON_WEAPON_HIT_THUMPABLE: &str = "OnWeaponHitThumpable";
const ON_WEAPON_HIT_TREE: &str = "OnWeaponHitTree";

/// The damage kind `OnPlayerGetDamage` names for a weapon hit.
const WEAPON_HIT: &str = "WEAPONHIT";
/// spec: weapon.melee.xp.002: the count `OnWeaponHitXp` carries for a melee hit, whatever the number of targets.
const MELEE_HIT_COUNT: f64 = 1.0;
/// spec: weapon.melee.xp.002: the Strength experience a hit that leaves its target alive trains.
const SURVIVOR_STRENGTH: f32 = 2.0;
/// The item the events of a shove or a stomp carry as the weapon.
const BARE_HANDS: &str = "Base.BareHands";

/// A message for the console of the client: what went wrong before an event could fire.
type Failure = String;

impl LinkParts {
	/// The numbers of the bare-hands weapon of the item scripts, for the shoves and stomps of the simulation.
	pub(crate) fn bare_hands_script(&self) -> Option<WeaponScript> {
		let world = self.host.world().ok()?;
		world.item_data().ok()?.weapon_script(BARE_HANDS)
	}

	/// One report of the player's attack: the events it stands for fire, and what the handlers raised is recorded in `errors`.
	pub(crate) fn fire_attack_report(
		&self,
		report: AttackReport,
		errors: &mut LuaEventErrors,
	) {
		let fired = match report {
			AttackReport::Started {
				player,
				bare_hands,
			} => self.begin_attack(player, bare_hands, errors),
			AttackReport::HitPoint {
				player,
				hit_count,
				bare_hands,
			} => {
				self.client.last_hit_counts.borrow_mut().insert(player, hit_count as i64);
				self.fire_weapon_event(player, bare_hands, ON_WEAPON_SWING_HIT_POINT, errors)
			}
			AttackReport::ZombieHit {
				player,
				zombie,
				part,
				bare_hands,
			} => self.fire_zombie_hit(player, zombie, part, bare_hands, errors),
			AttackReport::CharacterHit {
				player,
				target,
				damage,
				bare_hands,
			} => self.fire_character_hit(player, target, damage, bare_hands, errors),
			AttackReport::Struck {
				player,
				target,
				damage_number,
				killed,
				trains_strength,
				experience,
				maintenance,
				bare_hands,
			} => {
				let after = HitAfter {
					player,
					target,
					damage_number,
					bare_hands,
					killed,
					trains_strength,
					experience,
					maintenance,
				};
				self.fire_struck(&after, errors)
			}
			AttackReport::ObjectStruck {
				player,
				object,
			} => self.fire_object_struck(player, object, errors),
			AttackReport::TreesStruck {
				player,
			} => self.fire_weapon_event(player, false, ON_WEAPON_HIT_TREE, errors),
			AttackReport::Finished {
				player,
				bare_hands,
			} => self.fire_weapon_event(player, bare_hands, ON_ATTACK_FINISHED, errors),
		};
		if let Err(message) = fired {
			self.client.console.borrow_mut().push(message);
		}
	}

	/// The attack state began (weapon-melee WM4, weapon-equip WE13): every queued timed action is stopped, the game goes back to speed 1, and `OnWeaponSwing`
	/// fires with the player and the weapon of the attack.
	fn begin_attack(
		&self,
		player: Entity,
		bare_hands: bool,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		if let Err(error) = stop_call(&self.host, player, StopCall::Everything) {
			let message = format!("stopping the actions for an attack failed: {}", error.0);
			self.client.console.borrow_mut().push(message);
		}
		self.client.flow.set_current_speed(NORMAL_SPEED);
		self.fire_weapon_event(player, bare_hands, ON_WEAPON_SWING, errors)
	}

	/// Fires the attack event `name` with the player and the weapon of the attack (nothing for bare hands that hold no weapon).
	fn fire_weapon_event(
		&self,
		player: Entity,
		bare_hands: bool,
		name: &str,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		let Some(player_value) = &self.player else {
			return Ok(());
		};
		let mut arguments = vec![player_value.clone()];
		arguments.extend(self.weapon_value(player, bare_hands)?);
		errors.record_firing(name, trigger(name, &arguments));
		Ok(())
	}

	/// `OnWeaponHitThumpable(player, weapon, object)`, before the blow takes anything from the object (weapon-melee WM12). The object is the map's object the Lua
	/// reads from its square; a built object has no Lua object yet and the event carries nil.
	// pzr:dev D1589 a built object or a compost bin has no Lua object: `OnWeaponHitThumpable` names it as nil
	fn fire_object_struck(
		&self,
		player: Entity,
		object: StruckObject,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		let Some(player_value) = &self.player else {
			return Ok(());
		};
		let Some(weapon) = self.weapon_value(player, false)? else {
			return Ok(());
		};
		let arguments = [player_value.clone(), weapon, self.struck_object_value(object)?];
		errors.record_firing(ON_WEAPON_HIT_THUMPABLE, trigger(ON_WEAPON_HIT_THUMPABLE, &arguments));
		Ok(())
	}

	/// The Lua object of an object a swing struck.
	fn struck_object_value(
		&self,
		object: StruckObject,
	) -> Result<Value, Failure> {
		let StruckObject::Map {
			x,
			y,
			level,
			index,
		} = object
		else {
			return Ok(Value::Nil);
		};
		let square = SquarePos::new(x, y, level);
		let terrain = self.host.terrain().ok_or("there is no map")?;
		let kind = terrain
			.read()
			.square(square)
			.and_then(|found| found.object(index))
			.map(|found| found.kind())
			.ok_or("the struck object is gone")?;
		map_object_value(&self.lua, &self.host, square, index, kind).map_err(|error| error.to_string())
	}

	/// `OnHitZombie(zombie, player, part, weapon)`, before the hit does anything (weapon-melee WM18).
	fn fire_zombie_hit(
		&self,
		player: Entity,
		zombie: Entity,
		part: ZombieHitPart,
		bare_hands: bool,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		let Some(player_value) = &self.player else {
			return Ok(());
		};
		let Some(weapon) = self.weapon_value(player, bare_hands)? else {
			return Ok(());
		};
		let arguments = [
			self.character_value(zombie)?,
			player_value.clone(),
			self.body_part_value(part)?,
			weapon,
		];
		errors.record_firing(ON_HIT_ZOMBIE, trigger(ON_HIT_ZOMBIE, &arguments));
		Ok(())
	}

	/// `OnWeaponHitCharacter(player, target, weapon, damage)`, then `OnPlayerGetDamage(target, "WEAPONHIT", damage)` (weapon-melee WM18).
	fn fire_character_hit(
		&self,
		player: Entity,
		target: Entity,
		damage: f32,
		bare_hands: bool,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		let Some(player_value) = &self.player else {
			return Ok(());
		};
		let Some(weapon) = self.weapon_value(player, bare_hands)? else {
			return Ok(());
		};
		let target_value = self.character_value(target)?;
		let damage = Value::Number(f64::from(damage));
		let hit = [player_value.clone(), target_value.clone(), weapon, damage.clone()];
		errors.record_firing(ON_WEAPON_HIT_CHARACTER, trigger(ON_WEAPON_HIT_CHARACTER, &hit));
		let hurt = [target_value, Value::text(WEAPON_HIT), damage];
		errors.record_firing(ON_PLAYER_GET_DAMAGE, trigger(ON_PLAYER_GET_DAMAGE, &hurt));
		Ok(())
	}

	/// What the hit did (weapon-melee WM16, WM18, WM19; weapon-wear WW8): a kill fires `OnZombieDead`, a hit that left the target alive trains Strength, the
	/// hit fires `OnWeaponHitXp` when `experience` is set, and the weapon check's Maintenance experience comes last.
	fn fire_struck(
		&self,
		hit: &HitAfter,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		if hit.killed {
			self.fire_zombie_dead(hit.target, errors)?;
		} else if hit.trains_strength {
			self.award(hit.player, Perk::Strength, SURVIVOR_STRENGTH, errors)?;
		}
		if hit.experience {
			self.fire_hit_xp(hit, errors)?;
		}
		if let Some(amount) = hit.maintenance {
			self.award(hit.player, Perk::Maintenance, amount, errors)?;
		}
		Ok(())
	}

	/// `OnZombieDead(zombie)`: the zombie is still a zombie object and has the inventory of its body (weapon-melee WM18).
	// pzr:dev D1581 the inventory a zombie has when it dies holds the garments it was dressed in and nothing else: no items it carried (spawn-with items, pocket loot) and the garments are made fresh, with none of the holes or wear the zombie had
	fn fire_zombie_dead(
		&self,
		zombie: Entity,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		self.give_body_inventory(zombie)?;
		let arguments = [self.character_value(zombie)?];
		errors.record_firing(ON_ZOMBIE_DEAD, trigger(ON_ZOMBIE_DEAD, &arguments));
		Ok(())
	}

	/// `OnWeaponHitXp(player, weapon, target, damage, 1)` for one character a swing hit (weapon-melee WM16): `damage` is the damage number of the roll.
	/// The shipped experience code answers it.
	fn fire_hit_xp(
		&self,
		hit: &HitAfter,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		let Some(player_value) = &self.player else {
			return Ok(());
		};
		let Some(weapon) = self.weapon_value(hit.player, hit.bare_hands)? else {
			return Ok(());
		};
		let arguments = [
			player_value.clone(),
			weapon,
			self.character_value(hit.target)?,
			Value::Number(f64::from(hit.damage_number)),
			Value::Number(MELEE_HIT_COUNT),
		];
		errors.record_firing(ON_WEAPON_HIT_XP, trigger(ON_WEAPON_HIT_XP, &arguments));
		Ok(())
	}

	/// The engine's own experience award (the survivor's Strength): the addition of WM19 and the events it fires.
	fn award(
		&self,
		player: Entity,
		perk: Perk,
		amount: f32,
		errors: &mut LuaEventErrors,
	) -> Result<(), Failure> {
		let calls = add_experience(&self.host, &self.lua, player, perk, amount, true)
			.map_err(|error| format!("the experience award failed: {}", error.0))?;
		for EventCall {
			name,
			arguments,
		} in calls
		{
			errors.record_firing(name, trigger(name, &arguments));
		}
		Ok(())
	}

	/// The weapon of the attack as a Lua object: the bare-hands weapon for a shove, else the item in the primary hand (none when the hands hold none).
	fn weapon_value(
		&self,
		player: Entity,
		bare_hands: bool,
	) -> Result<Option<Value>, Failure> {
		if bare_hands {
			return self.bare_hands_value().map(Some);
		}
		let item = {
			let world = self.host.world().map_err(|error| error.0)?;
			let Ok(inventory) = world.part::<pz_actors::Inventory>(player) else {
				return Ok(None);
			};
			world.items().hand_item(inventory.container, Hand::Primary)
		};
		item.map(|item| self.item_value(item)).transpose()
	}

	/// The bare-hands weapon: an item of its own, made the first time an event carries it.
	fn bare_hands_value(&self) -> Result<Value, Failure> {
		let item = match self.bare_hands.get() {
			Some(item) => item,
			None => {
				let made = self.make_bare_hands()?;
				self.bare_hands.set(Some(made));
				made
			}
		};
		self.item_value(item)
	}

	fn make_bare_hands(&self) -> Result<ItemId, Failure> {
		let mut world = self.host.world_mut().map_err(|error| error.0)?;
		let started = world
			.start_item_from_text(BARE_HANDS, EmptySuffix::Allowed)
			.map_err(|error| error.to_string())?
			.ok_or_else(|| format!("the item scripts have no {BARE_HANDS}"))?;
		let item = started.item;
		world.items_mut().item_mut(item).fields_mut().mark_initialised();
		world.finish_new_item(started).map_err(|error| error.to_string())?;
		Ok(item)
	}

	/// The Lua object of an item.
	fn item_value(
		&self,
		item: ItemId,
	) -> Result<Value, Failure> {
		object_of(&self.host, &self.lua, Target::Item(item)).map_err(|error| error.0)
	}

	/// The Lua object of a character of the world (a zombie is an `IsoZombie`).
	fn character_value(
		&self,
		character: Entity,
	) -> Result<Value, Failure> {
		object_of(&self.host, &self.lua, Target::Player(character)).map_err(|error| error.0)
	}

	/// The `BodyPartType` constant of a part a hit event names.
	fn body_part_value(
		&self,
		part: ZombieHitPart,
	) -> Result<Value, Failure> {
		let name = body_part_of(part).name();
		let member = EnumValue::named(EnumClass::BodyPartType, name)
			.ok_or_else(|| format!("BodyPartType has no member {name}"))?;
		object_of(&self.host, &self.lua, Target::Enum(member)).map_err(|error| error.0)
	}

	/// A zombie that dies has the inventory of its body (the container the dead body's pockets are): made when it is first asked for, and holding the garments
	/// the zombie wore, worn where they were.
	fn give_body_inventory(
		&self,
		zombie: Entity,
	) -> Result<(), Failure> {
		let mut world = self.host.world_mut().map_err(|error| error.0)?;
		if world.part::<pz_actors::Inventory>(zombie).is_ok() {
			return Ok(());
		}
		let container = world.items_mut().add_character_inventory();
		let garments = world
			.part::<ZombieClothes>(zombie)
			.map(|clothes| clothes.worn.items)
			.unwrap_or_default();
		for garment in garments {
			let started = world
				.start_item_from_text(&garment.item_type, EmptySuffix::NotAllowed)
				.map_err(|error| error.to_string())?;
			let Some(started) = started else {
				continue;
			};
			let item = started.item;
			world.finish_new_item(started).map_err(|error| error.to_string())?;
			let mut items = world.items_mut();
			items.add_item(container, item);
			items.wear_at(container, &garment.location, item);
		}
		world
			.insert_part(
				zombie,
				pz_actors::Inventory {
					container,
				},
			)
			.map_err(|error| error.to_string())
	}
}

/// What the events after the hit read of it.
struct HitAfter {
	player: Entity,
	target: Entity,
	damage_number: f32,
	bare_hands: bool,
	killed: bool,
	trains_strength: bool,
	experience: bool,
	maintenance: Option<f32>,
}

fn body_part_of(part: ZombieHitPart) -> pz_actors::body_parts::BodyPart {
	use pz_actors::body_parts::BodyPart;
	match part {
		ZombieHitPart::Head => BodyPart::Head,
		ZombieHitPart::UpperTorso => BodyPart::TorsoUpper,
		ZombieHitPart::LowerTorso => BodyPart::TorsoLower,
	}
}
