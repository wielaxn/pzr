//! Calls on containers, item lists and the static `ItemContainer.new`.

use pz_items::inventory::ContainerId;

use crate::scenario::run::Run;
use crate::scenario::value::Value;

impl Run<'_> {
	pub fn call_on_container(
		&mut self,
		container: ContainerId,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let traits = self
			.world
			.capacity_traits(self.player)
			.map_err(|e| e.to_string())?;
		match function {
			"getCapacity" => Ok(Value::int(self.world.items().container_capacity(container))),
			"getEffectiveCapacity" => Ok(Value::int(
				self.world
					.items()
					.container_effective_capacity(container, &traits),
			)),
			"getCapacityWeight" => Ok(Value::float(self.world.items().capacity_weight(container))),
			"getContentsWeight" => Ok(Value::float(
				self.world.items().container_contents_weight(container),
			)),
			"getFreeCapacity" => Ok(Value::float(
				self.world.items().free_capacity(container, &traits),
			)),
			"isFull" => Ok(Value::Bool(self.world.items().is_full(container, &traits))),
			"getMaxWeight" => Ok(Value::float(self.world.items().max_weight(container))),
			"getWeightReduction" => Ok(Value::int(
				self.world.items().container(container).weight_reduction(),
			)),
			"isFridge" => Ok(Value::Bool(
				self.world.items().container(container).is_fridge(),
			)),
			"isFreezer" => Ok(Value::Bool(
				self.world.items().container(container).is_freezer(),
			)),
			"getItems" => Ok(Value::ItemList(container)),
			"hasRoomFor" => self.has_room_for(container, args),
			"isItemAllowed" => {
				let item = args[0].as_item()?;
				Ok(Value::Bool(self.world.items().is_item_allowed(
					container,
					item,
					&*self.world.item_acceptor().0,
				)))
			}
			"setCapacity" => {
				self.world
					.items_mut()
					.set_container_capacity(container, args[0].as_i32()?);
				Ok(Value::Nil)
			}
			"setWeightReduction" => {
				self.world
					.items_mut()
					.set_container_weight_reduction(container, args[0].as_i32()?);
				Ok(Value::Nil)
			}
			"setType" => match &args[0] {
				Value::Text(container_type) => {
					self.world
						.items_mut()
						.set_container_type(container, container_type);
					Ok(Value::Nil)
				}
				other => Err(format!("setType wants text, got {other:?}")),
			},
			"AddItem" => self.add_item(container, &args[0]),
			"contains" => {
				let item = args[0].as_item()?;
				Ok(Value::Bool(
					self.world.items().container(container).lists(item),
				))
			}
			_ => Err(format!("a container has no method {function}")),
		}
	}

	/// `hasRoomFor(character, item or weight)`.
	fn has_room_for(&self, container: ContainerId, args: &[Value]) -> Result<Value, String> {
		let traits = self
			.world
			.capacity_traits(self.player)
			.map_err(|e| e.to_string())?;
		let store = self.world.items();
		let room = match &args[1] {
			Value::Item(item) => {
				store.has_room_for_item(container, &traits, *item, &*self.world.item_acceptor().0)
			}
			weight => store.has_room_for_weight(container, &traits, weight.as_f32()?),
		};
		Ok(Value::Bool(room))
	}

	/// `AddItem(item)`, or `AddItem("Base.Type")` which makes the item first.
	fn add_item(&mut self, container: ContainerId, what: &Value) -> Result<Value, String> {
		let made = match what {
			Value::Text(full_type) => self.instance_item(full_type)?,
			other => {
				// CO12: an item added by object is aged first, in the container it leaves.
				self.world.update_food_age(other.as_item()?);
				other.clone()
			}
		};
		self.world.items_mut().add_item(container, made.as_item()?);
		Ok(made)
	}

	pub fn call_on_list(&self, container: ContainerId, function: &str) -> Result<Value, String> {
		match function {
			"size" => Ok(Value::int(
				self.world.items().container(container).items().len() as i32,
			)),
			_ => Err(format!("a list has no method {function}")),
		}
	}

	pub fn call_static(
		&mut self,
		class: &str,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match (class, function) {
			("ItemContainer", "new") => Ok(Value::Container(
				self.world.items_mut().add_free_container(),
			)),
			("IsoZombie", "new") => Ok(self.new_zombie()),
			_ => self.call_static_fluid(class, function, args),
		}
	}
}
