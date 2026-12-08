//! Reading scenario lines (`pzr-sim-scenario/1`) and running their steps on the scenario player.

use std::collections::HashMap;

use serde_json::Value;

use pz_probe_kit::sim_cases::case_lines;

use pz_actors::body_parts::BodyPart;

use crate::golden::ProfessionTable;
use crate::injury_calls::{call_body_damage, call_injury_player, call_part};
use crate::names;
use crate::player::{ScenarioPlayer, conditions_from_setup, experience_multipliers_from_setup};

/// A value a step read. The rules here only produce numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Read(pub f64);

/// One case.
pub struct Scenario {
	pub id: String,
	setup: Value,
	steps: Vec<Value>,
	/// Absolute tolerance for every number read (`tol`).
	pub tolerance: f64,
	/// Relative tolerance per read index (`rtol`).
	pub relative_tolerance: HashMap<usize, f64>,
}

/// The committed cases of one file, in order.
pub fn load_cases(
	folder: &str,
	name: &str,
) -> Vec<Scenario> {
	case_lines(folder, name)
		.iter()
		.map(|line| Scenario::parse(&serde_json::from_str(line).expect("a case line is JSON")))
		.collect()
}

impl Scenario {
	fn parse(line: &Value) -> Scenario {
		let relative_tolerance = line["rtol"]
			.as_object()
			.map(|map| {
				map.iter()
					.filter_map(|(index, tol)| Some((index.parse().ok()?, tol.as_f64()?)))
					.collect()
			})
			.unwrap_or_default();
		Scenario {
			id: line["id"].as_str().unwrap_or_default().to_owned(),
			setup: line["setup"].clone(),
			steps: line["steps"].as_array().cloned().unwrap_or_default(),
			tolerance: line["tol"].as_f64().unwrap_or(0.0),
			relative_tolerance,
		}
	}

	/// Runs the steps and returns the reads, or the reason a step cannot run.
	pub fn run(
		&self,
		professions: &ProfessionTable,
	) -> Result<Vec<Read>, String> {
		let mut run = Run {
			player: ScenarioPlayer::new(
				conditions_from_setup(&self.setup),
				experience_multipliers_from_setup(&self.setup),
			),
			professions,
			names: HashMap::new(),
			reads: Vec::new(),
		};
		run.steps(&self.steps)?;
		Ok(run.reads)
	}
}

/// Which part of the scenario player a name in the steps stands for.
#[derive(Clone, Copy)]
pub(crate) enum Target {
	Player,
	Stats,
	Traits,
	Experience,
	Moodles,
	BodyDamage,
	Part(BodyPart),
}

struct Run<'a> {
	player: ScenarioPlayer,
	professions: &'a ProfessionTable,
	names: HashMap<String, Target>,
	reads: Vec<Read>,
}

impl Run<'_> {
	fn steps(
		&mut self,
		steps: &[Value],
	) -> Result<(), String> {
		for step in steps {
			match step["op"].as_str() {
				Some("call") => self.call(step)?,
				Some("repeat") => self.repeat(step)?,
				Some("profession") => self.choose_profession(step)?,
				other => return Err(format!("step `{other:?}` is not supported")),
			}
		}
		Ok(())
	}

	fn repeat(
		&mut self,
		step: &Value,
	) -> Result<(), String> {
		let times = step["n"].as_u64().ok_or("repeat without a count")?;
		let inner = step["steps"].as_array().ok_or("repeat without steps")?;
		for _ in 0..times {
			self.steps(inner)?;
		}
		Ok(())
	}

	fn choose_profession(
		&mut self,
		step: &Value,
	) -> Result<(), String> {
		let id = step["id"].as_str().ok_or("profession without an id")?;
		let boosts = self
			.professions
			.get(id)
			.ok_or_else(|| format!("no recorded boosts for profession {id}"))?;
		self.player.profession = boosts.clone();
		Ok(())
	}

	fn target(
		&self,
		name: &str,
	) -> Result<Target, String> {
		match name {
			"player" => Ok(Target::Player),
			"stats" => Ok(Target::Stats),
			"xp" => Ok(Target::Experience),
			other => self.names.get(other).copied().ok_or_else(|| format!("unknown name {other}")),
		}
	}

	fn call(
		&mut self,
		step: &Value,
	) -> Result<(), String> {
		let target = self.target(step["on"].as_str().ok_or("call without a target")?)?;
		let function = step["fn"].as_str().ok_or("call without a function")?;
		let args = step["args"].as_array().map(Vec::as_slice).unwrap_or_default();
		let outcome = self.dispatch(target, function, args)?;
		if let Some(name) = step["as"].as_str() {
			match &outcome {
				Outcome::Object(object) => {
					self.names.insert(name.to_owned(), *object);
				}
				Outcome::Part(part) => {
					self.names.insert(name.to_owned(), Target::Part(*part));
				}
				_ => {}
			}
		}
		if step["read"].as_bool() == Some(true) {
			match outcome {
				Outcome::Read(value) => self.reads.push(value),
				_ => return Err(format!("{function} has nothing to read")),
			}
		}
		Ok(())
	}

	fn dispatch(
		&mut self,
		target: Target,
		function: &str,
		args: &[Value],
	) -> Result<Outcome, String> {
		match (target, function) {
			(Target::Player, "update") => {
				self.player.update();
				Ok(Outcome::Nothing)
			}
			(Target::Player, "getCharacterTraits") => Ok(Outcome::Object(Target::Traits)),
			(Target::Player, "getMoodles") => Ok(Outcome::Object(Target::Moodles)),
			(Target::Player, "getBodyDamage") => Ok(Outcome::Object(Target::BodyDamage)),
			(Target::Player, "getStats") => Ok(Outcome::Object(Target::Stats)),
			(Target::Player, "isDead" | "setReduceInfectionPower" | "getReduceInfectionPower") => {
				call_injury_player(&mut self.player, function, args)
			}
			(Target::BodyDamage, _) => call_body_damage(&mut self.player, function, args),
			(Target::Part(part), _) => call_part(&mut self.player, part, function, args),
			(Target::Player, "getPerkLevel") => {
				let perk = names::perk(text(args, 0)?)?;
				Ok(number(f64::from(self.player.perk_level(perk))))
			}
			(Target::Player, "setPerkLevelDebug") => {
				let perk = names::perk(text(args, 0)?)?;
				self.player.set_perk_level_debug(perk, number_arg(args, 1)? as u8);
				Ok(Outcome::Nothing)
			}
			(Target::Player, "getMaxWeight") => Ok(number(f64::from(self.player.max_weight()))),
			(Target::Player, "getWeightMod") => {
				Ok(number(f64::from(self.player.weight_modifier())))
			}
			(Target::Stats, "get") => match names::any_stat(text(args, 0)?)? {
				names::AnyStat::Body(stat) => Ok(number(f64::from(self.player.stats.get(stat)))),
				names::AnyStat::Extra(stat) => Ok(number(f64::from(self.player.extra.get(stat)))),
			},
			(Target::Stats, "set") => {
				let value = number_arg(args, 1)?;
				match names::any_stat(text(args, 0)?)? {
					names::AnyStat::Body(stat) => self.player.stats.set(stat, value),
					names::AnyStat::Extra(stat) => self.player.extra.set(stat, value),
				}
				Ok(Outcome::Nothing)
			}
			(Target::Traits, "add") => {
				self.player.traits.add(names::character_trait(text(args, 0)?)?);
				Ok(Outcome::Nothing)
			}
			(Target::Moodles, "getMoodleLevel") => {
				let moodle = names::moodle(text(args, 0)?)?;
				Ok(number(f64::from(self.player.moodles.level(moodle))))
			}
			(Target::Experience, "getXP") => {
				let perk = names::perk(text(args, 0)?)?;
				Ok(number(f64::from(self.player.experience.points(perk))))
			}
			(Target::Experience, "AddXP") => {
				let perk = names::perk(text(args, 0)?)?;
				let boost =
					args.get(3).and_then(Value::as_bool).ok_or("AddXP needs five arguments")?;
				self.player.add_experience(perk, number_arg(args, 1)? as f32, boost);
				Ok(Outcome::Nothing)
			}
			_ => Err(format!("call `{function}` is not supported")),
		}
	}
}

/// What a call gave back.
pub(crate) enum Outcome {
	Nothing,
	Object(Target),
	Part(BodyPart),
	Read(Read),
}

pub(crate) fn number(value: f64) -> Outcome {
	Outcome::Read(Read(value))
}

pub(crate) fn text(
	args: &[Value],
	index: usize,
) -> Result<&str, String> {
	let argument = args.get(index).ok_or("missing argument")?;
	argument["enum"].as_str().ok_or_else(|| format!("argument {index} is not an enum value"))
}

pub(crate) fn number_arg(
	args: &[Value],
	index: usize,
) -> Result<f64, String> {
	args.get(index)
		.and_then(Value::as_f64)
		.ok_or_else(|| format!("argument {index} is not a number"))
}
