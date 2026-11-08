//! Zombie ownership and state packets (spec packets-second-set Z1 to Z4).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Update bit: the movement state follows.
const UPDATE_STATE: u8 = 1;
/// Update bit: a target follows.
const UPDATE_TARGET: u8 = 2;
/// Update bit: a prediction follows.
const UPDATE_PREDICTION: u8 = 4;
/// Update bit: animation variables follow.
const UPDATE_VARIABLES: u8 = 8;
/// Update bit: a path goal follows.
const UPDATE_PATH: u8 = 16;
/// Update bit: a reanimated body follows (not decoded).
const UPDATE_REANIMATED_BODY: u8 = 32;
/// Update bit: a floor level follows.
const UPDATE_LEVEL: u8 = 64;
/// Update bit: grapple information follows.
const UPDATE_GRAPPLE: u8 = 128;

const GOAL_NONE: u8 = 0;
const GOAL_CHARACTER: u8 = 1;
const GOAL_LOCATION: u8 = 2;
const GOAL_SOUND: u8 = 3;

/// The zombies the receiving client simulates (id 45, server to client), spec Z1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZombieList {
	/// Online ids of the zombies the client owns; the whole list each time.
	pub owned: Vec<i16>,
}

impl ZombieList {
	/// Reads the list.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let count = r.count_i16()?;
		Ok(Self {
			owned: r.list(count, |r| r.i16())?,
		})
	}

	/// Writes the list.
	pub fn write(&self, w: &mut Writer) {
		w.count_i16(self.owned.len(), "owned zombies");
		for &zombie in &self.owned {
			w.i16(zombie);
		}
	}
}

/// Whom a zombie hunts, how long ago it saw flesh, and the angle to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZombieTarget {
	/// Online id of the target.
	pub target: i16,
	/// Time since flesh was seen.
	pub since_seen_flesh: i16,
	/// Angle to the target.
	pub target_angle: i16,
}

/// Where a zombie predicts it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZombiePrediction {
	/// Speed modifier.
	pub speed_modifier: i16,
	/// Prediction kind (1, 2, 7, 8 seen).
	pub kind: u8,
	/// Real position x.
	pub real_x: f32,
	/// Real position y.
	pub real_y: f32,
	/// Real floor level.
	pub real_z: u8,
}

/// Where a zombie's path leads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathGoal {
	/// No goal (0).
	None,
	/// A character, by online id (1).
	Character(i16),
	/// A location x, y, z (2).
	Location([f32; 3]),
	/// A sound at x, y, z (3).
	Sound([f32; 3]),
}

impl PathGoal {
	fn read(r: &mut Reader) -> Result<Self> {
		Ok(match r.u8()? {
			GOAL_NONE => Self::None,
			GOAL_CHARACTER => Self::Character(r.i16()?),
			GOAL_LOCATION => Self::Location([r.f32()?, r.f32()?, r.f32()?]),
			GOAL_SOUND => Self::Sound([r.f32()?, r.f32()?, r.f32()?]),
			other => {
				return Err(ProtocolError::UnsupportedVariant {
					what: "path goal",
					value: u32::from(other),
				});
			}
		})
	}

	fn write(&self, w: &mut Writer) {
		match self {
			Self::None => w.u8(GOAL_NONE),
			Self::Character(player) => {
				w.u8(GOAL_CHARACTER);
				w.i16(*player);
			}
			Self::Location(point) => write_goal_point(w, GOAL_LOCATION, point),
			Self::Sound(point) => write_goal_point(w, GOAL_SOUND, point),
		}
	}
}

fn write_goal_point(w: &mut Writer, goal: u8, point: &[f32; 3]) {
	w.u8(goal);
	for &value in point {
		w.f32(value);
	}
}

/// The zombie that holds this one, and how.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieGrapple {
	/// Online id of the grappler.
	pub grappled_by: i16,
	/// Grapple type name.
	pub grapple_type: String,
}

/// One zombie's state (spec Z2). Which optional parts follow is set by the update bits, which are derived from the
/// parts present.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieRecord {
	/// Online id.
	pub id: i16,
	/// Position x in tiles.
	pub x: f32,
	/// Position y in tiles.
	pub y: f32,
	/// Outfit id.
	pub outfit: i32,
	/// Health (scale unconfirmed).
	pub health: i16,
	/// Walk style.
	pub walk_type: u8,
	/// Animation variables as a bit set (bit 8).
	pub variables: Option<i16>,
	/// Floor level (bit 64).
	pub level: Option<u8>,
	/// Target (bit 2).
	pub target: Option<ZombieTarget>,
	/// Facing angle in radians.
	pub direction: f32,
	/// Prediction (bit 4).
	pub prediction: Option<ZombiePrediction>,
	/// Movement state number (bit 1).
	pub state: Option<u8>,
	/// Path goal (bit 16).
	pub path_goal: Option<PathGoal>,
	/// Grapple (bit 128).
	pub grapple: Option<ZombieGrapple>,
	/// Skin texture index.
	pub skin: i32,
}

impl ZombieRecord {
	/// Reads one record. A reanimated body (bit 32) is refused.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let id = r.i16()?;
		let update = r.u8()?;
		if update & UPDATE_REANIMATED_BODY != 0 {
			return Err(ProtocolError::UnsupportedVariant {
				what: "zombie update bit",
				value: u32::from(UPDATE_REANIMATED_BODY),
			});
		}
		let x = r.f32()?;
		let y = r.f32()?;
		let outfit = r.i32()?;
		let health = r.i16()?;
		let walk_type = r.u8()?;
		let variables = read_if(update, UPDATE_VARIABLES, r, |r| r.i16())?;
		let level = read_if(update, UPDATE_LEVEL, r, |r| r.u8())?;
		let target = read_if(update, UPDATE_TARGET, r, read_target)?;
		let direction = r.f32()?;
		let prediction = read_if(update, UPDATE_PREDICTION, r, read_prediction)?;
		let state = read_if(update, UPDATE_STATE, r, |r| r.u8())?;
		let path_goal = read_if(update, UPDATE_PATH, r, PathGoal::read)?;
		let grapple = read_if(update, UPDATE_GRAPPLE, r, read_grapple)?;
		let skin = r.i32()?;
		Ok(Self {
			id,
			x,
			y,
			outfit,
			health,
			walk_type,
			variables,
			level,
			target,
			direction,
			prediction,
			state,
			path_goal,
			grapple,
			skin,
		})
	}

	/// The update byte: one bit per optional part present.
	fn update_bits(&self) -> u8 {
		[
			(UPDATE_STATE, self.state.is_some()),
			(UPDATE_TARGET, self.target.is_some()),
			(UPDATE_PREDICTION, self.prediction.is_some()),
			(UPDATE_VARIABLES, self.variables.is_some()),
			(UPDATE_PATH, self.path_goal.is_some()),
			(UPDATE_LEVEL, self.level.is_some()),
			(UPDATE_GRAPPLE, self.grapple.is_some()),
		]
		.into_iter()
		.filter(|&(_, present)| present)
		.fold(0, |bits, (bit, _)| bits | bit)
	}

	/// Writes one record.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.id);
		w.u8(self.update_bits());
		w.f32(self.x);
		w.f32(self.y);
		w.i32(self.outfit);
		w.i16(self.health);
		w.u8(self.walk_type);
		if let Some(variables) = self.variables {
			w.i16(variables);
		}
		if let Some(level) = self.level {
			w.u8(level);
		}
		if let Some(target) = self.target {
			w.i16(target.target);
			w.i16(target.since_seen_flesh);
			w.i16(target.target_angle);
		}
		w.f32(self.direction);
		if let Some(prediction) = self.prediction {
			write_prediction(w, &prediction);
		}
		if let Some(state) = self.state {
			w.u8(state);
		}
		if let Some(goal) = &self.path_goal {
			goal.write(w);
		}
		if let Some(grapple) = &self.grapple {
			w.i16(grapple.grappled_by);
			w.string(&grapple.grapple_type);
		}
		w.i32(self.skin);
	}
}

fn read_if<T>(
	update: u8,
	bit: u8,
	r: &mut Reader,
	read: impl FnOnce(&mut Reader) -> Result<T>,
) -> Result<Option<T>> {
	if update & bit == 0 {
		return Ok(None);
	}
	read(r).map(Some)
}

fn read_target(r: &mut Reader) -> Result<ZombieTarget> {
	Ok(ZombieTarget {
		target: r.i16()?,
		since_seen_flesh: r.i16()?,
		target_angle: r.i16()?,
	})
}

fn read_prediction(r: &mut Reader) -> Result<ZombiePrediction> {
	Ok(ZombiePrediction {
		speed_modifier: r.i16()?,
		kind: r.u8()?,
		real_x: r.f32()?,
		real_y: r.f32()?,
		real_z: r.u8()?,
	})
}

fn write_prediction(w: &mut Writer, prediction: &ZombiePrediction) {
	w.i16(prediction.speed_modifier);
	w.u8(prediction.kind);
	w.f32(prediction.real_x);
	w.f32(prediction.real_y);
	w.u8(prediction.real_z);
}

fn read_grapple(r: &mut Reader) -> Result<ZombieGrapple> {
	Ok(ZombieGrapple {
		grappled_by: r.i16()?,
		grapple_type: r.string()?,
	})
}

fn read_records(r: &mut Reader) -> Result<Vec<ZombieRecord>> {
	let count = r.count_i16()?;
	r.list(count, ZombieRecord::read)
}

fn write_records(w: &mut Writer, zombies: &[ZombieRecord]) {
	w.count_i16(zombies.len(), "zombie records");
	for zombie in zombies {
		zombie.write(w);
	}
}

/// The owner's report of its zombies (ids 46 unreliable and 47 reliable, client to server), spec Z3.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieSimulation {
	/// The zombies.
	pub zombies: Vec<ZombieRecord>,
}

impl ZombieSimulation {
	/// Reads the report.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			zombies: read_records(r)?,
		})
	}

	/// Writes the report.
	pub fn write(&self, w: &mut Writer) {
		write_records(w, &self.zombies);
	}
}

/// The server's relay of zombie states (ids 48 unreliable and 49 reliable, server to client), spec Z4.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieSynchronization {
	/// Whether another player is close to these zombies.
	pub player_nearby: Flag,
	/// The zombies.
	pub zombies: Vec<ZombieRecord>,
}

impl ZombieSynchronization {
	/// Reads the relay.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			player_nearby: r.flag()?,
			zombies: read_records(r)?,
		})
	}

	/// Writes the relay.
	pub fn write(&self, w: &mut Writer) {
		w.flag(self.player_nearby);
		write_records(w, &self.zombies);
	}
}
