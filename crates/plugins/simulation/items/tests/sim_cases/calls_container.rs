//! Calls on containers, the player, the trait list and item lists, and the static `ItemContainer.new`.

use pz_items::inventory::ContainerId;

use crate::value::Value;
use crate::world::{ShippedAcceptFunctions, World};

impl World<'_> {
	pub fn call_on_container(
		&mut self,
		container: ContainerId,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let traits = self.traits;
		let store = &self.store;
		match function {
			"getCapacity" => Ok(Value::int(store.container_capacity(container))),
			"getEffectiveCapacity" => {
				Ok(Value::int(store.container_effective_capacity(container, &traits)))
			}
			"getCapacityWeight" => Ok(Value::float(store.capacity_weight(container))),
			"getContentsWeight" => Ok(Value::float(store.container_contents_weight(container))),
			"getFreeCapacity" => Ok(Value::float(store.free_capacity(container, &traits))),
			"isFull" => Ok(Value::Bool(store.is_full(container, &traits))),
			"getMaxWeight" => Ok(Value::float(store.max_weight(container))),
			"getWeightReduction" => Ok(Value::int(store.container(container).weight_reduction())),
			"isFridge" => Ok(Value::Bool(store.container(container).is_fridge())),
			"isFreezer" => Ok(Value::Bool(store.container(container).is_freezer())),
			"getItems" => Ok(Value::ItemList(container)),
			"hasRoomFor" => self.has_room_for(container, args),
			"isItemAllowed" => {
				let item = args[0].as_item()?;
				Ok(Value::Bool(store.is_item_allowed(container, item, &ShippedAcceptFunctions)))
			}
			"setCapacity" => {
				self.store.set_container_capacity(container, args[0].as_i32()?);
				Ok(Value::Nil)
			}
			"setWeightReduction" => {
				self.store.set_container_weight_reduction(container, args[0].as_i32()?);
				Ok(Value::Nil)
			}
			"setType" => match &args[0] {
				Value::Text(container_type) => {
					self.store.set_container_type(container, container_type);
					Ok(Value::Nil)
				}
				other => Err(format!("setType wants text, got {other:?}")),
			},
			"AddItem" => self.add_item(container, &args[0]),
			_ => Err(format!("a container has no method {function}")),
		}
	}

	/// `hasRoomFor(character, item or weight)`.
	fn has_room_for(
		&self,
		container: ContainerId,
		args: &[Value],
	) -> Result<Value, String> {
		let room = match &args[1] {
			Value::Item(item) => self.store.has_room_for_item(
				container,
				&self.traits,
				*item,
				&ShippedAcceptFunctions,
			),
			weight => self.store.has_room_for_weight(container, &self.traits, weight.as_f32()?),
		};
		Ok(Value::Bool(room))
	}

	/// `AddItem(item)`, or `AddItem("Base.Type")` which makes the item first.
	fn add_item(
		&mut self,
		container: ContainerId,
		what: &Value,
	) -> Result<Value, String> {
		let made = match what {
			Value::Text(full_type) => self.instance_item(full_type)?,
			other => {
				// CO12: an item added by object is aged first, in the container it leaves.
				self.store.update_food_age(other.as_item()?, self.clock, &self.aging);
				other.clone()
			}
		};
		self.store.add_item(container, made.as_item()?);
		Ok(made)
	}

	pub fn call_on_list(
		&self,
		container: ContainerId,
		function: &str,
	) -> Result<Value, String> {
		match function {
			"size" => Ok(Value::int(self.store.container(container).items().len() as i32)),
			_ => Err(format!("a list has no method {function}")),
		}
	}

	pub fn call_on_character(
		&mut self,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let inventory = self.inventory;
		match function {
			"getInventory" => Ok(Value::Container(inventory)),
			"getCharacterTraits" => Ok(Value::Traits),
			"getMaxWeight" => Ok(Value::float(self.store.max_weight(inventory))),
			"getInventoryWeight" => Ok(Value::float(self.store.carried_weight(inventory))),
			"isOverEncumbered" => Ok(Value::Bool(self.store.is_over_encumbered(inventory))),
			"setPrimaryHandItem" => {
				self.store.set_primary_hand(inventory, Some(args[0].as_item()?));
				Ok(Value::Nil)
			}
			"setSecondaryHandItem" => {
				self.store.set_secondary_hand(inventory, Some(args[0].as_item()?));
				Ok(Value::Nil)
			}
			"setClothingItem_Back" => {
				self.store.wear_on_back(inventory, Some(args[0].as_item()?));
				Ok(Value::Nil)
			}
			_ => Err(format!("the player has no method {function}")),
		}
	}

	pub fn call_on_traits(
		&mut self,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match (function, args) {
			("add", [Value::Enum(member)]) => {
				match member.as_str() {
					"CharacterTrait.ORGANIZED" => self.traits.organized = true,
					"CharacterTrait.DISORGANIZED" => self.traits.disorganized = true,
					other => return Err(format!("trait {other} changes no container rule")),
				}
				Ok(Value::Nil)
			}
			_ => Err(format!("the trait list has no method {function}")),
		}
	}

	pub fn call_static(
		&mut self,
		class: &str,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match (class, function) {
			("ItemContainer", "new") => Ok(Value::Container(self.store.add_free_container())),
			_ => self.call_static_fluid(class, function, args),
		}
	}
}
