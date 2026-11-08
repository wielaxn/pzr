//! Combat reports: weapon attacks and zombie bites (spec packets-second-set C1 to C4).

use crate::error::{ProtocolError, Result};
use crate::messages::combat_parts::{Fall, HitReportHead, PlayerCombatant, ZombieCombatant};
use crate::reader::Reader;
use crate::writer::Writer;

/// Report type of an attack on a square (the type ids of `packet-ids.tsv`).
pub const REPORT_SQUARE: i32 = 153;
/// Report type of an attack on an object.
pub const REPORT_OBJECT: i32 = 154;
/// Report type of an attack on a vehicle.
pub const REPORT_VEHICLE: i32 = 155;
/// Report type of an attack on a zombie.
pub const REPORT_ZOMBIE: i32 = 156;
/// Report type of an attack on a player.
pub const REPORT_PLAYER: i32 = 157;

/// What an attack was aimed at.
#[derive(Debug, Clone, PartialEq)]
pub enum HitTarget {
	/// A square (153): position x, y, z.
	Square([f32; 3]),
	/// An object (154): position x, y, z and the object's index.
	Object {
		/// Position x, y, z.
		position: [f32; 3],
		/// Object index.
		object_index: i32,
	},
	/// A vehicle (155): its online id.
	Vehicle(i16),
	/// A zombie (156) and where it falls.
	Zombie {
		/// The zombie.
		zombie: ZombieCombatant,
		/// Where it ends up.
		fall: Fall,
	},
	/// A player (157) and where the victim falls.
	Player {
		/// The victim.
		victim: Box<PlayerCombatant>,
		/// Where it ends up.
		fall: Fall,
	},
}

impl HitTarget {
	fn report_type(&self) -> i32 {
		match self {
			Self::Square(_) => REPORT_SQUARE,
			Self::Object { .. } => REPORT_OBJECT,
			Self::Vehicle(_) => REPORT_VEHICLE,
			Self::Zombie { .. } => REPORT_ZOMBIE,
			Self::Player { .. } => REPORT_PLAYER,
		}
	}

	fn read(report_type: i32, r: &mut Reader) -> Result<Self> {
		Ok(match report_type {
			REPORT_SQUARE => Self::Square(read_position(r)?),
			REPORT_OBJECT => Self::Object {
				position: read_position(r)?,
				object_index: r.i32()?,
			},
			REPORT_VEHICLE => Self::Vehicle(r.i16()?),
			REPORT_ZOMBIE => Self::Zombie {
				zombie: ZombieCombatant::read(r)?,
				fall: Fall::read(r)?,
			},
			REPORT_PLAYER => Self::Player {
				victim: Box::new(PlayerCombatant::read(r)?),
				fall: Fall::read(r)?,
			},
			other => {
				return Err(ProtocolError::UnsupportedVariant {
					what: "hit report type",
					value: other as u32,
				});
			}
		})
	}

	fn write(&self, w: &mut Writer) {
		match self {
			Self::Square(position) => write_position(w, position),
			Self::Object {
				position,
				object_index,
			} => {
				write_position(w, position);
				w.i32(*object_index);
			}
			Self::Vehicle(vehicle) => w.i16(*vehicle),
			Self::Zombie { zombie, fall } => {
				zombie.write(w);
				fall.write(w);
			}
			Self::Player { victim, fall } => {
				victim.write(w);
				fall.write(w);
			}
		}
	}
}

fn read_position(r: &mut Reader) -> Result<[f32; 3]> {
	Ok([r.f32()?, r.f32()?, r.f32()?])
}

fn write_position(w: &mut Writer, position: &[f32; 3]) {
	for &value in position {
		w.f32(value);
	}
}

/// One attack: the common head and what it was aimed at.
#[derive(Debug, Clone, PartialEq)]
pub struct HitReport {
	/// Attacker, weapon, hits and tracers.
	pub head: HitReportHead,
	/// What was attacked.
	pub target: HitTarget,
}

/// Player hit (id 152, both ways), spec C1: a report of attacks with one weapon.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerHit {
	/// Local player slot from a client; attacker's online id from the server.
	pub player: i16,
	/// Item id of the weapon.
	pub weapon: i32,
	/// One report per target.
	pub reports: Vec<HitReport>,
}

impl PlayerHit {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let player = r.i16()?;
		let weapon = r.i32()?;
		let count = usize::from(r.u8()?);
		let reports = r.list(count, |r| {
			let report_type = r.i32()?;
			let head = HitReportHead::read(r)?;
			let target = HitTarget::read(report_type, r)?;
			Ok(HitReport { head, target })
		})?;
		Ok(Self {
			player,
			weapon,
			reports,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
		w.i32(self.weapon);
		w.count_u8(self.reports.len(), "hit reports");
		for report in &self.reports {
			w.i32(report.target.report_type());
			report.head.write(w);
			report.target.write(w);
		}
	}
}

/// Zombie bites player (id 159, both ways), spec C4. The server relays it unchanged.
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieBitesPlayer {
	/// The biting zombie.
	pub zombie: ZombieCombatant,
	/// The victim.
	pub victim: PlayerCombatant,
	/// 1 eating body target, 2 attack did damage, 4 bite defended, 8 scratch, 16 laceration.
	pub bite_flags: i16,
	/// Hit direction in radians.
	pub hit_direction: f32,
	/// Name of the hit reaction ("Bite").
	pub hit_reaction: String,
	/// Index in the body part list.
	pub body_part: u8,
}

impl ZombieBitesPlayer {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			zombie: ZombieCombatant::read(r)?,
			victim: PlayerCombatant::read(r)?,
			bite_flags: r.i16()?,
			hit_direction: r.f32()?,
			hit_reaction: r.string()?,
			body_part: r.u8()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		self.zombie.write(w);
		self.victim.write(w);
		w.i16(self.bite_flags);
		w.f32(self.hit_direction);
		w.string(&self.hit_reaction);
		w.u8(self.body_part);
	}
}
