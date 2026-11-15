//! Running one scenario on a real [`World`]: the state it runs against, and the step interpreter. Calls are
//! dispatched by what the receiver is; each family of calls is in its own file.

use std::collections::HashMap;
use std::sync::Arc;

use pz_actors::CharacterSpec;
use pz_actors::SimOptions;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_entities::hecs::Entity;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{AcceptAnything, Item, ItemAcceptor, ItemClass};

use crate::scenario::golden::ProfessionTable;
use crate::scenario::parse::{Arg, Scenario, Step};
use crate::scenario::setup::{CaseOptions, raw_multiplier, start_clock, starts_in_room};
use crate::scenario::value::Value;

/// The accept function the key ring names, standing in for the shipped Lua one: a key (category `Key`) passes.
struct ShippedAcceptFunctions;

impl ItemAcceptor for ShippedAcceptFunctions {
	fn accepts(
		&self,
		accept_function: &str,
		container_item: &Item,
		candidate: &Item,
	) -> bool {
		match accept_function {
			"AcceptItemFunction.KeyRing" => candidate.class() == ItemClass::Key,
			_ => AcceptAnything.accepts(accept_function, container_item, candidate),
		}
	}
}

/// The seed of the random stream of every scenario world.
const SCENARIO_SEED: u64 = 1;

/// One scenario's world and the objects its steps named.
pub struct Run<'a> {
	pub world: CharacterHost,
	pub player: Entity,
	pub professions: &'a ProfessionTable,
	pub names: HashMap<String, Value>,
	pub reads: Vec<Value>,
	/// The zombie objects the steps made, as (x, y, z).
	pub zombies: Vec<[f64; 3]>,
}

/// Runs a scenario and returns what it read.
pub fn run_scenario(
	scenario: &Scenario,
	item_data: Option<Arc<ItemEnvironment>>,
	professions: &ProfessionTable,
) -> Result<Vec<Value>, String> {
	let mut run = Run::new(scenario, item_data, professions)?;
	run.steps(&scenario.steps)?;
	Ok(run.reads)
}

impl<'a> Run<'a> {
	/// The world a case starts in: its options, its clock and multiplier, and the scenario player with the
	/// names that exist before step 1 (spec scenario-format).
	fn new(
		scenario: &Scenario,
		item_data: Option<Arc<ItemEnvironment>>,
		professions: &'a ProfessionTable,
	) -> Result<Run<'a>, String> {
		let setup = &scenario.setup;
		let options = SimOptions::from_source(&CaseOptions(setup));
		let mut world = CharacterHost::new(
			SCENARIO_SEED,
			HostSetup {
				options,
				item_data,
				..HostSetup::default()
			},
		);
		world.set_item_acceptor(Box::new(ShippedAcceptFunctions));
		let (nights, hour) = start_clock(setup);
		world.set_clock_time(nights, hour);
		world.fix_raw_multiplier(Some(raw_multiplier(setup)));
		let player = world.spawn_character(CharacterSpec {
			in_room: starts_in_room(setup),
			..CharacterSpec::default()
		});
		let inventory = world.inventory_of(player).map_err(|e| e.to_string())?;
		let names = HashMap::from([
			("player".to_owned(), Value::Player),
			("inventory".to_owned(), Value::Container(inventory)),
			("stats".to_owned(), Value::Stats),
			("xp".to_owned(), Value::Experience),
		]);
		Ok(Run {
			world,
			player,
			professions,
			names,
			reads: Vec::new(),
			zombies: Vec::new(),
		})
	}

	fn steps(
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
				self.world.set_clock_time(*nights, *hour);
				Ok(())
			}
			Step::SetMultiplier {
				raw,
			} => {
				self.world.fix_raw_multiplier(Some(*raw));
				Ok(())
			}
			Step::Repeat {
				times,
				steps,
			} => (0..*times).try_for_each(|_| self.steps(steps)),
			Step::Profession {
				id,
			} => self.choose_profession(id),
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

	fn choose_profession(
		&mut self,
		id: &str,
	) -> Result<(), String> {
		let boosts = self
			.professions
			.get(id)
			.ok_or_else(|| format!("no recorded boosts for profession {id}"))?;
		self.world.choose_profession(self.player, boosts.clone()).map_err(|e| e.to_string())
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
			("getCombatConfig", []) => Ok(Value::CombatConfig),
			("getCell", []) => Ok(Value::Cell),
			_ => Err(format!("unsupported global function {function}")),
		}
	}

	pub fn instance_item(
		&mut self,
		full_type: &str,
	) -> Result<Value, String> {
		let item = self.world.instance_item(full_type).map_err(|e| e.to_string())?;
		Ok(Value::Item(item))
	}

	fn call_method(
		&mut self,
		receiver: &Value,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match receiver {
			Value::Player => self.call_on_player(function, args),
			Value::Stats => self.call_on_stats(function, args),
			Value::Experience => self.call_on_experience(function, args),
			Value::Moodles => self.call_on_moodles(function, args),
			Value::Traits => self.call_on_traits(function, args),
			Value::Item(item) => self.call_on_item(*item, function, args),
			Value::Container(container) => self.call_on_container(*container, function, args),
			Value::ItemList(container) => self.call_on_list(*container, function),
			Value::Tank(tank) => self.call_on_tank(*tank, function, args),
			Value::ItemFluids(item) => self.call_on_item_fluids(*item, function, args),
			Value::Colour(colour) => call_on_colour(colour, function),
			Value::BodyDamage => self.call_on_body_damage(function, args),
			Value::Nutrition => self.call_on_nutrition(function),
			Value::BodyPart(part) => self.call_on_body_part(*part, function, args),
			Value::CombatConfig => self.call_on_combat_config(function, args),
			Value::Zombie(index) => self.call_on_zombie(*index, function, args),
			other => Err(format!("{other:?} has no method {function}")),
		}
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
