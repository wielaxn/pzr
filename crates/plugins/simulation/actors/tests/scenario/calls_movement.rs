//! Calls of the movement and combat cases on the player and the objects it hands out: speed variables, body parts,
//! the combat configuration and zombies made in a script.

use pz_actors::body_parts::{BodyPart, Injuries};
use pz_actors::ecs::calls::combat::AttackTarget;

use crate::scenario::names;
use crate::scenario::run::Run;
use crate::scenario::value::Value;

/// The scenario player stands here. The cases only use distances between it and the zombies they make.
const PLAYER_X: f64 = 10776.5;
const PLAYER_Y: f64 = 9764.5;

fn argument(
	args: &[Value],
	index: usize,
) -> Result<&Value, String> {
	args.get(index).ok_or_else(|| "missing argument".to_owned())
}

impl Run<'_> {
	/// Player calls of the movement and combat cases.
	pub fn call_on_player_movement(
		&mut self,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let player = self.player;
		let failed = |e: pz_actors::headless::HostError| e.to_string();
		match function {
			"calculateBaseSpeed" => {
				Ok(Value::float(self.world.calculate_base_speed(player).map_err(failed)?))
			}
			"getVariableFloat" => self.variable_float(args),
			"getRunSpeedModifier" => {
				Ok(Value::float(self.world.movement(player).map_err(failed)?.gear.shoe))
			}
			"updateSpeedModifiers" => {
				self.world.update_speed_modifiers(player).map_err(failed)?;
				Ok(Value::Nil)
			}
			"setWornItem" => {
				let location = match argument(args, 0)? {
					Value::Text(location) => location.clone(),
					other => return Err(format!("expected a body location, got {other:?}")),
				};
				let item = argument(args, 1)?.as_item()?;
				self.world.wear_item(player, &location, item).map_err(failed)?;
				Ok(Value::Nil)
			}
			"getBodyDamage" => Ok(Value::BodyDamage),
			"getX" => Ok(Value::Number(PLAYER_X)),
			"getY" => Ok(Value::Number(PLAYER_Y)),
			"getWeaponLevel" => {
				Ok(Value::int(i32::from(self.world.weapon_level(player).map_err(failed)?)))
			}
			"calculateCritChance" => self.critical_chance_against(argument(args, 0)?),
			_ => Err(format!("the player has no method {function}")),
		}
	}

	/// `getVariableFloat(name, default)`: the speed variables by their animation names.
	fn variable_float(
		&self,
		args: &[Value],
	) -> Result<Value, String> {
		let Value::Text(name) = argument(args, 0)? else {
			return Err("getVariableFloat wants a name".to_owned());
		};
		let variables = self.world.movement(self.player).map_err(|e| e.to_string())?.variables;
		match name.as_str() {
			"WalkSpeed" => Ok(Value::float(variables.walk)),
			"RunSpeed" => Ok(Value::float(variables.run)),
			"WalkInjury" => Ok(Value::float(variables.walk_injury)),
			"IdleSpeed" => Ok(Value::float(variables.idle)),
			_ => Ok(argument(args, 1)?.clone()),
		}
	}

	fn critical_chance_against(
		&self,
		target: &Value,
	) -> Result<Value, String> {
		let Value::Zombie(index) = target else {
			return Err(format!("expected a zombie, got {target:?}"));
		};
		let [x, y, _] = self.zombies[*index];
		let distance = (x - PLAYER_X).hypot(y - PLAYER_Y);
		let chance = self
			.world
			.critical_chance(
				self.player,
				AttackTarget {
					distance_tiles: distance as f32,
				},
			)
			.map_err(|e| e.to_string())?;
		Ok(Value::int(chance))
	}

	/// `getBodyDamage` calls.
	pub fn call_on_body_damage(
		&mut self,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match function {
			"getBodyPart" => {
				Ok(Value::BodyPart(names::body_part(argument(args, 0)?.enum_name()?)?))
			}
			_ => Err(format!("the body damage has no method {function}")),
		}
	}

	/// Setters of one body part's injuries.
	pub fn call_on_body_part(
		&mut self,
		part: BodyPart,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let number = || argument(args, 0).and_then(Value::as_f32);
		let flag = || argument(args, 0).and_then(Value::as_bool);
		let second_number = || argument(args, 1).and_then(Value::as_f32);
		self.world
			.change_part(self.player, |injuries: &mut Injuries| {
				let injury = injuries.part_mut(part);
				match function {
					"setScratchTime" => injury.scratch_time = number()?,
					"setCutTime" => injury.cut_time = number()?,
					"setBurnTime" => injury.burn_time = number()?,
					"setDeepWoundTime" => injury.deep_wound_time = number()?,
					"setBiteTime" => injury.bite_time = number()?,
					"setFractureTime" => injury.fracture_time = number()?,
					"setStitchTime" => injury.stitch_time = number()?,
					"setAdditionalPain" => injury.additional_pain = number()?,
					"setBandaged" => injury.bandaged = flag()?,
					"setDeepWounded" => injury.deep_wounded = flag()?,
					"setHaveGlass" => injury.has_glass = flag()?,
					"setHaveBullet" => injury.has_bullet = flag()?,
					"setSplint" => {
						injury.splinted = flag()?;
						injury.splint_factor = second_number()?;
					}
					_ => return Err(format!("a body part has no method {function}")),
				}
				Ok(Value::Nil)
			})
			.map_err(|e| e.to_string())?
	}

	/// `getCombatConfig():get` and `:set`.
	pub fn call_on_combat_config(
		&mut self,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let key = names::combat_key(argument(args, 0)?.enum_name()?)?;
		match function {
			"get" => Ok(Value::Number(self.world.combat_config().get(key))),
			"set" => {
				let value = argument(args, 1)?.as_f64()?;
				self.world.combat_config_mut().set(key, value);
				Ok(Value::Nil)
			}
			_ => Err(format!("the combat configuration has no method {function}")),
		}
	}

	/// `IsoZombie.new(cell)`: a zombie at the origin that is in no cell.
	pub fn new_zombie(&mut self) -> Value {
		self.zombies.push([0.0, 0.0, 0.0]);
		Value::Zombie(self.zombies.len() - 1)
	}

	/// Position setters of a zombie made in a script.
	pub fn call_on_zombie(
		&mut self,
		index: usize,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let axis = match function {
			"setX" => 0,
			"setY" => 1,
			"setZ" => 2,
			_ => return Err(format!("a zombie has no method {function}")),
		};
		self.zombies[index][axis] = argument(args, 0)?.as_f64()?;
		Ok(Value::Nil)
	}
}
