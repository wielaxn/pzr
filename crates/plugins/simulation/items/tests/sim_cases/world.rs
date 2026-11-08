//! The state one scenario runs against, and the step interpreter. Calls are dispatched by what the receiver is;
//! each family of calls is in its own file.

use std::collections::HashMap;

use pz_data_items::items::ItemCatalog;
use pz_items::fluids::{FluidBook, FluidContainer};
use pz_items::food::{
	AgingSettings, DEFAULT_ELECTRICITY_SHUT_DAYS, DEFAULT_FRIDGE_FACTOR_OPTION,
	DEFAULT_ROT_SPEED_OPTION, WorldAgeHours, fridge_factor_for_option, rot_speed_for_option,
};
use pz_items::inventory::{
	AcceptAnything, CharacterTraits, ContainerId, Item, ItemAcceptor, ItemCategory, ItemStore,
};
use pz_items::quirks::Quirks;

use crate::scenario::{Arg, Scenario, Setup, Step};
use crate::value::Value;

/// The loaded game data every scenario shares.
pub struct Env {
	pub catalog: ItemCatalog,
	pub fluids: FluidBook,
}

/// The accept function the key ring names, standing in for the shipped Lua one: a key (category `Key`) passes.
pub struct ShippedAcceptFunctions;

impl ItemAcceptor for ShippedAcceptFunctions {
	fn accepts(
		&self,
		accept_function: &str,
		_container_item: &Item,
		candidate: &Item,
	) -> bool {
		match accept_function {
			"AcceptItemFunction.KeyRing" => candidate.category() == ItemCategory::Key,
			_ => AcceptAnything.accepts(accept_function, _container_item, candidate),
		}
	}
}

/// One scenario's world: the item store, the player, fluid containers and the named objects.
pub struct World<'e> {
	pub env: &'e Env,
	pub store: ItemStore,
	pub traits: CharacterTraits,
	pub inventory: ContainerId,
	pub tanks: Vec<FluidContainer>,
	pub clock: WorldAgeHours,
	pub aging: AgingSettings,
	pub names: HashMap<String, Value>,
	pub reads: Vec<Value>,
}

impl<'e> World<'e> {
	pub fn new(
		env: &'e Env,
		setup: &Setup,
	) -> World<'e> {
		let mut store = ItemStore::new(Quirks::default());
		let inventory = store.add_character_inventory();
		let mut names = HashMap::new();
		names.insert("player".to_owned(), Value::Character);
		names.insert("inventory".to_owned(), Value::Container(inventory));
		World {
			env,
			store,
			traits: CharacterTraits::default(),
			inventory,
			tanks: Vec::new(),
			clock: WorldAgeHours::from_clock(setup.nights, setup.hour),
			aging: aging_from(setup),
			names,
			reads: Vec::new(),
		}
	}

	/// Runs a scenario and returns what it read.
	pub fn run_scenario(
		env: &'e Env,
		scenario: &Scenario,
	) -> Result<Vec<Value>, String> {
		let mut world = World::new(env, &scenario.setup);
		world.run(&scenario.steps)?;
		Ok(world.reads)
	}

	fn run(
		&mut self,
		steps: &[Step],
	) -> Result<(), String> {
		steps.iter().try_for_each(|step| self.step(step))
	}

	fn step(
		&mut self,
		step: &Step,
	) -> Result<(), String> {
		match step {
			Step::SetClock {
				nights,
				hour,
			} => {
				self.clock = WorldAgeHours::from_clock(*nights, *hour);
				Ok(())
			}
			Step::SetMultiplier => Ok(()),
			Step::Repeat {
				times,
				steps,
			} => (0..*times).try_for_each(|_| self.run(steps)),
			Step::Call {
				on,
				function,
				args,
				save_as,
				read,
			} => {
				let args = self.resolve_args(args)?;
				let result = self
					.call(on.as_deref(), function, &args)
					.map_err(|e| format!("{function}: {e}"))?;
				if let Some(name) = save_as {
					self.names.insert(name.clone(), result.clone());
				}
				if *read {
					self.reads.push(result);
				}
				Ok(())
			}
		}
	}

	fn resolve_args(
		&self,
		args: &[Arg],
	) -> Result<Vec<Value>, String> {
		args.iter()
			.map(|arg| match arg {
				Arg::Literal(value) => Ok(value.clone()),
				Arg::Enum(member) => Ok(Value::Enum(member.clone())),
				Arg::Reference(name) => {
					self.names.get(name).cloned().ok_or_else(|| format!("no object named {name}"))
				}
			})
			.collect()
	}

	fn call(
		&mut self,
		on: Option<&str>,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match on {
			None | Some("@") => self.call_global(function, args),
			Some(class) if class.starts_with('@') => self.call_static(&class[1..], function, args),
			Some(name) => {
				let receiver = self
					.names
					.get(name)
					.cloned()
					.ok_or_else(|| format!("no object named {name}"))?;
				self.call_method(&receiver, function, args)
			}
		}
	}

	fn call_global(
		&mut self,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match (function, args) {
			("instanceItem", [Value::Text(full_type)]) => self.instance_item(full_type),
			_ => Err(format!("unsupported global function {function}")),
		}
	}

	pub fn instance_item(
		&mut self,
		full_type: &str,
	) -> Result<Value, String> {
		let script =
			self.env.catalog.get(full_type).ok_or_else(|| format!("no item {full_type}"))?;
		let item = self.store.create_item(script, &self.env.catalog, self.clock);
		Ok(Value::Item(item))
	}

	fn call_method(
		&mut self,
		receiver: &Value,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match receiver {
			Value::Item(item) => self.call_on_item(*item, function, args),
			Value::Container(container) => self.call_on_container(*container, function, args),
			Value::Character => self.call_on_character(function, args),
			Value::Traits => self.call_on_traits(function, args),
			Value::ItemList(container) => self.call_on_list(*container, function),
			Value::Tank(tank) => self.call_on_tank(*tank, function, args),
			Value::Colour(colour) => call_on_colour(colour, function),
			other => Err(format!("{other:?} has no method {function}")),
		}
	}
}

fn aging_from(setup: &Setup) -> AgingSettings {
	AgingSettings {
		rot_speed: rot_speed_for_option(setup.food_rot_speed.unwrap_or(DEFAULT_ROT_SPEED_OPTION)),
		fridge_factor: fridge_factor_for_option(
			setup.fridge_factor.unwrap_or(DEFAULT_FRIDGE_FACTOR_OPTION),
		),
		electricity_shut_days: setup.electricity_shut_days.unwrap_or(DEFAULT_ELECTRICITY_SHUT_DAYS),
	}
}

fn call_on_colour(
	colour: &[f32; 3],
	function: &str,
) -> Result<Value, String> {
	match function {
		"getR" => Ok(Value::float(colour[0])),
		"getG" => Ok(Value::float(colour[1])),
		"getB" => Ok(Value::float(colour[2])),
		_ => Err(format!("a colour has no method {function}")),
	}
}
