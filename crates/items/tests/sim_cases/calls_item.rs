//! Calls on items: weight, condition, food, drainables, bags.

use pz_items::food::Food;
use pz_items::inventory::ItemId;

use crate::value::Value;
use crate::world::World;

impl World<'_> {
	pub fn call_on_item(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		if let Some(result) = self.item_weight_call(item, function, args) {
			return result;
		}
		if let Some(result) = self.bag_call(item, function, args) {
			return result;
		}
		if let Some(result) = self.condition_call(item, function, args) {
			return result;
		}
		if let Some(result) = self.food_call(item, function, args) {
			return result;
		}
		if let Some(result) = self.drainable_call(item, function, args) {
			return result;
		}
		Err(format!("item has no method {function}"))
	}

	fn item_weight_call(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Option<Result<Value, String>> {
		let store = &mut self.store;
		Some(match function {
			"setActualWeight" => args[0].as_f32().map(|weight| {
				store.item_mut(item).set_actual_weight(weight);
				Value::Nil
			}),
			"getActualWeight" => Ok(Value::float(store.item(item).actual_weight())),
			"getWeight" => Ok(Value::float(store.item(item).weight())),
			"getContentsWeight" => Ok(Value::float(store.contents_weight(item))),
			"getUnequippedWeight" => Ok(Value::float(store.unequipped_weight(item))),
			"getEquippedWeight" => Ok(Value::float(store.equipped_weight(item))),
			"getHotbarEquippedWeight" => Ok(Value::float(store.hotbar_equipped_weight(item))),
			"getInventoryWeight" => Ok(Value::float(store.bag_inventory_weight(item))),
			"getMaxItemSize" => Ok(Value::float(store.item(item).max_item_size())),
			"getCategory" => Ok(store
				.item(item)
				.category()
				.name()
				.map_or(Value::Nil, |name| Value::Text(name.to_owned()))),
			_ => return None,
		})
	}

	fn bag_call(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Option<Result<Value, String>> {
		let inner = self.store.item(item).inner_container()?;
		Some(match function {
			"getInventory" => Ok(Value::Container(inner)),
			"setCapacity" => args[0].as_i32().map(|capacity| {
				self.store.set_container_capacity(inner, capacity);
				Value::Nil
			}),
			"getCapacity" => Ok(self
				.store
				.item_capacity(item)
				.map_or(Value::Nil, Value::int)),
			"getEffectiveCapacity" => Ok(self
				.store
				.item_effective_capacity(item, &self.traits)
				.map_or(Value::Nil, Value::int)),
			"setWeightReduction" => args[0].as_i32().map(|percent| {
				self.store.set_container_weight_reduction(inner, percent);
				Value::Nil
			}),
			"getWeightReduction" => Ok(Value::int(self.store.container(inner).weight_reduction())),
			_ => return None,
		})
	}

	fn condition_call(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Option<Result<Value, String>> {
		let condition = self.store.item_mut(item).condition_mut();
		Some(match function {
			"getCondition" => Ok(Value::int(condition.current())),
			"getConditionMax" => Ok(Value::int(condition.max())),
			"getConditionLowerChance" => Ok(Value::int(condition.lower_chance_one_in())),
			"isBroken" => Ok(Value::Bool(condition.is_broken())),
			"setCondition" => args[0].as_i32().map(|value| {
				condition.set_current(value);
				Value::Nil
			}),
			"setConditionMax" => args[0].as_i32().map(|value| {
				condition.set_max(value);
				Value::Nil
			}),
			_ => return None,
		})
	}

	fn food_call(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Option<Result<Value, String>> {
		if function == "updateAge" {
			self.store.item(item).food()?;
			self.store.update_food_age(item, self.clock, &self.aging);
			return Some(Ok(Value::Nil));
		}
		let quirks = *self.store.quirks();
		let food = self.store.item_mut(item).food_mut()?;
		Some(food_value(food, function, args, &quirks))
	}

	fn drainable_call(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Option<Result<Value, String>> {
		if function == "Use" {
			self.store.item(item).drainable()?;
			self.store.use_drainable(item);
			return Some(Ok(Value::Nil));
		}
		let drainable = self.store.item_mut(item).drainable_mut()?;
		Some(match function {
			"getCurrentUses" => Ok(Value::int(drainable.current_uses())),
			"getMaxUses" => Ok(Value::int(drainable.max_uses())),
			"getCurrentUsesFloat" => Ok(Value::float(drainable.current_uses_float())),
			"getUseDelta" => Ok(Value::float(drainable.use_delta())),
			"setCurrentUses" => args[0].as_i32().map(|uses| {
				drainable.set_current_uses(uses);
				Value::Nil
			}),
			"setCurrentUsesFloat" => args[0].as_f64().map(|fraction| {
				drainable.set_current_uses_float(fraction);
				Value::Nil
			}),
			_ => return None,
		})
	}
}

fn food_value(
	food: &mut Food,
	function: &str,
	args: &[Value],
	quirks: &pz_items::quirks::Quirks,
) -> Result<Value, String> {
	match function {
		"getAge" => Ok(Value::float(food.age())),
		"isFresh" => Ok(Value::Bool(food.is_fresh())),
		"isRotten" => Ok(Value::Bool(food.is_rotten())),
		"isCooked" => Ok(Value::Bool(food.is_cooked())),
		"isBurnt" => Ok(Value::Bool(food.is_burnt())),
		"getHungChange" => Ok(Value::float(food.stored_hunger())),
		"getHungerChange" => Ok(Value::float(food.hunger_change(quirks))),
		"getThirstChange" => Ok(Value::float(food.thirst_change())),
		"getStressChange" => Ok(Value::float(food.stress_change())),
		"getEnduranceChange" => Ok(Value::float(food.endurance_change())),
		"getBoredomChange" => Ok(Value::float(food.boredom_change())),
		"getUnhappyChange" => Ok(Value::float(food.unhappy_change())),
		"setAge" => args[0].as_f32().map(|days| {
			food.set_age(days);
			Value::Nil
		}),
		"setHungChange" => args[0].as_f32().map(|hunger| {
			food.set_stored_hunger(hunger);
			Value::Nil
		}),
		"setCooked" => args[0].as_bool().map(|flag| {
			food.set_cooked(flag);
			Value::Nil
		}),
		"setBurnt" => args[0].as_bool().map(|flag| {
			food.set_burnt(flag);
			Value::Nil
		}),
		_ => Err(format!("food has no method {function}")),
	}
}
