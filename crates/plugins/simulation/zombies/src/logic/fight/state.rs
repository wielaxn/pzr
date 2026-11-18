//! What a fighting zombie is doing, as components (spec `sim/client-rates.md` Z2 to Z5).
//!
//! A zombie that fights has a [`Fight`] and a [`ZombieBody`]; the plugin of the fight gives them to every zombie. Without that plugin no
//! zombie has a `Fight` and the chase rules run as they always did.

use pz_actors::combat::hit_on_zombie::ZombieHitPart;
use pz_core::Tick;

/// The unit vector a staggered zombie moves along: away from the one who hit it.
pub type Away = (f64, f64);

/// What the zombie does now. Each state with a length carries the tick it ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FightState {
	/// Not fighting: the chase rules move it.
	Free,
	/// Running at the target at the lunge speed until it touches it (F1).
	Lunging,
	/// One cycle of an attack, standing, begun at `since`; the bite lands a measured time after that (`BiteTunables::delay_s`).
	Attacking {
		since: Tick,
		until: Tick,
	},
	/// Pushed back by a hit.
	StaggeredBack {
		until: Tick,
		away: Away,
	},
	/// Falling after a knock-down; the time on the ground that follows was drawn when the zombie was knocked down.
	Falling {
		until: Tick,
		lies_for_s: f64,
	},
	/// Lying on the ground.
	Lying {
		until: Tick,
	},
	/// Getting up; the chase goes on afterwards.
	GettingUp {
		until: Tick,
	},
	/// Eating the body of a downed target, since this tick (the shuffle toward the body lasts a short while from the start).
	Eating {
		since: Tick,
	},
	/// Dead.
	Dead,
}

impl FightState {
	/// The name the game reports for the state (client-rates Z3, Z4), `None` when the zombie is not fighting.
	pub fn reported_name(self) -> Option<&'static str> {
		match self {
			FightState::Free | FightState::Dead => None,
			FightState::Lunging => Some("lunge"),
			FightState::Attacking {
				..
			} => Some("attack"),
			FightState::StaggeredBack {
				..
			} => Some("stagger back"),
			FightState::Falling {
				..
			} => Some("fall down"),
			FightState::Lying {
				..
			} => Some("on ground"),
			FightState::GettingUp {
				..
			} => Some("get up"),
			FightState::Eating {
				..
			} => Some("eat body"),
		}
	}

	/// Whether the zombie is on the ground or falling: a hit does not stagger it again, and it cannot lunge or attack.
	pub fn is_down(self) -> bool {
		matches!(
			self,
			FightState::Falling { .. } | FightState::Lying { .. } | FightState::GettingUp { .. }
		)
	}
}

/// The component: what the zombie is doing in the fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fight(pub FightState);

impl Fight {
	/// A zombie not fighting.
	pub const fn free() -> Fight {
		Fight(FightState::Free)
	}

	/// Whether the chase rules must leave the zombie alone: it is in a state of the fight.
	pub fn holds_zombie(&self) -> bool {
		self.0 != FightState::Free
	}
}

/// The component: the zombie's health and its count of recent hits.
///
/// The count only rises: how fast it falls in play is a rate of the zombie's own update and is not measured (combat-hit H4).
#[derive(Debug, Clone, Copy, PartialEq)]
// pzr:dev D043 the count of recent hits never falls and a dead zombie stays in the world as an entity; the rate the count falls at and the body left behind were not measured
pub struct ZombieBody {
	pub health: f32,
	pub recent_hits: u32,
	/// What the latest hit did, `None` until the zombie is hit.
	pub last_hit: Option<LastHit>,
	/// A weapon hit flagged the zombie to become a crawler (one in 30 hits that leave a standing zombie alive: 20 of 600 in ZC-RUN-2a). The change to
	/// crawling after the fall was not seen in the stock run (a useless zombie stays upright), so nothing reads the flag but the tests and the events.
	pub crawler_flag: bool,
}

/// What a hit leaves on the zombie besides its health and the count: the force it was pushed with, how long it staggers, the part it
/// landed on and whether the attacker was in front (spec `sim/combat-hit.md` Behaviour, H5, H6). The animation reads it to choose the
/// stagger and the fall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastHit {
	pub hit_force: f32,
	pub stagger_time_mod: f32,
	pub part: ZombieHitPart,
	/// The zombie faced the attacker when it was hit (combat-hit H1).
	pub attacker_in_front: bool,
}

/// The marker: this character is down (dead or lying), so zombies eat it instead of chasing it (client-rates Z3). The layer that decides
/// when a character is down puts it on and takes it off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Downed;
