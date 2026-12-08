//! Calls on the scenario player and the objects it hands out: its statistics, moodles, experience and trait list.

use pz_actors::Skills;
use pz_actors::ecs::components::nutrition::Nutrition;
use pz_actors::extra_stats::ExtraStats;

use crate::scenario::names::{self, AnyStat};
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
				self.world.update_character();
				Ok(Value::Nil)
			}
			"getInventory" => Ok(Value::Container(inventory)),
			"getCharacterTraits" => Ok(Value::Traits),
			"getMoodles" => Ok(Value::Moodles),
			"getStats" => Ok(Value::Stats),
			"getNutrition" => Ok(Value::Nutrition),
			"Eat" => self.eat(args),
			"DrinkFluid" => self.drink_fluid(args),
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

	fn eat(&mut self, args: &[Value]) -> Result<Value, String> {
		let food = first(args)?.as_item()?;
		let fraction = second(args)?.as_f32()?;
		self.world
			.eat(self.player, food, fraction)
			.map_err(|e| e.to_string())?;
		Ok(Value::Nil)
	}

	fn drink_fluid(&mut self, args: &[Value]) -> Result<Value, String> {
		let item = first(args)?.as_item()?;
		let share = second(args)?.as_f32()?;
		self.world
			.drink_fluid(self.player, item, share)
			.map_err(|e| e.to_string())?;
		Ok(Value::Nil)
	}

	pub fn call_on_stats(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		let stat = names::any_stat(first(args)?.enum_name()?)?;
		match function {
			"get" => self.read_stat(stat),
			"set" => self.write_stat(stat, second(args)?.as_f64()?),
			_ => Err(missing(function)),
		}
	}

	fn read_stat(&self, stat: AnyStat) -> Result<Value, String> {
		let value = match stat {
			AnyStat::Body(stat) => self.world.stat(self.player, stat),
			AnyStat::Extra(stat) => self
				.world
				.part::<ExtraStats>(self.player)
				.map(|extra| extra.get(stat)),
		};
		value.map(Value::float).map_err(|e| e.to_string())
	}

	fn write_stat(&mut self, stat: AnyStat, value: f64) -> Result<Value, String> {
		match stat {
			AnyStat::Body(stat) => self.world.set_stat(self.player, stat, value),
			AnyStat::Extra(stat) => self
				.world
				.change_part(self.player, |extra: &mut ExtraStats| extra.set(stat, value)),
		}
		.map(|()| Value::Nil)
		.map_err(|e| e.to_string())
	}

	pub fn call_on_nutrition(&mut self, function: &str) -> Result<Value, String> {
		let held: Nutrition = self.world.part(self.player).map_err(|e| e.to_string())?;
		match function {
			"getCalories" => Ok(Value::float(held.calories)),
			"getLipids" => Ok(Value::float(held.lipids)),
			"getCarbohydrates" => Ok(Value::float(held.carbohydrates)),
			"getProteins" => Ok(Value::float(held.proteins)),
			_ => Err(format!("the nutrition has no method {function}")),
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
			"setPerkBoost" => self.change_skills(|skills| {
				skills.set_boost_level(perk, args[1].as_i32().unwrap_or_default());
			}),
			"addXpMultiplier" => {
				let (value, last_level) = (args[1].as_f32()?, args[3].as_i32()?);
				self.change_skills(|skills| skills.add_multiplier(perk, value, last_level))
			}
			"getMultiplier" => {
				let skills: Skills = self.world.part(self.player).map_err(|e| e.to_string())?;
				Ok(Value::float(skills.multiplier(perk)))
			}
			"setXPToLevel" => {
				let level = second(args)?.as_i32()? as u8;
				self.change_skills(|skills| skills.start_at_level(perk, level))
			}
			_ => Err(format!("the experience has no method {function}")),
		}
	}

	fn change_skills(&mut self, change: impl FnOnce(&mut Skills)) -> Result<Value, String> {
		self.world
			.change_part(self.player, change)
			.map_err(|e| e.to_string())?;
		Ok(Value::Nil)
	}

	pub fn call_on_traits(&mut self, function: &str, args: &[Value]) -> Result<Value, String> {
		match function {
			"add" => {
				let identifier = names::trait_identifier(first(args)?.enum_name()?)?;
				self.world
					.change_known_traits(self.player, |known| {
						known.add(&identifier);
					})
					.map_err(|e| e.to_string())?;
				Ok(Value::Nil)
			}
			_ => Err(format!("the trait list has no method {function}")),
		}
	}
}
