//! What the client that owns the zombies decides, as typed reports, and what the fight did, as events.
//!
//! The server applies the damage but does not decide whether a hit knocks a zombie down or how often a zombie thumps (spec `sim/zombie-behaviour.md`, "Behaviour"; `sim/combat-hit.md` H5). Whatever stands for the client (the
//! network layer, the Lua layer, a test) posts those decisions here; the systems of the fight take them once a tick, in the order posted.

use pz_actors::HitReport;
use pz_actors::body_parts::BodyPart;
use pz_actors::combat::hit_on_zombie::ZombieHitPart;
use pz_actors::combat::zombie_wound::ZombieWoundKind;
use pz_entities::hecs::Entity;
use pz_world::SquarePos;

use crate::logic::fight::bite::BiteVerdict;

/// One thump a zombie made on a door, a window, a barricade or a wall piece, with the number of zombies thumping the same target (the client counts them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumpReport {
	pub zombie: Entity,
	pub square: SquarePos,
	/// The object's place in the square's list; its kind (door or window) and its barricade are read from the world.
	pub index: usize,
	pub thumpers: u32,
	/// The client says the object is a player-built wall piece (the world keeps no kind for it).
	pub wall_piece: bool,
}

/// The reports waiting for the fight.
#[derive(Debug, Default)]
pub struct FightReports {
	hits: Vec<HitReport>,
	thumps: Vec<ThumpReport>,
}

impl FightReports {
	pub fn post_hit(
		&mut self,
		report: HitReport,
	) {
		self.hits.push(report);
	}

	pub fn post_thump(
		&mut self,
		report: ThumpReport,
	) {
		self.thumps.push(report);
	}

	/// Takes every waiting report: hits and thumps, each in the order posted.
	pub fn take_all(&mut self) -> (Vec<HitReport>, Vec<ThumpReport>) {
		(std::mem::take(&mut self.hits), std::mem::take(&mut self.thumps))
	}
}

/// Something the fight did that the rest of the game wants to hear of (combat-hit H7: the zombie-hit and zombie-dead events).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FightEvent {
	/// A zombie was hit; `damage_number` is the number as passed, not the damage applied.
	ZombieHit {
		zombie: Entity,
		attacker: Entity,
		part: ZombieHitPart,
		damage_number: f32,
	},
	/// A hit killed a zombie.
	ZombieDied {
		zombie: Entity,
		killer: Entity,
	},
	/// An attack made a wound.
	WoundMade {
		victim: Entity,
		part: BodyPart,
		kind: ZombieWoundKind,
	},
	/// The roll of a landed bite did not wound.
	BiteHarmless {
		zombie: Entity,
		victim: Entity,
	},
	/// The worn defense stopped a wound.
	WoundStopped {
		victim: Entity,
		part: BodyPart,
		kind: ZombieWoundKind,
	},
	/// A zombie's bite landed on its target, a measured time after its attack started. A target with a body is wounded by the chain of
	/// player-danger DG4 to DG7 in the same tick (`WoundMade` or `WoundStopped` follow).
	BiteLanded {
		zombie: Entity,
		victim: Entity,
	},
	/// A zombie's bite did not land, for this reason.
	BiteStopped {
		zombie: Entity,
		victim: Entity,
		why: BiteVerdict,
	},
	/// A thump asked the world to take health from a door or window.
	Thumped {
		square: SquarePos,
		index: usize,
		damage: i32,
	},
}

/// The events of the fight since the host last took them, in the order they happened.
#[derive(Debug, Default)]
pub struct FightEvents(Vec<FightEvent>);

impl FightEvents {
	pub fn push(
		&mut self,
		event: FightEvent,
	) {
		self.0.push(event);
	}

	pub fn events(&self) -> &[FightEvent] {
		&self.0
	}

	/// Takes every event.
	pub fn take_all(&mut self) -> Vec<FightEvent> {
		std::mem::take(&mut self.0)
	}
}
