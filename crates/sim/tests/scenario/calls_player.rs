//! Calls on the scenario player and the objects it hands out: its statistics, moodles, experience and trait list.

use crate::scenario::names;
use crate::scenario::run::Run;
use crate::scenario::value::Value;

fn missing(function: &str) -> String {
	format!("no support for {function} with these arguments")
}

fn first(args: &[Value]) -> Result<&Value, String> {
	args.first().ok_or_else(|| "missing argument".to_owned())
}

fn second(args: &[Value]) -> Result<&Value, String> {
	args.get(1).ok_or_else(|| "missing argument".to_owned())
}

impl Run<'_> {
	pub fn call_on_player(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		let player = self.player;
		let inventory = self.world.inventory_of(player).map_err(|e| e.to_string())?;
		match function {
			"update" => {
				self.world
					.update_character(player)
					.map_err(|e| e.to_string())?;
				Ok(Value::Nil)
			}
			"getInventory" => Ok(Value::Container(inventory)),
			"getCharacterTraits" => Ok(Value::Traits),
			"getMoodles" => Ok(Value::Moodles),
			"getStats" => Ok(Value::Stats),
			"getXp" => Ok(Value::Experience),
			"getPerkLevel" => {
				let perk = names::perk(first(args)?.enum_name()?)?;
				let level = self
					.world
					.perk_level(player, perk)
					.map_err(|e| e.to_string())?;
				Ok(Value::int(i32::from(level)))
			}
			"setPerkLevelDebug" => {
				let perk = names::perk(first(args)?.enum_name()?)?;
				let level = second(args)?.as_i32()?;
				self.world
					.set_perk_level_debug(player, perk, level as u8)
					.map_err(|e| e.to_string())?;
				Ok(Value::Nil)
			}
			"getMaxWeight" => {
				let weight = self
					.world
					.max_carry_weight(player)
					.map_err(|e| e.to_string())?;
				Ok(Value::float(weight))
			}
			"getWeightMod" => {
				let modifier = self
					.world
					.weight_modifier(player)
					.map_err(|e| e.to_string())?;
				Ok(Value::float(modifier))
			}
			"getInventoryWeight" => Ok(Value::float(self.world.items().carried_weight(inventory))),
			"isOverEncumbered" => Ok(Value::Bool(
				self.world.items().is_over_encumbered(inventory),
			)),
			"setPrimaryHandItem" => {
				let item = first(args)?.as_item()?;
				self.world
					.items_mut()
					.set_primary_hand(inventory, Some(item));
				Ok(Value::Nil)
			}
			"setSecondaryHandItem" => {
				let item = first(args)?.as_item()?;
				self.world
					.items_mut()
					.set_secondary_hand(inventory, Some(item));
				Ok(Value::Nil)
			}
			"setClothingItem_Back" => {
				let item = first(args)?.as_item()?;
				self.world.items_mut().wear_on_back(inventory, Some(item));
				Ok(Value::Nil)
			}
			_ => self.call_on_player_movement(function, args),
		}
	}

	pub fn call_on_stats(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		let stat = names::stat(first(args)?.enum_name()?)?;
		match function {
			"get" => {
				let value = self
					.world
					.stat(self.player, stat)
					.map_err(|e| e.to_string())?;
				Ok(Value::float(value))
			}
			"set" => {
				let value = second(args)?.as_f64()?;
				self.world
					.set_stat(self.player, stat, value)
					.map_err(|e| e.to_string())?;
				Ok(Value::Nil)
			}
			_ => Err(missing(function)),
		}
	}

	pub fn call_on_moodles(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		match function {
			"getMoodleLevel" => {
				let moodle = names::moodle(first(args)?.enum_name()?)?;
				let level = self
					.world
					.moodle_level(self.player, moodle)
					.map_err(|e| e.to_string())?;
				Ok(Value::int(i32::from(level)))
			}
			_ => Err(format!("the moodles have no method {function}")),
		}
	}

	pub fn call_on_experience(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		let perk = names::perk(first(args)?.enum_name()?)?;
		match function {
			"getXP" => {
				let points = self
					.world
					.experience_points(self.player, perk)
					.map_err(|e| e.to_string())?;
				Ok(Value::float(points))
			}
			"AddXP" => {
				let amount = second(args)?.as_f32()?;
				let boost = args.get(3).ok_or("AddXP needs five arguments")?.as_bool()?;
				self.world
					.add_experience(self.player, perk, amount, boost)
					.map_err(|e| e.to_string())?;
				Ok(Value::Nil)
			}
			_ => Err(format!("the experience has no method {function}")),
		}
	}

	pub fn call_on_traits(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		match function {
			"add" => {
				let which = names::character_trait(first(args)?.enum_name()?)?;
				self.world
					.add_trait(self.player, which)
					.map_err(|e| e.to_string())?;
				Ok(Value::Nil)
			}
			_ => Err(format!("the trait list has no method {function}")),
		}
	}
}
