//! What the client that owns the zombies decides, as typed reports, and what the fight did, as events.
//!
//! The server applies the damage but does not decide when an attack lands, on which part, whether a hit knocks a zombie down or how
//! often a zombie thumps (spec `sim/zombie-behaviour.md`, "Behaviour"; `sim/combat-hit.md` H5). Whatever stands for the client (the
//! network layer, the Lua layer, a test) posts those decisions here; the systems of the fight take them once a tick, in the order posted.

use pz_actors::body_parts::BodyPart;
use pz_actors::combat::hit_on_zombie::{HitWeapon, ZombieHitPart};
use pz_actors::combat::zombie_wound::ZombieWoundKind;
use pz_entities::hecs::Entity;
use pz_world::SquarePos;

use crate::logic::fight::bite::BiteVerdict;

/// A weapon hit on a zombie, as the attacker's client reports it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitReport {
	pub zombie: Entity,
	pub attacker: Entity,
	pub weapon: HitWeapon,
	/// The weapon level the attacker reads for the weapon (combat-hit W1).
	pub weapon_level: u8,
	pub strength_level: u8,
	/// The damage number the swing or shot rolled, and the scale the caller chose.
	pub damage_number: f32,
	pub delta: f32,
	pub held_in_both_hands: bool,
	/// The hit is a report that the server only applies.
	pub remote: bool,
	pub ignore_damage: bool,
	/// The client decided the hit knocks the zombie down (decided from the weapon's knock-down value and the zombie's state).
	pub knocks_down: bool,
}

/// An attack of a zombie that the client decided has landed, on the part it asked, through the defense worn there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandingReport {
	pub zombie: Entity,
	pub victim: Entity,
	pub part: BodyPart,
	/// The sum of the worn defense against the kind of wound the attack makes, as a percentage (clothing D1 to D5). The kind is rolled
	/// by the server, so the client gives the defense for each of the three.
	pub defense: Defense,
}

/// The defense worn at a part, per kind of wound, in percent (clothing: bite defense for a bite, scratch defense for the other two).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Defense {
	pub bite: f32,
	pub scratch: f32,
}

impl Defense {
	/// The defense that works against a wound of this kind.
	pub fn against(
		self,
		kind: ZombieWoundKind,
	) -> f32 {
		match kind {
			ZombieWoundKind::Bite => self.bite,
			ZombieWoundKind::Laceration | ZombieWoundKind::Scratch => self.scratch,
		}
	}
}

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
	landings: Vec<LandingReport>,
	thumps: Vec<ThumpReport>,
}

impl FightReports {
	pub fn post_hit(
		&mut self,
		report: HitReport,
	) {
		self.hits.push(report);
	}

	pub fn post_landing(
		&mut self,
		report: LandingReport,
	) {
		self.landings.push(report);
	}

	pub fn post_thump(
		&mut self,
		report: ThumpReport,
	) {
		self.thumps.push(report);
	}

	/// Takes every waiting report: hits, landings and thumps, each in the order posted.
	pub fn take_all(&mut self) -> (Vec<HitReport>, Vec<LandingReport>, Vec<ThumpReport>) {
		(
			std::mem::take(&mut self.hits),
			std::mem::take(&mut self.landings),
			std::mem::take(&mut self.thumps),
		)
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
	/// The worn defense stopped a wound.
	WoundStopped {
		victim: Entity,
		part: BodyPart,
		kind: ZombieWoundKind,
	},
	/// A zombie's bite landed on its target, a measured time after its attack started. The wound it would make is the client's to decide (a
	/// `LandingReport` with the part and the worn defense); the fight makes none by itself.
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
